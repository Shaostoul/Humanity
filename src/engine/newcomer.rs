//! SOMEBODY NEW IN A WORLD OF THEIR OWN begins on the town square (2027-01-02): where whoever comes into a shared world without a
//! home arrives too (`humanity_ship::arrivals`), at the spot and the hour of data/ship/newcomers.ron `alone`. Before, the first
//! thing they saw was their kitchen's counter at arm's length, in whatever light the clock's first second fell.
//!
//! WHO IS NEW: whoever has done nothing yet of the first tasks their start gives them (`QuestTracker::untouched`). So no save says
//! it beside them: with the first task done, which takes a look round, the game opens at their home as ever.
//!
//! NEVER on a server (its welcome says where you arrive) or in a copy of a home you look round, and not with Settings' "Start every
//! session from the default home" or in the Dev mode on the home everyone starts with: both are about that home, and every rig
//! pins them (scripts/lib/rig-gameplay.js). Respawn stays the home's door. The headless runs load the world without this
//! (engine/sim_walk.rs, sim_verbs.rs) and stand at home.

use crate::engine::state::EngineState;
use humanity_ship::arrivals::{Arrivals, Rule};
use humanity_ship::floor_map::FloorMapFile;

/// Whether the character in `world` is new, in a world of their own.
fn is_new(gui: &crate::gui::GuiState, world: &hecs::World) -> bool {
    let own = matches!(gui.player.save_slot, humanity_systems::persistence::SaveSlot::Offline);
    if !own || gui.prefs.settings.fresh_world_each_launch || crate::config::stands_the_default_home(gui) {
        return false;
    }
    let mut q = world.query::<(&humanity_systems::quests::QuestTracker, &humanity_core::ecs::components::Controllable)>();
    let new = q.iter().next().is_some_and(|(t, _)| t.untouched());
    new
}

/// A save was just put on the world, or the world was just made for it: whoever is new stands on the square with the map and the ring
/// before them, their world begins at a good hour, and they see it once the town round them stands (engine/arriving.rs).
pub(crate) fn arrive(state: &mut EngineState) {
    if !is_new(&state.gui_state, &state.game_world.world) {
        return;
    }
    let (at, hour) = match spot(state) {
        Ok(found) => found,
        Err(why) => return log::warn!("Somebody new begins at their home, not on the square: {why}"),
    };
    crate::engine::home_plot::put_player_at(state, at);
    crate::engine::home_plot::turn_to_the_map(state, at);
    state.arriving.somebody_new();
    let begun = humanity_systems::time::begin_at(&state.data_store, hour);
    log::info!("Somebody new: they begin on the square at {at:?}{}", if begun { format!(", and their world at {hour} o'clock") } else { String::new() });
}

/// Where they stand, and the hour their world begins.
fn spot(state: &EngineState) -> Result<(glam::Vec3, f64), String> {
    let data = &state.data_dir;
    let ship = state.gui_state.build.ship_structure.as_ref().ok_or("no ship stands")?;
    let (rule, map) = (Rule::load(data)?, FloorMapFile::load(data)?);
    let machines = humanity_ship::machines::MachineHome::load_ship(data);
    let arrivals = Arrivals::of(ship, machines.as_ref(), data, Some(&map), &rule);
    Ok((arrivals.alone(ship, &map, &rule.alone).ok_or("no spot is free")?, rule.alone.hour))
}

#[cfg(test)]
#[path = "newcomer_tests.rs"]
mod tests;
