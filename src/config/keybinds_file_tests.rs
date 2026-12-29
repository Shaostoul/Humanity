// Child of config/keybinds_file.rs (#[path]): the key files read, watched, refused and written.
// Every file here is in a scratch folder (BUG-445: a test never touches the person's own data).

use super::*;
use humanity_core::input::bindings::{GameAction, Mods};

/// A scratch data folder holding the repo's data/keybinds.toml, and a person's file path beside it.
fn scratch() -> (humanity_core::test_temp::TempPath, PathBuf, PathBuf) {
    let dir = humanity_core::test_temp::dir("keybinds-file");
    let data = dir.join("data");
    std::fs::create_dir_all(&data).unwrap();
    std::fs::write(data.join(FILE), humanity_core::embedded_data::KEYBINDS_TOML).unwrap();
    // The settings folder exists, as the folder holding config.json does on a running game (the
    // watcher watches the person's file through its folder).
    std::fs::create_dir_all(dir.join("settings")).unwrap();
    let person = dir.join("settings").join(FILE);
    (dir, data, person)
}

/// Write a file the way an editor saves it.
fn save(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// What the key does now: the actions a press of `code` alone drives.
fn does(gui: &crate::gui::GuiState, code: &str) -> Vec<GameAction> {
    gui.prefs.keybinds.actions_for(code, Mods::NONE, true)
}

/// Poll the watcher until it reports a change and then nothing more for a moment, or give up after a few seconds. One
/// save is more than one event (on Linux the file made, then written), and the later ones are still that save's: taken
/// for the next one's, they failed `the_watch_follows_the_key_file_...` on GitHub now and then (2026-12-24).
fn wait_for_change(watch: &mut humanity_core::hot_reload::HotReloadCoordinator) -> Vec<String> {
    let start = std::time::Instant::now();
    let (mut seen, mut last) = (Vec::new(), start);
    while start.elapsed() < std::time::Duration::from_secs(5) && (seen.is_empty() || last.elapsed() < std::time::Duration::from_millis(500)) {
        let got = watch.poll();
        if !got.is_empty() {
            last = std::time::Instant::now();
        }
        seen.extend(got);
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    seen
}

/// EDITING THE PERSON'S FILE WHILE THE GAME RUNS CHANGES WHAT A KEY DOES: the one data watcher
/// reports a save to the file beside config.json, and the frame's gate reads it again
/// (`apply_changes`, what engine/hot_reload_gates.rs calls each frame).
///
/// Seen red 2026-12-08 with `watch_file` not watching (its body returning Ok at once): "the
/// watcher reported []: a save to the person's file was not seen".
#[test]
fn editing_the_persons_file_while_running_changes_what_a_key_does() {
    let (_dir, data, person) = scratch();
    let mut gui = crate::gui::GuiState::default();
    load_at_boot(&mut gui, &data, &person);
    assert_eq!(does(&gui, "KeyI"), vec![GameAction::Inventory], "the defaults first");

    let mut watch = humanity_core::hot_reload::HotReloadCoordinator::new(&data);
    watch.watch_file(&person, PERSON_TAG);
    save(&person, "[interaction]\ninventory = [\"T\"]\n");
    let changes = wait_for_change(&mut watch);
    assert!(changes.iter().any(|c| c == PERSON_TAG), "the watcher reported {changes:?}: a save to the person's file was not seen");

    assert!(apply_changes_at(&mut gui, &changes, &data, &person));
    assert_eq!(does(&gui, "KeyT"), vec![GameAction::Inventory], "T opens the inventory now");
    assert!(does(&gui, "KeyI").is_empty(), "and I does nothing");
    assert!(gui.shell.pending_toasts.iter().any(|(_, k)| *k == crate::gui::ToastKind::Success), "the person is told");
}

/// A HAND-EDITED FILE WITH A BAD KEY NAME OR A DOUBLED KEY IS REFUSED WITH WORDS, AND THE LAST GOOD
/// MAP STAYS. Fixing it brings the new keys in and clears the words.
///
/// Seen red 2026-12-08 with `reload` taking whatever read (the defaults alone) when a file was
/// refused: "assertion `left == right` failed: a bad key name: T stopped opening the inventory /
/// left: [] / right: [Inventory]".
#[test]
fn a_broken_edit_is_refused_with_words_and_the_last_good_map_stays() {
    let (_dir, data, person) = scratch();
    let mut gui = crate::gui::GuiState::default();
    save(&person, "[interaction]\ninventory = [\"T\"]\n");
    load_at_boot(&mut gui, &data, &person);
    assert_eq!(does(&gui, "KeyT"), vec![GameAction::Inventory]);

    for (what, text, line) in [
        ("a bad key name", "[interaction]\ninventory = [\"T\"]\njump = [\"Spce\"]\n", 3),
        ("a doubled key", "[interaction]\ninventory = [\"T\"]\njump = [\"T\"]\n", 3),
        ("an unknown action", "[interaction]\ninventory = [\"T\"]\njmup = [\"J\"]\n", 3),
    ] {
        save(&person, text);
        reload(&mut gui, &data, &person);
        assert_eq!(does(&gui, "KeyT"), vec![GameAction::Inventory], "{what}: T stopped opening the inventory");
        let (file, lines) = gui.prefs.keybind_file_problems.first().unwrap_or_else(|| panic!("{what}: no words on screen"));
        assert_eq!(file, &humanity_core::i18n::t("controls.person_file"));
        assert!(lines[0].contains(&format!("{line}")), "{what}: the words name the line: {lines:?}");
        assert!(gui.shell.pending_toasts.iter().any(|(_, k)| *k == crate::gui::ToastKind::Error), "{what}: a toast says so");
        gui.shell.pending_toasts.clear();
    }

    save(&person, "[interaction]\ninventory = [\"T\"]\njump = [\"J\"]\n");
    reload(&mut gui, &data, &person);
    assert!(gui.prefs.keybind_file_problems.is_empty(), "fixed: the words go");
    assert_eq!(does(&gui, "KeyJ"), vec![GameAction::Jump]);
}

/// A broken defaults file is refused the same way while running, and at boot the built-in copy
/// stands in for it, with its problems on screen.
#[test]
fn a_broken_defaults_file_keeps_the_keys_and_says_so() {
    let (_dir, data, person) = scratch();
    let mut gui = crate::gui::GuiState::default();
    load_at_boot(&mut gui, &data, &person);
    std::fs::write(data.join(FILE), "[movement]\njump = [\"Space\"\n").unwrap();
    let before = gui.prefs.keybinds.clone();
    reload(&mut gui, &data, &person);
    assert_eq!(gui.prefs.keybinds, before, "the keys stay");
    assert_eq!(gui.prefs.keybind_file_problems[0].0, humanity_core::i18n::t("controls.defaults_file"));

    let mut fresh = crate::gui::GuiState::default();
    load_at_boot(&mut fresh, &data, &person);
    assert_eq!(does(&fresh, "KeyW"), vec![GameAction::MoveForward], "the built-in copy stands in");
    assert!(!fresh.prefs.keybind_file_problems.is_empty(), "and the screen says why");
}

/// Our own save coming back through the watcher changes nothing and says nothing.
#[test]
fn reading_back_our_own_save_is_quiet() {
    let (_dir, data, person) = scratch();
    let mut gui = crate::gui::GuiState::default();
    load_at_boot(&mut gui, &data, &person);
    gui.prefs.keybinds.force_bind(GameAction::Inventory, false, "KeyT");
    save_to(&gui.prefs.keybinds, &person).unwrap();
    let before = gui.prefs.keybinds.clone();
    reload(&mut gui, &data, &person);
    assert_eq!(gui.prefs.keybinds, before);
    let said: Vec<&String> = gui.shell.pending_toasts.iter().map(|(w, _)| w).collect();
    assert!(said.is_empty(), "{said:?}");
}

/// THE CONTROLS PAGE WRITES THE PERSON'S FILE AND NOT CONFIG.JSON: a key the page changed (the
/// capture and the page mark `keybinds_dirty`: keybind_capture.rs and settings_controls_tests.rs
/// hold them to that) is written by the frame's tail into keybinds.toml, and the config.json made
/// from the same state carries no key.
///
/// Seen red 2026-12-08 with `save_if_changed_at` clearing the mark without writing: "the
/// person's key file was not written: The system cannot find the file specified. (os error 2)".
#[test]
fn the_controls_page_writes_the_persons_file_and_not_config_json() {
    let (_dir, data, person) = scratch();
    let mut gui = crate::gui::GuiState::default();
    load_at_boot(&mut gui, &data, &person);
    gui.prefs.keybinds.force_bind(GameAction::Inventory, false, "KeyT");
    gui.prefs.keybinds_dirty = true;
    gui.prefs.settings_dirty = false;
    save_if_changed_at(&mut gui, &person);
    let written = std::fs::read_to_string(&person).unwrap_or_else(|e| panic!("the person's key file was not written: {e}"));
    assert!(written.contains("inventory = [\"T\"]"), "the change is in the file: {written}");
    assert!(!gui.prefs.keybinds_dirty && !gui.prefs.settings_dirty, "written once, and config.json not marked");
    let json = serde_json::to_string(&crate::config::AppConfig::from_gui_state(&gui)).unwrap();
    for word in ["keybind", "voice_ptt", "KeyT", "push_to_talk"] {
        assert!(!json.contains(word), "config.json carries a key ({word}): {json}");
    }
}

/// A FILE REFUSED AT START IS NEVER WRITTEN OVER (the seam review, 2026-12-09, BUG-479). A person
/// with several changed keys makes one typo in Notepad while the game is closed: at start the game
/// used the defaults alone, and the next key changed on the Controls page wrote the whole file from
/// that, so every other line of theirs was gone. Now the start keeps every line that read (the
/// default only for the line to fix), and before the page writes over a file that does not read,
/// that file is kept whole as `keybinds.kept-<n>.toml` beside it, and the page says so.
///
/// Seen red 2026-12-09 against `load_at_boot` and `save_if_changed_at` as merged: "a line that read
/// is used at start: T does [] where it opened the inventory" (left: [] / right: [Inventory]).
#[test]
fn a_file_refused_at_start_is_kept_and_its_good_lines_survive_the_next_save() {
    let (_dir, data, person) = scratch();
    let mine = "[interaction]\ninventory = [\"T\"]\n[movement]\njump = [\"Spce\"]\ncrouch = [\"X\"]\n[world]\ntoggle_roof = [\"Y\"]\n";
    save(&person, mine);
    let mut gui = crate::gui::GuiState::default();
    load_at_boot(&mut gui, &data, &person);
    assert!(!gui.prefs.keybind_file_problems.is_empty(), "the bad line is on screen");
    assert_eq!(does(&gui, "KeyT"), vec![GameAction::Inventory], "a line that read is used at start: T does {:?} where it opened the inventory", does(&gui, "KeyT"));
    assert_eq!(does(&gui, "KeyX"), vec![GameAction::Crouch], "so is the line after the bad one");
    assert_eq!(does(&gui, "KeyY"), vec![GameAction::ToggleRoof], "and the last");
    assert_eq!(does(&gui, "Space"), vec![GameAction::Jump], "the line to fix keeps its default");

    // A key changed on the Controls page, the frame's tail writes the file.
    gui.prefs.keybinds.force_bind(GameAction::Interact, false, "KeyU");
    gui.prefs.keybinds_dirty = true;
    save_if_changed_at(&mut gui, &person);
    let kept = person.with_file_name("keybinds.kept-1.toml");
    assert_eq!(std::fs::read_to_string(&kept).unwrap_or_else(|e| panic!("the refused file was not kept: {e}")), mine, "kept whole, typo and all");
    assert_eq!(gui.prefs.keybind_file_kept.as_deref(), Some(kept.as_path()), "the Controls page can say where it is");
    let written = std::fs::read_to_string(&person).unwrap();
    for line in ["inventory = [\"T\"]", "crouch = [\"X\"]", "toggle_roof = [\"Y\"]", "interact = [\"U\"]"] {
        assert!(written.contains(line), "{line} survived the save: {written}");
    }
    assert!(gui.shell.pending_toasts.iter().any(|(w, _)| w.contains("keybinds.kept-1.toml")), "a toast says so: {:?}", gui.shell.pending_toasts.iter().map(|(w, _)| w).collect::<Vec<_>>());

    // A second save over a file that now reads keeps no second copy.
    gui.prefs.keybinds.force_bind(GameAction::Interact, false, "KeyK");
    gui.prefs.keybinds_dirty = true;
    save_if_changed_at(&mut gui, &person);
    assert!(!person.with_file_name("keybinds.kept-2.toml").exists(), "a file that reads is written as before");
}

/// THE WATCH FOLLOWS THE KEY FILE WHEN THE FIRST-BOOT STORAGE CHOICE MOVES IT (the seam review,
/// 2026-12-09). The engine watched the key file where it was at start (the per-user folder, while
/// nothing was chosen); choosing Portable moves config.json, and the key file with it, beside the
/// exe, so Notepad edits there were not read until a restart. Now the frame re-points the watch at
/// the file's new place when the choice is made (`follow_storage_choice`), and the watch of the old
/// place goes: one key file, watched in one place.
///
/// Seen red 2026-12-09 against the watcher as merged (a second `watch_file` added a place and kept
/// the first): "the old folder's key file is still watched: [\"<settings folder>/keybinds.toml\"]".
#[test]
fn the_watch_follows_the_key_file_when_the_storage_choice_moves_it() {
    let (dir, data, old) = scratch();
    let new = dir.join("beside-the-exe").join(FILE);
    std::fs::create_dir_all(new.parent().unwrap()).unwrap();
    let mut gui = crate::gui::GuiState::default();
    load_at_boot(&mut gui, &data, &old);
    let mut watch = humanity_core::hot_reload::HotReloadCoordinator::new(&data);
    watch.watch_file(&old, PERSON_TAG);

    // Portable chosen: the key file is now beside the exe.
    follow_key_file_at(&mut watch, &mut gui, &data, &new);
    // One save in two events, a moment apart, as Linux reports it now and then: both belong to this save.
    save(&new, "");
    let written = std::thread::spawn({
        let new = new.clone();
        move || {
            std::thread::sleep(std::time::Duration::from_millis(100));
            save(&new, "[interaction]\ninventory = [\"T\"]\n");
        }
    });
    let changes = wait_for_change(&mut watch);
    written.join().unwrap();
    assert!(changes.iter().any(|c| c == PERSON_TAG), "a save to the key file in its new place was not seen: {changes:?}");
    assert!(apply_changes_at(&mut gui, &changes, &data, &new));
    assert_eq!(does(&gui, "KeyT"), vec![GameAction::Inventory], "the edit in the new place works");

    save(&old, "[interaction]\ninventory = [\"Y\"]\n");
    std::thread::sleep(std::time::Duration::from_millis(400));
    let stale = watch.poll();
    assert!(stale.is_empty(), "the old folder's key file is still watched: {stale:?}");
}

/// A file refused WHILE RUNNING (a Notepad save with a typo) is kept the same way before the page
/// writes over it: the person's edits are in the kept copy, not lost.
///
/// Seen red 2026-12-09 against `save_if_changed_at` as merged: "the edit is kept whole" (left: "", no
/// kept copy: the page had written over the file).
#[test]
fn a_file_refused_while_running_is_kept_before_the_page_writes() {
    let (_dir, data, person) = scratch();
    let mut gui = crate::gui::GuiState::default();
    load_at_boot(&mut gui, &data, &person);
    let edit = "[interaction]\ninventory = [\"T\"]\njump = [\"Spce\"]\n";
    save(&person, edit);
    reload(&mut gui, &data, &person);
    gui.prefs.keybinds.force_bind(GameAction::Interact, false, "KeyU");
    gui.prefs.keybinds_dirty = true;
    save_if_changed_at(&mut gui, &person);
    assert_eq!(std::fs::read_to_string(person.with_file_name("keybinds.kept-1.toml")).unwrap_or_default(), edit, "the edit is kept whole");
}
