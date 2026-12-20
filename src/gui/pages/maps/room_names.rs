//! Which rooms the Map page's ship view names (maps increment 3; split out of ship_view.rs on
//! 2026-11-21, which is at its size budget). The rules moved into the ship crate on 2026-12-19
//! (crates/humanity-ship/src/finds.rs), so the map's names and Find aboard follow one rule; the web
//! plan mirrors them (web/shared/ship-plan.js `roomIsNamed`, `zoneFloor`).

pub use humanity_ship::finds::{room_is_named, zone_floor};
