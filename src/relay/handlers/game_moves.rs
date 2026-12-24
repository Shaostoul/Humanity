//! Passing players' movement on: one message a beat to each person, with a row for each mover they
//! have in view (2026-12-23, docs/design/flood-defense.md section 14).
//!
//! WHY. Every accepted move used to be sent on by itself, at once, as a message to every person in
//! view. Everyone arrives in the same town square, so that is the square of the crowd: 100 people
//! walking there are 150,000 messages a second, and at 200 the relay fell so far behind that
//! everyone was drawn where they had been 23 seconds before (the load test's run 51498859130).
//!
//! WHAT HAPPENS NOW. The newest move of each player waits here ([`MovesOut::note`]). On every beat
//! (`batch_every_s`, about 30 a second) each person is sent, in ONE message, the rows that are new
//! to them (`{"type": "game_moves", "moves": [row, ...]}`, a row as humanity_core::move_row writes
//! it): the `nearest` players at every beat they moved in, everyone else, and anyone who has not
//! changed since their last move, at most every `others_every_s`. The game draws people 0.15 s in
//! the past and walks them on by their real speed for a quarter second more (net/sync.rs), so a
//! row every quarter second still draws a steady walk. A row that waits is never lost: the newest
//! one goes when its time comes, so whoever stops is seen to stand where they stand.
//!
//! The numbers are the ship's rules (data/ship/shared_world.ron `delivery`). In order with the rest
//! (the increment 4 review's P4): a beat is built and sent while the world is held, and only of
//! players in view at that moment, so no row can reach a person after their `game_out_of_view`.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::ws::Utf8Bytes;
use glam::Vec3;
use humanity_core::move_row::MoveRow;

use super::game_state::GameWorld;
use crate::relay::flood::{key_id, KeyId};
use crate::relay::relay::{RelayMessage, RelayState};

/// One player's newest move.
#[derive(Debug, Clone)]
struct Newest {
    /// Which of their moves it is, counted from 1.
    nth: u64,
    /// Nothing but the time changed since the move before.
    still: bool,
    row: MoveRow,
    /// `row` as it is sent.
    text: String,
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
    /// `row` is where its player is now, in place of whatever of theirs still waited.
    pub fn note(&mut self, row: MoveRow) {
        let before = self.newest.get(&row.player_id);
        let new = Newest {
            nth: before.map_or(1, |b| b.nth + 1),
            still: before.is_some_and(|b| row.as_still_as(&b.row)),
            text: row.to_json(),
            row,
        };
        self.newest.insert(new.row.player_id, new);
    }

    /// `id` left the world.
    pub fn forget(&mut self, id: u64) {
        self.newest.remove(&id);
    }
}

impl GameWorld {
    /// One beat: the rows due to each viewer, by the viewer's id. Marks them as sent.
    pub fn moves_due(&mut self) -> Vec<(u64, Vec<&str>)> {
        self.moves_out.beat += 1;
        let MovesOut { newest, beat } = &self.moves_out;
        let rules = &self.rules.delivery;
        let wait = (rules.others_every_s / rules.batch_every_s).round() as u64;
        let mut out = Vec::new();
        for (viewer, seen) in self.interest.everyone() {
            let Some(me) = self.entities.get(viewer) else { continue };
            let me = Vec3::from(me.position);
            // How far the last of the nearest is; with fewer than that in view, everyone is near.
            let off = |m: &Newest| Vec3::from(m.row.position).distance_squared(me);
            let mut far: Vec<f32> = seen.keys().filter_map(|id| newest.get(id).map(off)).collect();
            let near = if far.len() > rules.nearest { *far.select_nth_unstable_by(rules.nearest, f32::total_cmp).1 } else { f32::INFINITY };
            let mut rows = Vec::new();
            for (id, sent) in seen.iter_mut() {
                let Some(m) = newest.get(id).filter(|m| m.nth != sent.nth) else { continue };
                // Moved by the relay since (a respawn, their own door): where they were is not news.
                if self.entities.get(id).is_none_or(|e| e.position != m.row.position) {
                    continue;
                }
                let at_once = !m.still && off(m) < near;
                if at_once || beat - sent.beat >= wait {
                    *sent = Sent { nth: m.nth, beat: *beat };
                    rows.push(m.text.as_str());
                }
            }
            if !rows.is_empty() {
                out.push((*viewer, rows));
            }
        }
        out
    }
}

/// Everyone's movement for one beat, on its way to the sockets: each finds its own by its key's
/// digest (hashing the key itself, 3,904 characters, once a message and socket was most of the
/// relay's work in a crowd).
#[derive(Debug, Clone)]
pub struct Beat {
    to: Arc<HashMap<KeyId, Utf8Bytes>>,
    made: std::time::Instant,
}

impl Beat {
    /// This person's frame, unless it has waited longer than `TOO_OLD` for a slow line: a newer one
    /// is behind it, and sending every old one first is how a line that hiccups stays behind.
    pub fn for_key(&self, id: &KeyId) -> Option<Utf8Bytes> {
        self.to.get(id).filter(|_| self.made.elapsed() < TOO_OLD).cloned()
    }
}

/// Past this a beat is not worth sending. (A second is also the silence after which the game starts
/// a player's drawing afresh, net/sync.rs `RESYNC_GAP_S`.)
const TOO_OLD: Duration = Duration::from_secs(1);

/// Send one beat.
pub async fn pass_on(state: &RelayState) {
    let mut world = state.game_world.write().await;
    let due: Vec<(u64, Utf8Bytes)> = world
        .moves_due()
        .into_iter()
        .map(|(viewer, rows)| {
            let message = format!("__game__:{{\"type\":\"game_moves\",\"moves\":[{}]}}", rows.join(","));
            (viewer, crate::relay::relay::notice_text(message))
        })
        .collect();
    let to: HashMap<KeyId, Utf8Bytes> = due.into_iter().filter_map(|(v, text)| Some((key_id(world.entities.get(&v)?.owner.as_deref()?), text))).collect();
    if !to.is_empty() {
        let _ = state.broadcast_tx.send(RelayMessage::GameMoves(Beat { to: Arc::new(to), made: std::time::Instant::now() }));
    }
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
