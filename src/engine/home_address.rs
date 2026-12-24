//! MOVING HOUSE (docs/design/ship-homes-and-logistics.md section 10.3, 2026-12-23): the home a person lives in,
//! with everything in it, goes to another address on the ship. The operator: "each player once per minute
//! change where they're located by walking over to the appropriate spot on the map". (Moving into another
//! HOUSE on the same plot is engine/moving_house.rs.)
//!
//! ONE WAY IN: whoever asks, a page or the town square's map, leaves the plot asked for in
//! `HomesArea::move_house`, and [`poll`] does it. On a server the server decides, and holds the wait between
//! two moves (`game_move_home`, relay/handlers/home_plots.rs `move_house`); its answer moves the home
//! ([`on_server`]). In a person's own world nobody else lives aboard, so the home moves at once.
//!
//! The person stays where they stand, except in the house that goes from around them, when they are stood
//! on the street by its old door, and on the ground it comes to, when they are stood at its new one.

use glam::Vec3;
use humanity_core::i18n::{t, tf};
use humanity_ship::home_cells::address_words;
use humanity_ship::ship_structure::ShipStructure;
use humanity_systems::persistence::live_save::active_home;
use humanity_systems::persistence::SaveSlot;

use crate::engine::home_plot::{aboard, move_home, off_neighbours_ground, plot_ground_of, put_player_at};
use crate::engine::state::EngineState;

/// The home on another plot, and what its move does with the person.
#[derive(Debug)]
struct Moving {
    ship: ShipStructure,
    /// Where they arrive home from now on (Respawn).
    door: Vec3,
    /// Where they are stood now; None: they stay.
    stand_at: Option<Vec3>,
}

/// What moving the home on `ship` to the plot `to` comes to, for a person standing at `standing` (None: not
/// aboard). Err for a plot that is no home like theirs, or that the home does not fit. Pure.
fn plan(ship: &ShipStructure, to: &str, standing: Option<Vec3>) -> Result<Moving, String> {
    let (design, from) = ship.home_design().zip(ship.home_plot()).ok_or("no home stands aboard")?;
    let plot = ship.plots.iter().find(|p| p.id == to && p.kind == design.kind).ok_or_else(|| format!("{to} is no {} plot", design.kind))?;
    let door = ShipStructure::plot_spawn(plot, &design);
    let on = standing.and_then(|p| plot_ground_of(ship, p)).map(|p| p.id.as_str());
    let (leaves, comes) = (on == Some(from.id.as_str()), on == Some(to));
    let ship = ship.ship_file().assemble(design, to)?;
    let stand_at = match (leaves, comes) {
        (_, true) => Some(door),
        (true, false) => off_neighbours_ground(&ship, standing),
        _ => None,
    };
    Ok(Moving { ship, door, stand_at })
}

/// Do what a page or the map asked for, if it asked. Once a frame.
pub(crate) fn poll(state: &mut EngineState) {
    let Some(to) = state.gui_state.homes.move_house.take() else { return };
    let said = match &state.gui_state.player.save_slot {
        SaveSlot::Offline => go(state, &to),
        _ => ask_server(state, &to),
    };
    if let Err(why) = said {
        state.gui_state.shell.pending_notices.push(why);
    }
}

fn ask_server(state: &EngineState, to: &str) -> Result<(), String> {
    let gui = &state.gui_state;
    let Some(ws) = gui.chat.ws_client.as_ref().filter(|w| w.is_connected() && gui.chat.ws_identified) else {
        return Err(t("where_you_live.connect_first").to_string());
    };
    ws.send(&serde_json::json!({ "type": humanity_ship::starts::MOVE_HOME, "plot": to }).to_string());
    log::info!("Moving house: asked the server");
    Ok(())
}

/// The server moved this person's home to the plot `to` (engine/save_slot.rs `on_game_message`): `slot` is
/// their save there. When it is not the one being played, its place is written into it.
pub(crate) fn on_server(state: &mut EngineState, slot: &SaveSlot, to: &str) {
    if state.gui_state.player.save_slot == *slot {
        if let Err(why) = go(state, to) {
            // The server's word stands: the next welcome builds the home there.
            log::warn!("Moving house: {why}");
        }
        return;
    }
    let place = crate::engine::save_slot::place_on(state.gui_state.build.ship_structure.as_ref(), to);
    crate::engine::save_slot::write_into(slot, |save| save.ship_place = place);
}

/// Move the live home to the plot `to` and say so. Err with a sentence, and nothing moved.
fn go(state: &mut EngineState, to: &str) -> Result<(), String> {
    if active_home().ship_place.is_some_and(|p| p.plot == to) {
        return Ok(());
    }
    let standing = aboard(state).then_some(state.camera.position);
    let failed = |why: String| {
        log::warn!("Moving house: {why}");
        tf("move_home.failed", &[("address", &address_words(to))])
    };
    let plan = plan(state.gui_state.build.ship_structure.as_ref().ok_or_else(|| failed("no ship".into()))?, to, standing).map_err(failed)?;
    crate::engine::save_slot::set_ship_place(state, Some(to.to_string()));
    move_home(state, plan.ship);
    state.fps_spawn = plan.door;
    if let Some(at) = plan.stand_at {
        put_player_at(state, at);
    }
    state.gui_state.shell.pending_notices.push(tf("move_home.done", &[("address", &address_words(to))]));
    if let Some(line) = crate::engine::household::house_moved(&mut state.gui_state, to) {
        state.gui_state.shell.pending_notices.push(line);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn at_home(plot: &str) -> ShipStructure {
        ShipStructure::load_and_assemble_shipped(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data"), Some(plot)).expect("the shipped ship")
    }

    /// WHERE A PERSON STANDS WHEN THEIR HOUSE MOVES: in the street, where they are; in the house or its pod,
    /// on the street by its old door; on the ground it comes to, at its new door. The home stands on the new
    /// plot, and the old one is a neighbour's again. A park, a plot that is none and the home of a guest move nothing.
    #[test]
    fn the_house_moves_and_the_person_stays_unless_they_were_in_the_way() {
        let ship = at_home("r0-32-0");
        let corner = |id: &str| ship.plots.iter().find(|p| p.id == id).map(|p| Vec3::new(p.origin.0, p.origin.1, p.origin.2)).unwrap();
        let (old, new) = (corner("r0-32-0"), corner("r0-18-251"));
        let street = ship.zones.iter().find(|z| z.id == "commons").unwrap().origin_vec() + Vec3::new(5.0, 1.7, 5.0);

        let m = plan(&ship, "r0-18-251", Some(street)).unwrap();
        assert_eq!((m.ship.home_plot().map(|p| p.id.as_str()), m.stand_at), (Some("r0-18-251"), None));
        assert!(m.ship.neighbour_plots().any(|p| p.id == "r0-32-0"), "the old plot is a neighbour's");
        assert!(plot_ground_of(&m.ship, m.door).is_some_and(|p| p.id == "r0-18-251"), "home is there now: {:?}", m.door);

        for inside in [Vec3::new(17.0, 1.7, 30.0), Vec3::new(17.0, -16.0, 5.0)] {
            let at = plan(&ship, "r0-18-251", Some(old + inside)).unwrap().stand_at.expect("the house went from around them");
            assert!(plot_ground_of(&m.ship, at).is_none(), "on the street: {at:?}");
            assert!((at - old).length() < 90.0 && (at.y - 1.7).abs() < 0.2, "by the old door: {at:?}");
        }
        let m = plan(&ship, "r0-18-251", Some(new + Vec3::new(10.0, 1.7, 20.0))).unwrap();
        assert_eq!(m.stand_at, Some(m.door), "the house came to where they stood");
        assert_eq!(plan(&ship, "r0-18-251", None).unwrap().stand_at, None, "not aboard");

        assert!(plan(&ship, "park-r23", None).is_err() && plan(&ship, "p1", None).is_err());
        assert!(plan(&ship.put_home_away().unwrap(), "r0-18-251", None).is_err(), "a guest");
    }
}
