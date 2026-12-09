//! THE KEY FILES (2026-12-08): the game's default keys and the person's own, both plain text that
//! Notepad edits and the running game reads again when saved.
//!
//! Operator, 2026-12-08: "Can we not make all bindings rebindable in a human readable format
//! editable with a text editor like notepad++? The notepad fallback always ensure people can edit
//! variables we want editable without requiring rebuilding the exe." (CLAUDE.md, "Moddable with a
//! text editor".)
//!
//! - **The defaults**: data/keybinds.toml, read from the data folder (a mod is an edit there) and
//!   built into the exe for a copy shipped without one (`embedded_data::KEYBINDS_TOML`). It names
//!   every action the code has and explains the key names.
//! - **The person's own file**: keybinds.toml beside config.json (`person_path`), holding only the
//!   keys they changed. Settings > Controls writes it (`save_if_changed`, from the frame's tail);
//!   config.json holds no key at all.
//!
//! Both are watched by the one data watcher (`HotReloadCoordinator::watch_file` for the person's,
//! whose folder is outside data/); a change to either reads both again (`reload`). A file that does
//! not read is refused, the keys stay as they were, and Settings > Controls and a toast say which
//! line is wrong and why (`humanity_core::input::keymap_file`). The rules of the format live there;
//! this file is only where the files are and when they are read and written.
//!
//! Here, under config (the gui's layer), and not in the engine, because Settings > Controls opens
//! and writes the person's file and must not reach up into the engine (scripts/crate-layers.json).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use humanity_core::i18n::{t, tf};
use humanity_core::input::bindings::{Keybinds, Keymap};
use humanity_core::input::keymap_file::{self, Problem};

/// The file's name, the same for both: data/keybinds.toml and the person's beside config.json.
pub const FILE: &str = "keybinds.toml";

/// How the watcher reports a change to the person's own file (`HotReloadCoordinator::watch_file`):
/// a name no file in data/ can have, so the two never mix.
pub const PERSON_TAG: &str = "<settings folder>/keybinds.toml";

/// The person's own key file: beside config.json, wherever that is (the stand-in folder in a test
/// build, BUG-443/445, so a test never reaches the real one).
pub fn person_path() -> PathBuf {
    super::AppConfig::config_path().with_file_name(FILE)
}

/// The defaults in the data folder.
pub fn defaults_path(data_dir: &Path) -> PathBuf {
    data_dir.join(FILE)
}

/// Is this change (as the watcher reports it) one of the key files?
pub fn is_key_file_change(changed: &str) -> bool {
    changed == PERSON_TAG || changed.replace('\\', "/") == FILE
}

/// What reading the two files gave: the keymap to use, and for each file that was refused its
/// name (as a person reads it) and the words of every problem in it.
pub struct Read {
    pub keybinds: Result<Keybinds, ()>,
    pub problems: Vec<(String, Vec<String>)>,
}

/// The words of a file's problems.
fn words(problems: &[Problem]) -> Vec<String> {
    problems.iter().map(|p| p.to_string()).collect()
}

/// The defaults as the data folder has them: Ok(None) when the folder has no copy (the built-in
/// one is used), Err with the problems when it does not read.
fn read_defaults(data_dir: &Path) -> Result<Option<Arc<Keymap>>, Vec<Problem>> {
    match std::fs::read_to_string(defaults_path(data_dir)) {
        Ok(text) => keymap_file::parse_defaults(&text).map(|m| Some(Arc::new(m))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(vec![Problem { line: 0, words: e.to_string() }]),
    }
}

/// The person's changes: none when they have no file yet.
fn read_person(person: &Path) -> Result<Vec<(humanity_core::input::bindings::GameAction, Vec<String>)>, Vec<Problem>> {
    match std::fs::read_to_string(person) {
        Ok(text) => keymap_file::parse_person(&text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(vec![Problem { line: 0, words: e.to_string() }]),
    }
}

/// Read both files. `keybinds` is Err when either was refused (the caller keeps what it has);
/// `problems` lists each refused file's words.
pub fn read(data_dir: &Path, person: &Path) -> Read {
    let mut problems = Vec::new();
    let defaults = match read_defaults(data_dir) {
        Ok(Some(map)) => Some(map),
        Ok(None) => {
            humanity_core::embedded_data::note_builtin_copy(FILE, "data/keybinds.toml is not in the data folder");
            Some(Keymap::shipped())
        }
        Err(p) => {
            problems.push((t("controls.defaults_file").to_string(), words(&p)));
            None
        }
    };
    let changes = match read_person(person) {
        Ok(c) => Some(c),
        Err(p) => {
            problems.push((t("controls.person_file").to_string(), words(&p)));
            None
        }
    };
    let keybinds = match (defaults, changes) {
        (Some(d), Some(c)) => Ok(Keybinds::with_changes(d, &c)),
        _ => Err(()),
    };
    Read { keybinds, problems }
}

/// The keys at boot. A file refused at boot has no last good map to keep, so the closest one that
/// reads is used: the built-in defaults for broken data/keybinds.toml (`note_builtin_copy` says so
/// in the log, as for every data file), the defaults alone for a broken person's file. Either way
/// the problems are shown on Settings > Controls until the file is fixed.
pub fn load_at_boot(gui: &mut crate::gui::GuiState, data_dir: &Path, person: &Path) {
    let got = read(data_dir, person);
    gui.keybind_file_problems = got.problems;
    gui.keybinds = match got.keybinds {
        Ok(kb) => kb,
        Err(()) => {
            let defaults = match read_defaults(data_dir) {
                Ok(Some(map)) => map,
                _ => {
                    humanity_core::embedded_data::note_builtin_copy(FILE, "data/keybinds.toml does not read");
                    Keymap::shipped()
                }
            };
            let changes = read_person(person).unwrap_or_default();
            Keybinds::with_changes(defaults, &changes)
        }
    };
    for (file, lines) in &gui.keybind_file_problems {
        log::warn!("{file}: {}", lines.join(" | "));
    }
}

/// Read both files again (one of them changed on disk). A file that does not read keeps the keys
/// as they were and says why, on Settings > Controls and in a toast; when both read, the new keys
/// work from the next key press. A read that changes nothing (the game's own save coming back
/// through the watcher) is quiet.
pub fn reload(gui: &mut crate::gui::GuiState, data_dir: &Path, person: &Path) {
    let got = read(data_dir, person);
    let was_refused = !gui.keybind_file_problems.is_empty();
    gui.keybind_file_problems = got.problems;
    match got.keybinds {
        Ok(kb) => {
            let changed = kb != gui.keybinds;
            if changed {
                gui.keybinds = kb;
                // Keep a capture or a pending move from pointing at keys that are gone.
                gui.keybind_conflict = None;
            }
            if changed || was_refused {
                log::info!("{FILE}: read again, the new keys work now");
                gui.pending_toasts.push((tf("controls.reloaded_toast", &[("file", &FILE)]), crate::gui::ToastKind::Success));
            }
        }
        Err(()) => {
            for (file, lines) in &gui.keybind_file_problems {
                log::warn!("{file} was refused, the keys stay as they were: {}", lines.join(" | "));
                let first = lines.first().cloned().unwrap_or_default();
                gui.pending_toasts.push((
                    tf("controls.problem_toast", &[("file", file), ("what", &first)]),
                    crate::gui::ToastKind::Error,
                ));
            }
        }
    }
}

/// The data watcher's changes this frame (engine/hot_reload_gates.rs): when one is a key file,
/// both are read again ([`reload`]). True when it did.
pub fn apply_changes(gui: &mut crate::gui::GuiState, changes: &[String], data_dir: &Path) -> bool {
    changes.iter().any(|c| is_key_file_change(c)) && apply_changes_at(gui, changes, data_dir, &person_path())
}

/// [`apply_changes`] with the person's file named (a test's scratch folder).
pub fn apply_changes_at(gui: &mut crate::gui::GuiState, changes: &[String], data_dir: &Path, person: &Path) -> bool {
    if !changes.iter().any(|c| is_key_file_change(c)) {
        return false;
    }
    reload(gui, data_dir, person);
    true
}

/// Write the person's file from `kb`, whole (a temp file, then a rename), holding only what
/// differs from the defaults.
pub fn save_to(kb: &Keybinds, person: &Path) -> Result<(), String> {
    if let Some(dir) = person.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    humanity_core::atomic_write::write_atomic(person, keymap_file::person_file_text(kb).as_bytes())
}

/// The frame's tail: when the Controls page changed a key, write the person's file (never
/// config.json). A test that asked `keep_saves_off_disk` writes nothing.
pub fn save_if_changed(gui: &mut crate::gui::GuiState) {
    #[cfg(test)]
    if super::saves_kept_off_disk() {
        gui.keybinds_dirty = false;
        return;
    }
    save_if_changed_at(gui, &person_path());
}

/// [`save_if_changed`] with the person's file named (a test's scratch folder).
pub fn save_if_changed_at(gui: &mut crate::gui::GuiState, person: &Path) {
    if !gui.keybinds_dirty {
        return;
    }
    gui.keybinds_dirty = false;
    if let Err(e) = save_to(&gui.keybinds, person) {
        log::warn!("{FILE}: could not be written: {e}");
        gui.pending_toasts.push((e, crate::gui::ToastKind::Error));
    }
}

/// Open `file` in the system's text editor: Notepad on Windows, the default text editor on a Mac,
/// whatever opens text on Linux. A phone has none to open (Android rung A1).
pub fn open_in_text_editor(file: &Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    let spawned = std::process::Command::new("notepad.exe").arg(file).spawn();
    #[cfg(target_os = "macos")]
    let spawned = std::process::Command::new("open").arg("-t").arg(file).spawn();
    #[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))]
    let spawned = std::process::Command::new("xdg-open").arg(file).spawn();
    #[cfg(target_os = "android")]
    let spawned: std::io::Result<std::process::Child> =
        Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "no text editor on a phone yet"));
    spawned.map(|_| ()).map_err(|e| format!("{}: {e}", file.display()))
}

/// "Open my key file": write it first when there is none yet (every default listed as a note, so
/// there is something to change), then open it.
pub fn open_person_file(kb: &Keybinds) -> Result<(), String> {
    let path = person_path();
    if !path.exists() {
        save_to(kb, &path)?;
    }
    open_in_text_editor(&path)
}

/// "Open the defaults": the data folder's copy, written out from the exe's own when the folder has
/// none, then opened.
pub fn open_defaults_file(data_dir: &Path) -> Result<(), String> {
    let path = defaults_path(data_dir);
    if !path.exists() {
        std::fs::create_dir_all(data_dir).map_err(|e| format!("{}: {e}", data_dir.display()))?;
        humanity_core::atomic_write::write_atomic(&path, humanity_core::embedded_data::KEYBINDS_TOML.as_bytes())?;
    }
    open_in_text_editor(&path)
}

#[cfg(test)]
#[path = "keybinds_file_tests.rs"]
mod tests;
