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
    gui.keybinds.actions_for(code, Mods::NONE, true)
}

/// Poll the watcher until it reports a change, or give up after a few seconds.
fn wait_for_change(watch: &humanity_core::hot_reload::HotReloadCoordinator) -> Vec<String> {
    let start = std::time::Instant::now();
    loop {
        let got = watch.poll();
        if !got.is_empty() || start.elapsed() > std::time::Duration::from_secs(5) {
            return got;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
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
    let changes = wait_for_change(&watch);
    assert!(changes.iter().any(|c| c == PERSON_TAG), "the watcher reported {changes:?}: a save to the person's file was not seen");

    assert!(apply_changes_at(&mut gui, &changes, &data, &person));
    assert_eq!(does(&gui, "KeyT"), vec![GameAction::Inventory], "T opens the inventory now");
    assert!(does(&gui, "KeyI").is_empty(), "and I does nothing");
    assert!(gui.pending_toasts.iter().any(|(_, k)| *k == crate::gui::ToastKind::Success), "the person is told");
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
        let (file, lines) = gui.keybind_file_problems.first().unwrap_or_else(|| panic!("{what}: no words on screen"));
        assert_eq!(file, &humanity_core::i18n::t("controls.person_file"));
        assert!(lines[0].contains(&format!("{line}")), "{what}: the words name the line: {lines:?}");
        assert!(gui.pending_toasts.iter().any(|(_, k)| *k == crate::gui::ToastKind::Error), "{what}: a toast says so");
        gui.pending_toasts.clear();
    }

    save(&person, "[interaction]\ninventory = [\"T\"]\njump = [\"J\"]\n");
    reload(&mut gui, &data, &person);
    assert!(gui.keybind_file_problems.is_empty(), "fixed: the words go");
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
    let before = gui.keybinds.clone();
    reload(&mut gui, &data, &person);
    assert_eq!(gui.keybinds, before, "the keys stay");
    assert_eq!(gui.keybind_file_problems[0].0, humanity_core::i18n::t("controls.defaults_file"));

    let mut fresh = crate::gui::GuiState::default();
    load_at_boot(&mut fresh, &data, &person);
    assert_eq!(does(&fresh, "KeyW"), vec![GameAction::MoveForward], "the built-in copy stands in");
    assert!(!fresh.keybind_file_problems.is_empty(), "and the screen says why");
}

/// Our own save coming back through the watcher changes nothing and says nothing.
#[test]
fn reading_back_our_own_save_is_quiet() {
    let (_dir, data, person) = scratch();
    let mut gui = crate::gui::GuiState::default();
    load_at_boot(&mut gui, &data, &person);
    gui.keybinds.force_bind(GameAction::Inventory, false, "KeyT");
    save_to(&gui.keybinds, &person).unwrap();
    let before = gui.keybinds.clone();
    reload(&mut gui, &data, &person);
    assert_eq!(gui.keybinds, before);
    let said: Vec<&String> = gui.pending_toasts.iter().map(|(w, _)| w).collect();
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
    gui.keybinds.force_bind(GameAction::Inventory, false, "KeyT");
    gui.keybinds_dirty = true;
    gui.settings_dirty = false;
    save_if_changed_at(&mut gui, &person);
    let written = std::fs::read_to_string(&person).unwrap_or_else(|e| panic!("the person's key file was not written: {e}"));
    assert!(written.contains("inventory = [\"T\"]"), "the change is in the file: {written}");
    assert!(!gui.keybinds_dirty && !gui.settings_dirty, "written once, and config.json not marked");
    let json = serde_json::to_string(&crate::config::AppConfig::from_gui_state(&gui)).unwrap();
    for word in ["keybind", "voice_ptt", "KeyT", "push_to_talk"] {
        assert!(!json.contains(word), "config.json carries a key ({word}): {json}");
    }
}
