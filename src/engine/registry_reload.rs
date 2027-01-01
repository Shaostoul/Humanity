//! The registries live (hot reload rung 1, 2026-12-11; docs/design/hot-reload.md, section 2 "The
//! registries live").
//!
//! Save any data file the game's registries are read from (items, recipes, plants, skills, status
//! effects, creatures, containers, quests, trade goods, ...) and the running game reads them all
//! again within a second, or says on screen which file did not read and why, and keeps what it had.
//! The operator, 2026-12-11: "We need to make this process as good as possible. Hot reload also
//! helps us develop and reduce token usage waste."
//!
//! How, in order (each step is a function below):
//! - WHICH FILES: the load reports every file it read and each folder it read whole
//!   (`embedded_data::reporting`), so a file a future registry reads is live the day it is added,
//!   with no list here to keep in step. Each file's mark (modified time and length) is kept.
//! - SETTLE: a save is often two or three events (truncate, write, rename), so a reload waits until
//!   no file of the set has been reported for `SETTLE`.
//! - WHAT CHANGED: the marks say, not the events: a file whose mark moved since it was read. So the
//!   Reload button and a folder whose watcher sees nothing (the rigs' NTFS junction) work the same.
//! - BUILD ASIDE, OFF THE FRAME: every registry, and the GUI's views of the same files, built again
//!   into a fresh store, inside the report scope, which also names each file that did not read in
//!   full. The load costs about 200 ms in a debug build (39 files, measured 2026-12-12 by
//!   `the_shipped_data_folder_is_watched_whole_and_reads`), many frames, so a save or the button
//!   builds it on a worker thread and the frame that finds it finished swaps it in. Only the dev
//!   verb (its answer is the outcome) and the world opening (the world needs the registries) wait.
//! - DECIDE: a changed file that did not read in full refuses the whole reload: nothing is swapped,
//!   and its old mark is kept, so it stays "changed" (and refused) until it reads, never quietly
//!   replaced by the built-in copy at some later reload. A file that did not read at start either
//!   and was not changed (an old data folder, BUG-163) gets the built-in copy as it did then.
//! - SWAP: every key of the fresh store moves into the live one at once (`DataStore::absorb`; each
//!   stamp moves, so views that keep derived rows rebuild), the views go into the GUI, and the
//!   person's own choices (seeded once at start, `registries::seed_registry_state`) are untouched.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use humanity_core::embedded_data::LoadReport;
use humanity_core::hot_reload::data_store::DataStore;

use crate::engine::state::EngineState;
use crate::gui::unread_files::{mark, Mark};

/// How long the files must go unreported before a save is read: one save is often two or three
/// events, and reading between them would refuse a half-written file.
pub(crate) const SETTLE: Duration = Duration::from_millis(300);

/// Everything the game's data load builds from the registry files.
pub(crate) struct GameData {
    /// The registries, by their DataStore keys (`registries::load_data_registries`).
    pub store: DataStore,
    /// The Workshop page's recipe list, read from the same recipes.csv, items.csv and
    /// vehicles/kits.ron (`gui::load_crafting_recipes`), then what the machines' tables work
    /// out (`gui::follow_recipes`).
    pub craft_recipes: Vec<crate::gui::GuiRecipe>,
}

/// Build every registry and view from `data_dir`, and report what was read and what did not read.
/// THE load, at start and at every reload, so the two can never read different files.
pub(crate) fn load(data_dir: &Path) -> (GameData, LoadReport) {
    humanity_core::embedded_data::reporting(|| {
        let mut store = DataStore::new();
        crate::engine::registries::load_data_registries(&mut store, data_dir);
        let mut craft_recipes = crate::gui::load_crafting_recipes(data_dir);
        crate::gui::follow_recipes(&mut craft_recipes, &store);
        GameData { store, craft_recipes }
    })
}

/// Set the GUI's copies of registries from the store: the quality grades and tap-water litres (the
/// Workshop page), the item registry (the Inventory card), what gear does (Avatar), the plants' names, the spawnable species (the Cheats page) and
/// the stores' shelves (emptied, so they are built again). Called after the
/// load at start and after every swap, so they are as fresh as the registries and nothing copies
/// them per frame (until 2026-12-11 each was copied once, while empty, so an edit never reached it).
pub(crate) fn mirror(store: &DataStore, gui: &mut crate::gui::GuiState) {
    gui.world_dev.quality_levels = store.get::<humanity_systems::crafting::quality::QualityLevels>("quality_levels").cloned().unwrap_or_default();
    gui.world.tap_litres = store.get::<humanity_systems::fluids::FluidTable>("fluid_table").map(|t| t.tap.clone()).unwrap_or_default();
    gui.prefs.item_registry = store.get::<humanity_systems::inventory::ItemRegistry>("item_registry").cloned().unwrap_or_default();
    gui.prefs.equipment = store.get::<humanity_systems::equipment::EquipmentRegistry>("equipment_registry").cloned().unwrap_or_default();
    gui.prefs.plant_names = store
        .get::<humanity_systems::farming::PlantRegistry>("plant_registry")
        .map(|r| r.plants.iter().map(|(id, p)| (id.clone(), p.name.clone())).collect())
        .unwrap_or_default();
    gui.world_people.creature_species = store
        .get::<humanity_systems::livestock::CreatureRegistry>("creature_registry")
        .map(crate::gui::pages::cheats::species_of)
        .unwrap_or_default();
    // The stores' shelves are built from data/ship/stores.ron and the items while empty
    // (engine/frame_settles.rs): emptied here, they are built again from the new registries.
    gui.acting.stores_shelves.clear();
    // The build menu's list too, from the blueprints.
    gui.build.blueprints.clear();
}

/// Read the garden's own files again (pests, weeds, soil, pollinators), whose names and advice were
/// read in the language before: they are put in the store once, at start (engine/sim_boot.rs).
fn garden_words(store: &mut DataStore) {
    use humanity_systems::farming::{pests, pollination, soil_ph, weeds};
    store.insert("garden_pests", pests::PestData::load());
    store.insert("garden_soil_ph", soil_ph::SoilPhData::load());
    store.insert(weeds::DATA_KEY, weeds::WeedData::load());
    store.insert(pollination::DATA_KEY, pollination::PollinationData::load());
}

/// The marks of the files in a folder read whole (its `.ron` files, as the quest loader reads), by
/// their path under data/.
fn folder_marks(data_dir: &Path, folder: &str) -> BTreeMap<String, Mark> {
    let mut out = BTreeMap::new();
    if let Ok(entries) = std::fs::read_dir(data_dir.join(folder)) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|x| x == "ron") {
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    out.insert(format!("{folder}/{name}"), mark(&path));
                }
            }
        }
    }
    out
}

/// The marks of a set: each file's, and each folder's files'.
#[derive(Default)]
struct Marks {
    files: BTreeMap<String, Mark>,
    folders: BTreeMap<String, BTreeMap<String, Mark>>,
}

/// Why a reload ran.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Trigger {
    /// A file of the set was saved and settled.
    Saved,
    /// "Reload data files now" on Settings > Data, or the dev verb `reload_data`.
    ByHand,
    /// The 3D world opening: an edit made while the game ran without a watcher is read then.
    WorldEntry,
    /// Another language was chosen (2026-12-22): the names and descriptions are laid over the
    /// files as they are read (`humanity_core::i18n_texts`), so they are read again.
    Language,
}

/// What a reload did.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Did {
    /// No file's mark had moved since it was read.
    Unchanged,
    /// Read again and swapped in: how many registries moved.
    Swapped { keys: usize },
    /// Not swapped: each changed file that did not read in full, and why.
    Refused(Vec<(String, String)>),
}

/// One reload: why it ran, which files had changed, what it did and how long it took.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Outcome {
    pub trigger: Trigger,
    pub changed: Vec<String>,
    pub result: Did,
    pub took_ms: f64,
}

impl Outcome {
    /// One sentence for the log, the dev verb's answer and the MCP tool (English: the screen's
    /// words are i18n keys, `tell`).
    pub(crate) fn sentence(&self) -> String {
        let changed = if self.changed.is_empty() { "no file".to_string() } else { self.changed.join(", ") };
        match &self.result {
            Did::Unchanged => "nothing to reload: every data file is as the game read it".to_string(),
            Did::Swapped { keys } if self.changed.is_empty() => format!("read again in the language chosen: {keys} registries swapped in ({:.1} ms)", self.took_ms),
            Did::Swapped { keys } => format!("read again after {changed} changed: {keys} registries swapped in ({:.1} ms)", self.took_ms),
            Did::Refused(problems) => format!(
                "refused, nothing swapped, the game keeps what it had: {}",
                problems.iter().map(|(f, why)| format!("{f}: {why}")).collect::<Vec<_>>().join(" | ")
            ),
        }
    }
}

/// What the reload keeps between frames (`EngineState::registry_reload`).
pub(crate) struct RegistryReload {
    data_dir: PathBuf,
    /// Each file the last good load read, with its mark from before that load.
    files: BTreeMap<String, Mark>,
    /// Each folder the last good load read whole, with its files' marks.
    folders: BTreeMap<String, BTreeMap<String, Mark>>,
    /// Files of the set reported since the last reload.
    pending: BTreeSet<String>,
    /// When the last of them was reported.
    last_reported: Option<Instant>,
    /// The last reload that did something, for the toast, Settings > Data and the dev verb.
    pub last: Option<Outcome>,
    /// A load running on its worker thread (or read and not yet swapped in).
    in_flight: Option<InFlight>,
    /// The language the registries' names and descriptions were read in.
    language: &'static str,
    /// What `look` found saved, until the answer to whoever asked says so.
    found: Vec<String>,
}

/// What a load gives back from its worker thread: the data, its report, and how long it took.
type Built = (GameData, LoadReport, f64);

/// A load started by `begin`, and what it was started from.
struct InFlight {
    trigger: Trigger,
    changed: BTreeSet<String>,
    /// The marks taken before the load (see `take_marks`).
    before: Marks,
    work: Work,
}

/// The load itself: on its worker thread, or, when no thread could be had, already read here.
enum Work {
    Worker(std::thread::JoinHandle<Built>),
    Read(Built),
}

impl RegistryReload {
    /// What a load of `data_dir` read, as the reload's set, marked now.
    pub(crate) fn new(data_dir: &Path, report: &LoadReport) -> Self {
        let mut r = Self {
            data_dir: data_dir.to_path_buf(),
            files: BTreeMap::new(),
            folders: BTreeMap::new(),
            pending: BTreeSet::new(),
            last_reported: None,
            last: None,
            in_flight: None,
            language: humanity_core::i18n::language(),
            found: Vec::new(),
        };
        r.take_marks(report, &Marks::default());
        r
    }

    /// The marks of every file and folder of the set, as they are now.
    fn marks_now(&self) -> Marks {
        Marks {
            files: self.files.keys().map(|rel| (rel.clone(), mark(&self.data_dir.join(rel)))).collect(),
            folders: self.folders.keys().map(|f| (f.clone(), folder_marks(&self.data_dir, f))).collect(),
        }
    }

    /// Keep the set `report` read, each file and folder marked as in `before` (marks taken before
    /// the load, so a save made while it read is seen at the next check) or, for one the load read
    /// for the first time, now.
    fn take_marks(&mut self, report: &LoadReport, before: &Marks) {
        self.files = report
            .files
            .iter()
            .map(|rel| (rel.clone(), before.files.get(rel).copied().unwrap_or_else(|| mark(&self.data_dir.join(rel)))))
            .collect();
        self.folders = report
            .folders
            .iter()
            .map(|f| (f.clone(), before.folders.get(f).cloned().unwrap_or_else(|| folder_marks(&self.data_dir, f))))
            .collect();
    }

    /// How many files and folders the set holds.
    pub(crate) fn watched(&self) -> usize {
        self.files.len() + self.folders.len()
    }

    /// Is `rel` (a path under data/, as the watcher reports it) one of the set, or in a folder of it?
    pub(crate) fn covers(&self, rel: &str) -> bool {
        let rel = rel.replace('\\', "/");
        self.files.contains_key(&rel)
            || rel.rsplit_once('/').is_some_and(|(folder, _)| self.folders.contains_key(folder))
    }

    /// Note the frame's reported changes that belong to the set.
    pub(crate) fn note(&mut self, changes: &[String], now: Instant) {
        for c in changes {
            if self.covers(c) {
                self.pending.insert(c.replace('\\', "/"));
                self.last_reported = Some(now);
            }
        }
    }

    /// Is a reported save ready to read (settled)?
    pub(crate) fn due(&self, now: Instant) -> bool {
        !self.pending.is_empty() && self.last_reported.is_some_and(|t| now.saturating_duration_since(t) >= SETTLE)
    }

    /// Every file of the set whose mark moved since it was read, and every file added to, changed
    /// in or gone from a folder read whole, sorted. (The reload itself takes the marks once and
    /// uses `changed_by`; this is for the tests.)
    #[cfg(test)]
    pub(crate) fn changed(&self) -> BTreeSet<String> {
        self.changed_by(&self.marks_now())
    }

    /// `changed`, against marks `now` taken by the caller.
    fn changed_by(&self, now: &Marks) -> BTreeSet<String> {
        let mut out: BTreeSet<String> =
            self.files.iter().filter(|(rel, m)| now.files.get(*rel) != Some(*m)).map(|(rel, _)| rel.clone()).collect();
        for (folder, was) in &self.folders {
            let empty = BTreeMap::new();
            let now = now.folders.get(folder).unwrap_or(&empty);
            for (rel, m) in now {
                if was.get(rel) != Some(m) {
                    out.insert(rel.clone());
                }
            }
            out.extend(was.keys().filter(|rel| !now.contains_key(*rel)).cloned());
        }
        out
    }

    /// Start a reload: when a file of the set changed, or another language was chosen, its load goes to a worker thread and
    /// `finish` decides and swaps when it has arrived (returns None); with nothing changed, the
    /// outcome at once. A save made while it reads is noted again and read by the next one.
    pub(crate) fn begin(&mut self, trigger: Trigger) -> Option<Outcome> {
        self.pending.clear();
        self.last_reported = None;
        // The marks from before the load decide what changed, and are what the swapped load is
        // marked with: a file saved again while it is read keeps the mark from before, so the next
        // check reads it again rather than missing the second save.
        let before = self.marks_now();
        let changed = self.changed_by(&before);
        let language = humanity_core::i18n::language();
        if changed.is_empty() && language == self.language {
            return Some(Outcome { trigger, changed: Vec::new(), result: Did::Unchanged, took_ms: 0.0 });
        }
        self.language = language;
        let dir = self.data_dir.clone();
        let read = move || {
            // A test build keeps a language per thread (i18n.rs, `CHOSEN_HERE`): the worker's is this one's.
            #[cfg(test)]
            humanity_core::i18n::set_language(language);
            let started = Instant::now();
            let (data, report) = load(&dir);
            (data, report, started.elapsed().as_secs_f64() * 1000.0)
        };
        let work = match std::thread::Builder::new().name("data-reload".into()).spawn(read.clone()) {
            Ok(worker) => Work::Worker(worker),
            Err(e) => {
                log::warn!("Data reload: no thread to read on ({e}), so this frame reads it");
                Work::Read(read())
            }
        };
        self.in_flight = Some(InFlight { trigger, changed, before, work });
        None
    }

    /// Is a load running, or read and not yet swapped in?
    pub(crate) fn busy(&self) -> bool {
        self.in_flight.is_some()
    }

    /// Has the running load finished, so `finish` will not wait for it?
    pub(crate) fn arrived(&self) -> bool {
        match &self.in_flight {
            Some(InFlight { work: Work::Worker(worker), .. }) => worker.is_finished(),
            Some(InFlight { work: Work::Read(_), .. }) => true,
            None => false,
        }
    }

    /// Decide and swap the load `begin` started (waiting for it if it has not arrived): a changed
    /// file that did not read refuses it all, and nothing is swapped and no mark moves; otherwise
    /// every key moves into `store`, and the Workshop page's list comes back for the GUI.
    pub(crate) fn finish(&mut self, store: &mut DataStore) -> (Outcome, Option<Vec<crate::gui::GuiRecipe>>) {
        let Some(InFlight { trigger, changed, before, work }) = self.in_flight.take() else {
            return (Outcome { trigger: Trigger::ByHand, changed: Vec::new(), result: Did::Unchanged, took_ms: 0.0 }, None);
        };
        let built = match work {
            Work::Read(built) => Ok(built),
            Work::Worker(worker) => worker.join(),
        };
        let (data, report, took_ms) = match built {
            Ok(built) => built,
            Err(panic) => {
                // A loader panicked (the panic hook wrote it to game-crash.log): refused like a file
                // that did not read, nothing swapped, no mark moved, so the next save tries again.
                let why = panic
                    .downcast_ref::<&str>()
                    .map(|s| s.to_string())
                    .or_else(|| panic.downcast_ref::<String>().cloned())
                    .unwrap_or_else(|| "the load stopped partway".to_string());
                let changed: Vec<String> = changed.into_iter().collect();
                let problems = vec![(changed.join(", "), why)];
                return (Outcome { trigger, changed, result: Did::Refused(problems), took_ms: 0.0 }, None);
            }
        };
        let problems: Vec<(String, String)> = report.refused.iter().filter(|(rel, _)| changed.contains(rel)).cloned().collect();
        let changed: Vec<String> = changed.into_iter().collect();
        if !problems.is_empty() {
            // Nothing swapped, and no mark moved: the refused file stays "changed" until it reads.
            return (Outcome { trigger, changed, result: Did::Refused(problems), took_ms }, None);
        }
        let keys = store.absorb(data.store).len();
        humanity_core::embedded_data::settle_builtin_copies(&report);
        self.take_marks(&report, &before);
        (Outcome { trigger, changed, result: Did::Swapped { keys }, took_ms }, Some(data.craft_recipes))
    }

    /// `begin` and `finish` at once, waiting for the load: the dev verb, the world opening and the
    /// tests.
    pub(crate) fn reload_into(&mut self, store: &mut DataStore, trigger: Trigger) -> (Outcome, Option<Vec<crate::gui::GuiRecipe>>) {
        match self.begin(trigger) {
            Some(outcome) => (outcome, None),
            None => self.finish(store),
        }
    }
}

/// Asked by hand: look for every file saved since the start or the last look, for the gates of the next frame (engine/hot_reload_gates.rs)
/// to read again. The registries know their own by their marks; the other files had none who looked, and the answer said that nothing
/// had changed (2026-12-26).
pub(crate) fn look(state: &mut EngineState) {
    let found = state.hot_reload.look();
    state.registry_reload.found.extend(found);
}

/// Reload now and wait for it: the dev verb (its answer is the outcome) and the world opening (the
/// world needs the registries). A load already running is swapped in first. Returns the sentence.
pub(crate) fn reload(state: &mut EngineState, trigger: Trigger) -> String {
    if state.registry_reload.busy() {
        let (outcome, recipes) = state.registry_reload.finish(&mut state.data_store);
        conclude(state, outcome, recipes);
    }
    let (outcome, recipes) = state.registry_reload.reload_into(&mut state.data_store, trigger);
    conclude(state, outcome, recipes)
}

/// Apply an outcome and tell the person: on a swap the Workshop page's list and the GUI's copies,
/// then the log always, a toast when something was read or refused, and Settings > Data's line.
/// Returns the sentence.
fn conclude(state: &mut EngineState, outcome: Outcome, recipes: Option<Vec<crate::gui::GuiRecipe>>) -> String {
    if let Some(recipes) = recipes {
        state.gui_state.acting.craft_recipes = recipes;
        mirror(&state.data_store, &mut state.gui_state);
    }
    if outcome.trigger == Trigger::Language {
        garden_words(&mut state.data_store);
    }
    let mut others = if outcome.trigger == Trigger::ByHand { std::mem::take(&mut state.registry_reload.found) } else { Vec::new() };
    others.retain(|f| !outcome.changed.contains(f));
    others.dedup();
    let sentence = said(&outcome, &others);
    match &outcome.result {
        Did::Unchanged if outcome.trigger != Trigger::ByHand => {}
        Did::Refused(_) => log::warn!("Data reload: {sentence}"),
        _ => log::info!("Data reload: {sentence}"),
    }
    tell(&mut state.gui_state, &outcome, &others, state.registry_reload.watched());
    if outcome.result != Did::Unchanged || outcome.trigger == Trigger::ByHand {
        state.registry_reload.last = Some(outcome);
    }
    sentence
}

/// The frame's step, from `hot_reload_gates::poll_and_apply`: note the saves that belong to the
/// set, swap in a load that has arrived, and start one off the frame for the Reload button or a
/// settled save. A press or a save while a load runs waits for it, then gets its own.
pub(crate) fn poll(state: &mut EngineState, changes: &[String]) {
    let now = Instant::now();
    state.gui_state.world_dev.data_reload.saves_noticed = state.hot_reload.watching();
    state.registry_reload.note(changes, now);
    if state.registry_reload.arrived() {
        let (outcome, recipes) = state.registry_reload.finish(&mut state.data_store);
        conclude(state, outcome, recipes);
    }
    if state.registry_reload.busy() {
        return;
    }
    let trigger = if std::mem::take(&mut state.gui_state.world_dev.data_reload.requested) {
        look(state);
        Trigger::ByHand
    } else if state.registry_reload.due(now) {
        Trigger::Saved
    } else if state.registry_reload.language != humanity_core::i18n::language() {
        Trigger::Language
    } else {
        return;
    };
    if let Some(outcome) = state.registry_reload.begin(trigger) {
        conclude(state, outcome, None);
    }
}

/// The outcome in one sentence, with the `others` that were saved and are not the registries'.
fn said(outcome: &Outcome, others: &[String]) -> String {
    if others.is_empty() {
        return outcome.sentence();
    }
    let lists = if outcome.result == Did::Unchanged { "the lists are as the game read them".to_string() } else { outcome.sentence() };
    format!("{lists}; also changed: {} (what the game reads while it runs shows from the next frame, the rest after a restart)", others.join(", "))
}

/// Put the outcome in front of the person: Settings > Data's line, and a toast for anything read
/// or refused (and for a press that found nothing to read, so the press is answered). A refusal goes
/// through gui/unread_files.rs, which says each save of a file once however many readers refuse it.
fn tell(gui: &mut crate::gui::GuiState, outcome: &Outcome, others: &[String], watched: usize) {
    use humanity_core::i18n::{t, tf};
    gui.world_dev.data_reload.watched = watched;
    if matches!(outcome.trigger, Trigger::ByHand | Trigger::Language) {
        gui.world_dev.data_reload.unread.say_again();
    }
    let toast = match &outcome.result {
        Did::Unchanged if outcome.trigger != Trigger::ByHand => return,
        // Only the language changed: the person sees it on the page, and no file was read anew.
        Did::Swapped { .. } if outcome.changed.is_empty() => return,
        Did::Unchanged if !others.is_empty() => None,
        Did::Unchanged => Some((t("data_reload.unchanged_toast").to_string(), crate::gui::ToastKind::Info)),
        Did::Swapped { .. } => Some((tf("data_reload.swapped_toast", &[("files", &outcome.changed.join(", "))]), crate::gui::ToastKind::Success)),
        Did::Refused(problems) => {
            gui.world_dev.data_reload.unread.kept(problems);
            None
        }
    };
    gui.shell.pending_toasts.extend(toast);
    if !others.is_empty() {
        gui.shell.pending_toasts.push((tf("data_reload.others_toast", &[("files", &others.join(", "))]), crate::gui::ToastKind::Success));
    }
    gui.world_dev.data_reload.last = Some(crate::gui::pages::settings::data_reload::LastDataReload {
        at: SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0),
        changed: outcome.changed.clone(),
        others: others.to_vec(),
        problems: match &outcome.result {
            Did::Refused(p) => p.clone(),
            _ => Vec::new(),
        },
        swapped: matches!(outcome.result, Did::Swapped { .. }),
    });
}

#[cfg(test)]
#[path = "registry_reload_tests.rs"]
mod tests;
