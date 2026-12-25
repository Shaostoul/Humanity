//! A ROOM SHARED WITH THE HOME BEHIND (2026-12-25, docs/design/joined-homes.md, rung 2): the Home page's
//! "Build a room between the two houses" and "Take it down", done.
//!
//! What it is, and how each of the two homes carries its half: humanity_ship::joined. Here the person's own home gets its
//! half and the furniture of the whole room, and the world is built again as it is after moving house
//! (engine/moving_house.rs). From then on the home is their own and saved with everything else.
//!
//! NOTHING OF THEIRS IS LOST. The room is not built while something of theirs stands where it goes, and not taken down
//! while one of its cupboards holds anything: the page says which. What they put into the room themselves stays where it
//! stands when the room goes.

use glam::Vec3;
use humanity_core::i18n::{t, tf};
use humanity_ship::joined::{self, FloorBox, Half, Joined};
use humanity_ship::ship_structure::{ShipStructure, HOME_ZONE_ID};

use crate::engine::state::EngineState;
use crate::gui::pages::home_outside::shared_room;

/// For how many people the room is that two homes share.
const PEOPLE: u32 = 2;

/// Do what the page asked for, if it asked (`HomesArea::shared_room`).
pub(crate) fn poll(state: &mut EngineState) {
    let Some(build) = state.gui_state.homes.shared_room.take() else { return };
    let (done, failed) = if build { ("home_outside.shared_built", "home_outside.shared_not_built") } else { ("home_outside.shared_gone", "home_outside.shared_not_gone") };
    let said = match change(state, build) {
        Ok(()) => t(done).to_string(),
        Err(why) => {
            log::warn!("The shared room was not {}: {why}", if build { "built" } else { "taken down" });
            tf(failed, &[("why", &why)])
        }
    };
    state.gui_state.shell.pending_notices.push(said);
}

fn change(state: &mut EngineState, build: bool) -> Result<(), String> {
    let gui = &state.gui_state;
    let no_home = || t("home_outside.no_home").to_string();
    let ship = gui.build.ship_structure.as_ref().ok_or_else(no_home)?;
    let (plot, mut design) = ship.home_plot().cloned().zip(ship.home_design()).ok_or_else(no_home)?;
    let mut machines = gui.homes.home_machines.clone().ok_or_else(no_home)?;
    let mut rows = machines.household_rows();
    let stands = shared_room(gui).ok_or_else(no_home)??;
    if stands == build {
        return Err(t(if build { "home_outside.shared_stands" } else { "home_outside.shared_none" }).to_string());
    }
    let ground = if build {
        let behind = joined::plot_behind(&plot.id);
        if !ship.plots.iter().any(|p| Some(&p.id) == behind.as_ref() && p.kind == plot.kind) {
            return Err(t("home_outside.shared_nobody_behind").to_string());
        }
        let file = Joined::load(&state.data_dir)?;
        let room = file.room_for(PEOPLE).ok_or_else(|| format!("{} has no room for {PEOPLE}", joined::JOINED_FILE))?;
        let ground = joined::ground(ship, &Half::made(&design, room)?).ok_or_else(no_home)?;
        let there = standing_on(state, ship, &machines, ground, plot.origin.1);
        if !there.is_empty() {
            return Err(tf("home_outside.shared_in_the_way", &[("things", &there.join(", "))]));
        }
        joined::build(&mut design, &mut rows, room)?;
        ground
    } else {
        let full = full_cupboards(state, &machines);
        if !full.is_empty() {
            return Err(tf("home_outside.shared_not_empty", &[("things", &full.join(", "))]));
        }
        let ground = Half::of(&design.body).and_then(|h| joined::ground(ship, &h)).ok_or_else(no_home)?;
        joined::take_down(&mut design, &mut rows);
        ground
    };
    let next = ship.ship_file().assemble(design, &plot.id)?;
    machines.set_household_rows(rows);
    crate::engine::own_home::make_own(&mut state.gui_state)?;
    crate::engine::moving_house::stand(state, next, machines);
    crate::engine::moving_house::settle(state, |p| on_deck(p, ground, plot.origin.1));
    log::info!("The room shared with the home behind {} was {}", plot.id, if build { "built" } else { "taken down" });
    Ok(())
}

/// Whether `p` (ship metres) is on `ground` of the deck at `y`, and not in the pod under it.
fn on_deck(p: Vec3, ground: FloorBox, y: f32) -> bool {
    p.y > y - 0.5 && joined::on_ground(ground, (p.x, p.z))
}

/// What of the person's stands on `ground` of the deck at `y`, by name, each once: their machines and furniture, and what they built or
/// parked there.
fn standing_on(state: &EngineState, ship: &ShipStructure, machines: &humanity_ship::machines::MachineHome, ground: FloorBox, y: f32) -> Vec<String> {
    use humanity_systems::construction::{Construction, PlanetSite, Structure};
    let of_home: std::collections::HashSet<String> = machines.all_instances().into_iter().filter(|i| i.zone == HOME_ZONE_ID).map(|i| i.id).collect();
    let placed = machines.placements(&Default::default(), Some(&ship.zone_rects()));
    let mut there: Vec<String> = joined::in_the_way(placed.iter().filter(|p| of_home.contains(&p.id)), ground).into_iter().map(|p| p.label.clone()).collect();
    let on = |p: Vec3| on_deck(p, ground, y);
    let world = &state.game_world.world;
    type Built<'a> = (&'a humanity_core::ecs::components::Transform, hecs::Or<&'a Structure, &'a Construction>, Option<&'a PlanetSite>);
    if world.query::<Built>().iter().any(|(at, _, site)| site.is_none() && on(at.position)) {
        there.push(t("home_outside.shared_a_piece").to_string());
    }
    if world.query::<(&humanity_core::ecs::components::Vehicle, &humanity_core::ecs::components::Transform)>().iter().any(|(_, at)| on(at.position)) {
        there.push(t("home_outside.shared_a_vehicle").to_string());
    }
    there.sort();
    there.dedup();
    there
}

/// The names of the room's own cupboards that hold something.
fn full_cupboards(state: &EngineState, machines: &humanity_ship::machines::MachineHome) -> Vec<String> {
    use humanity_core::ecs::components::MachineInstanceId;
    let types = machines.instance_types();
    let name = |id: &str| types.get(id).and_then(|ty| machines.catalog.get(ty)).map_or_else(|| id.to_string(), |d| d.label.clone());
    let world = &state.game_world.world;
    let mut held = world.query::<(&MachineInstanceId, &humanity_systems::inventory::containers::Container)>();
    held.iter().filter(|(id, c)| id.0.starts_with(joined::THINGS) && !c.is_empty()).map(|(id, _)| name(&id.0)).collect()
}
