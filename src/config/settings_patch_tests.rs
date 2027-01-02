//! The settings store's half of the one writer (docs/design/base-service.md, rung 1 piece 1b,
//! 2026-12-15): a save names only what changed, a change taken from another program goes in without
//! undoing this program's own and without being sent back, and the base service's write keeps what
//! others wrote to the file.

use super::*;
use serde_json::json;

/// A program's settings, loaded from a config as a start loads them.
fn loaded(config: &str) -> crate::gui::GuiState {
    let cfg: AppConfig = serde_json::from_str(config).unwrap();
    let mut state = crate::gui::GuiState::default();
    cfg.apply_to_gui_state(&mut state);
    state
}

/// The same, after its first save. What is known is the FILE as it was loaded, so the first save also
/// writes what the start changed or filled in: a key the file left out, now as the app holds it, and
/// a start-up migration's change (a plaintext key taken out of config.json must reach the file).
fn loaded_and_saved(config: &str) -> crate::gui::GuiState {
    let state = loaded(config);
    change(&state);
    state
}

/// What the store would send for `state` now (the merge patch), remembering it as known.
fn change(state: &crate::gui::GuiState) -> Option<serde_json::Value> {
    state.prefs.settings_known.change_to(&AppConfig::from_gui_state(state))
}

/// A SAVE NAMES ONLY WHAT CHANGED: the first save after a load writes what the start filled in (a
/// config of `{}` names nothing the app now holds), then nothing is to be sent; one setting changed
/// sends that setting alone, once; never loaded, the whole file goes (as a whole-file save writes it).
/// Seen red 2026-12-15 with `change_to` returning the whole settings every time: the second
/// assertion failed with every key in the patch.
#[test]
fn a_save_names_only_what_changed() {
    let first = change(&loaded("{}")).expect("the start filled in what an empty config left out");
    assert!(first.get("timestamp_zone").is_some() && first.get("fov").is_none(), "only what the start filled in: {first}");
    let mut state = loaded_and_saved("{}");
    assert_eq!(change(&state), None, "nothing changed since the first save");
    state.prefs.settings.fov = 61.0;
    assert_eq!(change(&state), Some(json!({"fov": 61.0})), "only the field of view changed");
    assert_eq!(change(&state), None, "and it was sent once");

    let never_loaded = crate::gui::GuiState::default();
    let whole = change(&never_loaded).expect("a program that never loaded sends everything");
    assert!(whole.get("fov").is_some() && whole.get("language").is_some(), "every key: {whole}");
}

/// THE SETTINGS SURVIVE BEING APPLIED AGAIN: a change taken mid-session runs every setting through
/// `apply_settings` once more, so the round trip must hand back what it was given, for a fresh
/// program and for a loaded one. A setting whose apply line reads anything but what the save wrote
/// fails here, by name.
#[test]
fn the_settings_survive_being_applied_again() {
    for (what, mut state) in [("a fresh program", crate::gui::GuiState::default()), ("a loaded program", loaded("{}"))] {
        let before = serde_json::to_value(AppConfig::from_gui_state(&state)).unwrap();
        AppConfig::from_gui_state(&state).apply_settings(&mut state);
        let after = serde_json::to_value(AppConfig::from_gui_state(&state)).unwrap();
        assert_eq!(humanity_core::merge_patch::diff(&before, &after), None, "{what}: applying its own settings again changed them");
    }
}

/// TAKING A CHANGE MADE ELSEWHERE: the change goes in, this program's own change not yet saved stays,
/// a mute of this session alone (never saved) stays, a saved server removed elsewhere goes, the
/// frame is asked to apply the settings, and the next save sends this program's change alone: never
/// the taken one back, so neither program undoes the other. Seen red 2026-12-15 without the session
/// mute's keeping: "the session's mute stays".
#[test]
fn a_change_taken_goes_in_without_undoing_this_programs_own() {
    let mut state = loaded_and_saved(r#"{"saved_servers":[{"name":"A","url":"https://a.example"},{"name":"B","url":"https://b.example"}]}"#);
    assert_eq!(state.chat.chat_servers.len(), 2, "both saved servers loaded");
    state.calls.wip_mute = Some(crate::gui::bottom_strip::WipMute { until: None, version: "1".into() });
    state.prefs.settings.font_size = 150.0; // this program's own, not saved yet

    take_settings(&mut state, &json!({"fov": 62.0, "saved_servers": [{"name": "A", "url": "https://a.example"}]}));

    assert_eq!(state.prefs.settings.fov, 62.0, "the change went in");
    assert_eq!(state.prefs.settings.font_size, 150.0, "this program's own change stays");
    assert!(state.calls.wip_mute.as_ref().is_some_and(|m| m.until.is_none()), "the session's mute stays");
    assert_eq!(state.chat.chat_servers.iter().map(|s| s.url.as_str()).collect::<Vec<_>>(), ["https://a.example"], "the server removed elsewhere went");
    assert!(state.prefs.settings_dirty, "the frame applies the settings");
    assert_eq!(change(&state), Some(json!({"font_size": 150.0})), "the next save sends this program's change alone");
}

/// A CHANGE THAT DOES NOT READ AS SETTINGS is not taken (logged), and nothing in the program moves.
#[test]
fn a_change_that_is_not_settings_is_not_taken() {
    let mut state = loaded("{}");
    let fov = state.prefs.settings.fov;
    take_settings(&mut state, &json!({"fov": "wide"}));
    assert_eq!(state.prefs.settings.fov, fov);
    assert!(!state.prefs.settings_dirty);
}

/// THE BASE SERVICE'S WRITE keeps what others wrote: a key this version does not know (a person's,
/// a newer version's), a change made on disk since, and every setting the patch does not name; a
/// null removes its key; a missing file starts from the defaults; a file that is not settings is
/// replaced by the defaults with the change, never left as a half-written mix.
#[test]
fn the_base_services_write_keeps_what_others_wrote() {
    let dir = humanity_core::test_temp::dir("settings-patch-write");
    let path = dir.join("config.json");
    std::fs::write(&path, r#"{"fov": 90, "from_a_newer_version": {"x": 1}, "language": "fr", "drop_me": true}"#).unwrap();
    write_settings_patch_at(&path, &json!({"fov": 70, "drop_me": null})).unwrap();
    let file: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(file, json!({"fov": 70, "from_a_newer_version": {"x": 1}, "language": "fr"}));

    let missing = dir.join("none.json");
    write_settings_patch_at(&missing, &json!({"fov": 71})).unwrap();
    let file: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&missing).unwrap()).unwrap();
    assert_eq!(file["fov"], json!(71), "the change");
    assert!(file.get("language").is_some(), "over the defaults: {file}");

    let broken = dir.join("broken.json");
    std::fs::write(&broken, "{ not json").unwrap();
    write_settings_patch_at(&broken, &json!({"fov": 72})).unwrap();
    let file: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&broken).unwrap()).unwrap();
    assert_eq!(file["fov"], json!(72));
    assert!(file.get("language").is_some(), "the defaults, not a half-written mix: {file}");
}
