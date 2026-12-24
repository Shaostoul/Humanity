//! The character's OWN home (2026-10-04): what the build editor changes outside the Dev mode is
//! kept in the character's save, never in the shared data files.
//!
//! WHY. Until this, every play mode wrote the editor's edits into the data files
//! (data/machines/home.ron, data/homes/<kind>.ron), which are the DEFAULT home every new player
//! starts from. Once fresh installs started in Normal mode with progress kept (the operator's
//! decision of 2026-10-04, src/config.rs), that let a Normal player:
//!   - keep a placed machine through "Start every session from the default home" for free (the
//!     machine was in the data file, so the fresh home had it, while the item was spent);
//!   - get a machine back after a snapshot restore that had already given its item back (the
//!     restore rewinds the save, not the data file);
//!   - put that machine in every other character's home on the install.
//!
//! THE RULE (`Capability::DefaultHomeAuthoring`, Dev only):
//!   - Dev writes the data files, exactly as before: the operator authors the default home and
//!     the ship in-game, and every test rig is a Dev sandbox (scripts/lib/rig-gameplay.js). The
//!     ship only offline: in a shared world the ship is the server's (`config::ship_editing_for`).
//!   - Normal and Creative keep the character's own home in their save (`WorldSave::home`,
//!     `persistence::SavedHome`): the home DESIGN (walls, openings, lights, stairs, the spawn
//!     point; the whole home zone's body) and the household's MACHINES (instances, arrays,
//!     connections, conduit graph, and what was paid for each). The precedent is
//!     `WorldSave::constructions`, the blueprint builds moved into the save for the same reason.
//!   - A home that is already the character's own stays theirs when the mode changes to Dev under it
//!     (2026-12-23, `authors_data_files`): what stands in the world is not the default home, so nothing of
//!     it is written there.
//!   - Dev stands either home on the plot, and its build editor changes the one that stands (2026-12-23,
//!     `SettingsState::dev_own_home`): the default home until the person picks their own on the Home
//!     page (gui/pages/home_outside.rs, `stand_asked_home`), then whichever stood last
//!     (`follow_the_mode`). While the default home stands, its houses and finishes are only looked at.
//!
//! STRUCTURAL EDITS GO INTO THE SAVE TOO, with the machines, because the home's two halves are
//! one thing to the player and to the world: machines stand at zone-local metres inside the
//! design's walls, so keeping one without the other would put a saved machine inside a wall the
//! default home has moved. The design is the same `HomeDesign` a data file holds, assembled onto
//! the player's plot at world load in place of the file's design of the same kind (when it fits
//! the plot; otherwise the file's, with a log line).
//!
//! A character with no own home (None) lives in the default home, and an update to the data
//! files reaches them. Their home becomes their own at the first edit outside Dev, from then on.
//!
//! PAYMENTS (`MachineHome::paid`): a placement outside Creative and Dev takes the machine's item
//! (engine::editor `pay_for_machine`). Removing the machine by ANY path gives the item back
//! (`refund_removed_machines`, every frame before the editor's history tick, so no undo snapshot
//! ever holds a payment for a machine that is gone); an undo or redo that brings a paid machine
//! back takes the item again, and is refused when the player no longer has it
//! (`settle_restore`).

pub(crate) use crate::config::authors_data_files;
use crate::config::Capability;
use crate::engine::state::EngineState;
use crate::gui::GuiState;
use humanity_core::i18n;
use humanity_ship::machines::MachineHome;
use humanity_systems::machine_levels::{self, MachineLevels};
use humanity_systems::persistence::SavedHome;
use humanity_ship::ship_structure::{HomeDesign, ShipStructure};
use std::collections::BTreeMap;
use std::path::Path;

/// The home standing in the world becomes the character's own: moving house (engine/moving_house.rs).
/// Err, in the words that say why, while the home everyone starts with stands there in the Dev mode.
pub(crate) fn make_own(gui: &mut GuiState) -> Result<(), String> {
    if authors_data_files(gui) {
        return Err(i18n::t("home_outside.not_yours").to_string());
    }
    gui.world.own_home_live = true;
    Ok(())
}

/// The character's own home that applies now: the save's, unless the Dev mode is authoring the
/// data files (`SettingsState::dev_own_home` off).
pub(crate) fn in_effect(gui: &GuiState) -> Option<&SavedHome> {
    gui.world.own_home.as_ref().filter(|_| !authors_data_files(gui))
}

/// The home design the world load puts on the player's plot in place of the design file's, if
/// any (`ShipStructure::assemble_from_own`).
pub(crate) fn design_in_effect(gui: &GuiState) -> Option<&HomeDesign> {
    in_effect(gui).map(|o| &o.design)
}

/// The character's own home as the editor has it now: the assembled ship's home design and the
/// household's machine rows. None when the ship was not assembled from a design (the legacy
/// fallback layout), which has no home of the player's to keep.
pub(crate) fn capture(ship: Option<&ShipStructure>, machines: Option<&MachineHome>) -> Option<SavedHome> {
    let design = ship?.home_design()?;
    Some(SavedHome { design, machines: machines.map(|m| m.household_rows()).unwrap_or_default() })
}

/// Put the own home's machines into a layout loaded from the data files (nothing for None).
pub(crate) fn overlay_machines(home: &mut MachineHome, own: Option<&SavedHome>) {
    if let Some(own) = own {
        home.set_household_rows(own.machines.clone());
    }
}

/// Where the editor's edits went.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Kept {
    /// The shared data files (the Dev mode); the line the editor shows.
    DataFiles(String),
    /// The character's own home (`GuiState.world.own_home`); the caller writes the save.
    Save(String),
}

/// Keep the build editor's edits where they belong (`authors_data_files`). Dev: the shared data files,
/// exactly as before 2026-10-04 (the home design always, the ship file and the ship's machines
/// offline, the household's machines at `machines_path`). Normal and Creative: the home captured
/// into `gui.own_home`, and NO file written (the caller writes the save, `keep_edits_now`). Pure
/// on `gui` and the files under `data_dir`.
pub(crate) fn keep_editor_edits(gui: &mut GuiState, data_dir: &Path, machines_path: &Path) -> Result<Kept, String> {
    if authors_data_files(gui) {
        return write_data_files(gui, data_dir, machines_path).map(Kept::DataFiles);
    }
    keep_own_home(gui).map(Kept::Save)
}

/// The Dev mode's save (the editor's Save button and autosave until 2026-10-04, unchanged): the
/// home design always (the ship itself is generated, never saved), the ship's machines only while
/// the ship's structure is this session's to edit (`config::ship_editing_for`: offline, never in a
/// shared world, ship homes increment 5), then the household's machines. Each is attempted; Err
/// names what was not written.
pub(crate) fn write_data_files(gui: &GuiState, data_dir: &Path, machines_path: &Path) -> Result<String, String> {
    let mut errors: Vec<String> = Vec::new();
    let mut note = String::new();
    if let Some(ship) = gui.build.ship_structure.as_ref() {
        let ship_scope = crate::config::ship_editing_for(gui);
        match ship.save_assembled(data_dir) {
            Ok(n) => {
                note = n;
                if ship_scope {
                    if let Some(machines) = gui.homes.home_machines.as_ref() {
                        match machines.save_ship_part(machines_path) {
                            Ok(Some(p)) => log::info!("Ship machines written to {}", p.display()),
                            Ok(None) => {}
                            Err(e) => errors.push(i18n::tf("construction.keep.ship_machines_failed", &[("error", &e)])),
                        }
                    }
                }
            }
            Err(e) => errors.push(e),
        }
    }
    if let Some(machines) = gui.homes.home_machines.as_ref() {
        match machines.save(machines_path) {
            Ok(()) => {
                log::info!("Machine layout written to {}", machines_path.display());
                if note.is_empty() {
                    note = i18n::t("construction.keep.machines").to_string();
                }
            }
            Err(e) => errors.push(i18n::tf("construction.keep.machines_failed", &[("error", &e)])),
        }
    }
    if errors.is_empty() {
        Ok(note)
    } else {
        Err(i18n::sentences(&[&note, &i18n::sentences_of(&errors)]))
    }
}

/// Capture the character's own home into `gui.own_home`: from now on it is
/// their home, written into every save that keeps progress. The line the editor shows says
/// where it went, and that it is kept for this session only while "Start every session from the
/// default home" is on. In the Dev mode it says that the ship's own changes are not saved with it.
pub(crate) fn keep_own_home(gui: &mut GuiState) -> Result<String, String> {
    let own = capture(gui.build.ship_structure.as_ref(), gui.homes.home_machines.as_ref()).ok_or_else(|| i18n::t("construction.keep.not_kept").to_string())?;
    gui.world.own_home = Some(own);
    gui.world.own_home_live = true;
    let dev = gui.prefs.settings.play_mode.allows(Capability::DefaultHomeAuthoring);
    let key = match gui.prefs.settings.fresh_world_each_launch {
        true => "construction.keep.this_session",
        false if dev => "construction.keep.own_in_dev",
        false => "construction.keep.in_save",
    };
    Ok(i18n::t(key).to_string())
}

/// Which home stands on the plot when the play mode changes under it. Every frame, before anything is saved.
///
/// To Dev: a home of the character's own that stands there, however it came there, is the one the next start
/// shows too (`SettingsState::dev_own_home`), so nobody's home is gone after a restart.
///
/// Out of Dev, with the home everyone starts with standing there: what was built on it and not yet written is
/// that home's, and goes into the data files as it would have in Dev; and the character's own home, when their
/// save holds one, is asked for in its place. Without that the next thing they built made the default home
/// theirs and wrote it over the one in their save.
///
/// `machines_path`: the household's file, looked up only when it is written.
pub(crate) fn follow_the_mode(gui: &mut GuiState, data_dir: &Path, machines_path: impl FnOnce() -> std::path::PathBuf) {
    if gui.world.own_home_live && crate::config::stands_the_default_home(gui) {
        gui.prefs.settings.dev_own_home = true;
        gui.prefs.settings_dirty = true;
    }
    let stands = authors_data_files(gui) && gui.build.ship_structure.is_some();
    let stood = std::mem::replace(&mut gui.homes.default_home_stood, stands);
    if !stood || stands || gui.world.own_home_live || gui.prefs.settings.play_mode.allows(Capability::DefaultHomeAuthoring) {
        return;
    }
    if std::mem::take(&mut gui.build.construction_unsaved) {
        let mode = std::mem::replace(&mut gui.prefs.settings.play_mode, crate::config::PlayMode::Dev);
        let written = write_data_files(gui, data_dir, &machines_path());
        gui.prefs.settings.play_mode = mode;
        if let Err(e) = written {
            log::warn!("Construction: what was built in the Dev mode was not all written: {e}");
            gui.shell.pending_notices.push(i18n::tf("construction.keep.failed", &[("error", &e)]));
        }
    }
    if gui.world.own_home.is_some() {
        gui.homes.dev_home = Some(true);
    }
}

/// Stand the home asked for on the plot, if one was (`HomesArea::dev_home`: the Home page in the Dev mode, or
/// `follow_the_mode`), and say which one stands, or why it can't.
pub(crate) fn stand_asked_home(state: &mut EngineState) {
    let Some(own) = state.gui_state.homes.dev_home.take() else { return };
    let said = match stand(state, own) {
        Ok(()) if own => i18n::t("home_outside.stands_own").to_string(),
        Ok(()) => i18n::t("home_outside.stands_shared").to_string(),
        Err(why) => {
            log::warn!("Dev home: {why}");
            i18n::tf("home_outside.stands_failed", &[("why", &why)])
        }
    };
    state.gui_state.shell.pending_notices.push(said);
}

/// The home standing is kept where it belongs, then the other is built in its place from its own source
/// (`save_slot::build_home`). Err leaves the one standing.
fn stand(state: &mut EngineState, own: bool) -> Result<(), String> {
    if std::mem::take(&mut state.gui_state.build.construction_unsaved) {
        if let Err(e) = keep_edits_now(state) {
            state.gui_state.build.construction_unsaved = true;
            return Err(e);
        }
    }
    refresh_own_home(&mut state.gui_state);
    let levels = machine_levels::levels(&state.game_world.world);
    let was = std::mem::replace(&mut state.gui_state.prefs.settings.dev_own_home, own);
    if let Err(e) = crate::engine::save_slot::build_home(state) {
        state.gui_state.prefs.settings.dev_own_home = was;
        return Err(e);
    }
    state.gui_state.build.construction_active = false; // the editor was open on the other home
    // The rebuild took away the machines only the other home has, with what was in them.
    let left = machine_levels::apply(&mut state.game_world.world, &levels);
    let (waiting, _) = waiting_levels(&state.gui_state, left);
    machine_levels::restore(&mut state.game_world.world, &waiting);
    state.gui_state.prefs.settings_dirty = true;
    Ok(())
}

/// Before a save that keeps progress: while the live home is the character's own (it came from
/// their save, or they changed it outside Dev this session), record it as it stands, so a save
/// never pairs a backpack that paid for a machine with a home that does not have it yet. Leaves
/// the own home as it is before the world has loaded and while the default home stands.
pub(crate) fn refresh_own_home(gui: &mut GuiState) {
    if !gui.world.own_home_live {
        return;
    }
    if let Some(now) = capture(gui.build.ship_structure.as_ref(), gui.homes.home_machines.as_ref()) {
        gui.world.own_home = Some(now);
    }
}

/// The editor's Save button, its 60 s autosave and the flush on quit (engine::editor
/// `autosave_ship_structure`, lib.rs): keep the edits where the mode keeps them, and outside Dev
/// write the save at once, so the edit and what it cost reach the disk together.
pub(crate) fn keep_edits_now(state: &mut EngineState) -> Result<String, String> {
    let machines_path = humanity_systems::persistence::live_save::active_home_machines_path(&state.data_dir);
    match keep_editor_edits(&mut state.gui_state, &state.data_dir, &machines_path)? {
        Kept::DataFiles(note) => Ok(note),
        Kept::Save(note) => {
            crate::save_load::save_active_home(
                &mut state.game_world.world,
                &state.gui_state.build.placed_items,
                &state.data_store,
                !state.gui_state.prefs.settings.fresh_world_each_launch,
                state.gui_state.world.own_home.as_ref(),
            );
            Ok(note)
        }
    }
}

/// The levels left over when a home was built (`machine_levels::apply`), told apart: those of the
/// character's own home while the default one stands in its place in the Dev mode, which wait in the
/// world, and in every save, until their machines are back; and the rest, gone with their machines.
pub(crate) fn waiting_levels(gui: &GuiState, left: Vec<MachineLevels>) -> (Vec<MachineLevels>, Vec<MachineLevels>) {
    let own = gui.world.own_home.as_ref().filter(|_| !gui.world.own_home_live);
    let (Some(own), Some(mut home)) = (own, gui.homes.home_machines.clone()) else { return (Vec::new(), left) };
    overlay_machines(&mut home, Some(own));
    let theirs: std::collections::HashSet<String> = home.all_instances().into_iter().map(|i| i.id).collect();
    left.into_iter().partition(|l| theirs.contains(&l.id))
}

/// At startup, once the save's progress has been applied (lib.rs): the save's own home becomes
/// the session's, and when it is the one to stand on the plot its machines take the household's place in the layout
/// loaded from the data files, so the Home page, the offline catch-up and the menu's live power
/// count the character's own machines. True when the layout changed (the caller respawns the
/// menu's machine entities). The design goes on the plot at world load (`design_in_effect`).
pub(crate) fn adopt_saved_home(gui: &mut GuiState, save: &humanity_systems::persistence::WorldSave) -> bool {
    gui.world.own_home = save.home.clone();
    let Some(own) = in_effect(gui).cloned() else {
        return false;
    };
    let Some(home) = gui.homes.home_machines.as_mut() else {
        return false;
    };
    home.set_household_rows(own.machines);
    true
}

/// The machine layout for world load: the data file's, with the character's own machines in
/// place of the household's when one applies. Also says whether the live home is now their own.
pub(crate) fn machines_for_world(gui: &mut GuiState, path: &Path) -> Option<MachineHome> {
    let mut home = humanity_systems::grow_machines::load_home(path)?;
    let own = in_effect(gui).cloned();
    gui.world.own_home_live = own.is_some();
    overlay_machines(&mut home, own.as_ref());
    Some(home)
}

/// A save applied onto the running world (a snapshot restore, the character picker's Play,
/// lib.rs `launcher_pending_load`), after `apply_save_to_world`: the home goes back to the one
/// that save holds, the character's own or the default, machines and design both, so a restore
/// that gave a machine's item back also takes the machine away. Rebuilds the home (meshes,
/// colliders, machine entities) and puts the save's machine levels on machines it brought back.
/// The Dev mode's home is the data files', which a save does not hold: there only the save's own
/// home is taken up (to be written back), and the home standing is left as it is.
pub(crate) fn reapply_saved_home(state: &mut EngineState, save: &humanity_systems::persistence::WorldSave) {
    state.gui_state.world.own_home = save.home.clone();
    if authors_data_files(&state.gui_state) {
        return;
    }
    let path = humanity_systems::persistence::live_save::active_home_machines_path(&state.data_dir);
    if let Some(home) = machines_for_world(&mut state.gui_state, &path) {
        state.gui_state.homes.home_machines = Some(home);
    }
    let own_design = design_in_effect(&state.gui_state).cloned();
    // A server's save is the SHIPPED design (ship homes increment 6, `save_slot::design_of`), never
    // data/homes/<kind>.ron, which an offline Dev session can change; your own home the file's.
    let server = humanity_systems::persistence::live_save::active_home().is_server();
    if let Some(ship) = state.gui_state.build.ship_structure.as_ref() {
        if let (Some(plot), Some(now)) = (ship.home_plot().map(|p| p.id.clone()), ship.home_design()) {
            let design = own_design.filter(|d| d.kind == now.kind).or_else(|| {
                if server {
                    HomeDesign::built_in(&now.kind)
                } else {
                    HomeDesign::load(&state.data_dir, &now.kind).ok()
                }
            });
            if let Some(design) = design {
                match ship.ship_file().assemble(design, &plot) {
                    Ok(next) => state.gui_state.build.ship_structure = Some(next),
                    Err(e) => log::warn!("own home: the restored home does not go on plot {plot} ({e}); the home stays as it stood"),
                }
            }
        }
    }
    crate::engine::home_meshes::rebuild_homestead(state);
    humanity_systems::machine_levels::land_held(&mut state.game_world.world);
}

/// Give back what was paid for every machine no longer placed (removed by any path since the
/// last frame), each with a line for the player. Called every frame, before the periodic save
/// and the editor's history tick.
pub(crate) fn refund_removed_machines(state: &mut EngineState) {
    let gone = match state.gui_state.homes.home_machines.as_mut() {
        Some(h) if !h.paid.is_empty() => h.take_unplaced_payments(),
        _ => return,
    };
    for (_id, item) in gone {
        let line = give_back_with_line(state, &item);
        state.gui_state.shell.pending_notices.push(line);
    }
}

/// `give_back` for the live game, with the line that tells the player where the item went.
fn give_back_with_line(state: &mut EngineState, item: &str) -> String {
    let name = item_name(state.data_store.get::<humanity_systems::inventory::ItemRegistry>("item_registry"), item);
    match give_back(&mut state.game_world.world, &state.data_store, item) {
        GaveBack::Backpack => i18n::tf("construction.pay.back_in_pack", &[("item", &name)]),
        GaveBack::Storage => i18n::tf("construction.pay.back_in_storage", &[("item", &name)]),
    }
}

/// Where a payment went back to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum GaveBack {
    Backpack,
    Storage,
}

fn item_name(items: Option<&humanity_systems::inventory::ItemRegistry>, item: &str) -> String {
    items.and_then(|r| r.items.get(item)).map(|d| d.name.clone()).unwrap_or_else(|| item.to_string())
}

/// Give one `item` back to the player: into the backpack when it fits (by volume, as anything
/// carried), else into the home's storage, through the channel a machine's output takes
/// (`home_stock_outputs`, filed into the Barn by engine/stock_piles.rs `receive_machine_outputs`
/// the same frame). Pure on the world and the data store.
pub(crate) fn give_back(
    world: &mut hecs::World,
    data: &humanity_core::hot_reload::data_store::DataStore,
    item: &str,
) -> GaveBack {
    use humanity_core::ecs::components::Controllable;
    use humanity_systems::inventory::Inventory;
    let items = data.get::<humanity_systems::inventory::ItemRegistry>("item_registry");
    let max_stack = humanity_systems::inventory::stack_limit(items, item);
    let unit_vol = items.map(|r| r.volume_for(item)).unwrap_or(0.0);
    let player = world.query::<(hecs::Entity, (&Inventory, &Controllable))>().iter().next().map(|(e, _)| e);
    if let Some(mut pack) = player.and_then(|p| world.get::<&mut Inventory>(p).ok()) {
        if pack.add_item_volume_gated(item, 1, max_stack, unit_vol) == 0 {
            return GaveBack::Backpack;
        }
    }
    if let Some(Ok(mut out)) = data.get::<std::sync::Mutex<Vec<(String, u32)>>>("home_stock_outputs").map(|m| m.lock()) {
        out.push((item.to_string(), 1));
    }
    GaveBack::Storage
}

/// What putting `target` in place of the layout `now` costs and gives back: (the payments that
/// come back with it, to be taken again; the ones it drops, to be given back), each (instance id,
/// item). Pure.
pub(crate) fn payment_changes(now: Option<&MachineHome>, target: Option<&MachineHome>) -> (Vec<(String, String)>, Vec<(String, String)>) {
    let empty = BTreeMap::new();
    let now = now.map_or(&empty, |h| &h.paid);
    let then = target.map_or(&empty, |h| &h.paid);
    let charges = then.iter().filter(|(id, item)| now.get(*id) != Some(*item)).map(|(a, b)| (a.clone(), b.clone())).collect();
    let refunds = now.iter().filter(|(id, item)| then.get(*id) != Some(*item)).map(|(a, b)| (a.clone(), b.clone())).collect();
    (charges, refunds)
}

/// Settle the payments of an undo or a redo that is about to put `target` in place: the paid
/// machines it brings back take their items again (from the backpack, else the home's storage
/// while it is in reach), and the ones it removes give theirs back. Err (and nothing changed)
/// when the player no longer has an item to put a machine back with: the step is refused, with
/// the line saying what is missing.
pub(crate) fn settle_restore(state: &mut EngineState, target: Option<&MachineHome>) -> Result<(), String> {
    let (charges, refunds) = payment_changes(state.gui_state.homes.home_machines.as_ref(), target);
    if !charges.is_empty() {
        let storage = humanity_systems::crafting::home_store::HomeStore::here(&state.data_store).reachable();
        let mut need: BTreeMap<&str, u32> = BTreeMap::new();
        for (_, item) in &charges {
            *need.entry(item.as_str()).or_insert(0) += 1;
        }
        for (item, n) in &need {
            let have = crate::engine::editor::count_available(&state.game_world.world, &state.gui_state.build.placed_items, storage, item);
            if have < *n {
                let items = state.data_store.get::<humanity_systems::inventory::ItemRegistry>("item_registry");
                return Err(i18n::tf(
                    if storage { "construction.pay.cannot_put_back" } else { "construction.pay.cannot_put_back_pack" },
                    &[("n", n), ("item", &item_name(items, item)), ("have", &have)],
                ));
            }
        }
        for (_, item) in &charges {
            crate::engine::editor::take_one(&mut state.game_world.world, &mut state.gui_state.build.placed_items, storage, item);
            let name = item_name(state.data_store.get::<humanity_systems::inventory::ItemRegistry>("item_registry"), item);
            state.gui_state.shell.pending_notices.push(i18n::tf("construction.pay.taken_again", &[("item", &name)]));
        }
    }
    for (_, item) in refunds {
        let line = give_back_with_line(state, &item);
        state.gui_state.shell.pending_notices.push(line);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::PlayMode;
    use humanity_ship::machines::MachineInstance;
    use humanity_ship::ship_structure::ShipStructure;

    /// A throwaway data dir holding the tree's ship files and machine files and the SHIPPED
    /// homestead design (never the developer's own data/homes/homestead.ron, which an editor
    /// Save rewrites). Since 2026-12-18 the ship's files are the generated ship's
    /// (`ring_plots::world_ship_files`) and the household the shipped one, home_cell.ron (the seed
    /// ship's blueprints/ship_structure.ron and the acre's home.ron before).
    fn data_dir(tag: &str) -> humanity_core::test_temp::TempPath {
        let repo = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let dir = humanity_core::test_temp::path(&format!("own_home_{tag}"));
        humanity_ship::ring_plots::copy_world_ship_files(&repo, &dir).expect("the world ship's files are copied");
        for rel in ["machines/home_cell.ron", "machines/ship.ron", "machines/catalog.ron"] {
            let to = dir.join(rel);
            std::fs::create_dir_all(to.parent().unwrap()).unwrap();
            std::fs::copy(repo.join(rel), &to).unwrap();
        }
        let design = HomeDesign::built_in("homestead").expect("the homestead design is built in");
        design.save(&dir.join("homes").join("homestead.ron")).unwrap();
        dir
    }

    /// The generated ship's own file of places (the seed ship's whole file was
    /// blueprints/ship_structure.ron until 2026-12-18).
    const SHIP_FILE: &str = "ship/shared_places.ron";

    /// The shipped household's file, under the data dir.
    const HOUSEHOLD: &str = "machines/home_cell.ron";

    /// The files an editor save may write, as bytes (absent = None).
    fn data_files(dir: &Path) -> Vec<(String, Option<Vec<u8>>)> {
        [SHIP_FILE, "homes/homestead.ron", HOUSEHOLD, "machines/ship.ron"]
            .iter()
            .map(|rel| (rel.to_string(), std::fs::read(dir.join(rel)).ok()))
            .collect()
    }

    /// A session on `dir`: the ship assembled onto the default plot, the machines loaded.
    fn session(dir: &Path, mode: PlayMode) -> GuiState {
        let mut gui = GuiState::default();
        gui.prefs.settings.play_mode = mode;
        gui.build.ship_structure = Some(ShipStructure::load_and_assemble(dir, None).expect("the ship assembles"));
        gui.homes.home_machines = humanity_systems::grow_machines::load_home(&dir.join(HOUSEHOLD));
        gui
    }

    /// What the editor does on a placement paid for (engine::editor `try_place_held_machine`):
    /// a smelter row in the home zone, and its item in the payments. And a wall drawn across the
    /// home (`try_place_wall_node`), a structural edit. Returns the smelter's id.
    fn place_and_build(gui: &mut GuiState, paid: Option<&str>) -> String {
        let home = gui.homes.home_machines.as_mut().expect("machines");
        let id = home.unique_instance_id("smelter");
        home.instances.push(MachineInstance {
            id: id.clone(),
            machine: "smelter".into(),
            room: "home".into(),
            offset: (3.0, 0.0, 3.0),
            rotation: 0.0,
            zone: "home".into(),
            screen_source: None,
            screen_size_m: None,
        });
        if let Some(item) = paid {
            home.paid.insert(id.clone(), item.to_string());
        }
        let ship = gui.build.ship_structure.as_mut().unwrap();
        let hz = ship.home_zone_index();
        let body = &mut ship.zones[hz].body;
        let mut wall = body.walls[0].clone();
        wall.a = (1.0, 1.0);
        wall.b = (1.0, 4.0);
        body.walls.push(wall);
        id
    }

    fn walls(ship: &ShipStructure) -> usize {
        ship.zones[ship.home_zone_index()].body.walls.len()
    }

    /// A NORMAL-MODE PLACEMENT GOES TO THE SAVE, NOT THE DATA FILES, AND COMES BACK AFTER A SAVE
    /// AND A LOAD (2026-10-04). The editor kept every mode's edits in the shared data files, so a
    /// machine placed in Normal survived a fresh start for free, came back after a snapshot
    /// restore that gave its item back, and stood in every other character's home on the install.
    /// Now Normal's edits go to the character's own home in their save, the files stay
    /// byte-for-byte as they were, and a later session gets both halves back: the machine (with
    /// what was paid for it) into the layout, the wall into the home assembled on the plot.
    ///
    /// Seen red 2026-10-05 against the editor's save as it was (every mode wrote the files:
    /// `keep_editor_edits` sending Normal to `write_data_files` too): "a Normal-mode edit wrote
    /// homes/homestead.ron".
    #[test]
    fn a_normal_mode_placement_is_kept_in_the_save_not_the_data_files_and_comes_back() {
        let dir = data_dir("normal");
        let machines_path = dir.join(HOUSEHOLD);
        let mut gui = session(&dir, PlayMode::Normal);
        let before = data_files(&dir);
        let walls_before = walls(gui.build.ship_structure.as_ref().unwrap());
        let id = place_and_build(&mut gui, Some("smelter_0"));

        let kept = keep_editor_edits(&mut gui, &dir, &machines_path).expect("kept");
        for ((rel, was), (_, now)) in before.iter().zip(data_files(&dir)) {
            assert!(*was == now, "a Normal-mode edit wrote {rel}");
        }
        assert!(matches!(kept, Kept::Save(_)), "Normal keeps its edits in the save: {kept:?}");
        let own = gui.world.own_home.clone().expect("the character's own home holds the edit");
        assert!(own.machines.instances.iter().any(|i| i.id == id));
        assert_eq!(own.machines.paid.get(&id).map(String::as_str), Some("smelter_0"));

        // The save, written and read back.
        let save_path = dir.join("saves").join("offline_home.json");
        let world = hecs::World::new();
        let data = humanity_core::hot_reload::data_store::DataStore::new();
        crate::save_load::save_home_at(&save_path, &world, &[], &data, true, gui.world.own_home.as_ref());
        let back = humanity_systems::persistence::load_world(&save_path).expect("the save reads back");
        assert!(back.home.is_some(), "the save holds the home");

        // The next session: the data files' layout, with the save's home put in.
        let mut next = GuiState::default();
        next.homes.home_machines = humanity_systems::grow_machines::load_home(&machines_path);
        assert!(!next.homes.home_machines.as_ref().unwrap().instances.iter().any(|i| i.id == id), "the data file never had it");
        assert!(adopt_saved_home(&mut next, &back), "the save's home applies in Normal");
        let m = next.homes.home_machines.as_ref().unwrap();
        assert!(m.instances.iter().any(|i| i.id == id && i.machine == "smelter"), "the smelter comes back after a save and a load");
        assert_eq!(m.paid.get(&id).map(String::as_str), Some("smelter_0"), "and what was paid for it");
        assert!(m.instances.iter().any(|i| MachineHome::is_ship_zone(&i.zone)), "the ship's machines are still there");
        // And the wall: the world load puts the save's design on the plot.
        let ship = crate::engine::home_plot::assemble_for_boot(&dir, &next).expect("assembles");
        assert_eq!(walls(&ship), walls_before + 1, "the wall comes back after a save and a load");
    }

    /// A DEV-MODE PLACEMENT STILL GOES TO THE DATA FILES: the operator authors the default home
    /// in-game, so the same edit in Dev is written to the household's file (data/machines/home_cell.ron) and
    /// data/homes/homestead.ron, the character's save gets no home of its own, and nothing paid
    /// is written into a shared file.
    ///
    /// Seen red 2026-10-05 with `keep_editor_edits` sending Dev to the save: "a Dev-mode edit is
    /// written to the data files: Save(\"Saved your home in your character's save.\")" (with the
    /// fresh-home switch still on by default the line read "Kept for this session only: ...").
    #[test]
    fn a_dev_mode_placement_still_goes_to_the_data_files() {
        let dir = data_dir("dev");
        let machines_path = dir.join(HOUSEHOLD);
        let mut gui = session(&dir, PlayMode::Dev);
        let walls_before = walls(gui.build.ship_structure.as_ref().unwrap());
        let id = place_and_build(&mut gui, Some("smelter_0"));
        let kept = keep_editor_edits(&mut gui, &dir, &machines_path).expect("written");
        assert!(matches!(kept, Kept::DataFiles(_)), "a Dev-mode edit is written to the data files: {kept:?}");
        assert!(gui.world.own_home.is_none(), "the Dev mode gives the character no home of their own");
        let written = humanity_systems::grow_machines::load_home(&machines_path).expect("home_cell.ron loads");
        assert!(written.instances.iter().any(|i| i.id == id), "the smelter is in data/machines/home_cell.ron");
        assert!(written.paid.is_empty(), "a payment is never written into a shared file");
        let text = std::fs::read_to_string(&machines_path).unwrap();
        assert!(!text.contains("paid"), "home_cell.ron carries no payments");
        let design = HomeDesign::load(&dir, "homestead").expect("the home design loads");
        assert_eq!(design.body.walls.len(), walls_before + 1, "the wall is in data/homes/homestead.ron");
    }

    /// A DEV-MODE SAVE IN A SHARED WORLD WRITES THE HOME AND NOT THE SHIP FILE (ship homes
    /// increment 5, 2026-10-05). In a shared world the ship is the server's
    /// (`config::ship_editing_for`), so the Dev mode's save keeps the home as it always did (the
    /// design, a wall drawn across it, in data/homes/homestead.ron) and writes neither the ship
    /// file nor the ship's machines, whatever was changed in them: here the Commons relabelled and
    /// its fish tank moved. Offline the same save writes the ship's machines: there the Dev mode
    /// keeps everything it can. Since 2026-12-18 the ship itself is generated
    /// (crates/humanity-ship/src/ring_plots.rs) and never saved, so its file of places is left as it
    /// was offline too (offline the seed ship's file took the Commons' new label until then).
    ///
    /// Seen red 2026-10-05 with own_home.rs's ship scope still asking the play mode alone
    /// (`gui.settings.play_mode.allows(Capability::ShipStructureEditing)` in `write_data_files`):
    /// "a Dev save in a shared world wrote blueprints/ship_structure.ron".
    #[test]
    fn a_dev_save_in_a_shared_world_writes_the_home_and_not_the_ship_file() {
        let dir = data_dir("dev_shared");
        let machines_path = dir.join(HOUSEHOLD);
        let mut gui = session(&dir, PlayMode::Dev);
        gui.world_people.copresence_active = true;
        let walls_before = walls(gui.build.ship_structure.as_ref().unwrap());
        place_and_build(&mut gui, None);
        let ship = gui.build.ship_structure.as_mut().unwrap();
        ship.zones.iter_mut().find(|z| z.id == "commons").expect("the Commons").label = "Relabelled in a shared world".into();
        let machines = gui.homes.home_machines.as_mut().unwrap();
        machines.instances.iter_mut().find(|i| i.id == "aqua_c1").expect("the Commons' fish tank").offset.0 += 1.0;
        let file = |rel: &str| std::fs::read(dir.join(rel)).ok();
        let before = data_files(&dir);

        let kept = keep_editor_edits(&mut gui, &dir, &machines_path).expect("written");
        assert!(matches!(kept, Kept::DataFiles(_)), "the Dev mode still writes the data files: {kept:?}");
        for (rel, was) in before.iter().filter(|(rel, _)| rel == SHIP_FILE || rel == "machines/ship.ron") {
            assert!(*was == file(rel), "a Dev save in a shared world wrote {rel}");
        }
        let design = HomeDesign::load(&dir, "homestead").expect("the home design loads");
        assert_eq!(design.body.walls.len(), walls_before + 1, "the wall is in data/homes/homestead.ron");

        gui.world_people.copresence_active = false;
        let ship_machines_before = file("machines/ship.ron");
        keep_editor_edits(&mut gui, &dir, &machines_path).expect("written offline");
        let ship_text = std::fs::read_to_string(dir.join(SHIP_FILE)).unwrap();
        assert!(!ship_text.contains("Relabelled in a shared world"), "the generated ship is never saved, offline either");
        assert!(file("machines/ship.ron") != ship_machines_before, "offline, the Dev mode's save writes the ship's machines");
    }

    /// The own home is the save's only outside Dev: in the Dev mode a save's own home is kept as
    /// it is but not applied until it is picked (Dev builds and sees the default home), and a character with none
    /// keeps the data files' layout.
    ///
    /// Seen red 2026-12-23 with the save's home never applied in Dev: "Dev applies the save's home when it
    /// is the one picked".
    #[test]
    fn a_saved_home_applies_outside_dev_and_when_picked_there() {
        let dir = data_dir("dev_skips");
        let machines_path = dir.join(HOUSEHOLD);
        let mut normal = session(&dir, PlayMode::Normal);
        let id = place_and_build(&mut normal, None);
        keep_own_home(&mut normal).unwrap();
        let mut save = humanity_systems::persistence::WorldSave::new_offline("t", "homestead");
        save.home = normal.world.own_home.clone();
        let mut dev = GuiState::default();
        dev.prefs.settings.play_mode = PlayMode::Dev;
        dev.homes.home_machines = humanity_systems::grow_machines::load_home(&machines_path);
        assert!(!adopt_saved_home(&mut dev, &save), "Dev does not apply the save's home");
        assert!(dev.world.own_home.is_some(), "but keeps it, to write back into the save");
        assert!(!dev.homes.home_machines.as_ref().unwrap().instances.iter().any(|i| i.id == id));
        assert!(design_in_effect(&dev).is_none());

        // The two homes of the Dev mode (2026-12-23): their own, picked on the Home page, is the one that
        // applies, and what is built on it goes to the save.
        let before = data_files(&dir);
        dev.prefs.settings.dev_own_home = true;
        assert!(adopt_saved_home(&mut dev, &save), "Dev applies the save's home when it is the one picked");
        assert!(dev.homes.home_machines.as_ref().unwrap().instances.iter().any(|i| i.id == id));
        assert!(design_in_effect(&dev).is_some());
        dev.build.ship_structure = session(&dir, PlayMode::Dev).build.ship_structure;
        let more = place_and_build(&mut dev, None);
        let kept = keep_editor_edits(&mut dev, &dir, &machines_path).expect("kept");
        assert!(matches!(kept, Kept::Save(_)), "{kept:?}");
        assert!(before == data_files(&dir), "building on their own home in Dev went into the shared files");
        assert!(dev.world.own_home.as_ref().unwrap().machines.instances.iter().any(|i| i.id == more));
    }

    /// Nobody's home is gone after a restart: their own standing in Dev, whichever way it came there, is what
    /// the next start stands again; and outside Dev nothing is remembered for it.
    ///
    /// Seen red 2026-12-23 with nothing remembered: "Dev, own home standing: true, left: (false, false),
    /// right: (true, true)".
    #[test]
    fn their_own_home_standing_in_dev_is_remembered() {
        let dir = data_dir("remembered");
        let mut gui = GuiState::default();
        for (mode, live, remembered) in [(PlayMode::Creative, true, false), (PlayMode::Dev, false, false), (PlayMode::Dev, true, true)] {
            gui.prefs.settings.play_mode = mode;
            gui.world.own_home_live = live;
            gui.prefs.settings_dirty = false;
            follow_the_mode(&mut gui, &dir, || dir.join(HOUSEHOLD));
            assert_eq!((gui.prefs.settings.dev_own_home, gui.prefs.settings_dirty), (remembered, remembered), "{mode:?}, own home standing: {live}");
        }
    }

    /// Leaving the Dev mode with the home everyone starts with on the plot costs nobody a home (2026-12-23):
    /// what was just built on it in Dev goes into the data files, not the save, and the home of their own that
    /// the save holds is asked for. With none in the save, the default home stays standing.
    ///
    /// Seen red 2026-12-23 with nothing written on leaving: "nothing is left to write into the save".
    #[test]
    fn leaving_dev_writes_the_shared_home_and_asks_for_their_own() {
        let dir = data_dir("leaving_dev");
        let machines_path = dir.join(HOUSEHOLD);
        let mut theirs = session(&dir, PlayMode::Creative);
        move_into_the_tower(&mut theirs).unwrap();
        keep_own_home(&mut theirs).unwrap();
        for saved in [theirs.world.own_home.clone(), None] {
            let mut gui = session(&dir, PlayMode::Dev);
            gui.world.own_home = saved.clone();
            follow_the_mode(&mut gui, &dir, || machines_path.clone());
            assert!(gui.homes.dev_home.is_none(), "nothing changes while Dev goes on");
            let id = place_and_build(&mut gui, None);
            gui.build.construction_unsaved = true;
            gui.prefs.settings.play_mode = PlayMode::Creative;
            follow_the_mode(&mut gui, &dir, || machines_path.clone());
            assert_eq!(gui.prefs.settings.play_mode, PlayMode::Creative);
            assert!(!gui.build.construction_unsaved, "nothing is left to write into the save");
            let file = humanity_systems::grow_machines::load_home(&machines_path).unwrap();
            assert!(file.instances.iter().any(|i| i.id == id), "what was built in Dev is the shared home's");
            assert_eq!(gui.homes.dev_home, saved.as_ref().map(|_| true), "their own home is asked for when there is one");
            let kept = gui.world.own_home.as_ref().map(|o| o.design.body.finishes.clone());
            assert_eq!(kept, saved.as_ref().map(|o| o.design.body.finishes.clone()), "and is as it was");
            gui.homes.dev_home = None;
            follow_the_mode(&mut gui, &dir, || machines_path.clone());
            assert!(gui.homes.dev_home.is_none(), "it is asked for once");
        }
    }

    /// What is in the machines of their own home waits while the default one stands in its place, and what
    /// was in a machine of neither home goes with it.
    ///
    /// Seen red 2026-12-23 with no level kept waiting: "left: ([], ["smelter_0", "sold"]), right:
    /// (["smelter_0"], ["sold"])".
    #[test]
    fn the_levels_of_their_own_home_wait_while_the_default_one_stands() {
        let dir = data_dir("waiting_levels");
        let mut gui = session(&dir, PlayMode::Dev);
        gui.prefs.settings.dev_own_home = true;
        let id = place_and_build(&mut gui, None);
        keep_own_home(&mut gui).unwrap();
        let level = |id: &str| MachineLevels { id: id.into(), charge_wh: None, water_l: Some(7.0), vessel: None, stove_burned_kg: None };
        let ids = |l: &[MachineLevels]| l.iter().map(|l| l.id.clone()).collect::<Vec<_>>();
        let (waiting, gone) = waiting_levels(&gui, vec![level(&id)]);
        assert!(waiting.is_empty() && gone.len() == 1, "their own home stands: a machine it no longer has is gone");
        gui.world.own_home_live = false;
        gui.homes.home_machines = humanity_systems::grow_machines::load_home(&dir.join(HOUSEHOLD));
        let (waiting, gone) = waiting_levels(&gui, vec![level(&id), level("sold")]);
        assert_eq!((ids(&waiting), ids(&gone)), (vec![id], vec!["sold".to_string()]));
    }

    /// Every home of the character's own on the way to the Dev mode leaves the shared files alone
    /// (2026-12-23): they moved into the tower house in Creative, changed the play mode to Dev under it
    /// and built something. What stands is their home, so all of it goes to their save.
    #[test]
    fn a_house_moved_into_in_creative_stays_in_the_save_when_the_mode_changes_to_dev() {
        let dir = data_dir("creative_then_dev");
        let machines_path = dir.join(HOUSEHOLD);
        let mut gui = session(&dir, PlayMode::Creative);
        let before = data_files(&dir);
        move_into_the_tower(&mut gui).expect("a person moves house in Creative");
        keep_editor_edits(&mut gui, &dir, &machines_path).expect("kept");

        gui.prefs.settings.play_mode = PlayMode::Dev;
        let id = place_and_build(&mut gui, None);
        let kept = keep_editor_edits(&mut gui, &dir, &machines_path).expect("kept");
        for ((rel, was), (_, now)) in before.iter().zip(data_files(&dir)) {
            assert!(*was == now, "a home of their own went into {rel}");
        }
        assert!(matches!(kept, Kept::Save(_)), "it is kept in the save: {kept:?}");
        let own = design_in_effect(&gui).expect("their home is in effect in Dev too, while it stands");
        assert_eq!(own.body.finishes.get("design").map(String::as_str), Some("homestead_tower"));
        assert!(gui.world.own_home.as_ref().unwrap().machines.instances.iter().any(|i| i.id == id), "with what they built in Dev");
    }

    /// The page control that moves house (the showcase's `move_into`, for tools and pictures) writes no
    /// shared file in the Dev mode: it is refused while the home everyone starts with stands on the plot, and
    /// with their own picked the house moved into is the character's own from then on.
    ///
    /// Seen red 2026-12-23 with the move let through: "nobody moves house in the home everyone starts with".
    #[test]
    fn moving_house_by_the_page_control_in_dev_writes_no_shared_file() {
        let dir = data_dir("control_in_dev");
        let machines_path = dir.join(HOUSEHOLD);
        let mut gui = session(&dir, PlayMode::Dev);
        let before = data_files(&dir);
        assert!(move_into_the_tower(&mut gui).is_err(), "nobody moves house in the home everyone starts with");
        assert!(!gui.world.own_home_live);
        gui.prefs.settings.dev_own_home = true;
        move_into_the_tower(&mut gui).expect("their own home is theirs to move");
        place_and_build(&mut gui, None);
        let kept = keep_editor_edits(&mut gui, &dir, &machines_path).expect("kept");
        for ((rel, was), (_, now)) in before.iter().zip(data_files(&dir)) {
            assert!(*was == now, "moving house in Dev went into {rel}");
        }
        assert!(matches!(kept, Kept::Save(_)), "it is kept in the save: {kept:?}");
    }

    /// What engine/moving_house.rs does to the home standing in the world, without the machines' places.
    fn move_into_the_tower(gui: &mut GuiState) -> Result<(), String> {
        let ship = gui.build.ship_structure.as_ref().expect("a ship");
        let mut tower = HomeDesign::built_in("homestead_tower").expect("the tower house is built in");
        tower.body.finishes.insert("design".into(), "homestead_tower".into());
        let next = ship.ship_file().assemble(tower, "r0-32-0").expect("it fits the plot");
        make_own(gui)?;
        gui.build.ship_structure = Some(next);
        Ok(())
    }

    /// Removing a paid machine gives its payment back, by any path (the ledger is pruned against
    /// the placed rows), and an undo or redo settles what it brings back or takes away.
    #[test]
    fn a_removed_machine_gives_its_payment_back_and_a_restore_settles_both_ways() {
        let dir = data_dir("refund");
        let mut gui = session(&dir, PlayMode::Normal);
        let before = gui.homes.home_machines.clone();
        let id = place_and_build(&mut gui, Some("smelter_0"));
        let placed = gui.homes.home_machines.clone();
        // Undo of the placement: the smelter's payment goes back; redo takes it again.
        let (charges, refunds) = payment_changes(placed.as_ref(), before.as_ref());
        assert!(charges.is_empty());
        assert_eq!(refunds, vec![(id.clone(), "smelter_0".to_string())], "undoing a paid placement gives the item back");
        let (charges, refunds) = payment_changes(before.as_ref(), placed.as_ref());
        assert_eq!(charges, vec![(id.clone(), "smelter_0".to_string())], "redoing it takes the item again");
        assert!(refunds.is_empty());
        // Deleted by the Remove button (MachineHome::remove_instance): the payment is taken out
        // once, to be given back, and never again.
        let home = gui.homes.home_machines.as_mut().unwrap();
        home.remove_instance(&id);
        assert_eq!(home.take_unplaced_payments(), vec![(id.clone(), "smelter_0".to_string())]);
        assert!(home.take_unplaced_payments().is_empty(), "a payment is given back once");
    }

    /// Where a payment goes back: the backpack when it fits, else the home's storage channel.
    #[test]
    fn a_payment_goes_back_to_the_backpack_else_to_storage() {
        use humanity_core::ecs::components::Controllable;
        use humanity_systems::inventory::Inventory;
        let mut data = humanity_core::hot_reload::data_store::DataStore::new();
        data.insert("home_stock_outputs", std::sync::Mutex::new(Vec::<(String, u32)>::new()));
        let mut world = hecs::World::new();
        let player = world.spawn((Inventory::new(4), Controllable));
        assert_eq!(give_back(&mut world, &data, "smelter_0"), GaveBack::Backpack);
        assert_eq!(world.get::<&Inventory>(player).unwrap().count_item("smelter_0"), 1);
        // A full backpack: storage.
        {
            let mut inv = world.get::<&mut Inventory>(player).unwrap();
            for slot in inv.slots.iter_mut() {
                *slot = Some(humanity_systems::inventory::ItemStack::new("rock_0".into(), 99, 99));
            }
        }
        assert_eq!(give_back(&mut world, &data, "smelter_0"), GaveBack::Storage);
        let out = data.get::<std::sync::Mutex<Vec<(String, u32)>>>("home_stock_outputs").unwrap().lock().unwrap().clone();
        assert_eq!(out, vec![("smelter_0".to_string(), 1)]);
    }
}
