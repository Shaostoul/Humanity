//! The home live (hot reload rung 3, 2026-12-12): save the home's design, the ship file or the
//! household's machines, and the home is rebuilt around you, where you stand, without a restart.
//!
//! WHY. The operator, 2026-12-12: "Can we make it so I can hang out in offline singleplayer and
//! watch you build the homestead around me by editing the game files." Until now these files were
//! read once, at world entry (docs/design/hot-reload.md, section 6): an edit in Notepad, or one an
//! AI wrote, needed a restart to be seen. The build editor already rebuilt the home live from its
//! own edits (`home_meshes::rebuild_homestead`: the meshes, the walls you walk into, the lights,
//! the rooms, the machines and their live entities, the doors, the hull); this module feeds that
//! same rebuild from the files.
//!
//! HOW, in order (docs/design/hot-reload.md, section 7, rung 3):
//! - WHICH FILES: the ones this home was built from. `homes/<design>.ron` (the design in effect),
//!   `ship/shared_places.ron` (the shared places of the generated ship the home stands on),
//!   `ship/homes.ron` (which of its homes are open, and how many stand whole), the
//!   household's machine file (`machines/<file>.ron`, the start's household) and the ship machine
//!   file that one names.
//! - SETTLE: a save is read once the files have gone unreported for `registry_reload::SETTLE`
//!   (300 ms), so an editor that writes in pieces is read once, whole.
//! - READ WITHOUT HARM: each changed file is read through `HomeDesign::parse`, the generated ship
//!   made again (`ShipStructure::load_ship_file`), or a plain parse of the machine file, which never
//!   move a file aside. (The start-up loaders quarantine a file that does not parse; a file caught half-saved
//!   must never be renamed away mid-edit.)
//! - DECIDE: a changed file that does not read, or a design that no longer goes on its plot,
//!   refuses the whole rebuild with its words; nothing changes and the home stays as it was. A file
//!   whose content is what the game already holds (the build editor's own save) rebuilds nothing.
//! - REBUILD: the new ship and machines go into the GUI's live copies, the ones the build editor
//!   edits, and `rebuild_homestead` runs (the pipes too, through `rebuild_machine_objects`).
//! - ONLY WHERE THE FILES ARE THE HOME: offline, and when the home was built from the data files
//!   (the Dev play mode, or a character with no home of their own in its save; the same rule
//!   `save_slot::assemble_start` and `own_home::machines_for_world` follow). Elsewhere the saves
//!   wait and the game says why once. While the build editor is open they wait for it to close,
//!   so a file never changes the home under an edit in progress.

use crate::engine::state::EngineState;
use humanity_ship::home_cells::HOMES_FILE;
use humanity_ship::machines::catalog::CATALOG_FILE;
use humanity_ship::machines::{MachineCatalog, MachineHome};
use humanity_ship::ring_plots::SHARED_PLACES_FILE;
use humanity_ship::ship_structure::{HomeDesign, ShipStructure, HOME_DESIGNS_DIR};
use humanity_ship::tram::TRAM_STOP_FILE;
use std::collections::BTreeSet;
use std::path::Path;
use std::time::Instant;

/// The files a live home was built from, as paths under data/ (the watcher's own form).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct HomeFiles {
    pub design: String,
    pub ship: String,
    pub machines: Option<String>,
    pub ship_machines: Option<String>,
    /// The machine catalog beside the household's file (`machines/catalog.ron`, minimum-home rung 1):
    /// every machine and furniture type the household places is defined there, so a save to it
    /// changes the home's machines as surely as a save to the household's own file.
    pub catalog: Option<String>,
}

impl HomeFiles {
    /// The files of `ship` (assembled with a home) and its household's machine file `machines`
    /// (under data/), whose `ship_machines` names one more. None for a ship with no home.
    pub(crate) fn of(ship: &ShipStructure, machines: Option<String>, home: Option<&MachineHome>) -> Option<Self> {
        let design = ship.home_design()?;
        // A file beside the household's (the ship machines it names, the catalog), in its folder.
        let beside = |file: &str| {
            machines.as_ref().map(|m| match m.rsplit_once('/') {
                Some((folder, _)) => format!("{folder}/{file}"),
                None => file.to_string(),
            })
        };
        let ship_machines = home.and_then(|h| h.ship_machines.as_deref()).and_then(beside);
        let catalog = beside(CATALOG_FILE);
        Some(HomeFiles { design: format!("{HOME_DESIGNS_DIR}/{}.ron", design.kind), ship: SHARED_PLACES_FILE.to_string(), machines, ship_machines, catalog })
    }

    /// The machine files among them (the household's, its ship machines, the catalog), in that order.
    fn machine_files(&self) -> impl Iterator<Item = &String> {
        [&self.machines, &self.ship_machines, &self.catalog].into_iter().flatten()
    }

    /// Is `rel` one of them?
    pub(crate) fn covers(&self, rel: &str) -> bool {
        let rel = rel.replace('\\', "/");
        rel == self.design || self.ship_files().contains(&rel.as_str()) || self.machine_files().any(|m| *m == rel)
    }

    /// The files the ship round the home is made from that a save to may change: its shared places, the
    /// stop every tram calls at, and which homes are open and stand whole.
    fn ship_files(&self) -> [&str; 3] {
        [&self.ship, TRAM_STOP_FILE, HOMES_FILE]
    }
}

/// What the saved files make of the live home: the ship to put in its place (when the design or
/// the ship file changed what it holds) and the machines (when theirs did). None for a part the
/// saves did not change.
#[derive(Debug)]
pub(crate) struct Saved {
    pub ship: Option<ShipStructure>,
    pub machines: Option<MachineHome>,
}

/// Read the `changed` files of `files` from `data_dir` against the live home (`live`, and its
/// machines `live_machines`). Err lists each changed file that cannot be used and why, and then
/// nothing is used: the home stays as it was. Pure but for reading the files.
pub(crate) fn read_saved(
    data_dir: &Path,
    files: &HomeFiles,
    changed: &BTreeSet<String>,
    live: &ShipStructure,
    live_machines: Option<&MachineHome>,
) -> Result<Saved, Vec<(String, String)>> {
    let mut problems: Vec<(String, String)> = Vec::new();
    let read = |rel: &str, problems: &mut Vec<(String, String)>| match std::fs::read_to_string(data_dir.join(rel)) {
        Ok(text) => Some(text),
        Err(e) => {
            problems.push((rel.to_string(), format!("could not be read ({e})")));
            None
        }
    };
    // The structure: the design and the ship file, put together again on the plot the home stands on.
    let live_design = live.home_design();
    let design = match (changed.contains(&files.design), &live_design) {
        (true, Some(now)) => read(&files.design, &mut problems).and_then(|text| match HomeDesign::parse(&text, &now.kind) {
            Ok(d) => Some(d),
            Err(why) => {
                problems.push((files.design.clone(), why));
                None
            }
        }),
        _ => None,
    };
    // The ship: made again from the generator's files and the shared places (the saved file among
    // them), as a world load makes it.
    let ship_saved = files.ship_files().into_iter().find(|f| changed.contains(*f));
    let ship_file = if let Some(saved) = ship_saved {
        match ShipStructure::load_ship_file(data_dir) {
            Ok(file) => Some(file),
            Err(why) => {
                problems.push((saved.to_string(), why));
                None
            }
        }
    } else {
        None
    };
    let mut ship = None;
    if (design.is_some() || ship_file.is_some()) && problems.is_empty() {
        let plot = live.home_plot().map(|p| p.id.clone());
        match (live_design, plot) {
            (Some(now), Some(plot)) => {
                let blamed = ship_saved.filter(|_| design.is_none()).map_or_else(|| files.design.clone(), str::to_string);
                let file = ship_file.unwrap_or_else(|| live.ship_file());
                match file.assemble(design.unwrap_or(now), &plot) {
                    Ok(new) if same(&new, live) && new.stand == live.stand => {}
                    Ok(new) => ship = Some(new),
                    Err(why) => problems.push((blamed, format!("does not go on plot {plot}: {why}"))),
                }
            }
            _ => problems.push((files.design.clone(), "the home in the world was not built on a plot, so it cannot be built again".to_string())),
        }
    }
    // The machines: each changed machine file parsed for its words, then the household loaded as
    // every world load loads it (the catalog resolved, its ship machines merged, the grow
    // machines' food computed). Each is parsed strictly here because its own loader answers a file that
    // does not parse with the copy built into the exe, and a file someone is halfway through saving
    // must leave the home as it stands, never turn it into the shipped one.
    let mut machines = None;
    let machine_files: Vec<&String> = files.machine_files().filter(|m| changed.contains(*m)).collect();
    if !machine_files.is_empty() {
        let before = problems.len();
        for rel in &machine_files {
            if let Some(text) = read(rel, &mut problems) {
                let parsed = if files.catalog.as_ref() == Some(*rel) {
                    MachineCatalog::parse(&text).map(|_| ())
                } else {
                    ron::from_str::<MachineHome>(&text).map(|_| ()).map_err(|e| e.to_string())
                };
                if let Err(e) = parsed {
                    problems.push(((*rel).clone(), format!("failed to parse: {e}")));
                }
            }
        }
        if problems.len() == before {
            if let Some(household) = &files.machines {
                match humanity_systems::grow_machines::load_home(&data_dir.join(household)) {
                    // The resolved catalog is never written into the household's file (it is
                    // `serde(skip)`), so it is compared on its own: a catalog edit is a change.
                    Some(home) if live_machines.is_some_and(|now| same(&home, now) && same(&home.catalog, &now.catalog)) => {}
                    Some(home) => machines = Some(home),
                    None => problems.push((household.clone(), "did not load (see game.log)".to_string())),
                }
            }
        }
    }
    if problems.is_empty() {
        Ok(Saved { ship, machines })
    } else {
        Err(problems)
    }
}

/// The same content, as the files would hold it (both written as RON). A save of what the game
/// already holds (the build editor's own Save) rebuilds nothing.
fn same<T: serde::Serialize>(a: &T, b: &T) -> bool {
    match (ron::to_string(a), ron::to_string(b)) {
        (Ok(x), Ok(y)) => x == y,
        _ => false,
    }
}

/// What one look at the saves did.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Did {
    /// The saved files hold what the home already is.
    Unchanged,
    /// Rebuilt: whether the structure and the machines changed.
    Rebuilt { structure: bool, machines: bool },
    /// Not rebuilt: each changed file that could not be used, and why. The home stays as it was.
    Refused(Vec<(String, String)>),
    /// Not now: why the saves wait (the build editor is open, a shared world, a home of your own).
    Waiting(&'static str),
}

/// One look at the saves: which files had changed, what it did and how long it took.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Outcome {
    pub changed: Vec<String>,
    pub result: Did,
    pub took_ms: f64,
}

impl Outcome {
    /// One sentence for the log, the dev verb and the MCP tool (English; the screen's words are
    /// i18n keys, `tell`).
    pub(crate) fn sentence(&self) -> String {
        let files = if self.changed.is_empty() { "no file".to_string() } else { self.changed.join(", ") };
        match &self.result {
            Did::Unchanged => format!("home files saved ({files}) hold what the home already is; nothing rebuilt"),
            Did::Rebuilt { structure, machines } => {
                let what = match (structure, machines) {
                    (true, true) => "the structure and the machines",
                    (true, false) => "the structure",
                    _ => "the machines",
                };
                format!("home rebuilt from {files}: {what} ({:.1} ms)", self.took_ms)
            }
            Did::Refused(problems) => format!(
                "home not rebuilt, it stays as it was: {}",
                problems.iter().map(|(f, why)| format!("{f}: {why}")).collect::<Vec<_>>().join(" | ")
            ),
            Did::Waiting(key) => format!("home files saved ({files}) wait: {}", humanity_core::i18n::t(key)),
        }
    }
}

/// What the live home keeps between frames (`EngineState::home_reload`).
#[derive(Default)]
pub(crate) struct HomeReload {
    /// Saved files of the home not read yet.
    pending: BTreeSet<String>,
    /// When the last of them was reported (the settle runs from here).
    last_reported: Option<Instant>,
    /// The reason the saves last waited, so the toast is said once, not every frame.
    said_waiting: Option<&'static str>,
    /// The last look that did something (or was asked for), for the dev verb and the MCP tool.
    pub last: Option<Outcome>,
}

impl HomeReload {
    /// Note the frame's reported changes that are files of the home.
    pub(crate) fn note(&mut self, files: &HomeFiles, changes: &[String], now: Instant) {
        for c in changes {
            if files.covers(c) {
                self.pending.insert(c.replace('\\', "/"));
                self.last_reported = Some(now);
            }
        }
    }

    /// Has a save settled, ready to read?
    pub(crate) fn due(&self, now: Instant) -> bool {
        !self.pending.is_empty()
            && self.last_reported.is_some_and(|t| now.saturating_duration_since(t) >= crate::engine::registry_reload::SETTLE)
    }
}

/// Why the saves cannot change the home now, as an i18n key; None when they can. `joined` (a shared
/// world), `editing` (the build editor is open), `files_are_home` (the home was built from the
/// data files: the Dev play mode, or no home of your own in the save, and not a server's save).
pub(crate) fn waits(joined: bool, editing: bool, files_are_home: bool) -> Option<&'static str> {
    if joined {
        Some("home_reload.wait_shared")
    } else if !files_are_home {
        Some("home_reload.wait_own_home")
    } else if editing {
        Some("home_reload.wait_editor")
    } else {
        None
    }
}

/// Were the home and its machines built from the data files? The rule a world load follows
/// (`save_slot::assemble_start`, `own_home::machines_for_world`): the Dev play mode builds from
/// them; outside it, a character's own home in its save wins, and a server's save builds the
/// shipped design.
fn files_are_home(state: &EngineState) -> bool {
    let dev = crate::engine::own_home::authors_data_files(&state.gui_state);
    let server = matches!(humanity_systems::persistence::live_save::active_home().slot, humanity_systems::persistence::SaveSlot::Server { .. });
    dev || (!server && crate::engine::own_home::in_effect(&state.gui_state).is_none())
}

/// The files of the home in the world now (None before a world with a home is loaded).
fn files_now(state: &EngineState) -> Option<HomeFiles> {
    let ship = state.gui_state.build.ship_structure.as_ref()?;
    let machines = humanity_systems::persistence::live_save::active_home_machines_path(&state.data_dir);
    let rel = machines.strip_prefix(&state.data_dir).ok().map(|p| p.to_string_lossy().replace('\\', "/"));
    HomeFiles::of(ship, rel, state.gui_state.homes.home_machines.as_ref())
}

/// One frame: note the home's saved files, and once they settle, rebuild the home from them (or
/// say why not). Called from the hot-reload gates every frame.
pub(crate) fn poll(state: &mut EngineState, changes: &[String]) {
    if !state.world_loaded {
        // The next world load reads the files itself.
        state.home_reload.pending.clear();
        return;
    }
    // What the neighbours' homes are finished in (data/homes/finishes.ron, the recipes, looks.ron):
    // drawn again at once, whoever's home the files are.
    if changes.iter().any(|c| humanity_ship::home_variety::note_edit(c)) && state.gpu.is_some() {
        crate::engine::home_meshes::rebuild_homestead(state);
    }
    // Which files they are is read from the disk: only when something was saved.
    if changes.is_empty() && state.home_reload.pending.is_empty() {
        return;
    }
    let Some(files) = files_now(state) else { return };
    let now = Instant::now();
    state.home_reload.note(&files, changes, now);
    if !state.home_reload.due(now) {
        return;
    }
    let changed: Vec<String> = state.home_reload.pending.iter().cloned().collect();
    if let Some(key) = waits(state.game_joined, state.gui_state.build.construction_active, files_are_home(state)) {
        if state.home_reload.said_waiting != Some(key) {
            state.home_reload.said_waiting = Some(key);
            conclude(state, Outcome { changed, result: Did::Waiting(key), took_ms: 0.0 });
        }
        return;
    }
    state.home_reload.said_waiting = None;
    let pending = std::mem::take(&mut state.home_reload.pending);
    let outcome = rebuild_from(state, &files, &pending);
    conclude(state, outcome);
}

/// Read the saved `changed` files and rebuild the home from them, now.
fn rebuild_from(state: &mut EngineState, files: &HomeFiles, changed: &BTreeSet<String>) -> Outcome {
    let started = Instant::now();
    let changed_list: Vec<String> = changed.iter().cloned().collect();
    let Some(live) = state.gui_state.build.ship_structure.as_ref() else {
        return Outcome { changed: changed_list, result: Did::Unchanged, took_ms: 0.0 };
    };
    let result = match read_saved(&state.data_dir, files, changed, live, state.gui_state.homes.home_machines.as_ref()) {
        Err(problems) => Did::Refused(problems),
        Ok(Saved { ship: None, machines: None }) => Did::Unchanged,
        Ok(Saved { ship, machines }) => {
            let (structure, machines_changed) = (ship.is_some(), machines.is_some());
            if let Some(ship) = ship {
                state.gui_state.build.ship_structure = Some(ship);
            }
            if let Some(home) = machines {
                state.gui_state.homes.home_machines = Some(home);
            }
            if state.gpu.is_some() {
                // The whole rebuild a build editor change runs, the pipes included
                // (`rebuild_machine_objects` rebuilds them).
                crate::engine::home_meshes::rebuild_homestead(state);
            }
            Did::Rebuilt { structure, machines: machines_changed }
        }
    };
    Outcome { changed: changed_list, result, took_ms: started.elapsed().as_secs_f64() * 1000.0 }
}

/// Log the outcome, tell the player, and keep it for the verb and the tool.
fn conclude(state: &mut EngineState, outcome: Outcome) {
    let sentence = outcome.sentence();
    match &outcome.result {
        Did::Refused(_) => log::warn!("Home files: {sentence}"),
        _ => log::info!("Home files: {sentence}"),
    }
    tell(&mut state.gui_state, &outcome);
    state.home_reload.last = Some(outcome);
}

/// Tell the player in a toast. A refusal goes through gui/unread_files.rs, which says each save of a
/// file once: the loader under this reload notes the same file.
pub(crate) fn tell(gui: &mut crate::gui::GuiState, outcome: &Outcome) {
    use humanity_core::i18n::{t, tf};
    let toast = match &outcome.result {
        Did::Unchanged => return,
        Did::Rebuilt { .. } => (tf("home_reload.rebuilt_toast", &[("files", &outcome.changed.join(", "))]), crate::gui::ToastKind::Success),
        Did::Refused(problems) => return gui.world_dev.data_reload.unread.kept(problems),
        Did::Waiting(key) => (t(key).to_string(), crate::gui::ToastKind::Info),
    };
    gui.shell.pending_toasts.push(toast);
}

/// The dev verb `reload_home` and the MCP tool: read every file of the home now, changed or not
/// (no settle), and rebuild from what differs. Returns the sentence.
pub(crate) fn reload_now(state: &mut EngineState) -> String {
    let Some(files) = files_now(state) else {
        return "no home in the world: enter the world first".to_string();
    };
    if let Some(key) = waits(state.game_joined, state.gui_state.build.construction_active, files_are_home(state)) {
        return format!("home files wait: {}", humanity_core::i18n::t(key));
    }
    // Every file of the home that is on disk (one the game reads from its built-in copy is not
    // anyone's edit).
    let all: BTreeSet<String> = std::iter::once(files.design.as_str())
        .chain(files.ship_files())
        .chain(files.machine_files().map(String::as_str))
        .filter(|rel| state.data_dir.join(rel).is_file())
        .map(str::to_string)
        .collect();
    state.home_reload.pending.clear();
    state.home_reload.said_waiting = None;
    let outcome = rebuild_from(state, &files, &all);
    let sentence = outcome.sentence();
    conclude(state, outcome);
    sentence
}

/// THE SHIP DID NOT ASSEMBLE, SAID WHERE THE PLAYER LOOKS (2026-12-19). A world entry whose ship
/// does not assemble shows the legacy default home instead (engine/world_sim.rs `build`). Until
/// then that was said in game.log and on the build editor's page only, so on 2026-12-18 the
/// operator met the old home with no word of why: his exe read a data folder one landing newer,
/// whose ship/drums.ron had a field (`skin`) that exe did not know. It is said the way a refused
/// home file is (`conclude` above): the file, its line and the parser's own words in an error
/// toast, one that stays up to be read (gui/mod.rs `toast`), and the same words kept on the build
/// editor's page; and for a field or a variant this version does not know, a line saying an update
/// will fix it.
pub(crate) fn tell_ship_not_assembled(gui: &mut crate::gui::GuiState, why: &str) {
    let line = ship_not_assembled_line(why);
    gui.build.construction_save_note = line.clone();
    gui.shell.pending_toasts.push((line, crate::gui::ToastKind::Error));
}

/// The words `tell_ship_not_assembled` says. `why` is as the ship's loaders write it, `<file>: <the
/// parser's words>` (humanity-ship's drums.rs and ship_gen), and RON starts its words with the
/// place it stopped, `line:column` or `line:column-line:column`, read here as the line.
pub(crate) fn ship_not_assembled_line(why: &str) -> String {
    use crate::gui::unread_files::{is_ron_position, names_something_unknown};
    use humanity_core::i18n::{t, tf};
    let (file, words) = match why.split_once(": ") {
        Some((file, rest)) if is_data_file(file) => (Some(file), rest),
        _ => (None, why),
    };
    let (line, words) = match words.split_once(": ") {
        Some((at, rest)) if is_ron_position(at) => (at.split(':').next(), rest),
        _ => (None, words),
    };
    let words = words.trim_end().trim_end_matches('.');
    let said = match (file, line) {
        (Some(file), Some(line)) => tf("common.label_value", &[("label", &tf("home_reload.file_line", &[("file", &file), ("line", &line)])), ("value", &words)]),
        (Some(file), None) => tf("common.label_value", &[("label", &file), ("value", &words)]),
        (None, _) => words.to_string(),
    };
    let mut out = tf("home_reload.ship_not_assembled", &[("why", &said)]);
    if names_something_unknown(words) {
        humanity_core::i18n::add_sentence(&mut out, t("home_reload.newer_data"));
    }
    out
}

/// A path under data/ the ship's loaders name (`ship/drums.ron`): no spaces, a data file's ending.
fn is_data_file(s: &str) -> bool {
    !s.contains(' ') && [".ron", ".json", ".csv", ".toml"].iter().any(|ext| s.ends_with(ext))
}

#[cfg(test)]
#[path = "home_reload_tests.rs"]
mod tests;
