//! What has failed in the ship's air, kept by the server and told to every game in its shared world
//! (2026-12-22; docs/design/ship-life-support.md 12.11).
//!
//! Every game works each ring's air out by itself from the shared clock
//! (`humanity_systems::ship_air`), so nothing about the air is ever sent. What failed, on which ring
//! and when, is the one thing a clock cannot say: the world keeps that list (`GameWorld::air_events`,
//! saved with it), a game is sent it in its `game_welcome` (msg_handlers.rs, [`welcome_field`]) and
//! every socket hears a `game_ship_air` when it changes. A game takes it only while it is in the
//! shared world (engine/ship_air_events.rs), as it does the gameplay rules.
//!
//! NOTHING FAILS BY ITSELF. Today the one cause is a drill the world's owner starts and ends
//! (`air.fail` and `air.mend` in data/admin/actions.json, admin/air.rs); an attack or a hole will
//! call the same [`GameWorld::air_fail`].

use std::sync::Arc;

use humanity_systems::ship_air::{AirEvent, FailureKind, ShipAirData};
use humanity_systems::time;

use super::game_state::GameWorld;
use crate::relay::relay::{RelayMessage, RelayState};

/// The most events the world keeps: each is a line sent to every game that joins.
pub const MOST_EVENTS: usize = 64;

/// How long a mended event is kept, in days of the shared clock, before a new one pushes it out:
/// longer than any game still works its air out from it (`ShipAirModel::advance`).
const KEPT_DAYS: f64 = 730.0;

/// The kinds of failure this server knows, from its data/ship/air.ron.
pub fn kinds() -> Vec<FailureKind> {
    ShipAirData::load(&humanity_core::storage::data_dir()).map(|d| d.failures).unwrap_or_else(|e| {
        tracing::error!("The ship's air has no kinds of failure: {e}");
        Vec::new()
    })
}

impl GameWorld {
    /// The day of the shared clock, as every game counts it for the air.
    pub fn air_day(&self) -> f64 {
        self.game_time / (f64::from(time::HOST_HOURS_PER_DAY) * time::SECONDS_PER_HOUR)
    }

    /// `kind` fails on ring `ring` (counted from 0) now. False when it already has and is not mended,
    /// or when the list is full of failures still under way.
    pub fn air_fail(&mut self, kind: &str, ring: usize) -> bool {
        let now = self.air_day();
        self.air_events.retain(|e| e.mended.map_or(true, |m| now - m < KEPT_DAYS));
        if self.air_events.iter().any(|e| e.kind == kind && e.ring == ring && e.mended.is_none()) {
            return false;
        }
        if self.air_events.len() >= MOST_EVENTS {
            // The one mended longest ago makes room.
            let oldest = (0..self.air_events.len())
                .filter(|i| self.air_events[*i].mended.is_some())
                .min_by(|a, b| self.air_events[*a].mended.unwrap_or(now).total_cmp(&self.air_events[*b].mended.unwrap_or(now)));
            let Some(i) = oldest else { return false };
            self.air_events.remove(i);
        }
        self.air_events.push(AirEvent { kind: kind.to_string(), ring, began: now, mended: None });
        true
    }

    /// `kind` is mended on ring `ring` now. False when it had not failed there.
    pub fn air_mend(&mut self, kind: &str, ring: usize) -> bool {
        let now = self.air_day();
        let Some(e) = self.air_events.iter_mut().find(|e| e.kind == kind && e.ring == ring && e.mended.is_none()) else {
            return false;
        };
        e.mended = Some(now);
        true
    }
}

/// The welcome's `ship_air`: what has failed, as a game is sent it.
pub fn welcome_field(events: &[AirEvent]) -> serde_json::Value {
    serde_json::json!(events)
}

/// The `game_ship_air` message every game is sent when the list changes.
pub fn events_message(events: &[AirEvent]) -> serde_json::Value {
    serde_json::json!({ "type": "game_ship_air", "events": events })
}

/// Tell every connected game what has failed, after it changed. Nothing on a server with the game
/// switched off.
pub fn announce(state: &Arc<RelayState>, events: &[AirEvent]) {
    if state.features.enabled(crate::relay::features::Feature::Game) {
        let _ = state.broadcast_tx.send(RelayMessage::System { message: format!("__game__:{}", events_message(events)) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The world keeps what failed at the shared clock's own day, once each, mends it, and carries it
    /// over a restart. Seen red 2026-12-22 with the saved list not read: "a restart forgot what had
    /// failed".
    #[test]
    fn the_world_keeps_what_failed_through_a_restart() {
        let db = crate::relay::storage::Storage::open_temp("ship_air_events");
        let mut world = GameWorld::new();
        world.game_time = 10.25 * 86_400.0;
        assert!(world.air_fail("lamps_out", 0));
        assert!(!world.air_fail("lamps_out", 0), "it has failed already");
        assert!(world.air_fail("lamps_out", 1), "the other ring's lamps are its own");
        assert!(!world.air_mend("crop_failure", 0), "nothing to mend");
        world.game_time = 12.5 * 86_400.0;
        assert!(world.air_mend("lamps_out", 0));
        let event = |ring, mended| AirEvent { kind: "lamps_out".into(), ring, began: 10.25, mended };
        let kept = vec![event(0, Some(12.5)), event(1, None)];
        assert_eq!(world.air_events, kept);
        world.save_to_db(&db).expect("the world saves");
        let mut after = GameWorld::new();
        assert!(after.restore_from_db(&db));
        assert_eq!(after.air_events, kept, "a restart forgot what had failed");
        assert!(after.air_fail("lamps_out", 0), "mended, it can fail again");
    }

    /// The list never grows past its limit: the one mended longest ago goes first, and one still
    /// under way never does. Seen red 2026-12-22 with the first in the list going instead: "the one
    /// under way was dropped".
    #[test]
    fn the_list_of_failures_never_outgrows_its_limit() {
        let mut world = GameWorld::new();
        assert!(world.air_fail("flock_lost", 1), "one that stays failed");
        for i in 0..MOST_EVENTS + 5 {
            world.game_time = i as f64 * 86_400.0;
            assert!(world.air_fail("lamps_out", 0), "failure {i}");
            assert!(world.air_mend("lamps_out", 0));
        }
        assert_eq!(world.air_events.len(), MOST_EVENTS);
        assert!(world.air_events.iter().any(|e| e.mended.is_none()), "the one under way was dropped");
        assert_eq!(world.air_events[1].began, 6.0, "the oldest mended ones went");
    }
}
