//! LOOKING ROUND A COPY OF A HOME (the home showcase, docs/design/home-showcase.md): a copy
//! (`humanity_systems::home_copy`) stands in the world in place of your own home, you walk through it, and one key puts you
//! back where you were. What the person sees of it: gui/home_look.rs.
//!
//! IT IS A SAVE OF ITS OWN THAT IS NEVER WRITTEN (`SaveSlot::Shown`). Your own home is saved and left as it stands; the copy
//! is put on the world the way a server's save is (engine/save_slot.rs `follow`, `take_up`); and nothing you do there is
//! kept, since `save_load::save_active_home` writes nothing for it. So nothing of yours can end up in a copy, and nothing of
//! a copy's in your home.
//!
//! A POSTED ONE (gui/home_look.rs `walk_through`) is fetched on a thread of its own and opened by the same `open`, once the
//! world stands. POSTING ONE writes the copy to a file, and takes its picture from where the person stands with every screen
//! of the home dark (`Post`): the screens show the pages of whoever stands there. Then the Files page's own form opens with
//! the two files, and nothing is sent before the person sends that.
//!
//! YOU ARE ALONE THERE. The copy stands on the ship as only you see it, on the first plot of its kind, beside the town
//! centre: standing in the shared world you leave it first, and join it again when you are back. AND THE HOME STANDS THERE BY
//! ITSELF (operator, 2026-12-24: "the home by itself with no other homes on the ring in a spot next to a ... town hall. That way
//! users can see a size comparison"): the ring's floor, its streets, parks and town centres are your own ship's, and no other home stands on
//! it, near (`homes_round`) or far (`by_itself`, read by far_plots.rs and plot_copies.rs).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::engine::save_slot::{fresh_save, may_swap, start_row, Look};
use crate::engine::state::EngineState;
use crate::gui::home_look::{refused as words, Ask, Back, HomeLook, Looking, Post};
use crate::gui::GuiState;
use humanity_core::ecs::components::CropInstance;
use humanity_core::i18n;
use humanity_ship::home_cells::{Homes, Stand};
use humanity_ship::home_variety::{DESIGN_CHOICE, GARDEN_CHOICE};
use humanity_ship::machines::MachineHome;
use humanity_ship::ship_structure::{HomeDesign, ShipStructure};
use humanity_ship::starts::{Growing, Start, Starts};
use humanity_systems::farming::PlantRegistry;
use humanity_systems::home_copy::{closed_rooms, HomeCopy, ENDING};
use humanity_systems::persistence::live_save::{active_home, restored_save_waiting};
use humanity_systems::persistence::{slot_path, SaveSlot, SavedHome, WorldSave};

/// Every frame before the save follows the world picked (engine/frame_copresence.rs): open the copy asked for, or go back.
pub(crate) fn poll(state: &mut EngineState) {
    // The rooms ticked on the page go into the next save.
    let ticked = &state.gui_state.homes.closed_to_visitors;
    if crate::save_load::closed_to_visitors(&state.data_store).map_or(!ticked.is_empty(), |kept| kept != ticked) {
        crate::save_load::put_closed_to_visitors(&mut state.data_store, ticked.clone());
    }
    let standing = state.world_loaded && !restored_save_waiting();
    // A home of the Home plans page waits for the world, as a posted one does: its button may be the first a person presses.
    let look = &mut state.gui_state.homes.look;
    let ask = if matches!(look.ask, Some(Ask::Plan(_))) && !standing { None } else { look.ask.take() };
    let came = arrived(&mut state.gui_state.homes.look, standing);
    let theirs = came.is_some() && !matches!(ask, Some(Ask::Mine | Ask::Example | Ask::Plan(_)));
    let copy = match &ask {
        Some(Ask::Mine) => Some(mine(state)),
        Some(Ask::Example) => Some(example(&state.data_dir)),
        Some(Ask::Plan(design)) => Some(plan(&state.data_dir, design)),
        _ => came,
    };
    if let Some(Err(why)) = copy.map(|c| c.and_then(|c| open(state, c, theirs))) {
        state.gui_state.shell.pending_notices.push(i18n::tf("home_look.not_opened", &[("why", &why)]));
    }
    if ask == Some(Ask::Post) {
        if let Err(why) = post(&mut state.gui_state) {
            state.gui_state.shell.pending_notices.push(i18n::tf("home_look.not_posted", &[("why", &why)]));
        }
    }
    leave(&mut state.gui_state, ask == Some(Ask::Back));
}

/// The posted home that was being fetched, once it is here and the world it goes into stands (one that did not come says so
/// at once).
fn arrived(look: &mut HomeLook, standing: bool) -> Option<Result<HomeCopy, String>> {
    use std::sync::mpsc::TryRecvError;
    let coming = look.coming.as_mut()?;
    if coming.here.is_none() {
        coming.here = match coming.from.try_recv() {
            Ok(copy) => Some(copy),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err(i18n::t("home_look.broken").to_string())),
        };
    }
    match &coming.here {
        Some(Ok(_)) if !standing => None,
        Some(_) => look.coming.take().and_then(|c| c.here),
        None => None,
    }
}

/// How many frames of the world pass with the screens dark before the picture: a frame is mixed with the ones before it, and
/// nothing of a page may be left in it.
const DARK_FRAMES: u32 = 60;

/// Write the copy looked round to a file in a new folder of the person's own (`posted_homes_dir`), and have its picture taken. Not
/// under the protected setup, which lets no copy of a home out.
fn post(gui: &mut GuiState) -> Result<(), String> {
    if !gui.chat.protected.setup.home_copy_allowed() {
        return Err(i18n::t("home_look.protected").to_string());
    }
    let look = &mut gui.homes.look;
    let Some(l) = look.now.as_ref().filter(|l| !l.theirs) else { return Err(i18n::t("home_look.no_home").to_string()) };
    let folder = crate::net::file_clean::posted_homes_dir().join(crate::engine::pictures::stamp());
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    // Its file's name is seen by whoever downloads it: the word for a home, never the moment it was made.
    let name = crate::engine::pictures::in_a_file_name(i18n::t("home_look.file_name"));
    let home = folder.join(format!("{name}.{ENDING}"));
    std::fs::write(&home, l.copy.to_bytes()).map_err(|e| e.to_string())?;
    look.post = Some(Post { home, picture: folder.join(format!("{name}.png")), dark: DARK_FRAMES });
    Ok(())
}

/// The file the picture of a posted copy goes to, in the frame it is due: asked once for every frame of the world.
pub(crate) fn picture_due(look: &mut HomeLook) -> Option<PathBuf> {
    let post = look.post.as_mut().filter(|p| p.dark > 0)?;
    post.dark -= 1;
    (post.dark == 0).then(|| post.picture.clone())
}

/// The picture at `path` is written, or is not: true when it was a posted copy's, whose form opens now, without a picture
/// when there is none.
pub(crate) fn pictured(gui: &mut GuiState, path: &Path, how: &Result<(), String>) -> bool {
    let Some(post) = gui.homes.look.post.take_if(|p| p.dark == 0 && p.picture == path) else { return false };
    if let Err(why) = how {
        gui.shell.pending_notices.push(i18n::tf("photo.not_saved", &[("why", why)]));
    }
    crate::gui::home_look::open_form(gui, post.home, how.is_ok().then_some(post.picture));
    true
}

/// The way out of a copy: back to the world left behind when `asked`, or into another world picked on the Avatar page since,
/// which has its own save and says itself whether it is played alone. The next `save_slot::follow` does the rest.
fn leave(gui: &mut GuiState, asked: bool) {
    let elsewhere = gui.homes.look.now.as_ref().is_some_and(|l| l.back.pairing != gui.player.launcher_last_world);
    if !asked && !elsewhere {
        return;
    }
    gui.homes.look.post = None;
    if let Some(l) = gui.homes.look.now.take().filter(|_| !elsewhere) {
        gui.world_people.copresence_solo = l.back.solo;
        gui.homes.look.returning = Some(l.back);
    }
}

/// The home standing in the world and what grows in it, as it is now: all a copy of it is made of, so that one can be made on
/// a thread of its own (engine/open_rooms.rs).
pub(crate) struct Stands {
    start: String,
    home: SavedHome,
    crops: Vec<CropInstance>,
    /// The rooms its owner keeps closed.
    closed: BTreeSet<String>,
}

impl Stands {
    /// The copy, called `name`.
    pub(crate) fn copy(&self, name: &str) -> Result<HomeCopy, String> {
        HomeCopy::but_for(&self.closed, name, &self.start, &self.home, &self.crops).map_err(words)
    }
}

/// A copy of the home standing in the world, as it is now.
fn mine(state: &EngineState) -> Result<HomeCopy, String> {
    as_it_stands(state)?.copy(i18n::t("home_look.mine_name"))
}

/// What a copy of the home standing in the world is made of. Err in words when none stands.
pub(crate) fn as_it_stands(state: &EngineState) -> Result<Stands, String> {
    let gui = &state.gui_state;
    let home = crate::engine::own_home::capture(gui.build.ship_structure.as_ref(), gui.homes.home_machines.as_ref());
    let home = home.ok_or_else(|| i18n::t("home_look.no_home").to_string())?;
    let mut growing = state.game_world.world.query::<&CropInstance>();
    let crops: Vec<CropInstance> = growing.iter().cloned().collect();
    let closed = closed_rooms(&home.design, &gui.homes.private_kinds, &gui.homes.closed_to_visitors);
    Ok(Stands { start: active_home().start, home, crops, closed })
}

/// What grows in the example home (data/homes/example.ron).
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Example {
    growing: Vec<Growing>,
}

/// The example: the furnished homestead a new person gets, every bed and tower of it planted (`Example`).
pub(crate) fn example(data_dir: &Path) -> Result<HomeCopy, String> {
    furnished(data_dir, i18n::t("home_look.example_name"), None)
}

/// A home of the Home plans page (data/homes/plans.json), `design` its house, with the garden its picture shows.
pub(crate) fn plan(data_dir: &Path, design: &str) -> Result<HomeCopy, String> {
    let plans = crate::gui::pages::home_plans::load(data_dir).plans;
    let plan = plans.iter().find(|p| p.design == design).ok_or_else(|| i18n::t("home_look.no_home").to_string())?;
    furnished(data_dir, i18n::t_dyn(&plan.name), Some((&plan.design, &plan.garden)))
}

/// The one-person homestead with everything in it and every bed planted, called `name`; in another house and garden
/// (`other`: their ids) its things stand where they would if a person moved there (`house_move::furnish`).
fn furnished(data_dir: &Path, name: &str, other: Option<(&str, &str)>) -> Result<HomeCopy, String> {
    let starts = Starts::load(data_dir);
    let planted = humanity_core::embedded_data::load_data_or_embedded(data_dir, "homes/example.ron", humanity_core::data_parse::parse_ron::<Example>)?;
    let start = Start { growing: planted.growing, ..starts.default_start().clone() };
    let household = starts.household(&start.id, "");
    let path = humanity_ship::machines::home_ron_path(data_dir, &start.id, &household.id);
    let laid = humanity_systems::grow_machines::load_home(&path).ok_or_else(|| i18n::t("home_look.no_home").to_string())?;
    let first = HomeDesign::load(data_dir, &start.design)?;
    let home = match other {
        None => SavedHome { design: first, machines: laid.household_rows() },
        Some((house, garden)) => {
            let (design, machines) = moved(&laid, &first.kind, house, garden)?;
            SavedHome { design, machines: machines.household_rows() }
        }
    };
    let crops = humanity_systems::farming::first_planting::sown(data_dir, &start, &household.id);
    HomeCopy::of(name, &start.id, &home, &crops).map_err(words)
}

/// The house `house` with the garden `garden`, and the household `laid`, which is laid out for the first house of `kind`, moved into it.
pub(crate) fn moved(laid: &MachineHome, kind: &str, house: &str, garden: &str) -> Result<(HomeDesign, MachineHome), String> {
    let built = |id: &str| HomeDesign::built_in(id).filter(|d| d.kind == kind).ok_or_else(|| format!("{id} is no {kind} design"));
    let (first, mut design, mut machines) = (built(kind)?, built(house)?, laid.clone());
    design.body.finishes.insert(DESIGN_CHOICE.to_string(), house.to_string());
    design.body.finishes.insert(GARDEN_CHOICE.to_string(), garden.to_string());
    humanity_ship::house_move::furnish(&mut machines, laid, &first, &first, &first, &design);
    Ok((design, machines))
}

/// Look round `copy`, somebody else's when `theirs`. Err, in words, leaves everything as it is.
fn open(state: &mut EngineState, copy: HomeCopy, theirs: bool) -> Result<(), String> {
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
    state.gui_state.homes.look.now = Some(Looking { copy, theirs, n, back });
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
    Back {
        slot: gui.player.save_slot.clone(),
        save,
        at: crate::engine::creature_ground::player_eye(state),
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

/// Whether a copy is being looked round: then no other home of the ring is drawn.
pub(crate) fn by_itself(gui: &GuiState) -> bool {
    gui.homes.look.now.is_some()
}

/// How many homes stand round the one on `ship`, the home of `slot`: none round a copy, and as many as the ship's data says
/// round your own once you are back. The parks near it stand either way.
pub(crate) fn homes_round(ship: &mut ShipStructure, slot: &SaveSlot, data_dir: &Path) {
    let as_filed = || Homes::load(data_dir).ok().map(|h| h.stand);
    match slot {
        SaveSlot::Shown { .. } => ship.stand = Some(Stand { homes: 0, ..ship.stand.or_else(as_filed).unwrap_or_default() }),
        _ if ship.stand.is_some_and(|s| s.homes == 0) => ship.stand = as_filed(),
        _ => {}
    }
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
pub(crate) mod tests;
