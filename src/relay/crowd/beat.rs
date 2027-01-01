//! One beat of one stretch: what each person in it is sent now (docs/design/flood-defense.md sections 14, 16 and 21).
//!
//! It copies where everybody near is, once, into rows of numbers beside each other, and works from the copy: no lock is held but
//! that of the person who is looked at, which nobody else wants. In ONE message for each person, in this order:
//! - who came into their view, whole (`game_player_joined` when they have just joined the world, else `game_in_view`), and
//!   who left it (`game_player_left`, `game_out_of_view`): within `in_view_m`, and out again past `out_of_view_m`, the gap
//!   keeping somebody at the edge from flickering. In a crowd the nearest `most_in_view` players, and out again when a quarter more than that
//!   are nearer. Whoever a crowd takes out of view is a number in the beat's bytes, and comes back with their next row: the app
//!   keeps in mind who they are (`View::met`). At most `meets_a_beat` are told of anew, the nearest first;
//! - the news about whom they see ([`super::Crowd::tell`]);
//! - the rows that are due (humanity_core::move_row): the few nearest whenever they move, the next ones several times a second,
//!   everybody else in view the less often the more are nearer (`paces`, `others_every_s`). Each row says how soon the next may be expected, and the
//!   game draws people that much later, on a smooth curve (net/sync.rs), so nobody is seen to stop and start. A row that waits is never
//!   lost: the newest goes when its time comes, with the moment it was true, so whoever stops is seen to stop there and
//!   then. Of somebody who does not move only their place is said again now and then (`still_every_s`).
//!
//! The numbers are the ship's rules (data/ship/shared_world.ron `delivery`).

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use axum::extract::ws::Message;
use glam::Vec3;
use humanity_core::move_row;
use humanity_core::round_the_ring::counted_near;
use humanity_ship::moves::Pace;

use super::ground::Ground;
use super::walker::{Card, Seen, View, Walker};
use super::{frame, held, Crowd, News, Stretch, Told};
use crate::relay::relay::notice_text;

/// So many people are looked at in one piece of work: some tenths of a millisecond.
pub const PIECE: usize = 32;
/// How often it is asked how long a message takes to somebody (world_room.rs).
const PING_EVERY: Duration = Duration::from_secs(2);
/// The most news kept for somebody whose line has no room.
const NEWS_KEPT: usize = 100;

/// Everybody near the stretch, as they were when the beat began. The lists beside each other, sorted by `ids`.
#[derive(Default)]
struct Near {
    ids: Vec<u64>,
    x: Vec<f32>,
    y: Vec<f32>,
    /// Along the ring, never more than half way round either way.
    z: Vec<f32>,
    /// Which move it is (0: none to send) and where in `rows` it stands.
    moves: Vec<(u64, u32, u32)>,
    /// Whether it is a player, and not one of the crew.
    players: Vec<bool>,
    rows: Vec<u8>,
    bodies: Vec<Body>,
}

struct Body {
    /// Which person it is; None for one of the crew.
    player: Option<Arc<Walker>>,
    card: Arc<Card>,
    at: [f32; 3],
    rotation: [f32; 4],
    came: u64,
    woke: bool,
    /// What whoever a crew member comes into view of is sent: the same for all of them, so written once.
    comes: OnceLock<Message>,
    /// The same of a person, and what whoever they joined in view of is sent: what stands before who they are, which each is told
    /// as far as they may know it, and what stands behind.
    met: OnceLock<(String, String)>,
    joins: OnceLock<(String, String)>,
}

pub struct Beat {
    stretch: Arc<Stretch>,
    nth: u64,
    ground: Arc<Ground>,
    near: Near,
    people: Vec<Arc<Walker>>,
    news: Vec<News>,
    /// Seconds between two rows, the same in beats, for each pace, the others last.
    paces: Vec<(f32, u64)>,
    still: u64,
    /// Pieces not done yet.
    left: AtomicUsize,
    asked: Option<Instant>,
}

/// What a worker keeps between two people, so that nothing is made anew for each.
#[derive(Default)]
pub struct Scratch {
    seen: Vec<Seen>,
    /// How far each of `Near` is, squared.
    far: Vec<f32>,
    /// Those in view who have a move: how far (squared), which of `Near`, which of `seen`.
    moving: Vec<(f32, u32, u32)>,
    away: Vec<f32>,
    rows: Vec<(f32, Vec<u8>)>,
    met: Vec<u32>,
}

/// How far each pace reaches for somebody with players at these distances (squared, in any order): the first that
/// reaches past a player is theirs.
fn reaches(paces: &[Pace], away: &mut [f32]) -> Vec<f32> {
    let reach = |p: &Pace| {
        let within = p.within_m * p.within_m;
        if away.len() > p.nearest { within.min(*away.select_nth_unstable_by(p.nearest, f32::total_cmp).1) } else { within }
    };
    paces.iter().map(reach).collect()
}

/// How far somebody sees other players (squared) who has `players` at these distances: who comes into view, and who stays in it. `view` is that
/// with few people about; with more than `most` near, as far as the nearest so many reach, and a quarter more of them.
fn sees_to(view: (f32, f32), most: usize, away: &mut [f32]) -> (f32, f32) {
    if away.len() <= most {
        return view;
    }
    let (_, last, further) = away.select_nth_unstable_by(most - 1, f32::total_cmp);
    let last = *last;
    let stays = match most / 4 {
        0 => last,
        more if further.len() > more => *further.select_nth_unstable_by(more - 1, f32::total_cmp).1,
        _ => view.1,
    };
    (view.0.min(last), view.1.min(stays))
}

/// A stretch whose beat is done may have its next.
struct Done<'a>(&'a Beat, &'a Crowd);

impl Drop for Done<'_> {
    fn drop(&mut self) {
        if self.0.left.fetch_sub(1, Ordering::AcqRel) == 1 {
            self.0.stretch.busy.store(false, Ordering::Release);
            self.1.times.since("a beat, from its tick until the last of a stretch is looked at", self.0.asked);
        }
    }
}

impl Beat {
    /// Copy where everybody near `stretch` is. None when nobody is in it any more.
    pub fn of(crowd: &Crowd, stretch: Arc<Stretch>, nth: u64, asked: Option<Instant>) -> Option<Beat> {
        let step = crowd.times.step("a beat: copies who is near");
        let ground = crowd.ground();
        let (people, mut walkers) = {
            let here = crowd.here();
            let of = |at: i32| here.stretches.get(&at).map(|(_, people)| people.as_slice()).unwrap_or_default();
            let near: Vec<Arc<Walker>> = ground.cut.beside(stretch.at).flat_map(of).cloned().collect();
            (of(stretch.at).to_vec(), near)
        };
        let news = std::mem::take(&mut *held(&stretch.news));
        if people.is_empty() {
            stretch.busy.store(false, Ordering::Release);
            return None;
        }
        walkers.sort_unstable_by_key(|w| w.id);
        let crew = crowd.crew.read().unwrap_or_else(PoisonError::into_inner).clone();
        let mut near = Near::default();
        let mut crew = crew.iter().peekable();
        let puts = |near: &mut Near, id: u64, at: [f32; 3], body: Body| {
            near.ids.push(id);
            near.x.push(at[0]);
            near.y.push(at[1]);
            near.z.push(counted_near(at.into(), Vec3::ZERO, ground.round_m).z);
            near.players.push(body.player.is_some());
            near.bodies.push(body);
        };
        let of_crew = |c: &super::Crew| Body { player: None, card: c.card.clone(), at: c.at, rotation: c.rotation, came: 0, woke: false, comes: OnceLock::new(), met: OnceLock::new(), joins: OnceLock::new() };
        for w in walkers {
            while let Some(c) = crew.next_if(|c| c.id < w.id) {
                near.moves.push((0, 0, 0));
                puts(&mut near, c.id, c.at, of_crew(c));
            }
            let now = w.now();
            let from = near.rows.len() as u32;
            let which = now.newest().map_or(0, |(which, row)| {
                near.rows.extend_from_slice(row);
                which
            });
            near.moves.push((which, from, near.rows.len() as u32));
            let (id, at) = (w.id, now.at);
            let mut body = Body { player: None, card: now.card.clone(), at, rotation: now.rotation, came: now.came, woke: now.woke, comes: OnceLock::new(), met: OnceLock::new(), joins: OnceLock::new() };
            drop(now);
            body.player = Some(w);
            puts(&mut near, id, at, body);
        }
        for c in crew {
            near.moves.push((0, 0, 0));
            puts(&mut near, c.id, c.at, of_crew(c));
        }
        drop(step);
        let rules = &ground.rules.delivery;
        let beats = |s: f32| (s / rules.batch_every_s).round() as u64;
        let paces = rules.paces.iter().map(|p| p.every_s).chain([rules.others_every_s]).map(|s| (s, beats(s))).collect();
        let still = beats(rules.still_every_s);
        let left = AtomicUsize::new(people.len().div_ceil(PIECE));
        Some(Beat { stretch, nth, near, people, news, paces, still, left, asked, ground })
    }

    /// Whose beat it is.
    #[cfg(test)]
    pub fn at(&self) -> i32 {
        self.stretch.at
    }

    /// In how many pieces the people are looked at.
    pub fn pieces(&self) -> usize {
        self.people.len().div_ceil(PIECE)
    }

    /// Look at the people of piece `nth`.
    pub fn looks_at(&self, crowd: &Crowd, nth: usize, scratch: &mut Scratch) {
        let _done = Done(self, crowd);
        let _step = crowd.times.step("a beat: a piece of its people");
        for w in self.people.iter().skip(nth * PIECE).take(PIECE) {
            self.looks_at_one(crowd, w, scratch);
        }
    }

    fn looks_at_one(&self, crowd: &Crowd, w: &Walker, s: &mut Scratch) {
        let mut view = w.view();
        let View { line, seen, met, kept, looked, heard, trip, .. } = &mut *view;
        let Some(to) = line.as_ref().filter(|to| !to.is_closed()) else {
            *line = None;
            return;
        };
        let sees = |seen: &[Seen], id: u64| seen.binary_search_by_key(&id, |s| s.id).is_ok();
        let had_heard = std::mem::replace(heard, self.news.last().map_or(*heard, |n| n.nth.max(*heard)));
        let new = || self.news.iter().filter(move |n| n.nth > had_heard);
        // What is new of somebody they only keep in mind, they are told when they meet again.
        for n in new() {
            if let Ok(i) = met.binary_search_by_key(&n.about, |id| u64::from(*id)) {
                met.remove(i);
            }
        }
        let no_room = to.capacity() == 0;
        // The beat of the stretch they have walked into was quicker than this one of the stretch they came from, and what this
        // one knows is older than what they were told.
        if no_room || self.nth <= *looked {
            // They are looked at with the next one that has room, and what was said meanwhile of those they see waits.
            kept.extend(new().filter(|n| sees(seen, n.about)).map(|n| n.frame.clone()));
            let over = kept.len().saturating_sub(NEWS_KEPT);
            kept.drain(..over);
            if no_room {
                crowd.times.count("a beat: somebody left out, their line has no room");
            }
            return;
        }
        let last = std::mem::replace(looked, self.nth);
        let near = &self.near;
        let Ok(me) = near.ids.binary_search(&w.id) else { return };
        let (x, y, z) = (near.x[me], near.y[me], near.z[me]);
        let rules = &self.ground.rules.delivery;
        let view = (rules.in_view_m * rules.in_view_m, rules.out_of_view_m * rules.out_of_view_m);
        // (The shorter way round, as round_the_ring.rs `apart` has it.)
        let round = self.ground.round_m.filter(|r| *r > 0.0).unwrap_or(f32::INFINITY);
        s.far.clear();
        s.far.extend(near.x.iter().zip(&near.y).zip(&near.z).map(|((to_x, to_y), to_z)| {
            let (dx, dy, dz) = (to_x - x, to_y - y, (to_z - z).abs());
            let dz = if dz > round / 2.0 { round - dz } else { dz };
            dx * dx + dy * dy + dz * dz
        }));
        s.away.clear();
        if near.ids.len() > rules.most_in_view {
            let players = s.far.iter().zip(&near.players).enumerate().filter(|(i, (away, player))| **player && **away <= view.1 && *i != me);
            s.away.extend(players.map(|(_, (away, _))| *away));
        }
        let of_players = sees_to(view, rules.most_in_view, &mut s.away);
        let strangers_to = self.strangers_to(w.id, (&seen[..], &met[..]), of_players.0, &s.far, &mut s.away);
        let mut frames = std::mem::take(kept);
        s.seen.clear();
        s.moving.clear();
        s.away.clear();
        s.met.clear();
        s.rows.resize_with(self.paces.len() + 1, Default::default);
        s.rows.iter_mut().for_each(|(_, rows)| rows.clear());
        let crowded_out = self.paces.len();
        let mut had = seen.iter().peekable();
        let mut knew = met.iter().map(|id| u64::from(*id)).peekable();
        for (i, id) in near.ids.iter().enumerate() {
            while let Some(gone) = had.next_if(|h| h.id < *id) {
                frames.push(goes(crowd, gone));
            }
            let before = had.next_if(|h| h.id == *id);
            while knew.next_if(|k| k < id).is_some() {}
            let knows = knew.next_if_eq(id).is_some();
            if i == me {
                continue;
            }
            let away = s.far[i];
            let (in_view, out_of_view) = if near.players[i] { of_players } else { view };
            let one = match before {
                // (Who never moved has no row to come back with.)
                Some(one) if away > out_of_view && away <= view.1 && near.moves[i].0 > 0 => {
                    move_row::put_varint(&mut s.rows[crowded_out].1, one.id);
                    s.met.push(one.id as u32);
                    continue;
                }
                Some(one) if away > out_of_view => {
                    frames.push(frame(&serde_json::json!({ "type": "game_out_of_view", "entity_id": one.id })));
                    continue;
                }
                Some(one) => *one,
                None if knows && away <= in_view => Seen::new(*id, true),
                None if knows && away <= view.1 => {
                    s.met.push(*id as u32);
                    continue;
                }
                None if away <= in_view.min(strangers_to) => {
                    frames.push(self.comes(crowd, w, i, last));
                    Seen::new(*id, near.players[i])
                }
                None => continue,
            };
            if near.moves[i].0 > 0 {
                s.moving.push((away, i as u32, s.seen.len() as u32));
                s.away.push(away);
            }
            s.seen.push(one);
        }
        frames.extend(had.map(|gone| goes(crowd, gone)));
        frames.extend(new().filter(|n| sees(&s.seen, n.about)).map(|n| n.frame.clone()));

        let reaches = reaches(&rules.paces, &mut s.away);
        let every = self.paces.iter().map(|(every_s, _)| *every_s).chain([move_row::CROWDED_OUT_S]);
        s.rows.iter_mut().zip(every).for_each(|(rows, every_s)| rows.0 = every_s);
        for &(away, i, at) in &s.moving {
            let (which, from, to) = near.moves[i as usize];
            let sent = &mut s.seen[at as usize];
            let pace = reaches.iter().position(|reach| away < *reach).unwrap_or(reaches.len());
            let wait = if which == sent.nth { self.still } else { self.paces[pace].1 };
            if self.nth.saturating_sub(sent.beat) < wait {
                continue;
            }
            (sent.nth, sent.beat) = (which, self.nth);
            s.rows[pace].1.extend_from_slice(&near.rows[from as usize..to as usize]);
        }
        frames.extend(move_row::message(self.ground.round_m, &s.rows).map(|bytes| Message::Binary(bytes.into())));
        std::mem::swap(seen, &mut s.seen);
        met.clone_from(&s.met);
        if !frames.is_empty() {
            // Behind all of it, so that its answer says when they had it.
            frames.extend(trip.asks(self.nth, PING_EVERY, Instant::now()).map(|words| Message::Ping(words.to_vec().into())));
            // There is room: nobody else puts anything into it.
            let _ = to.try_send(Told { frames, made: crowd.times.now() });
        }
    }

    /// How far (squared) the nearest `meets_a_beat` of those reach whom viewer `me` has in view from now on and was told nothing of: the others
    /// come with the next beats. In a square with thousands everybody they meet at once would be half a megabyte to each.
    fn strangers_to(&self, me: u64, (seen, met): (&[Seen], &[u32]), in_view: f32, far: &[f32], away: &mut Vec<f32>) -> f32 {
        let (near, most) = (&self.near, self.ground.rules.delivery.meets_a_beat);
        if near.ids.len() <= seen.len() + met.len() + most {
            return f32::INFINITY;
        }
        away.clear();
        let (mut seen, mut met) = (seen.iter().map(|s| s.id).peekable(), met.iter().map(|id| u64::from(*id)).peekable());
        for ((id, far), _) in near.ids.iter().zip(far).zip(&near.players).filter(|(_, player)| **player) {
            while seen.next_if(|s| s < id).is_some() {}
            while met.next_if(|m| m < id).is_some() {}
            if *far <= in_view && *id != me && seen.peek() != Some(id) && met.peek() != Some(id) {
                away.push(*far);
            }
        }
        if away.len() > most { *away.select_nth_unstable_by(most - 1, f32::total_cmp).1 } else { f32::INFINITY }
    }

    /// What `viewer` is sent when `i` came into their view, who was looked at `last` in that beat: whether they joined since, or are met.
    fn comes(&self, crowd: &Crowd, viewer: &Walker, i: usize, last: u64) -> Message {
        let (id, body) = (self.near.ids[i], &self.near.bodies[i]);
        let Body { at, rotation, woke, .. } = body;
        let (kind, seen) = (&body.card.kind, &body.card.components);
        let Some(person) = &body.player else {
            let comes = || {
                let entity = serde_json::json!({ "entity_id": id, "entity_type": kind, "position": at, "rotation": rotation, "components": seen });
                frame(&serde_json::json!({ "type": "game_in_view", "entity": entity }))
            };
            return body.comes.get_or_init(comes).clone();
        };
        // A crowd looks at each other pair by pair, so what is the same for everybody is written once, round who they are.
        let look = || seen.get("appearance").map(|look| format!(r#","appearance":{look}"#)).unwrap_or_default();
        // They woke after a death: whoever is near sees the burst of light (docs/design/game-setting-and-intro.md 2.1).
        let joins = || {
            let said = serde_json::json!({ "type": "game_player_joined", "player_id": id, "position": at, "woke": woke }).to_string();
            (String::new(), format!("{},{}", look(), said.strip_prefix('{').unwrap_or_default()))
        };
        let met = || {
            let entity = serde_json::json!({ "entity_id": id, "entity_type": kind, "position": at, "rotation": rotation }).to_string();
            (format!(r#"{{"type":"game_in_view","entity":{},"components":"#, entity.strip_suffix('}').unwrap_or_default()), format!("{}}}}}}}", look()))
        };
        let (before, behind) = if body.came >= last { body.joins.get_or_init(joins) } else { body.met.get_or_init(met) };
        let who = crowd.names.now().person_seen(&viewer.key_id, &person.key_id, seen).to_string();
        Message::Text(notice_text(format!("__game__:{before}{}{behind}", who.strip_suffix('}').unwrap_or_default())))
    }
}

/// What is said of somebody who is nowhere near any more: that they left the world, when they did.
fn goes(crowd: &Crowd, gone: &Seen) -> Message {
    if gone.player && !crowd.is_here(gone.id) {
        return frame(&serde_json::json!({ "type": "game_player_left", "player_id": gone.id }));
    }
    frame(&serde_json::json!({ "type": "game_out_of_view", "entity_id": gone.id }))
}
