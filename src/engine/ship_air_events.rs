//! What has failed in the shared world's air, into the game (2026-12-22;
//! docs/design/ship-life-support.md 12.11). The relay sends the list in the `game_welcome`
//! (handlers/ship_air_events.rs) and a `game_ship_air` to every socket when it changes; the game's
//! own air (`humanity_systems::ship_air`) is worked out from it and the shared clock while the game
//! is in that world, and forgets it when the game leaves (home_plot.rs `forget_shared_world`).
//! `engine::net_route` routes the messages here.

use humanity_core::hot_reload::data_store::DataStore;
use humanity_systems::ship_air::{self, AirEvent};

/// The most events a game takes from a server: past this the server is not one of ours.
const MOST_EVENTS: usize = 256;

fn events_of(v: &serde_json::Value) -> Vec<AirEvent> {
    let mut events: Vec<AirEvent> = v.as_array().map(|a| a.iter().filter_map(|e| serde_json::from_value(e.clone()).ok()).collect()).unwrap_or_default();
    events.truncate(MOST_EVENTS);
    events
}

/// A welcome: what has failed here so far (nothing from a relay that sends none).
pub(crate) fn on_welcome(data: &DataStore, v: &serde_json::Value) {
    ship_air::set_events(data, events_of(&v["ship_air"]));
}

/// A `game_ship_air` (something failed or was mended): taken while in the shared world, ignored
/// otherwise, since every socket hears it. True when the message was one.
pub(crate) fn on_game_message(data: &DataStore, v: &serde_json::Value, in_shared_world: bool) -> bool {
    if v.get("type").and_then(|t| t.as_str()) != Some("game_ship_air") {
        return false;
    }
    if in_shared_world {
        ship_air::set_events(data, events_of(&v["events"]));
    }
    true
}

/// Out of the shared world: nothing has failed in the person's own.
pub(crate) fn forget(data: &DataStore) {
    ship_air::set_events(data, Vec::new());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::relay::handlers::{game_state::GameWorld, ship_air_events};
    use humanity_core::ecs::systems::System;
    use humanity_systems::ship_air::{ShipAir, ShipAirModel, ShipAirSystem, HOME_RING, MODEL_KEY, STATE_KEY};
    use humanity_systems::time::GameTime;
    use std::sync::Mutex;

    /// TWO GAMES ON ONE SERVER READ THE SAME AIR THROUGH A FAILURE (the design's 12.11, part e2): one
    /// there when the lamps went out and when they came back, one welcomed ten days after; both hear
    /// only what the server sends. A chat-only socket's game ignores it, and leaving forgets it. Seen
    /// red 2026-12-22 with the air kept when the list changes: "leaving kept the server's failure:
    /// 1654 ppm".
    #[test]
    fn two_games_on_one_server_read_the_same_air_through_a_failure() {
        let model = ShipAirModel::load(&humanity_core::storage::data_dir()).expect("the ring's air loads");
        let game = || {
            let mut data = DataStore::new();
            ship_air::register(&mut data);
            data.insert(MODEL_KEY, model.clone());
            data.insert("game_time", Mutex::new(GameTime::default()));
            data
        };
        let tick = |data: &DataStore, server: &GameWorld| {
            data.get::<Mutex<GameTime>>("game_time").unwrap().lock().unwrap().set_elapsed(server.game_time);
            ShipAirSystem.tick(&mut hecs::World::new(), 0.02, data);
        };
        let ppm = |data: &DataStore| {
            let ship = data.get::<Mutex<ShipAir>>(STATE_KEY).unwrap().lock().unwrap();
            (model.co2_ppm(&ship.rings[HOME_RING]), model.co2_ppm(&ship.rings[HOME_RING + 1]))
        };
        let mut server = GameWorld::new();
        let (stayed, solo) = (game(), game());
        let welcome = |server: &GameWorld| serde_json::json!({ "type": "game_welcome", "ship_air": ship_air_events::welcome_field(&server.air_events) });
        for hour in 0..24 * 40 {
            server.game_time = (100.0 * 24.0 + f64::from(hour)) * 3600.0;
            if hour == 0 {
                on_welcome(&stayed, &welcome(&server));
            }
            if hour == 24 * 5 + 7 {
                assert!(server.air_fail("lamps_out", HOME_RING));
            } else if hour == 24 * 30 {
                assert!(server.air_mend("lamps_out", HOME_RING));
            }
            if hour == 24 * 5 + 7 || hour == 24 * 30 {
                let word = ship_air_events::events_message(&server.air_events);
                assert!(on_game_message(&stayed, &word, true));
                assert!(on_game_message(&solo, &word, false), "it is this module's message either way");
            }
            tick(&stayed, &server);
        }
        let joined = game();
        on_welcome(&joined, &welcome(&server));
        tick(&joined, &server);
        tick(&solo, &server);
        let ((a, other), (b, _), (own, _)) = (ppm(&stayed), ppm(&joined), ppm(&solo));
        assert!((a / b - 1.0).abs() < 1e-3, "one who stayed reads {a:.1} ppm, one who joined {b:.1}");
        assert!(a > other + 100.0, "25 dark days left ring 1 at {a:.0} ppm and the other ring at {other:.0}");
        assert!((own - other).abs() < 5.0, "a game outside the shared world took its failure: {own:.0} ppm against {other:.0}");
        forget(&joined);
        tick(&joined, &server);
        assert!((ppm(&joined).0 - other).abs() < 5.0, "leaving kept the server's failure: {:.0} ppm", ppm(&joined).0);
    }

    /// THE ROUTER AND THE LEAVING USE THIS MODULE (read from the source, as server_rules.rs's own
    /// test does: an EngineState is too heavy to build in a lib test). Seen red 2026-12-22 with the
    /// line in home_plot.rs taken out: "leaving the shared world keeps its failures".
    #[test]
    fn the_router_and_the_leaving_tell_the_ships_air() {
        let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
        let read = |f: &str| std::fs::read_to_string(root.join(f)).unwrap();
        let route = read("src/engine/net_route.rs");
        assert!(route.contains("crate::engine::ship_air_events::on_welcome(&state.data_store, &v)"), "the welcome arm never tells the ship's air");
        assert!(route.contains("crate::engine::ship_air_events::on_game_message(&state.data_store, &v, in_shared_world)"), "a game_ship_air is never routed");
        assert!(read("src/engine/home_plot.rs").contains("crate::engine::ship_air_events::forget(&state.data_store)"), "leaving the shared world keeps its failures");
    }
}
