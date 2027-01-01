//! MOVING INTO ANOTHER HOUSE (2026-12-22, docs/design/home-grid.md section 13.6, rung 6): the Home page's
//! "Move into this house", done.
//!
//! The plot stays, and with it the garden, the pod below and the lift; the house on it becomes another of
//! the kind's designs (`home_variety::design_of`), in the roof, walls, fence and paint the person picked.
//! What stands in the home moves by one rule, `humanity_ship::house_move`: the machines and furniture
//! (`furnish`), and by the same rule's `HouseMove::point` the pieces built with the hammer, the parked
//! vehicles, a pack left lying and the person, who is stood inside the new front door.
//!
//! The house is the character's own from then on, in every play mode: kept in their save, by the same
//! autosave as the build editor's edits (engine/own_home.rs `make_own`), and never in the home everyone
//! starts with, which is the Dev mode's build editor's alone. Walls, doors and lamps the person changed belong to the old
//! house and stay behind with it, which the page says before they move.

use humanity_core::i18n::{t, tf, tn};
use humanity_ship::home_structure::HomeStructure;
use humanity_ship::home_variety::{house_of, DESIGN_CHOICE};
use humanity_ship::house_move::{furnish, HouseMove, Moved};
use humanity_ship::machines::MachineHome;
use humanity_ship::ship_structure::{HomeDesign, ShipStructure};

use crate::engine::state::EngineState;

/// Do what the page asked for, if it asked (`HomesArea::move_into`).
pub(crate) fn poll(state: &mut EngineState) {
    let Some(id) = state.gui_state.homes.move_into.take() else { return };
    let said = match move_into(state, &id) {
        Ok(moved) if moved.outside > 0 => format!("{} {}", t("home_outside.moved_in"), tn("home_outside.moved_outside", moved.outside as i64, &[])),
        Ok(_) => t("home_outside.moved_in").to_string(),
        Err(why) => {
            log::warn!("Moving house: not into {id}: {why}");
            tf("home_outside.move_failed", &[("why", &why)])
        }
    };
    state.gui_state.shell.pending_notices.push(said);
}

fn move_into(state: &mut EngineState, id: &str) -> Result<Moved, String> {
    let gui = &state.gui_state;
    let ship = gui.build.ship_structure.as_ref();
    let (ship, plot, from) = ship
        .and_then(|s| Some((s, s.home_plot()?.clone(), s.home_design()?)))
        .ok_or_else(|| t("home_outside.no_home").to_string())?;
    if humanity_ship::joined::joined_with(ship).is_some() {
        return Err(t("home_outside.shared_first").to_string());
    }
    let mut to = HomeDesign::built_in(id).filter(|d| d.kind == from.kind).ok_or_else(|| format!("{id} is no {} design", from.kind))?;
    to.body.finishes = from.body.finishes.clone();
    to.body.finishes.insert(DESIGN_CHOICE.to_string(), id.to_string());
    to.body.put_fence(from.body.is_fenced());
    let next = ship.ship_file().assemble(to.clone(), &plot.id)?;

    // The household's things. Its file is laid out for the house data/homes/<kind>.ron is.
    let mut machines = gui.homes.home_machines.clone().ok_or_else(|| t("home_outside.no_home").to_string())?;
    let shipped = |body: &HomeStructure| house_of(&from.kind, body).map(|(_, d)| d).ok_or_else(|| format!("no {} design is built in", from.kind));
    let file = HomeDesign::load(&state.data_dir, &from.kind)?;
    let laid_in = shipped(&file.body)?;
    let path = humanity_systems::persistence::live_save::active_home_machines_path(&state.data_dir);
    let laid = humanity_systems::grow_machines::load_home(&path).ok_or_else(|| format!("{} does not read", path.display()))?;
    let lives_in = shipped(&from.body)?;
    crate::engine::own_home::make_own(&mut state.gui_state)?;
    let moved = furnish(&mut machines, &laid, laid_in, lives_in, &from, &to);

    stand(state, next, machines);

    // What else stands on the plot, by the same rule.
    let (corner, end) = plot.aabb();
    let mv = HouseMove { from: &from, to: &to };
    let goes = |p| plot.home_to_ship(mv.carried(plot.ship_to_home(p)));
    crate::engine::home_plot::carry_built_pieces_to(&mut state.game_world.world, (corner, end), goes, |r| r);

    settle(state, |p| crate::engine::home_plot::over_plot(p, (corner, end)));
    log::info!("Moving house: into {id} on plot {}, {} things out on the grass", plot.id, moved.outside);
    Ok(moved)
}

/// The home on its plot becomes the one in `next`, with `machines` as what stands in it.
pub(crate) fn stand(state: &mut EngineState, next: ShipStructure, machines: MachineHome) {
    let before = crate::engine::home_plot::Anchors::of(&state.gui_state);
    state.gui_state.homes.home_machines = Some(machines);
    state.gui_state.build.construction_zone = next.home_zone_index();
    state.gui_state.build.ship_structure = Some(next);
    // The rows may stand in another order now, and a rebuild with as many machines as before only moves
    // each drawn body to its place in the list: make them again.
    state.machine_pick.clear();
    crate::engine::home_meshes::rebuild_homestead(state);
    crate::engine::home_plot::carry_anchored_things(state, &before);
}

/// After `stand`: the player inside the front door if they are where something was built (`in_the_way`), the editor's undo from here on,
/// and the home saved.
pub(crate) fn settle(state: &mut EngineState, in_the_way: impl Fn(glam::Vec3) -> bool) {
    let door = state.gui_state.build.ship_structure.as_ref().and_then(crate::engine::home_plot::own_door);
    if let Some(door) = door {
        state.fps_spawn = door;
        if in_the_way(state.camera.position) {
            crate::engine::home_plot::put_player_at(state, door);
        }
    }
    let snap = crate::engine::editor::editor_snapshot(state);
    crate::engine::home_plot::history_after_move(&mut state.construction_history, snap);
    crate::engine::save_slot::refresh_household_views(&mut state.gui_state, &state.data_dir);
    state.gui_state.build.construction_unsaved = true;
}
