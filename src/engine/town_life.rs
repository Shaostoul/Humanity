//! THE TOWN'S PEOPLE IN THE WORLD (2026-12-24, docs/design/crowd-simulation.md, "One town's day"): which
//! town square somebody is looking at, with their own eye or through a camera whose screen they are
//! before, and who is on it this frame.
//!
//! Who comes, when, and the line each walks are worked out by `humanity_ship::town_life` from the
//! timetable (data/crowd/town_day.ron), the ship as it stands and the clock everybody shares. So nothing
//! is sent, and two players on one square see the same people. That work is done on a thread of its own,
//! half an hour ahead; a frame only looks up where everybody is, and has those a player is in the way of
//! step round them (`aside`), which each computer does for itself.
//!
//! Its cost is the stage `cpu.town_life`, inside `cpu.animation` (the Performance page's "Characters").

use crate::engine::animation::ActIn;
use crate::engine::interact::{engaged_root, machine_anchor_near, Engaged, ObjectRef, Placed};
use crate::engine::state::{EngineState, HomeFrame};
use crate::gui::screen_surface::ScreenSource;
use glam::{Vec2, Vec3};
use humanity_animation::interact::phase_len;
use humanity_animation::{AnchorDef, CharacterLibrary, ClipSet, Phase};
use humanity_ship::crowd_nav::Footprint;
use humanity_ship::town_life::aside::{Aside, Planned};
use humanity_ship::town_life::ground::{sites, Ground, Parts, Site};
use humanity_ship::town_life::people::number;
use humanity_ship::town_life::plan::{block_of, people_at, Block, Rhythm, Town};
use humanity_ship::town_life::written::{people_on, At, Leg};
use humanity_ship::town_life::{seed_of, told, TownDay};
use humanity_systems::time::{home_longitude_deg, GameTime};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender, TryRecvError};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// How much faster or slower than life the people move while their clock is put right, as a share.
const SLIDE: f64 = 0.05;
/// Farther off than this it is put right at once, seconds.
const JUMP_S: f64 = 3.0;
/// A clock that has not moved for so long is stopped, not between two of its steps, seconds.
const STILL_S: f64 = 0.5;
/// A camera's screen drawn this lately is one being watched.
const WATCHED: Duration = Duration::from_secs(1);
/// Only somebody this near the edge of the square or a door that stands on it, or past the edge, can be at a door, metres.
const AT_THE_EDGE_M: f32 = 4.0;

/// One of the town's people this frame, in the ship's own metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Townsperson {
    /// Their number in the town, and one that is theirs alone in every town.
    pub id: u32,
    pub number: u64,
    pub feet: Vec3,
    pub facing: f32,
    pub pace: f32,
    /// What brings them, and whether it is their work.
    pub brings: Brings,
    pub at_work: bool,
    /// Near enough to a way in for a door to open for them.
    by_a_door: bool,
}

/// What brings somebody: one of `TownDay::errands`, or a round written out (`TownDay::elsewhere`) and the stop of it they are at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Brings {
    Errand(usize),
    Round(usize, Option<At>),
}

impl Brings {
    /// Its name in the timetable.
    fn id<'a>(&self, day: &'a TownDay) -> Option<&'a str> {
        match self {
            Brings::Errand(n) => day.errands.get(*n).map(|e| e.id.as_str()),
            Brings::Round(n, _) => day.elsewhere.rounds.get(*n).map(|r| r.id.as_str()),
        }
    }
}

/// What the people are worked out from. The same again gives the same people.
#[derive(Clone, Debug, PartialEq)]
struct What {
    site: Site,
    /// The ship's and its machines' count of changes, and the timetable's.
    ship: (u64, u64),
    day: u64,
    groups: usize,
    rhythm: Rhythm,
    /// The half hour they are wanted from.
    block: i64,
}

impl What {
    /// Whether the people worked out for `other` are of any use here: the same people, and about at the time wanted. Any other ship
    /// or number of them is asked for when that is done, so a house being built never keeps them from coming.
    fn served_by(&self, other: &What) -> bool {
        self.site == other.site && self.day == other.day && self.rhythm == other.rhythm && (other.block..=other.block + 1).contains(&self.block)
    }
}

struct Job {
    what: What,
    day: Arc<TownDay>,
    parts: Parts,
    /// The dev switch: work everything out again, whatever was worked out before.
    afresh: bool,
    /// Set when nobody needs it any more.
    stop: Arc<AtomicBool>,
}

struct Answer {
    what: What,
    blocks: Vec<(i64, Arc<Block>)>,
    /// Where they can stand, for the ones who step aside; None when there is nobody.
    ground: Option<Arc<Ground>>,
    /// False while more of them are being worked out: the other groups, and the next half hour.
    whole: bool,
}

impl Answer {
    fn nobody(what: What) -> Answer {
        Answer { what, blocks: Vec::new(), ground: None, whole: true }
    }

    /// Whether this shows more than `shown` does. The first people of a new plan are fewer than those of the one before, who
    /// are about until all of the new ones are there.
    fn adds_to(&self, shown: Option<&Answer>) -> bool {
        self.whole || shown.is_none_or(|s| s.what.groups < self.what.groups || !self.what.served_by(&s.what))
    }
}

/// The thread that plans, and what it is at, with the word that stops it. It answers as the people are worked out, the last time
/// with the whole of them (`Answer::whole`), or None when it was stopped.
struct Worker {
    jobs: Sender<Job>,
    answers: Receiver<Option<Answer>>,
    at_it: Option<(What, Arc<AtomicBool>)>,
}

/// The time the people live by, `Rhythm`'s seconds: the game's clock, put right by moving a little
/// faster or slower, so a word from the server never makes anybody jump.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Clock {
    now: Option<(Rhythm, f64)>,
    /// The game's clock when it last moved, and how long it has stood since, real seconds.
    elapsed: f64,
    still_s: f64,
}

impl Clock {
    /// `dt` real seconds on: `elapsed` is the game's clock and `rate` how fast it runs. While it is held
    /// still, or stops with the game, they stand still too. None when it runs too fast for people to be about.
    fn advance(&mut self, elapsed: f64, rate: f64, day_s: f64, ahead_h: f64, dt: f64) -> Option<(Rhythm, f64)> {
        self.still_s = if elapsed == self.elapsed { self.still_s + dt } else { 0.0 };
        self.elapsed = elapsed;
        let held = rate == 0.0 || self.still_s > STILL_S;
        let rate = if rate == 0.0 { self.now.map_or(1.0, |n| n.0.rate) } else { rate };
        let rhythm = Rhythm { rate, day_s, ahead_h };
        if !rhythm.walks() {
            self.now = None;
            return None;
        }
        let (truth, dt) = (elapsed / rate, if held { 0.0 } else { dt });
        let t = match self.now {
            Some((was, t)) if was == rhythm => {
                let off = truth - (t + dt);
                if off.abs() > JUMP_S { truth } else { t + dt + off.clamp(-SLIDE * dt, SLIDE * dt) }
            }
            _ => truth,
        };
        self.now = Some((rhythm, t));
        self.now
    }
}

/// The seat each stop of the rounds written out is on, by the round and the leg of it; None where the ship has none there.
/// reuse: site: found once for each while the ship stands as it did at this count of changes, and the square is the one with
/// this corner; with the switch off they are looked for every frame.
#[derive(Default)]
struct Seats {
    of: ((u64, u64, u64), Vec3),
    found: HashMap<(usize, usize), Option<Placed>>,
}

/// The town's people as the app holds them.
#[derive(Default)]
pub(crate) struct TownLife {
    clock: Clock,
    /// reuse: site: the town squares of the ship as it was at this count of changes; with the switch off
    /// they are looked for every frame.
    squares: Option<((u64, u64, u64), Vec<Site>)>,
    worker: Option<Worker>,
    /// reuse: site: what was worked out, shown while it is what is wanted; with the switch off it is
    /// worked out again, from the walls up, as often as the thread can.
    shown: Option<Answer>,
    /// Who is a step off their line for a player.
    aside: Aside,
    seats: Seats,
    /// Everybody in sight this frame.
    pub here: Vec<Townsperson>,
}

impl TownLife {
    /// The people at a door or near one, their feet and how fast they walk, for the doors to open to
    /// (engine/doors.rs).
    pub fn at_the_doors(&self) -> impl Iterator<Item = (Vec3, f32)> + '_ {
        self.here.iter().filter(|p| p.by_a_door).map(|p| (p.feet, p.pace))
    }

    /// The names over the people near `eye`, in the ship's own metres, and what brings them.
    pub fn labels(&self, eye: Vec3, home: HomeFrame) -> Vec<crate::gui::CrewLabel> {
        if self.here.is_empty() {
            return Vec::new();
        }
        let files = told();
        let (Some(day), Some(shown)) = (&files.day, &self.shown) else { return Vec::new() };
        let seed = seed_of(&shown.what.site.id, day.seed);
        let near = self.here.iter().filter(|p| p.feet.distance(eye) <= day.named_within_m);
        near.map(|p| crate::gui::CrewLabel {
            pos: home.to_render(crate::engine::net_route::over_the_head(p.feet)),
            name: files.folk.name(seed, p.id),
            activity: p.brings.id(&day).map(words_for).unwrap_or_default(),
            working: p.at_work,
        })
        .collect()
    }

    /// Give the thread `job`, starting it if it is not running. One job at a time: what is wanted next is
    /// asked for when this is answered.
    fn ask(&mut self, job: Job) {
        if self.worker.is_none() {
            let (jobs, to_do) = channel::<Job>();
            let (done, answers) = channel();
            let started = std::thread::Builder::new().name("town-life".into()).spawn(move || {
                let mut town: Option<Town> = None;
                while let Ok(job) = to_do.recv() {
                    let last = answer(&mut town, job, &mut |some| drop(done.send(Some(some))));
                    if done.send(last).is_err() {
                        break;
                    }
                }
            });
            match started {
                Ok(_) => self.worker = Some(Worker { jobs, answers, at_it: None }),
                Err(e) => return log::error!("The town's people have no thread to be planned on: {e}"),
            }
        }
        if let Some(w) = &mut self.worker {
            w.at_it = Some((job.what.clone(), job.stop.clone()));
            // A thread that is gone is found by the next `hear`.
            let _ = w.jobs.send(job);
        }
    }

    /// Stop the thread when it is at people nobody needs: another square's, another hour's, or anybody's while nobody is by a square.
    /// Until 2027-01-01 it finished them first, and the square in sight stayed empty for up to 40 seconds more.
    fn keep_at_it(&self, wanted: Option<&What>) {
        if let Some((what, stop)) = self.worker.as_ref().and_then(|w| w.at_it.as_ref()) {
            if !wanted.is_some_and(|w| w.served_by(what)) {
                stop.store(true, Ordering::Relaxed);
            }
        }
    }

    /// Take what the thread has answered.
    fn hear(&mut self) {
        while let Some(w) = &mut self.worker {
            match w.answers.try_recv() {
                Ok(a) => {
                    if a.as_ref().is_none_or(|a| a.whole) {
                        w.at_it = None;
                    }
                    if a.as_ref().is_some_and(|a| a.adds_to(self.shown.as_ref())) {
                        self.shown = a;
                    }
                }
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => {
                    // Whatever it failed at is not tried again until something about it changes.
                    log::error!("The thread that plans the town's people failed; nobody comes for now");
                    self.shown = w.at_it.take().map(|(what, _)| Answer::nobody(what));
                    self.worker = None;
                }
            }
        }
    }
}

/// What brings somebody, in words; its own name when a timetable made one up.
fn words_for(errand: &str) -> String {
    let key = format!("town_life.doing.{errand}");
    if humanity_core::i18n::has(&key) { humanity_core::i18n::t_dyn(&key).to_string() } else { errand.to_string() }
}

/// What the thread does with a job, `town` being what it worked out last. `tell` hears the first of them before the rest is
/// worked out. None when it is stopped.
fn answer(town: &mut Option<Town>, job: Job, tell: &mut dyn FnMut(Answer)) -> Option<Answer> {
    let Job { what, day, parts, afresh, stop } = job;
    let began = Instant::now();
    let ground = match Ground::build(&day, &parts) {
        Ok(g) => g,
        Err(e) => {
            log::warn!("Nobody comes to {:?}: {e}", what.site.id);
            return Some(Answer::nobody(what));
        }
    };
    let seed = seed_of(&what.site.id, day.seed);
    let same = |t: &Town| !afresh && t.seed == seed && t.rhythm == what.rhythm && *t.day == *day && *t.ground == ground;
    if !town.as_ref().is_some_and(same) {
        *town = Some(Town::new(day, Arc::new(ground), seed, what.rhythm));
    }
    let Some(t) = town else { return Some(Answer::nobody(what)) };
    let from = what.block as f64 * humanity_ship::town_life::plan::BLOCK_S;
    t.forget_before(from);
    let ground = t.ground.clone();
    let took = || began.elapsed().as_secs_f64() * 1000.0;
    let mut some = |groups: usize, blocks: &[(i64, Arc<Block>)]| {
        if groups == 1 {
            log::info!("The town's people: the first {} at {:?} are there after {:.0} ms", people_at(blocks, from).len(), what.site.id, took());
        }
        tell(Answer { what: What { groups, ..what.clone() }, blocks: blocks.to_vec(), ground: Some(ground.clone()), whole: false });
    };
    let Some(blocks) = t.in_turn(what.groups, from, &|| !stop.load(Ordering::Relaxed), &mut some) else {
        log::info!("The town's people: the plan for half hour {} at {:?} is stopped after {:.0} ms, nobody needs it any more", what.block, what.site.id, took());
        return None;
    };
    let visits: usize = blocks.iter().map(|b| b.1.visits.len()).sum();
    let away: u32 = blocks.iter().map(|b| b.1.turned_away).sum();
    log::info!("The town's people: {visits} visits to {:?} round half hour {} planned in {:.0} ms ({away} found no way through)", what.site.id, what.block, took());
    Some(Answer { what, blocks, ground: Some(ground), whole: true })
}

/// Where somebody looks from: the player's eye while they are aboard, then each camera whose screen was
/// drawn just now.
fn eyes(state: &EngineState) -> Vec<Vec3> {
    let mine = || state.home_frame().to_home(state.camera.effective_position());
    let mut out: Vec<Vec3> = state.aboard_station.then(mine).into_iter().collect();
    let now = Instant::now();
    for s in &state.screens.surfaces {
        let ScreenSource::Camera(post) = &s.core.source else { continue };
        if s.world_render().and_then(|r| r.last).is_some_and(|at| now.saturating_duration_since(at) < WATCHED) {
            out.extend(state.screens.camera_posts.iter().find(|p| p.0 == *post).map(|p| Vec3::from(p.1.position)));
        }
    }
    out
}

/// The square to show: the nearest to the first eye that has one within `reach` metres.
fn choose<'a>(squares: &'a [Site], eyes: &[Vec3], reach: f32) -> Option<&'a Site> {
    eyes.iter().find_map(|e| squares.iter().map(|s| (s.off(*e), s)).filter(|s| s.0 <= reach).min_by(|a, b| a.0.total_cmp(&b.0)).map(|s| s.1))
}

/// Everybody on the square of `shown` at `t` near enough to one of `eyes` (`TownDay::seen_within_m`).
fn everybody(shown: &Answer, day: &TownDay, t: f64, eyes: &[Vec3]) -> Vec<Townsperson> {
    let site = &shown.what.site;
    let seed = seed_of(&site.id, day.seed);
    let (lo, hi) = (site.square.min, site.square.max);
    let inside = |p: Vec3| p.x > lo.0 + AT_THE_EDGE_M && p.x < hi.0 - AT_THE_EDGE_M && p.z > lo.1 + AT_THE_EDGE_M && p.z < hi.1 - AT_THE_EDGE_M;
    // The station's glass head stands in the middle of the square: until 2027-01-01 its door stayed shut and people walked through it.
    let by_one = |p: Vec3| site.doors.iter().any(|d| (d.x - p.x).hypot(d.z - p.z) <= AT_THE_EDGE_M);
    let people = people_at(&shown.blocks, t).into_iter().map(|p| Townsperson {
        id: p.id,
        number: number(seed, p.id),
        feet: site.corner + p.feet,
        facing: p.face.x.atan2(p.face.y),
        pace: p.pace,
        brings: Brings::Errand(p.errand),
        at_work: day.errands.get(p.errand).is_some_and(|e| e.rounds),
        by_a_door: !inside(p.feet) || by_one(p.feet),
    });
    people.filter(|p| eyes.iter().any(|e| e.distance(p.feet) <= day.seen_within_m)).collect()
}

/// Everybody on a round written out, near enough to one of `eyes`: where the square's walking map does not reach.
fn on_rounds(site: &Site, day: &TownDay, rhythm: Rhythm, t: f64, eyes: &[Vec3]) -> Vec<Townsperson> {
    let seed = seed_of(&site.id, day.seed);
    let people = people_on(day, rhythm, t).into_iter().map(|(p, at)| Townsperson {
        id: p.id,
        number: number(seed, p.id),
        feet: site.corner + p.feet,
        facing: p.face.x.atan2(p.face.y),
        pace: p.pace,
        brings: Brings::Round(p.errand, at),
        at_work: day.elsewhere.rounds.get(p.errand).is_some_and(|r| r.crew),
        // The doors are on the ground: nobody up there opens the one below them.
        by_a_door: p.feet.y.abs() < 1.0,
    });
    people.filter(|p| eyes.iter().any(|e| e.distance(p.feet) <= day.seen_within_m)).collect()
}

/// The stop a round written out is at.
fn leg_at(day: &TownDay, at: At) -> Option<&Leg> {
    day.elsewhere.rounds.get(at.round)?.way.get(at.leg)
}

impl Seats {
    /// Look for the seat of everybody of `here` who is at one: the ship's own, where it stands.
    fn find(state: &mut EngineState, day: &TownDay, of: ((u64, u64, u64), Vec3), here: &[Townsperson]) {
        if !humanity_core::reuse::enabled() || state.town_life.seats.of != of {
            state.town_life.seats = Seats { of, found: HashMap::new() };
        }
        let Some(lib) = state.animation.library() else { return };
        for p in here {
            let Brings::Round(_, Some(at)) = p.brings else { continue };
            let Some(Leg::Sit { seat, .. }) = leg_at(day, at) else { continue };
            if !state.town_life.seats.found.contains_key(&(at.round, at.leg)) {
                let seat = lib.anchors.index(seat).and_then(|a| machine_anchor_near(state, &lib, a, p.feet, SEAT_M));
                state.town_life.seats.found.insert((at.round, at.leg), seat);
            }
        }
    }
}

impl TownLife {
    /// What the body of somebody at a stop of a round does, and where their feet are and which way they face while they do it.
    /// Somebody whose seat is not there stands.
    pub fn act_in(&self, lib: &CharacterLibrary, person: &Townsperson, body: usize) -> Option<(ActIn, Vec3, f32)> {
        let Brings::Round(_, Some(at)) = person.brings else { return None };
        let files = told();
        // They turn round first, and stand a moment before they go on.
        let (since, left) = (at.since - TURNED_S, at.left - TURNED_S);
        if since < 0.0 || left < 0.0 {
            return None;
        }
        let clips = &lib.bodies.get(body)?.clips;
        match leg_at(files.day.as_ref()?, at)? {
            Leg::Sit { .. } => {
                let placed = (*self.seats.found.get(&(at.round, at.leg))?)?;
                let def = lib.anchors.anchors.get(placed.anchor)?;
                let (phase, t) = in_its_time(def, clips, since, left);
                let from = (placed.approach(def), placed.root(def).1);
                let e = Engaged { placed, phase, t, from, leave: false, approach_s: 0.0, seat: Default::default() };
                let (feet, facing) = engaged_root(lib, &e, body);
                Some((ActIn { anchor: placed.anchor, phase: Some(phase), t: Some(t), placed: Some(placed) }, feet, facing))
            }
            Leg::Tend { .. } => {
                let anchor = lib.anchors.index(BUSH)?;
                // Hands in the leaves a while, then a look at it, over and over.
                let (since, left) = in_a_turn(since, left)?;
                let (phase, t) = in_its_time(&lib.anchors.anchors[anchor], clips, since, left);
                let placed = Placed { anchor, origin: person.feet, yaw: person.facing, object: ObjectRef::Shown };
                Some((ActIn { anchor, phase: Some(phase), t: Some(t), placed: Some(placed) }, person.feet, person.facing))
            }
            Leg::Stand { .. } | Leg::To(..) => None,
        }
    }
}

/// How far from where they stand a seat may be to be the one they mean, metres.
const SEAT_M: f32 = 0.3;
/// The row of data/characters/interactions.ron for hands in a bush.
const BUSH: &str = "bush_front";
/// How long somebody takes to turn to a seat or a bush, seconds.
const TURNED_S: f32 = 0.6;
/// The hands go into the leaves so long, and hang for the rest of each turn, seconds.
const HANDS_IN_S: f32 = 6.5;
const HANDS_EVERY_S: f32 = 9.0;

/// Which of an act's three phases somebody is in who began it `since` seconds ago and has ended it in `left`.
fn in_its_time(def: &AnchorDef, clips: &ClipSet, since: f32, left: f32) -> (Phase, f32) {
    let [enter, exit] = [Phase::Enter, Phase::Exit].map(|p| phase_len(def, p, clips));
    if since < enter {
        (Phase::Enter, since)
    } else if left < exit {
        (Phase::Exit, exit - left)
    } else {
        (Phase::Hold, since - enter)
    }
}

/// The turn of the hands somebody is in, `since` seconds into a stop with `left` to go: since its beginning and to its end.
/// None between two turns, and when the stop would end before the turn does.
fn in_a_turn(since: f32, left: f32) -> Option<(f32, f32)> {
    let of_it = since.rem_euclid(HANDS_EVERY_S);
    let to_go = HANDS_IN_S - of_it;
    (since >= 0.0 && to_go > 0.0 && to_go <= left).then_some((of_it, to_go))
}

/// The feet of everybody the day's plan does not know: the players and the ship's own crew.
pub(crate) fn the_others(state: &EngineState) -> Vec<Vec3> {
    use humanity_core::ecs::components::{Transform, EYE_HEIGHT_M};
    let world = &state.game_world.world;
    let mut out: Vec<Vec3> = state.aboard_station.then(|| crate::engine::creature_ground::player_feet(state)).into_iter().collect();
    // Nobody steps round somebody the player has blocked and does not see.
    out.extend(world.query::<(&Transform, &crate::net::sync::RemotePlayer)>().iter().filter(|(_, r)| !crate::engine::block::hides_player(&state.gui_state, r)).map(|(t, _)| t.position - Vec3::Y * EYE_HEIGHT_M as f32));
    out.extend(world.query::<(&Transform, &crate::net::sync::RemoteNpc)>().iter().map(|(t, _)| t.position - Vec3::Y * crate::engine::animation::CREW_POSITION_OVER_FEET_M));
    out
}

/// Whoever of `here` is in the way of one of `others` steps aside, `keep` metres from them.
fn make_way(here: &mut [Townsperson], aside: &mut Aside, ground: &Ground, corner: Vec3, others: &[Vec3], keep: f32, dt: f32) {
    let people: Vec<Planned> = here.iter().map(|p| Planned { id: p.id, at: p.feet - corner, going: Vec2::new(p.facing.sin(), p.facing.cos()) * p.pace }).collect();
    let others: Vec<Vec3> = others.iter().map(|o| *o - corner).collect();
    for (p, off) in here.iter_mut().zip(aside.step(&people, &others, keep, |at| ground.open(at), dt)) {
        p.feet += Vec3::new(off.x, 0.0, off.y);
    }
}

/// One frame: who is about, and what is wanted of the thread next.
pub(crate) fn step(state: &mut EngineState, dt: f32, showroom: bool) {
    let _cost = humanity_core::frame_costs::stage("cpu.town_life");
    state.town_life.here.clear();
    state.town_life.hear();
    let files = told();
    let Some(day) = files.day else { return };
    let groups = day.groups_of(&state.gui_state.prefs.settings.townspeople);
    // The clock runs on while nobody is shown, so they are where they should be when somebody is.
    let ahead_h = (home_longitude_deg(&state.data_store) / 360.0 * 24.0 * 1000.0).round() / 1000.0;
    let game = state.data_store.get::<std::sync::Mutex<GameTime>>("game_time").and_then(|m| m.lock().ok()).map(|g| (g.elapsed_seconds, f64::from(g.time_scale), g.seconds_per_day()));
    let Some((elapsed, rate, day_s)) = game else { return };
    let Some((rhythm, t)) = state.town_life.clock.advance(elapsed, rate, day_s, ahead_h, f64::from(dt)) else { return };
    if showroom {
        return;
    }
    let eyes = if groups == 0 { Vec::new() } else { eyes(state) };
    if eyes.is_empty() {
        state.town_life.keep_at_it(None);
        return;
    }
    let reuse = humanity_core::reuse::enabled();
    let stamp = (state.gui_state.build.ship_rev, state.home_draw.edits, files.times);
    let Some(ship) = state.gui_state.build.ship_structure.as_ref() else { return };
    if !reuse || state.town_life.squares.as_ref().is_none_or(|s| s.0 != stamp) {
        state.town_life.squares = Some((stamp, sites(ship, &day)));
    }
    let Some(site) = state.town_life.squares.as_ref().and_then(|s| choose(&s.1, &eyes, day.seen_within_m)).cloned() else {
        state.town_life.keep_at_it(None);
        return;
    };
    let what = What { site, ship: (stamp.0, stamp.1), day: stamp.2, groups, rhythm, block: block_of(t) };
    state.town_life.keep_at_it(Some(&what));

    let shown = state.town_life.shown.as_ref().filter(|s| s.what.site == what.site && s.what.rhythm == what.rhythm && s.what.day == what.day);
    let mut here = shown.map(|s| everybody(s, &day, t, &eyes)).unwrap_or_default();
    if let Some(ground) = shown.and_then(|s| s.ground.clone()).filter(|_| day.make_way_m > 0.0) {
        let others = the_others(state);
        make_way(&mut here, &mut state.town_life.aside, &ground, what.site.corner, &others, day.make_way_m, dt);
    }
    here.extend(on_rounds(&what.site, &day, rhythm, t, &eyes));
    let corner = what.site.corner;
    let shown = state.town_life.shown.as_ref();
    let wanted = !reuse || shown.is_none_or(|s| !s.whole || s.what != what);
    if wanted && !state.town_life.worker.as_ref().is_some_and(|w| w.at_it.is_some()) {
        let pieces: Vec<(String, Footprint)> = crate::engine::home_meshes::placements_now(state).unwrap_or_default().iter().map(|p| (p.id.clone(), Footprint::of_placed(p))).collect();
        match Parts::of(ship, &day, &what.site, pieces.iter().map(|(id, f)| (id.as_str(), *f))) {
            Ok(parts) => state.town_life.ask(Job { what, day: day.clone(), parts, afresh: !reuse, stop: Arc::default() }),
            Err(e) => {
                log::warn!("Nobody comes to the square: {e}");
                state.town_life.shown = Some(Answer::nobody(what));
            }
        }
    }
    Seats::find(state, &day, (stamp, corner), &here);
    state.town_life.here = here;
}

#[cfg(test)]
#[path = "town_life_tests.rs"]
mod tests;
