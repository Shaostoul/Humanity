//! WHERE THE HOUSE STANDS on a plot (docs/design/who-may-come-in.md, section 4). A garden is everybody's to walk through and the house on
//! it is its household's, so the gate (home_doors.rs) has to know which is which.
//!
//! On most plots stands the home the ship's files deal to it, which everybody sees there (`ShipPlots::indoors`). Whoever lives
//! on one may have another: another design, or walls of their own. So their app says where its house stands, `game_house {boxes}`, after
//! each welcome and whenever it changes: flat boxes on their plot and nothing else of the home. The server keeps them beside the
//! home (`game_houses`), and not only while they are here: a line that moved as they came and went would tell a stranger when
//! they are in. They are sent to nobody, and go with the home.

use super::game_state::GameWorld;
use super::home_knocks::home_of;
use super::msg_handlers::perception_rate_allows;
use crate::relay::relay::RelayState;
use crate::relay::storage::plot_owner_id;
use humanity_ship::indoors::Indoors;
use std::sync::Arc;

/// The house `boxes` says, on `plot` of this ship.
fn read(world: &GameWorld, plot: &str, boxes: &str) -> Option<Indoors> {
    let size = world.ship_plots.plot(plot)?.size;
    Indoors::read(&serde_json::from_str::<Vec<[f32; 4]>>(boxes).ok()?, (size.0, size.2))
}

/// `game_house`: where the house stands on the plot of whoever has `my_key`. Somebody who shares another's home says nothing that
/// counts: that home is not theirs (`Storage::keep_house`).
pub async fn house(state: &Arc<RelayState>, my_key: &str, raw: &serde_json::Value) {
    if !perception_rate_allows(state, my_key, "house") {
        return;
    }
    let world = state.game_world.read().await;
    let Some(plot) = home_of(&world, my_key) else { return };
    let boxes = raw["boxes"].to_string();
    let Some(house) = read(&world, plot, &boxes) else { return };
    let owner = plot_owner_id(my_key);
    match state.db.keep_house(&world.ship_plots.ship_id, &owner, plot, &boxes) {
        Ok(true) => world.home_doors.change().house_stands(plot, &owner, house),
        Ok(false) => {}
        Err(e) => tracing::warn!("Game: could not keep where a house stands: {e}"),
    }
}

/// A home may have changed hands, whichever way: the gate goes by the houses of those who live there now.
pub fn houses_changed(state: &RelayState, world: &GameWorld) {
    let ship = &world.ship_plots.ship_id;
    let held = match state.db.houses(ship) {
        Ok(held) => held,
        // As it was: read again at the next change and at the next join.
        Err(e) => return tracing::warn!("Game: could not read whose houses stand where: {e}"),
    };
    let unread = world.home_doors.change().keep_houses(held);
    for (plot, owner) in unread {
        match state.db.house_of(ship, &owner) {
            Ok(boxes) => {
                if let Some(house) = boxes.and_then(|b| read(world, &plot, &b)) {
                    world.home_doors.change().house_stands(&plot, &owner, house);
                }
            }
            Err(e) => tracing::warn!("Game: could not read where a house stands: {e}"),
        }
    }
}

#[cfg(test)]
#[path = "home_houses_tests.rs"]
mod tests;
