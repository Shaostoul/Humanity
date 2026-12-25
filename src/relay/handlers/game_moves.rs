//! Passing players' movement on: one message a beat to each person, with a row for each mover they
//! have in view (2026-12-23, docs/design/flood-defense.md sections 14 and 16).
//!
//! WHY. Every accepted move used to be sent on by itself, at once, as a message to every person in
//! view. Everyone arrives in the same town square, so that is the square of the crowd: 100 people
//! walking there are 150,000 messages a second, and at 200 the relay fell so far behind that
//! everyone was drawn where they had been 23 seconds before (the load test's run 51498859130).
//!
//! WHAT HAPPENS NOW. The newest move of each player waits here ([`MovesOut::note`]). On every beat
//! (`batch_every_s`, about 30 a second) each person is sent, in ONE message of a few hundred bytes
//! (humanity_core::move_row), the rows that are new to them and due: the few players nearest to
//! them whenever they move, the next ones several times a second, everybody else in view once or
//! twice (`paces`, `others_every_s`). Each row says how soon the next may be expected, and the game
//! draws people that much later, on a smooth curve from row to row (net/sync.rs), so nobody is
//! seen to stop and start. A row that waits is never lost: the newest one goes when its time comes,
//! with the moment it was true, so whoever stops is seen to stop there and then. Nothing is sent
//! about somebody who does not move but their place again now and then (`still_every_s`), for a
//! game that missed it.
//!
//! The numbers are the ship's rules (data/ship/shared_world.ron `delivery`). In order with the rest
//! (the increment 4 review's P4): a beat is built and sent while the world is held, and only of
//! players in view at that moment, so no row can reach a person after their `game_out_of_view`.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::extract::ws::Message;
use glam::Vec3;
use humanity_core::move_row::{self, MoveRow};
use humanity_ship::moves::DeliveryRules;

use super::game_interest::Each;
use super::game_state::GameWorld;
use crate::relay::flood::key_id;
use crate::relay::relay::RelayState;

/// One player's newest move.
#[derive(Debug, Clone)]
struct Newest {
    /// Which of their moves it is, counted from 1. An update that says the same as the one before is
    /// no move.
    nth: u64,
    /// Where they are.
    position: [f32; 3],
    /// The move as it is sent, with the time it was made.
    row: Vec<u8>,
}

/// What a viewer was last sent about someone in their view (game_interest.rs `Interest`).
#[derive(Debug, Clone, Copy, Default)]
pub struct Sent {
    nth: u64,
    beat: u64,
}

/// The newest move of each player, until they leave.
#[derive(Debug, Clone, Default)]
pub struct MovesOut {
    newest: HashMap<u64, Newest>,
    beat: u64,
}

impl MovesOut {
    /// `row` is where its player is now, in place of whatever of theirs still waited, on a ship `round_m` right round.
    pub fn note(&mut self, row: MoveRow, round_m: Option<f32>) {
        let packed = row.pack(round_m);
        let theirs = self.newest.entry(row.player_id).or_insert(Newest { nth: 0, position: row.position, row: Vec::new() });
        theirs.position = row.position;
        if theirs.nth == 0 || !move_row::same_but_time(&packed, &theirs.row) {
            theirs.nth += 1;
            theirs.row = packed;
        }
    }

    /// `id` left the world.
    pub fn forget(&mut self, id: u64) {
        self.newest.remove(&id);
    }
}

/// How far each pace reaches for somebody with players at these distances (squared, in any order): the first that
/// reaches past a player is theirs.
fn reaches(rules: &DeliveryRules, away: &mut [f32]) -> Vec<f32> {
    let reach = |p: &humanity_ship::moves::Pace| {
        let within = p.within_m * p.within_m;
        if away.len() > p.nearest { within.min(*away.select_nth_unstable_by(p.nearest, f32::total_cmp).1) } else { within }
    };
    rules.paces.iter().map(reach).collect()
}

impl GameWorld {
    /// One beat: the message due to each viewer, by the viewer's id. Marks its rows as sent.
    pub fn moves_due(&mut self) -> Vec<(u64, Vec<u8>)> {
        self.moves_out.beat += 1;
        let MovesOut { newest, beat } = &self.moves_out;
        let (rules, round_m) = (&self.rules.delivery, self.round_m);
        let beats = |s: f32| (s / rules.batch_every_s).round() as u64;
        // Each pace, the others last: seconds between two rows, the same in beats, and its rows.
        let paces: Vec<(f32, u64)> = rules.paces.iter().map(|p| p.every_s).chain([rules.others_every_s]).map(|s| (s, beats(s))).collect();
        let still = beats(rules.still_every_s);
        let mut out = Vec::new();
        for (viewer, seen) in self.interest.everyone() {
            let Some(me) = self.entities.get(viewer) else { continue };
            let me = Vec3::from(me.position);
            // The shorter way round the ring: somebody a step past the line where its numbers start again is near.
            let off = |m: &Newest| humanity_core::round_the_ring::apart(Vec3::from(m.position), me, round_m).length_squared();
            let mut away: Vec<f32> = seen.keys().filter_map(|id| newest.get(id).map(off)).collect();
            let reaches = reaches(rules, &mut away);
            let mut rows: Vec<(f32, Vec<u8>)> = paces.iter().map(|(every_s, _)| (*every_s, Vec::new())).collect();
            for (id, sent) in seen.iter_mut() {
                let Some(m) = newest.get(id) else { continue };
                let away = off(m);
                let pace = reaches.iter().position(|reach| away < *reach).unwrap_or(reaches.len());
                let wait = if m.nth == sent.nth { still } else { paces[pace].1 };
                // Moved by the relay since (a respawn, their own door): where they were is not news.
                if beat - sent.beat < wait || self.entities.get(id).is_none_or(|e| e.position != m.position) {
                    continue;
                }
                *sent = Sent { nth: m.nth, beat: *beat };
                rows[pace].1.extend(&m.row);
            }
            if let Some(message) = move_row::message(round_m, &rows) {
                out.push((*viewer, message));
            }
        }
        out
    }
}

/// Past this a beat is not worth sending to a socket with a slow line: a newer one is behind it, and
/// sending every old one first is how a line that hiccups stays behind. (A second is also the silence
/// after which the game starts a player's drawing afresh, net/sync.rs `RESYNC_GAP_S`.)
const TOO_OLD: Duration = Duration::from_secs(1);

/// Send one beat.
pub async fn pass_on(state: &RelayState) {
    let mut world = state.game_world.write().await;
    let due = world.moves_due();
    let to = due.into_iter().filter_map(|(v, bytes)| Some((key_id(world.entities.get(&v)?.owner.as_deref()?), vec![Message::Binary(bytes.into())]))).collect();
    Each::new(to, Some(Instant::now() + TOO_OLD)).send(state);
    drop(world);
}

/// Send the beats for as long as the relay runs.
pub fn start(state: Arc<RelayState>) {
    tokio::spawn(async move {
        let every = state.game_world.read().await.rules.delivery.batch_every_s;
        let mut beat = tokio::time::interval(Duration::from_secs_f32(every));
        beat.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            beat.tick().await;
            pass_on(&state).await;
        }
    });
}

#[cfg(test)]
#[path = "game_moves_tests.rs"]
mod tests;
