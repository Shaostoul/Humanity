//! Starts from another folder. The working folder belongs to the whole program, so each test that moves
//! it runs in a program of its own: this test program again, asked for one child test, started in an
//! empty folder.

use super::*;

const CHILD: &str = "HUMANITY_START_FOLDER_CHILD";

/// Run the child test `name` in a program of its own that starts in a new, empty folder.
fn in_an_empty_folder(name: &str) {
    let folder = std::env::temp_dir().join(format!("{}start_{name}_{}", humanity_core::test_temp::PREFIX, std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("an empty folder");
    let module = module_path!().split_once("::").map_or(module_path!(), |(_, rest)| rest);
    let out = std::process::Command::new(std::env::current_exe().expect("this test program's path"))
        .args([format!("{module}::{name}").as_str(), "--exact", "--ignored", "--test-threads=1", "--nocapture"])
        .env(CHILD, "1")
        .current_dir(&folder)
        .output()
        .expect("run this test program again");
    let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    let _ = std::fs::remove_dir_all(&folder);
    assert!(out.status.success(), "{name}, started in an empty folder: {}\n{said}", out.status);
    assert!(said.contains("1 passed"), "{name} did not run:\n{said}");
}

/// A START FROM ANOTHER FOLDER READS EVERY FILE (BUG-725): the files the operator's log named, and
/// each graphics list whole. Seen red 2026-12-23 with `settle` moving nowhere, as v0.1598.0 stayed:
/// "started in another folder, the app does not find [\"i18n/en.json\", \"world/death.ron\", ...]", all
/// fourteen of them.
#[test]
fn a_start_from_another_folder_finds_every_file() {
    in_an_empty_folder("every_file_is_found");
}

#[test]
#[ignore = "the child half of a_start_from_another_folder_finds_every_file, which runs it in a program of its own"]
fn every_file_is_found() {
    if std::env::var_os(CHILD).is_none() {
        return;
    }
    assert!(!Path::new("data").exists(), "this start is meant to begin where there is no data folder");
    settle(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data"));
    let missing: Vec<&str> = [
        "i18n/en.json",
        "world/death.ron",
        "vegetation/trees.ron",
        "updater/check_every.json",
        "gui/screens.json",
        "gui/mirror_levels.json",
        "gui/shadow_levels.json",
        "gui/bounced_light_detail.json",
        "gui/furniture_detail.json",
        "gui/garment_textures.json",
        "gui/graphics_presets.json",
        "gui/privacy_tiers.json",
        "net/call_connection.json",
        "market/categories.json",
    ]
    .into_iter()
    .filter(|rel| !Path::new("data").join(rel).is_file())
    .collect();
    assert!(missing.is_empty(), "started in another folder, the app does not find {missing:?}");
    let offered = [
        ("mirrors", crate::renderer::mirror::levels().len()),
        ("room light shadows", crate::renderer::local_shadows::levels().len()),
        ("bounced light", crate::renderer::bounced_light_detail::detail_levels().len()),
        ("furniture", crate::gui::furniture_detail::levels().len()),
        ("garments", crate::gui::garment_textures::levels().len()),
    ];
    assert!(offered.iter().all(|(_, n)| *n > 1), "started in another folder, Graphics offers {offered:?}");
}

/// A CHOICE IS NEVER SAVED OVER BECAUSE ITS LIST DID NOT READ (BUG-725): with no list to be found, the
/// settings are loaded and saved, and every choice is still the person's. Seen red 2026-12-23 with the
/// default put in place of an id the list does not hold, as v0.1598.0 did: "saved over the person's
/// choices", all six, "garment_textures was \"2k\", saved as \"1k\"" among them.
#[test]
fn a_choice_outlives_a_list_that_did_not_read() {
    in_an_empty_folder("choices_with_no_lists");
}

#[test]
#[ignore = "the child half of a_choice_outlives_a_list_that_did_not_read, which runs it in a program of its own"]
fn choices_with_no_lists() {
    if std::env::var_os(CHILD).is_none() {
        return;
    }
    assert_eq!(crate::gui::garment_textures::levels().len(), 1, "this test needs the lists not to be found");
    let chosen = serde_json::json!({
        "garment_textures": "2k",
        "furniture_detail": "simple",
        "bounced_light_detail": "ultra",
        "mirror_reflections": "low",
        "local_shadows": "simplified",
        "update_check_every": "every_three_days_from_the_persons_own_file",
    });
    let loaded: crate::config::AppConfig = serde_json::from_value(chosen.clone()).expect("the settings read");
    let mut state = crate::gui::GuiState::default();
    loaded.apply_to_gui_state(&mut state);
    let saved = serde_json::to_value(crate::config::AppConfig::from_gui_state(&state)).expect("the settings save");
    let changed: Vec<String> =
        chosen.as_object().unwrap().iter().filter(|(key, was)| saved[key.as_str()] != **was).map(|(key, was)| format!("{key} was {was}, saved as {}", saved[key.as_str()])).collect();
    assert!(changed.is_empty(), "saved over the person's choices: {changed:#?}");
}

/// WHERE EACH START WORKS: a start beside the data folder stays, one in a rig's folder (its `data` is a
/// link to the checkout's) stays there, one from anywhere else moves, another copy's folder included, and
/// a new computer with no data folder yet stays.
#[test]
fn each_start_works_where_its_data_is() {
    let root = std::env::temp_dir().join(format!("{}start_rule_{}", humanity_core::test_temp::PREFIX, std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let (app, other, rig, empty) = (root.join("app"), root.join("other copy"), root.join("rig"), root.join("empty"));
    for dir in [app.join("data"), other.join("data"), rig.clone(), empty.clone()] {
        std::fs::create_dir_all(dir).expect("the folders");
    }
    link_dir(&rig.join("data"), &app.join("data"));
    let data = app.join("data");
    assert_eq!(folder_for(&data, &app), None, "beside its data folder");
    assert_eq!(folder_for(&data, &rig), None, "a rig's own folder, its data a link");
    assert_eq!(folder_for(&data, &empty), Some(app.clone()), "a folder with no data");
    assert_eq!(folder_for(&data, &other), Some(app.clone()), "another copy's folder");
    assert_eq!(folder_for(Path::new("data"), &empty), None, "no data folder found yet");
    // The link first, so removing the folders never reaches through it.
    let _ = std::fs::remove_dir(rig.join("data")).or_else(|_| std::fs::remove_file(rig.join("data")));
    let _ = std::fs::remove_dir_all(&root);
}

/// Make `link` a junction (Windows; a symlink elsewhere) to the folder `target`, as every rig links its
/// data/ to the checkout's.
fn link_dir(link: &Path, target: &Path) {
    #[cfg(windows)]
    {
        let out = std::process::Command::new("cmd").args(["/C", "mklink", "/J"]).arg(link).arg(target).output().expect("run mklink");
        assert!(out.status.success(), "mklink /J failed: {}", String::from_utf8_lossy(&out.stderr));
    }
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).expect("make the link");
}
