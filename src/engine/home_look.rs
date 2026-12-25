//! LOOKING ROUND A COPY OF A HOME (the home showcase, docs/design/home-showcase.md): a copy
//! (`humanity_systems::home_copy`) stands in the world in place of your own home, you walk through it, and one key puts you
//! back where you were. What the person sees of it: gui/home_look.rs.
//!
//! IT IS A SAVE OF ITS OWN THAT IS NEVER WRITTEN (`SaveSlot::Shown`). Your own home is saved and left as it stands; the copy
//! is put on the world the way a server's save is (engine/save_slot.rs `follow`, `take_up`); and nothing you do there is
//! kept, since `save_load::save_active_home` writes nothing for it. So nothing of yours can end up in a copy, and nothing of
//! a copy's in your home.
//!
//! YOU ARE ALONE THERE. The copy stands on the ship as only you see it, on the first plot of its kind, beside the town
//! centre: standing in the shared world you leave it first, and join it again when you are back.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::engine::save_slot::{fresh_save, may_swap, start_row, Look};
use crate::engine::state::EngineState;
use crate::gui::home_look::{Ask, Back, Looking};
use crate::gui::GuiState;
use humanity_core::ecs::components::{Controllable, CropInstance, Transform};
use humanity_core::i18n;
use humanity_ship::ship_structure::HomeDesign;
use humanity_ship::starts::{Growing, Start, Starts};
use humanity_systems::farming::PlantRegistry;
use humanity_systems::home_copy::{HomeCopy, Refused};
use humanity_systems::persistence::live_save::{active_home, restored_save_waiting};
use humanity_systems::persistence::{slot_path, SaveSlot, SavedHome, WorldSave};

/// Every frame before the save follows the world picked (engine/frame_copresence.rs): open the copy asked for, or go back.
pub(crate) fn poll(state: &mut EngineState) {
    let ask = state.gui_state.homes.look.ask.take();
    let copy = match ask {
        Some(Ask::Mine) => Some(mine(state)),
        Some(Ask::Example) => Some(example(&state.data_dir)),
        _ => None,
    };
    if let Some(Err(why)) = copy.map(|c| c.and_then(|c| open(state, c))) {
        state.gui_state.shell.pending_notices.push(i18n::tf("home_look.not_opened", &[("why", &why)]));
    }
    leave(&mut state.gui_state, ask == Some(Ask::Back));
}

/// The way out of a copy: back to the world left behind when `asked`, or into another world picked on the Avatar page since,
/// which has its own save and says itself whether it is played alone. The next `save_slot::follow` does the rest.
fn leave(gui: &mut GuiState, asked: bool) {
    let elsewhere = gui.homes.look.now.as_ref().is_some_and(|l| l.back.pairing != gui.player.launcher_last_world);
    if !asked && !elsewhere {
        return;
    }
    if let Some(l) = gui.homes.look.now.take().filter(|_| !elsewhere) {
        gui.world_people.copresence_solo = l.back.solo;
        gui.homes.look.returning = Some(l.back);
    }
}

/// A refused copy, in words.
fn words(why: Refused) -> String {
    i18n::t(match why {
        Refused::TooLarge => "home_look.too_large",
        Refused::Broken => "home_look.broken",
    })
    .to_string()
}

/// A copy of the home standing in the world, as it is now.
fn mine(state: &EngineState) -> Result<HomeCopy, String> {
    let gui = &state.gui_state;
    let home = crate::engine::own_home::capture(gui.build.ship_structure.as_ref(), gui.homes.home_machines.as_ref());
    let home = home.ok_or_else(|| i18n::t("home_look.no_home").to_string())?;
    let mut growing = state.game_world.world.query::<&CropInstance>();
    let crops: Vec<CropInstance> = growing.iter().cloned().collect();
    HomeCopy::of(i18n::t("home_look.mine_name"), &active_home().start, &home, &crops).map_err(words)
}

/// What grows in the example home (data/homes/example.ron).
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Example {
    growing: Vec<Growing>,
}

/// The example: the furnished homestead a new person gets, every bed and tower of it planted (`Example`).
pub(crate) fn example(data_dir: &Path) -> Result<HomeCopy, String> {
    let starts = Starts::load(data_dir);
    let planted = humanity_core::embedded_data::load_data_or_embedded(data_dir, "homes/example.ron", humanity_core::data_parse::parse_ron::<Example>)?;
    let start = Start { growing: planted.growing, ..starts.default_start().clone() };
    let household = starts.household(&start.id, "");
    let path = humanity_ship::machines::home_ron_path(data_dir, &start.id, &household.id);
    let laid = humanity_systems::grow_machines::load_home(&path).ok_or_else(|| i18n::t("home_look.no_home").to_string())?;
    let home = SavedHome { design: HomeDesign::load(data_dir, &start.design)?, machines: laid.household_rows() };
    let crops = humanity_systems::farming::first_planting::sown(data_dir, &start, &household.id);
    HomeCopy::of(i18n::t("home_look.example_name"), &start.id, &home, &crops).map_err(words)
}

/// Look round `copy`. Err, in words, leaves everything as it is.
fn open(state: &mut EngineState, copy: HomeCopy) -> Result<(), String> {
    let gui = &state.gui_state;
    if !may_swap(state.world_loaded, restored_save_waiting(), gui.build.construction_active) || !crate::engine::home_plot::aboard(state) {
        return Err(i18n::t("home_look.not_now").to_string());
    }
    fits(gui, &state.data_dir, &copy)?;
    // From one copy to the next, the way back stays the first one's.
    let back = match state.gui_state.homes.look.now.take() {
        Some(l) => l.back,
        None => back(state),
    };
    static LOOKS: AtomicU64 = AtomicU64::new(1);
    let n = LOOKS.fetch_add(1, Ordering::Relaxed);
    log::info!("Home copy: looking round one with {} machines and {} plants", copy.machines.instances.len(), copy.crops.len());
    state.gui_state.world_people.copresence_solo = true;
    state.gui_state.homes.look.now = Some(Looking { copy, n, back });
    Ok(())
}

/// Whether the copy's house stands on this ship: asked before anything is taken down, since a house that does not go on a
/// plot would stand as the shipped one instead (`save_slot::assemble_start`).
fn fits(gui: &GuiState, data_dir: &Path, copy: &HomeCopy) -> Result<(), String> {
    let cannot = |e: String| {
        log::warn!("Home copy: {e}");
        i18n::t("home_look.does_not_fit").to_string()
    };
    let ship = gui.build.ship_structure.as_ref().ok_or_else(|| cannot("no ship".into()))?.ship_file();
    let kind = start_row(&Starts::load(data_dir), &copy.start).plot_kind.clone();
    if copy.design.kind != kind {
        return Err(cannot(format!("a {} home of the {} start", copy.design.kind, copy.start)));
    }
    let plot = ship.default_plot_of_kind(&kind).ok_or_else(|| cannot(format!("no {kind} plot")))?;
    ship.assemble(copy.design.clone(), &plot).map(|_| ()).map_err(cannot)
}

/// The world as it stands, for the way back: what a save written now would hold (`save_load::whole_save`).
fn back(state: &mut EngineState) -> Back {
    crate::engine::own_home::refund_removed_machines(state);
    crate::engine::own_home::refresh_own_home(&mut state.gui_state);
    let gui = &state.gui_state;
    let world = &state.game_world.world;
    let mut save = crate::save_load::whole_save(&active_home().path, world, &gui.build.placed_items, &state.data_store, gui.world.own_home.as_ref());
    // A look round is no time away: a save with no moment on it has none to make up for (`resume_home`).
    save.timestamp = 0;
    let at = world.query::<(&Transform, &Controllable)>().iter().next().map(|(t, _)| t.position);
    Back {
        slot: gui.player.save_slot.clone(),
        save,
        at: at.unwrap_or(state.camera.position),
        pairing: gui.player.launcher_last_world.clone(),
        solo: gui.world_people.copresence_solo,
    }
}

/// The save `take_up` puts on the world for `slot` when it is none on disk: the copy's, or your own world on its way back.
pub(crate) fn held(gui: &GuiState, saves_dir: &Path, data_dir: &Path, slot: &SaveSlot, look: &Look) -> Option<(WorldSave, PathBuf)> {
    let save = match slot {
        SaveSlot::Shown { .. } => shown_save(data_dir, &Starts::load(data_dir), &gui.homes.look.now.as_ref()?.copy, look),
        _ => gui.homes.look.returning.as_ref().filter(|b| b.slot == *slot)?.save.clone(),
    };
    Some((save, slot_path(saves_dir, slot)))
}

/// After `slot` was put on the world: a person who came back stands where they stood.
pub(crate) fn settled(state: &mut EngineState, slot: &SaveSlot) {
    if let Some(back) = state.gui_state.homes.look.returning.take().filter(|b| b.slot == *slot) {
        crate::engine::home_plot::put_player_at(state, back.at);
    }
}

/// The world of a copy: its house, machines and garden, and a visitor with empty hands and no errands.
pub(crate) fn shown_save(data_dir: &Path, starts: &Starts, copy: &HomeCopy, look: &Look) -> WorldSave {
    let mut save = fresh_save(data_dir, starts, &copy.start, "", "", look);
    let plants = humanity_core::embedded_data::load_data_or_embedded(data_dir, "plants.csv", PlantRegistry::from_csv);
    save.home = Some(copy.home());
    save.crops = plants.map(|p| copy.planted(&p)).unwrap_or_default();
    save.inventory.clear();
    save.inventory_state.clear();
    save.inventory_age.clear();
    save.placed_items = Some(Vec::new());
    save.quests = Some(Default::default());
    save
}

#[cfg(test)]
#[path = "home_look_tests.rs"]
mod tests;
