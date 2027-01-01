//! THE SHARED WORLD'S DAY, set by its owner (docs/design/in-app-ops.md, `world.day`). The world's clock can run faster than real time
//! (72 times as fast while it is tried out is 72 days a day), its day is kept, and running at 1x again does not bring the day back: before
//! opening day an owner sets it to 1.
//!
//! Nothing gets older or younger by it. Everything the world keeps a time for, the next meals, the food that lies about, what has failed
//! in the ship's air, moves by as much as the clock. Every game does the same with its own crops and machines when it hears the clock
//! (`humanity_systems::time::rebase_total`). The hour stays, so the sun does not jump. The fleet's ledger is a record: it keeps its times.

use std::sync::Arc;

use super::game_state::GameWorld;
use super::ship_air_events;
use crate::relay::relay::{RelayMessage, RelayState};
use humanity_systems::time::{HOST_HOURS_PER_DAY, SECONDS_PER_HOUR};

const DAY_S: f64 = HOST_HOURS_PER_DAY as f64 * SECONDS_PER_HOUR;

impl GameWorld {
    /// The day it is, the first being 1, as the game's bar counts them.
    pub fn day(&self) -> u32 {
        (self.game_time / DAY_S) as u32 + 1
    }

    /// It is day `day` from now on, at the same hour. By how many seconds the clock moved.
    fn set_day(&mut self, day: u32) -> f64 {
        let by = (f64::from(day.max(1)) - f64::from(self.day())) * DAY_S;
        self.game_time += by;
        for e in self.entities.values_mut() {
            e.last_update += by;
            if let Some(at) = e.components.get_mut("next_meal_at") {
                if let Some(s) = at.as_f64() {
                    *at = serde_json::json!(s + by);
                }
            }
        }
        for at in self.player_next_meal.values_mut().chain(self.fleet_power_last.values_mut()) {
            *at += by;
        }
        let days = by / DAY_S;
        for e in &mut self.air_events {
            e.began += days;
            e.mended = e.mended.map(|m| m + days);
        }
        for h in &mut self.air_holes {
            h.began += days;
            h.mended = h.mended.map(|m| m + days);
            h.speeds.iter_mut().for_each(|(since, _)| *since += days);
        }
        by
    }
}

/// Set the running world's day, keep it, and tell every game. The day it was.
pub async fn set(state: &Arc<RelayState>, day: u32) -> Result<u32, String> {
    let mut world = state.game_world.write().await;
    let was = world.day();
    let by = world.set_day(day);
    if by == 0.0 {
        return Ok(was);
    }
    state.db.lying_things_clock_moved(by).map_err(|e| e.to_string())?;
    world.save_to_db(&state.db)?;
    if state.features.enabled(crate::relay::features::Feature::Game) {
        // What has failed first: a game that hears the new day works the air out from it.
        ship_air_events::announce(state, &world);
        let _ = state.broadcast_tx.send(RelayMessage::System { message: format!("__game__:{}", world.time_sync_json()) });
    }
    tracing::info!("The shared world's day was {was} and is {day} now");
    Ok(was)
}

#[cfg(test)]
#[path = "world_date_tests.rs"]
mod tests;
