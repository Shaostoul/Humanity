//! The registries live (hot reload rung 1, 2026-12-11): a saved file is read again, a file that does
//! not read is refused and the game keeps what it had, the person's choices survive, and a folder
//! read whole counts a new file. Each test works in a data folder of its own (`test_temp`), never
//! the real one (memory `feedback_tests_never_touch_real_data`).

use super::*;
use humanity_ship::machines::MachineCatalog;
use humanity_systems::inventory::ItemRegistry;

/// items.csv's header today, and one row named `name` whose description holds a comma.
fn items_csv(name: &str) -> String {
    format!(
        "id,name,category,subcategory,base_material,weight_kg,stack_size,durability,description,content_class,volume_l\n\
         test_widget_0,{name},tool,hand,steel,1.5,1,0,\"A widget, for tests\",solid,0.5\n"
    )
}

/// A data folder holding `files`, loaded as the game loads at start: the store, the reload's set,
/// and the folder (deleted when the guard drops).
fn start(files: &[(&str, &str)]) -> (DataStore, RegistryReload, humanity_core::test_temp::TempPath) {
    let root = humanity_core::test_temp::dir("registry_reload");
    let data = root.join("data");
    for (rel, text) in files {
        write(&data, rel, text);
    }
    let (game_data, report) = load(&data);
    let mut store = DataStore::new();
    store.absorb(game_data.store);
    crate::engine::registries::seed_registry_state(&mut store);
    let reload = RegistryReload::new(&data, &report);
    (store, reload, root)
}

fn write(data: &Path, rel: &str, text: &str) {
    let path = data.join(rel);
    std::fs::create_dir_all(path.parent().expect("a parent")).expect("make the folder");
    std::fs::write(&path, text).expect("write the file");
}

fn widget_name(store: &DataStore) -> String {
    let items = store.get::<ItemRegistry>("item_registry").expect("an item registry");
    items.items.get("test_widget_0").map(|d| d.name.clone()).unwrap_or_default()
}

/// Save, read again, swap: the edit is in the store, its stamp moved, the Workshop page's list came
/// back with it, and a check with nothing changed reads nothing.
///
/// Seen red 2026-12-12 with `changed_by` returning nothing (marks never compared): the swap failed
/// with "nothing to reload: every data file is as the game read it".
#[test]
fn a_saved_file_is_read_again_and_swapped_in() {
    let (mut store, mut reload, root) = start(&[("items.csv", &items_csv("Test Widget"))]);
    let data = root.join("data");
    assert_eq!(widget_name(&store), "Test Widget");
    assert!(reload.covers("items.csv"), "the file the load read is watched");
    assert!(reload.covers("recipes.csv"), "a file it read from the built-in copy is watched too, for when one is put there");
    assert!(!reload.covers("notes.txt"), "a file no registry reads is not");

    let (nothing, _) = reload.reload_into(&mut store, Trigger::ByHand);
    assert_eq!(nothing.result, Did::Unchanged, "nothing saved, nothing read: {}", nothing.sentence());

    let stamp = store.stamp("item_registry");
    write(&data, "items.csv", &items_csv("Renamed Widget"));
    let (outcome, recipes) = reload.reload_into(&mut store, Trigger::Saved);
    assert!(matches!(outcome.result, Did::Swapped { .. }), "{}", outcome.sentence());
    assert_eq!(outcome.changed, vec!["items.csv".to_string()]);
    assert_eq!(widget_name(&store), "Renamed Widget", "the saved name is in the store");
    assert_ne!(store.stamp("item_registry"), stamp, "its stamp moved, so the views that keep rows rebuild");
    assert!(recipes.is_some(), "the Workshop page's list was built from the same files");
    let items = store.get::<ItemRegistry>("item_registry").expect("an item registry");
    assert_eq!(items.items["test_widget_0"].description, "A widget, for tests", "the card reads the whole quoted description");

    let (again, _) = reload.reload_into(&mut store, Trigger::Saved);
    assert_eq!(again.result, Did::Unchanged, "the swapped file's mark was taken: {}", again.sentence());
}

/// Choosing another language reads the files again with its names over them, on the load's own
/// thread, with no file changed; choosing English again brings the English back.
#[test]
fn choosing_a_language_reads_the_names_in_it() {
    // Any item's name the shipped Chinese holds: one written down here failed when that item went.
    let at = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/i18n/zh/items.csv.json");
    let words: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(at).expect("the Chinese items")).expect("JSON");
    let (en, zh) = words["words"].as_object().expect("words").iter()
        .filter_map(|(k, v)| Some((k.strip_prefix("name/")?, v.as_str()?)))
        .find(|(en, zh)| en.chars().all(|c| c.is_ascii_alphabetic()) && !zh.is_ascii())
        .expect("an item with a Chinese name");
    let (mut store, mut reload, _root) = start(&[("items.csv", &items_csv(en))]);
    assert_eq!(widget_name(&store), en);
    for (code, name) in [("zh", zh), ("en", en)] {
        assert!(humanity_core::i18n::set_language(code));
        let (outcome, recipes) = reload.reload_into(&mut store, Trigger::Language);
        assert!(matches!(outcome.result, Did::Swapped { .. }), "{}", outcome.sentence());
        assert!(outcome.changed.is_empty() && recipes.is_some());
        assert_eq!(widget_name(&store), name);
        let (again, _) = reload.reload_into(&mut store, Trigger::Saved);
        assert_eq!(again.result, Did::Unchanged, "read once for each language: {}", again.sentence());
    }
}

/// A saved file this version cannot read is refused: nothing is swapped, the game keeps the last
/// good registry (not the built-in copy), the reason names the file, it stays refused until fixed,
/// and once fixed it is read.
///
/// Seen red 2026-12-12 with the refusal check removed: "not refused: read again after items.csv
/// changed: 28 registries swapped in".
#[test]
fn a_saved_file_that_does_not_read_is_refused_and_the_game_keeps_what_it_had() {
    let (mut store, mut reload, root) = start(&[("items.csv", &items_csv("Test Widget"))]);
    let data = root.join("data");
    let stamp = store.stamp("item_registry");
    let broken = items_csv("Test Widget").replace(",1.5,", ",heavy,");
    write(&data, "items.csv", &broken);

    let (outcome, recipes) = reload.reload_into(&mut store, Trigger::Saved);
    let Did::Refused(problems) = &outcome.result else { panic!("not refused: {}", outcome.sentence()) };
    assert_eq!(problems.len(), 1, "only the saved file: {problems:?}");
    assert_eq!(problems[0].0, "items.csv");
    assert!(problems[0].1.contains("items.csv"), "the reason names the file: {}", problems[0].1);
    assert!(recipes.is_none(), "no view is handed back");
    assert_eq!(widget_name(&store), "Test Widget", "the last good name stays");
    assert_eq!(store.stamp("item_registry"), stamp, "nothing was swapped");

    let (still, _) = reload.reload_into(&mut store, Trigger::ByHand);
    assert!(matches!(still.result, Did::Refused(_)), "it stays refused until it reads: {}", still.sentence());

    write(&data, "items.csv", &items_csv("Fixed Widget"));
    let (fixed, _) = reload.reload_into(&mut store, Trigger::Saved);
    assert!(matches!(fixed.result, Did::Swapped { .. }), "{}", fixed.sentence());
    assert_eq!(widget_name(&store), "Fixed Widget");
}

/// ONE FAULT, ONE MESSAGE (BUG-675, 2026-12-22): a file two readers of this load meet (food_system.ron: cooking
/// and preserving) saved with a mistake is refused by the reload, and each reader notes it too. The screen says
/// it once, when the reading is over: the file, its line, and that the game keeps what it had. The same save
/// refused again says nothing more; "Reload data files now" says it again, and so does a new save. And the
/// machine catalog, which the home's own reload refuses with its loader's note beside it, is one message too.
///
/// Seen red 2026-12-22 four ways: said while the save was still being read ("nothing yet"), each
/// reader saying it for itself ("one message"), the words of a file read at the start ("keeps what it
/// had"), and a button that answered nothing ("asked by hand"). Until 2026-12-24 both reloads read the catalog
/// (this one for the prices of parts), and the test broke that one file for both.
#[test]
fn a_file_broken_while_the_game_runs_is_one_message() {
    use crate::engine::home_reload;
    const FOOD: &str = "food_system.ron";
    const CATALOG: &str = "machines/catalog.ron";
    let built_in = |rel: &str| humanity_core::embedded_data::get_embedded(rel).expect("a built-in copy");
    // `good` with its first `right` misspelled, and the line that stands on.
    let misspelled = |good: &str, right: &str, wrong: &str| -> (String, usize) {
        let at = good.find(right).unwrap_or_else(|| panic!("no {right}"));
        (good.replacen(right, wrong, 1), good[..at].matches('\n').count() + 1)
    };
    let (mut store, mut reload, root) = start(&[(FOOD, built_in(FOOD)), (CATALOG, built_in(CATALOG))]);
    let data = root.join("data");
    let mut gui = crate::gui::GuiState::default();
    // The messages about one file (the list of files is the whole test program's).
    let told = |gui: &mut crate::gui::GuiState, rel: &str, reading: bool| -> Vec<String> {
        crate::gui::unread_files::tell(gui, &data, reading);
        gui.shell.pending_toasts.drain(..).map(|(words, _)| words).filter(|w| w.contains(rel)).collect()
    };
    let _ = told(&mut gui, FOOD, false);

    let (broken, line) = misspelled(built_in(FOOD), "min_air_c: Some(29.4)", "min_air_c: Some(warm)");
    write(&data, FOOD, &broken);
    let (refused, _) = reload.reload_into(&mut store, Trigger::Saved);
    assert!(matches!(refused.result, Did::Refused(_)), "{}", refused.sentence());
    tell(&mut gui, &refused, &[], 1);
    assert_eq!(told(&mut gui, FOOD, true), Vec::<String>::new(), "nothing yet: a save is still being read");
    let said = told(&mut gui, FOOD, false);
    assert_eq!(said.len(), 1, "one message: {said:#?}");
    assert!(said[0].starts_with(&format!("The game could not use {FOOD}, line {line}, so it keeps what it had. What is wrong: ")), "the file, its line and that the game keeps what it had: {}", said[0]);

    let again = |reload: &mut RegistryReload, store: &mut DataStore, gui: &mut crate::gui::GuiState, trigger: Trigger| {
        let (refused, _) = reload.reload_into(store, trigger);
        tell(gui, &refused, &[], 1);
        told(gui, FOOD, false).len()
    };
    assert_eq!(again(&mut reload, &mut store, &mut gui, Trigger::Saved), 0, "the same save is said once");
    assert_eq!(again(&mut reload, &mut store, &mut gui, Trigger::ByHand), 1, "asked by hand, it is answered");
    write(&data, FOOD, &format!("{broken}\n"));
    assert_eq!(again(&mut reload, &mut store, &mut gui, Trigger::Saved), 1, "a new save that is still wrong is said");

    // The home's own reload, and the catalog's loader, which notes what it cannot read as well.
    let (broken, line) = misspelled(built_in(CATALOG), "utility: Beads", "utility: Beadz");
    write(&data, CATALOG, &broken);
    let _ = MachineCatalog::load(Some(&data.join("machines")));
    let why = MachineCatalog::parse(&broken).expect_err("a utility nobody knows");
    let homes = home_reload::Outcome {
        changed: vec![CATALOG.to_string()],
        result: home_reload::Did::Refused(vec![(CATALOG.to_string(), format!("failed to parse: {why}"))]),
        took_ms: 1.0,
    };
    home_reload::tell(&mut gui, &homes);
    let said = told(&mut gui, CATALOG, false);
    assert_eq!(said.len(), 1, "one message for the catalog: {said:#?}");
    assert!(said[0].starts_with(&format!("The game could not use {CATALOG}, line {line}, so it keeps what it had. What is wrong: Unexpected variant named `Beadz`")), "{}", said[0]);
}

/// A FILE THAT IS NO LIST IS TOLD OF TOO: asked by hand, the answer, the message and the page name every saved file, never that nothing
/// changed. (It said "every data file is as the game read it" while data/marks/paths.ron had just been saved.)
///
/// Seen red (2026-12-26) with the other files left out of the answer: "nothing to reload: every data file is as the game read it".
#[test]
fn a_saved_file_of_no_list_is_told_of() {
    let paths = || vec!["marks/paths.ron".to_string()];
    let outcome = Outcome { trigger: Trigger::ByHand, changed: Vec::new(), result: Did::Unchanged, took_ms: 1.0 };
    assert!(said(&outcome, &[]).starts_with("nothing to reload"), "{}", said(&outcome, &[]));
    let words = said(&outcome, &paths());
    assert!(words.contains("also changed: marks/paths.ron") && !words.contains("nothing to reload"), "{words}");
    let mut gui = crate::gui::GuiState::default();
    tell(&mut gui, &outcome, &paths(), 1);
    let toasts: Vec<String> = gui.shell.pending_toasts.drain(..).map(|(words, _)| words).collect();
    assert!(toasts.len() == 1 && toasts[0].contains("marks/paths.ron"), "{toasts:?}");
    assert_eq!(gui.world_dev.data_reload.last.as_ref().map(|l| l.others.clone()), Some(paths()));
}

/// A file that did not read at start and was not saved since (an old data folder, BUG-163) gets the
/// built-in copy as it did then, and blocks no reload of another file.
#[test]
fn an_unchanged_file_that_never_read_blocks_nothing() {
    let stale = "id,a_column_nobody_knows\nx,1\n";
    let (mut store, mut reload, root) = start(&[("items.csv", &items_csv("Test Widget")), ("status_effects.csv", stale)]);
    write(&root.join("data"), "items.csv", &items_csv("Renamed Widget"));
    let (outcome, _) = reload.reload_into(&mut store, Trigger::Saved);
    assert!(matches!(outcome.result, Did::Swapped { .. }), "{}", outcome.sentence());
    assert_eq!(widget_name(&store), "Renamed Widget");
}

/// The person's own choices sit beside the registries and are never reset by a reload.
///
/// Seen red 2026-12-12 with the choice slots seeded inside the reload's load again: "the preserving
/// choice survives" failed with None.
#[test]
fn a_reload_keeps_the_persons_choices() {
    let (mut store, mut reload, root) = start(&[("items.csv", &items_csv("Test Widget"))]);
    let pick = humanity_systems::preserving::Choice { recipe: "dry_apples".into(), method: "sun".into(), time: 8.0, psi: 0.0, vented: false };
    *store
        .get::<std::sync::Mutex<Option<humanity_systems::preserving::Choice>>>(humanity_systems::preserving::CHOICE_KEY)
        .expect("the preserving slot is seeded")
        .lock()
        .unwrap() = Some(pick.clone());
    write(&root.join("data"), "items.csv", &items_csv("Renamed Widget"));
    let (outcome, _) = reload.reload_into(&mut store, Trigger::Saved);
    assert!(matches!(outcome.result, Did::Swapped { .. }), "{}", outcome.sentence());
    let kept = store
        .get::<std::sync::Mutex<Option<humanity_systems::preserving::Choice>>>(humanity_systems::preserving::CHOICE_KEY)
        .and_then(|m| m.lock().unwrap().clone());
    assert_eq!(kept, Some(pick), "the preserving choice survives");
}

/// A mod's new quest file in the quest folder counts as a change, and is read.
///
/// Seen red 2026-12-12 with `changed_by` returning nothing: the change list was [] where
/// ["quests/my_mod.ron"] was expected.
#[test]
fn a_new_file_in_a_folder_read_whole_is_a_change() {
    let (mut store, mut reload, root) = start(&[("items.csv", &items_csv("Test Widget"))]);
    assert!(reload.covers("quests/my_mod.ron"), "the quest folder is watched whole");
    write(&root.join("data"), "quests/my_mod.ron", "[]");
    assert_eq!(reload.changed().into_iter().collect::<Vec<_>>(), vec!["quests/my_mod.ron".to_string()]);
    let (outcome, _) = reload.reload_into(&mut store, Trigger::Saved);
    assert!(matches!(outcome.result, Did::Swapped { .. }), "{}", outcome.sentence());
    assert!(reload.changed().is_empty(), "the new file's mark was taken");
}

/// A save is read once the files have gone unreported for `SETTLE`, and a save to a file no
/// registry reads waits for nothing.
#[test]
fn a_save_settles_before_it_is_read() {
    let (_store, mut reload, _root) = start(&[("items.csv", &items_csv("Test Widget"))]);
    let t0 = Instant::now();
    reload.note(&["notes.txt".to_string()], t0);
    assert!(!reload.due(t0 + SETTLE * 2), "a file no registry reads asks for nothing");
    reload.note(&["items.csv".to_string()], t0);
    assert!(!reload.due(t0), "not while the save may still be being written");
    assert!(!reload.due(t0 + SETTLE / 2));
    reload.note(&["items.csv".to_string()], t0 + SETTLE / 2);
    assert!(!reload.due(t0 + SETTLE), "a second event starts the wait again");
    assert!(reload.due(t0 + SETTLE / 2 + SETTLE));
}

/// A save is read on a worker thread, never by the frame: `begin` returns before the load has read,
/// the store keeps what it had until `finish` swaps the load in, and the load timed itself there.
///
/// Seen red 2026-12-12 with `begin` reading on the frame (the worker joined, then the load read
/// there): "begin returned before the load had read: begin took 209.8 ms, the load 96.2 ms".
#[test]
fn a_save_is_read_off_the_frame_and_swapped_in_when_it_arrives() {
    let (mut store, mut reload, root) = start(&[("items.csv", &items_csv("Test Widget"))]);
    let data = root.join("data");
    write(&data, "items.csv", &items_csv("Renamed Widget"));
    let began = Instant::now();
    assert!(reload.begin(Trigger::Saved).is_none(), "a changed file starts a load");
    let begin_ms = began.elapsed().as_secs_f64() * 1000.0;
    assert!(reload.busy(), "and it is running");
    assert_eq!(widget_name(&store), "Test Widget", "the store keeps what it had while the load reads");
    let (outcome, recipes) = reload.finish(&mut store);
    assert!(matches!(outcome.result, Did::Swapped { .. }), "{}", outcome.sentence());
    assert!(
        begin_ms < outcome.took_ms,
        "begin returned before the load had read: begin took {begin_ms:.1} ms, the load {:.1} ms",
        outcome.took_ms
    );
    assert!(recipes.is_some(), "the Workshop page's list came with it");
    assert_eq!(widget_name(&store), "Renamed Widget", "swapped in once it arrived");
    assert!(!reload.busy() && !reload.arrived(), "nothing left running");
}

/// The shipped data folder (read only): every file the registries and the Workshop page read is in
/// the watched set, it all reads (nothing refused), and what a reload costs. Run with --nocapture to
/// see the set and the time (measured 2026-12-12 in a debug build: 39 files and 1 folder, about
/// 200 ms, so a reload reads on a worker thread, section 2 of docs/design/hot-reload.md).
#[test]
fn the_shipped_data_folder_is_watched_whole_and_reads() {
    let data = Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let started = Instant::now();
    let (_data, report) = load(&data);
    let first = started.elapsed();
    let started = Instant::now();
    let _ = load(&data);
    let second = started.elapsed();
    println!("the registry load read {} files and {} folders: first {:?}, again {:?}", report.files.len(), report.folders.len(), first, second);
    println!("{}", report.files.join("\n"));
    for rel in [
        "items.csv",
        "recipes.csv",
        "plants.csv",
        "status_effects.csv",
        "skills/skills.csv",
        "food_system.ron",
        "garden/nutrients.ron",
        "containers/fluids.ron",
        "manufacturing.ron",
        "crafting/tools.ron",
        "vehicles/kits.ron",
        "printing/made_how.ron",
        "printing/put_together.ron",
    ] {
        assert!(report.files.iter().any(|f| f == rel), "{rel} is read by the registry load but not in its set: {:?}", report.files);
    }
    assert!(report.folders.iter().any(|f| f == "quests"), "the quest folder is read whole");
    assert!(report.refused.is_empty(), "the shipped data reads in full: {:?}", report.refused);
}

/// Crafting's search finds a thing by its kind (2026-12-22): "weapon" lists every weapon and round the game
/// has and "armor" every piece of armor, whether it is forged, printed or put together, though a musket ball
/// or a cuirass says neither in its name. The website's twin is in scripts/tests/rock-web.test.js.
#[test]
fn a_search_by_kind_finds_every_weapon_and_piece_of_armor() {
    let (game, _) = load(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data"));
    let items = game.store.get::<ItemRegistry>("item_registry").expect("an item registry");
    let found = |word: &str| -> std::collections::HashSet<&str> {
        let rows = game.craft_recipes.iter().filter(|r| !r.choice && !r.takes_apart() && r.find.contains(word));
        rows.flat_map(|r| r.outputs.iter().map(|(id, _)| id.as_str())).collect()
    };
    let (weapons, armor) = (found("weapon"), found("armor"));
    let is_armor = |sub: &str| sub.ends_with("_armor");
    let mut missing: Vec<&str> = items.items.values()
        .filter(|i| i.category == "weapon" && !weapons.contains(i.id.as_str()) || is_armor(&i.subcategory) && !armor.contains(i.id.as_str()))
        .map(|i| i.id.as_str())
        .collect();
    missing.sort_unstable();
    assert!(missing.is_empty(), "{} that a search by kind does not find: {missing:?}", missing.len());
    assert!(weapons.contains("musket_ball_0") && armor.contains("cuirass_plate_0"), "the two named above");
    assert!(!armor.contains("musket_ball_0") && !weapons.contains("cuirass_plate_0"), "and the search tells one kind from the other");
}
