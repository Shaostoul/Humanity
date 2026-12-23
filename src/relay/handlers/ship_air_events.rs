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
//! THE HOLES in the ship go with it (13.9 rung 3, `humanity_systems::sealing`): what each ring loses is worked out
//! from them the same way, so a hole is sent when it is made and when it is mended, and never in between.
//!
//! NOTHING FAILS BY ITSELF. Today the one cause is a drill the world's owner starts and ends
//! (`air.fail`, `air.mend`, `air.hole` and `air.patch` in data/admin/actions.json, admin/air.rs); an attack will
//! call the same [`GameWorld::air_hole`].

use std::sync::Arc;

use humanity_systems::sealing::{Cause, Hull, Maker, NoHole, Now, Sealing, SHIP, SPACE};
use humanity_systems::ship_air::{AirEvent, FailureKind, ShipAirData};
use humanity_systems::time;

use super::game_state::GameWorld;
use crate::relay::relay::{RelayMessage, RelayState};

/// The most events the world keeps: each is a line sent to every game that joins.
pub const MOST_EVENTS: usize = 64;

/// The most holes, and the most a game takes (engine/ship_air_events.rs).
pub const MOST_HOLES: usize = 256;

/// How long a mended event is kept, in days of the shared clock, before a new one pushes it out:
/// longer than any game still works its air out from it (`ShipAirModel::advance`). A patched hole is kept as long,
/// and never let go sooner: every game would find the air it took back at once. By then a ring is full again.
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

    /// A hole of `m2` to space in `part` of the ship (`hull` is the ship as built), now. Gives back its number.
    /// One that is refused changes nothing.
    pub fn air_hole(&mut self, hull: &Hull, part: &str, m2: f64, made: (Cause, Maker)) -> Result<u32, NoHole> {
        let now = self.air_now();
        // The one way a hole is made is `Sealing::open`'s, with its rules.
        let mut ship = Sealing::default();
        ship.put(SHIP, hull.clone());
        ship.set_ship_holes(self.air_holes.clone());
        let id = ship.open(SHIP, part, SPACE, m2, made, now)?;
        let mut holes = ship.holes;
        holes.retain(|h| h.mended.map_or(true, |m| now.day - m < KEPT_DAYS));
        if holes.len() > MOST_HOLES {
            return Err(NoHole::TooMany);
        }
        self.air_holes = holes;
        Ok(id)
    }

    /// The shared clock's day, and its speed.
    fn air_now(&self) -> Now {
        Now { day: self.air_day(), clock_speed: self.time_scale }
    }

    /// The clock runs at `scale` from now on, and every open hole is told, since it lets out so much a real second.
    /// True when there was one to tell.
    pub fn run_clock_at(&mut self, scale: f64) -> bool {
        self.time_scale = scale;
        let now = self.air_now();
        self.air_holes.iter_mut().filter(|h| h.hull == SHIP).fold(false, |told, h| h.clock_runs(now) || told)
    }

    /// Hole number `id` is patched now. False when there is none, or it is mended already.
    pub fn air_patch(&mut self, id: u32) -> bool {
        let now = self.air_day();
        let Some(h) = self.air_holes.iter_mut().find(|h| h.id == id && h.mended.is_none()) else { return false };
        h.mended = Some(now);
        true
    }
}

/// The welcome's `ship_air`: what has failed and where the ship is holed, as a game is sent it.
pub fn welcome_field(world: &GameWorld) -> serde_json::Value {
    serde_json::json!({ "events": world.air_events, "holes": world.air_holes })
}

/// The `game_ship_air` message every game is sent when either list changes.
pub fn changed_message(world: &GameWorld) -> serde_json::Value {
    serde_json::json!({ "type": "game_ship_air", "ship_air": welcome_field(world) })
}

/// Tell every connected game what has failed, after it changed. Nothing on a server with the game
/// switched off.
pub fn announce(state: &Arc<RelayState>, world: &GameWorld) {
    if state.features.enabled(crate::relay::features::Feature::Game) {
        let _ = state.broadcast_tx.send(RelayMessage::System { message: format!("__game__:{}", changed_message(world)) });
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

    /// THE WORLD KEEPS ITS HOLES through a restart, and tells an open one when the clock's speed changes, then or while
    /// the server was off. Seen red 2026-12-22 with the saved holes not read: "a restart forgot the
    /// holes, left: []".
    #[test]
    fn the_world_keeps_its_holes_through_a_restart() {
        let db = crate::relay::storage::Storage::open_temp("ship_air_holes");
        let ship = Hull::of_ship(&humanity_core::storage::data_dir()).expect("the ship's parts");
        let mut world = GameWorld::new();
        world.time_scale = 1.0;
        world.game_time = 10.0 * 86_400.0;
        let open = world.air_hole(&ship, "hall-1-3", 1.0, (Cause::Attack, Maker::Attacker)).expect("a hole");
        let patched = world.air_hole(&ship, "strip-2-4", 16.0, (Cause::Debris, Maker::Nobody)).expect("another");
        world.game_time = 11.0 * 86_400.0;
        assert!(world.air_patch(patched) && !world.air_patch(patched) && !world.air_patch(99));
        assert!(world.run_clock_at(72.0) && !world.run_clock_at(72.0), "the open one is told once");
        let kept = world.air_holes.clone();
        assert_eq!((kept[0].id, kept[0].speeds.clone(), kept[1].speeds.len()), (open, vec![(10.0, 1.0), (11.0, 72.0)], 1));
        world.save_to_db(&db).expect("the world saves");
        let mut after = GameWorld::new();
        after.time_scale = 72.0;
        assert!(after.restore_from_db(&db));
        assert_eq!(after.air_holes, kept, "a restart forgot the holes");
        let mut slower = GameWorld::new();
        slower.time_scale = 24.0;
        assert!(slower.restore_from_db(&db));
        assert_eq!(slower.air_holes[0].speeds.last(), Some(&(11.0, 24.0)), "its owner slowed the clock while it was off");
    }

    /// A HOLE THAT IS REFUSED CHANGES NOTHING, and one patched lately is never let go to make room: every game would find
    /// its air back at once. One patched two years ago goes with the next, and its number is not used again. Seen red
    /// 2026-12-22 with the old ones let go before the new one is judged: "a refused hole changed the
    /// list, left: []".
    #[test]
    fn a_hole_refused_changes_nothing() {
        let ship = Hull::of_ship(&humanity_core::storage::data_dir()).expect("the ship's parts");
        let mut world = GameWorld::new();
        for i in 0..MOST_HOLES as u32 {
            assert_eq!(world.air_hole(&ship, "hall-1-3", 0.01, (Cause::Debris, Maker::Nobody)), Ok(i + 1));
            assert!(world.air_patch(i + 1));
        }
        let kept = world.air_holes.clone();
        assert_eq!(world.air_hole(&ship, "hall-1-3", 0.01, (Cause::Debris, Maker::Nobody)), Err(NoHole::TooMany));
        world.game_time = 800.0 * 86_400.0;
        assert_eq!(world.air_hole(&ship, "hall-9-3", 0.01, (Cause::Debris, Maker::Nobody)), Err(NoHole::NoSuchPart));
        assert_eq!(world.air_holes, kept, "a refused hole changed the list");
        assert_eq!(world.air_hole(&ship, "hall-1-3", 0.01, (Cause::Debris, Maker::Nobody)), Ok(MOST_HOLES as u32 + 1));
        assert_eq!(world.air_holes.len(), 1, "the old ones go with the next");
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
