//! The home live (hot reload rung 3, 2026-12-12): a saved design, ship file or machine file is read
//! against the home in the world; what differs comes back to be rebuilt, a save of what the home
//! already is rebuilds nothing, and a file that cannot be used refuses the rebuild with its words
//! and is never moved aside. Each test works in a data folder of its own (`test_temp`), never the
//! real one (memory `feedback_tests_never_touch_real_data`), started from the copies built into
//! the exe.

use super::*;
use humanity_core::embedded_data::{HOME_HOMESTEAD_RON, MACHINES_CATALOG_RON, MACHINES_HOME_CELL_RON};
// The data files a test writes come from the copies built into the exe (the shipped home), never
// the repo's data/, which another session may be editing; the generated ship's own files (not
// built into the exe) are copied from the repo's data/ship/.

/// A data folder holding the generated ship's files, the homestead, its household's machines and
/// the machine catalog, and the home as a world load builds it from them: the ship with the home
/// on its default plot, and the machines.
fn start() -> (humanity_core::test_temp::TempPath, ShipStructure, MachineHome, HomeFiles) {
    let root = humanity_core::test_temp::dir("home_reload");
    let data = root.join("data");
    humanity_ship::ring_plots::copy_world_ship_files(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data"), &data).expect("copy the generated ship's files");
    for (rel, text) in [
        ("homes/homestead.ron", HOME_HOMESTEAD_RON),
        ("machines/home_cell.ron", MACHINES_HOME_CELL_RON),
        ("machines/catalog.ron", MACHINES_CATALOG_RON),
    ] {
        write(&data, rel, text);
    }
    let ship = ShipStructure::load_and_assemble(&data, None).expect("the shipped home goes on its plot");
    let machines = humanity_systems::grow_machines::load_home(&data.join("machines/home_cell.ron")).expect("the shipped machines load");
    let files = HomeFiles::of(&ship, Some("machines/home_cell.ron".to_string()), Some(&machines)).expect("an assembled home has files");
    (root, ship, machines, files)
}

fn write(data: &Path, rel: &str, text: &str) {
    let path = data.join(rel);
    std::fs::create_dir_all(path.parent().expect("a parent")).expect("make the folder");
    std::fs::write(&path, text).expect("write the file");
}

fn changed(rels: &[&str]) -> BTreeSet<String> {
    rels.iter().map(|r| r.to_string()).collect()
}

/// The live home's design, changed by `edit` and saved over its file, as an editor would. The
/// tests change the parsed design rather than its text, so they hold whatever the shipped
/// homestead holds this week.
fn save_design(data: &Path, files: &HomeFiles, ship: &ShipStructure, edit: impl FnOnce(&mut HomeDesign)) -> HomeDesign {
    let mut design = ship.home_design().expect("a home");
    edit(&mut design);
    design.save(&data.join(&files.design)).expect("save the design");
    design
}

/// The household's machines with their first row moved 1 m west, saved over its file. Returns
/// that row's id and its new offset.
fn save_moved_machine(data: &Path) -> (String, (f32, f32, f32)) {
    let mut home: MachineHome = ron::from_str(MACHINES_HOME_CELL_RON).expect("the shipped machines parse");
    let row = home.instances.first_mut().expect("the shipped household has a machine");
    row.offset.0 -= 1.0;
    let moved = (row.id.clone(), row.offset);
    let text = ron::ser::to_string_pretty(&home, ron::ser::PrettyConfig::default()).expect("the machines write");
    write(data, "machines/home_cell.ron", &text);
    moved
}

/// The files are the ones the home was built from, named as the watcher names them.
///
/// Seen red 2026-12-14 with the catalog left out of `HomeFiles` (`catalog: None`): "the catalog
/// beside the household's file" failed.
#[test]
fn the_files_are_the_design_the_ship_and_the_household() {
    let (_root, _ship, _machines, files) = start();
    assert_eq!(files.design, "homes/homestead.ron");
    assert_eq!(files.ship, "ship/shared_places.ron");
    assert_eq!(files.machines.as_deref(), Some("machines/home_cell.ron"));
    let named: MachineHome = ron::from_str(MACHINES_HOME_CELL_RON).expect("the shipped machines parse");
    let ship_machines = named.ship_machines.as_ref().map(|f| format!("machines/{f}"));
    assert_eq!(files.ship_machines, ship_machines, "the ship machines the household names");
    assert_eq!(files.catalog.as_deref(), Some("machines/catalog.ron"), "the catalog beside the household's file");
    for rel in ["homes/homestead.ron", "ship/shared_places.ron", "ship/homes.ron", "machines/home_cell.ron", "machines/catalog.ron", "homes\\homestead.ron"] {
        assert!(files.covers(rel), "{rel} is a file of the home");
    }
    // machines/ship.ron is a file of the home: the household names it (`ship_machines`). Another
    // household's file is not.
    for rel in ["items.csv", "homes/apartment.ron", "machines/home.ron", "ship/looks.ron"] {
        assert!(!files.covers(rel), "{rel} is not");
    }
}

/// A saved design comes back as the ship to rebuild, on the same plot, with the edit in it.
///
/// Seen red 2026-12-12 with the design never read (`design` always None): "the saved design comes
/// back to be rebuilt" failed.
#[test]
fn a_saved_design_comes_back_as_the_ship_to_rebuild() {
    let (root, ship, machines, files) = start();
    let data = root.join("data");
    let edited = save_design(&data, &files, &ship, |d| d.body.shell_material += 1);
    let saved = read_saved(&data, &files, &changed(&["homes/homestead.ron"]), &ship, Some(&machines)).expect("the saved design reads");
    let new = saved.ship.expect("the saved design comes back to be rebuilt");
    assert_eq!(new.home_design().expect("a home").body.shell_material, edited.body.shell_material, "with the edit in it");
    assert_eq!(new.home_plot().map(|p| p.id.clone()), ship.home_plot().map(|p| p.id.clone()), "on the plot it stood on");
    assert!(saved.machines.is_none(), "the machines were not saved");
}

/// A save of what the home already is (the build editor's own Save, which writes the design back
/// in its own layout) rebuilds nothing.
///
/// Seen red 2026-12-12 with `same` always false: "a save of what the home already is rebuilds
/// nothing" failed.
#[test]
fn a_save_of_what_the_home_already_is_rebuilds_nothing() {
    let (root, ship, machines, files) = start();
    let data = root.join("data");
    ship.home_design().expect("a home").save(&data.join(&files.design)).expect("the editor's save");
    let saved = read_saved(&data, &files, &changed(&["homes/homestead.ron", "ship/shared_places.ron", "machines/home_cell.ron"]), &ship, Some(&machines))
        .expect("the files read");
    assert!(saved.ship.is_none() && saved.machines.is_none(), "a save of what the home already is rebuilds nothing");
}

/// A design caught half-written does not parse: refused with its words (the line and column), and
/// the file stays where it is, never moved aside the way the start-up loader moves a broken file.
///
/// Seen red 2026-12-12 with the design read through `HomeDesign::load`: "the file stays where it
/// is" failed (the start-up loader had moved it aside).
#[test]
fn a_design_that_does_not_parse_is_refused_and_stays_where_it_is() {
    let (root, ship, machines, files) = start();
    let data = root.join("data");
    let half = &HOME_HOMESTEAD_RON[..HOME_HOMESTEAD_RON.len() / 2];
    write(&data, &files.design, half);
    let problems = read_saved(&data, &files, &changed(&["homes/homestead.ron"]), &ship, Some(&machines)).expect_err("half a file does not read");
    assert!(data.join(&files.design).is_file(), "the file stays where it is");
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].0, "homes/homestead.ron");
    assert!(problems[0].1.starts_with("failed to parse"), "the reason says so: {}", problems[0].1);
}

/// A design that reads but no longer goes on its plot (grown past it) is refused, and says why.
#[test]
fn a_design_that_no_longer_fits_its_plot_is_refused() {
    let (root, ship, machines, files) = start();
    let data = root.join("data");
    save_design(&data, &files, &ship, |d| d.body.width = 9_000.0);
    let problems = read_saved(&data, &files, &changed(&["homes/homestead.ron"]), &ship, Some(&machines)).expect_err("a home bigger than its plot");
    assert_eq!(problems[0].0, "homes/homestead.ron");
    assert!(problems[0].1.contains("does not go on plot"), "the reason names the plot: {}", problems[0].1);
}

/// A saved machine file comes back as the machines to rebuild, with the edit in them; and a machine
/// file that does not parse refuses the rebuild, even when the design beside it reads.
///
/// Seen red 2026-12-12 with the machine file's own parse not counted: "the reason is the parse,
/// with its line" failed with "did not load (see game.log)", words that send a person to a log.
#[test]
fn a_saved_machine_file_comes_back_and_a_broken_one_refuses_everything() {
    let (root, ship, machines, files) = start();
    let data = root.join("data");
    let (id, offset) = save_moved_machine(&data);
    let saved = read_saved(&data, &files, &changed(&["machines/home_cell.ron"]), &ship, Some(&machines)).expect("the machines read");
    let home = saved.machines.expect("the saved machines come back to be rebuilt");
    let row = home.instances.iter().find(|i| i.id == id).expect("the moved row");
    assert_eq!(row.offset, offset, "with the edit in them");
    assert!(saved.ship.is_none(), "the structure was not saved");

    write(&data, "machines/home_cell.ron", &MACHINES_HOME_CELL_RON[..MACHINES_HOME_CELL_RON.len() / 3]);
    save_design(&data, &files, &ship, |d| d.body.shell_material += 1);
    let problems = read_saved(&data, &files, &changed(&["homes/homestead.ron", "machines/home_cell.ron"]), &ship, Some(&machines))
        .expect_err("a machine file that does not parse refuses everything");
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].0, "machines/home_cell.ron");
    assert!(problems[0].1.starts_with("failed to parse"), "the reason is the parse, with its line: {}", problems[0].1);
}

/// The shipped catalog with every type's colour changed, as an editor would save it.
fn changed_catalog_text() -> String {
    let mut catalog = humanity_ship::machines::MachineCatalog::parse(MACHINES_CATALOG_RON).expect("the shipped catalog parses");
    for def in catalog.machines.values_mut().chain(catalog.furniture.values_mut()) {
        def.color = (0.125, 0.5, 0.75);
    }
    ron::ser::to_string_pretty(&catalog, ron::ser::PrettyConfig::default()).expect("the catalog writes")
}

/// A saved catalog comes back as the machines to rebuild, since every machine and piece of
/// furniture the household places is defined there, though the household's own file is unchanged.
///
/// Seen red 2026-12-14 with the catalog compared only through the household's file (`same(&home,
/// now)` alone, the catalog being `serde(skip)`): "a saved catalog comes back as the machines"
/// failed.
#[test]
fn a_saved_catalog_comes_back_as_the_machines() {
    let (root, ship, machines, files) = start();
    let data = root.join("data");
    write(&data, "machines/catalog.ron", &changed_catalog_text());
    let saved = read_saved(&data, &files, &changed(&["machines/catalog.ron"]), &ship, Some(&machines));
    let saved = saved.unwrap_or_else(|why| panic!("the saved catalog is used: {why:?}"));
    assert!(saved.ship.is_none(), "the structure is not rebuilt for a catalog");
    let home = saved.machines.expect("a saved catalog comes back as the machines");
    assert!(home.catalog.values().any(|d| d.color == (0.125, 0.5, 0.75)), "with the saved types in it");
}

/// A half-saved catalog refuses the rebuild. Its own loader turns a catalog that does not parse
/// into an empty one, so loading the household through it would empty the home of its machines.
///
/// Seen red 2026-12-14 with the catalog left out of the strict parse: "the half-saved catalog is
/// refused" failed.
#[test]
fn a_half_saved_catalog_is_refused_and_the_machines_stay() {
    let (root, ship, machines, files) = start();
    let data = root.join("data");
    let text = changed_catalog_text();
    write(&data, "machines/catalog.ron", &text[..text.len() / 2]);
    let refused = read_saved(&data, &files, &changed(&["machines/catalog.ron"]), &ship, Some(&machines)).expect_err("the half-saved catalog is refused");
    assert!(
        refused.iter().any(|(rel, why)| rel == "machines/catalog.ron" && why.starts_with("failed to parse")),
        "the reason names the catalog and its parse: {refused:?}"
    );
}

/// The saves wait where the files are not the home, or while the build editor is open, each with
/// its own words; the shared world first, then a home of your own, then the editor.
#[test]
fn the_saves_wait_where_the_files_are_not_the_home() {
    assert_eq!(waits(false, false, true), None, "offline, files are the home, no editor: rebuild");
    assert_eq!(waits(true, false, true), Some("home_reload.wait_shared"));
    assert_eq!(waits(false, false, false), Some("home_reload.wait_own_home"));
    assert_eq!(waits(false, true, true), Some("home_reload.wait_editor"));
    assert_eq!(waits(true, true, false), Some("home_reload.wait_shared"), "the shared world is said first");
    for key in ["home_reload.wait_shared", "home_reload.wait_own_home", "home_reload.wait_editor", "home_reload.rebuilt_toast"] {
        assert_ne!(humanity_core::i18n::t(key), key, "{key} has its words in en.json");
    }
}

/// A save is read once the home's files have gone unreported for the settle time; a save to another
/// file asks for nothing.
#[test]
fn a_save_settles_before_it_is_read() {
    let (_root, _ship, _machines, files) = start();
    let mut reload = HomeReload::default();
    let settle = crate::engine::registry_reload::SETTLE;
    let t0 = Instant::now();
    reload.note(&files, &["items.csv".to_string()], t0);
    assert!(!reload.due(t0 + settle * 2), "a file of no home asks for nothing");
    reload.note(&files, &["homes/homestead.ron".to_string()], t0);
    assert!(!reload.due(t0), "not while the save may still be being written");
    reload.note(&files, &["machines/home_cell.ron".to_string()], t0 + settle / 2);
    assert!(!reload.due(t0 + settle), "a second save starts the wait again");
    assert!(reload.due(t0 + settle / 2 + settle));
}

/// THE OFFLINE CHECK (`just validate-data`, 2026-12-12): every home design in the repo's data/homes/
/// reads and goes on the ship file's plot of its kind, the ship file reads, and every machine file
/// in data/machines/ reads, each through the same non-destructive readers the live rebuild uses (so
/// nothing is ever moved aside). An AI building the home by editing these files checks its work
/// here when no game is running; the running game says the same words when it refuses a save.
///
/// Seen red 2026-12-12 with data/machines/cabin.ron cut short: "home files that the game would
/// refuse: machines/cabin.ron: failed to parse: 56:19-56:20: Expected string". And red for real on
/// 2026-12-14, when the catalog landed and was read as a household's file: "machines/catalog.ron:
/// failed to parse: 3365:1: Unexpected missing field named `instances` in `MachineHome`".
#[test]
fn the_repo_home_files_read_and_fit() {
    let data = Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let mut problems: Vec<String> = Vec::new();
    // The ship the homes go on: generated from data/ship/ and its shared places, as a world load
    // makes it.
    let ship = match ShipStructure::load_ship_file(&data) {
        Ok(s) => Some(s),
        Err(why) => {
            problems.push(format!("{}: {why}", humanity_ship::ring_plots::SHARED_PLACES_FILE));
            None
        }
    };
    let mut designs = 0;
    for entry in std::fs::read_dir(data.join(HOME_DESIGNS_DIR)).expect("data/homes") {
        let path = entry.expect("an entry").path();
        let Some(kind) = path.file_stem().and_then(|s| s.to_str()) else { continue };
        // The files there that are no home design: the starts, the houses' finishes, how greenhouses are built, what a
        // stone wall is laid of, the benches of the parks, which tanks and pipes are clear, the rooms two homes share and what grows in the example home.
        if path.extension().and_then(|e| e.to_str()) != Some("ron") || ["starts", "finishes", "greenhouses", "stones", "woodwork", "clear_vessels", "joined", "example"].contains(&kind) {
            continue;
        }
        designs += 1;
        let rel = format!("{HOME_DESIGNS_DIR}/{kind}.ron");
        let text = std::fs::read_to_string(&path).expect("a home design");
        let design = match HomeDesign::parse(&text, kind) {
            Ok(d) => d,
            Err(why) => {
                problems.push(format!("{rel}: {why}"));
                continue;
            }
        };
        let Some(ship) = &ship else { continue };
        match ship.default_plot_of_kind(kind) {
            Some(plot) => {
                if let Err(why) = ship.ship_file().assemble(design, &plot) {
                    problems.push(format!("{rel}: does not go on plot {plot}: {why}"));
                }
            }
            None => problems.push(format!("{rel}: the ship file has no {kind} plot to put it on")),
        }
    }
    let mut machine_files = 0;
    for entry in std::fs::read_dir(data.join("machines")).expect("data/machines") {
        let path = entry.expect("an entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("ron") {
            continue;
        }
        machine_files += 1;
        let text = std::fs::read_to_string(&path).expect("a machine file");
        let name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
        // The catalog is its own shape (every type, once); the rest are households' files.
        let parsed = if name == humanity_ship::machines::catalog::CATALOG_FILE {
            humanity_ship::machines::MachineCatalog::parse(&text).map(|_| ())
        } else {
            ron::from_str::<MachineHome>(&text).map(|_| ()).map_err(|e| e.to_string())
        };
        if let Err(e) = parsed {
            problems.push(format!("machines/{name}: failed to parse: {e}"));
        }
    }
    assert!(designs >= 1 && machine_files >= 3, "found {designs} home designs and {machine_files} machine files: the folders moved?");
    assert!(problems.is_empty(), "home files that the game would refuse:\n  {}", problems.join("\n  "));
}

/// THE SHIP'S FAILURE IS SAID WHERE THE PLAYER LOOKS (2026-12-19): a data folder whose
/// ship/drums.ron has a field this version does not know (on 2026-12-18 the operator's exe read a
/// drums.ron one landing newer, with `skin`) does not assemble, and the world entry's fallback
/// (`tell_ship_not_assembled`, called from engine/world_sim.rs `build`) puts up an error toast
/// naming the file, its line and the parser's words, with the line that an update will fix a newer
/// file, and keeps the same words on the build editor's page.
#[test]
fn a_ship_file_with_a_field_this_version_does_not_know_puts_the_notice_up() {
    use humanity_core::i18n::{t, tf};
    use humanity_ship::drums::DRUMS_FILE;
    let root = humanity_core::test_temp::dir("ship_notice");
    let data = root.join("data");
    humanity_ship::ring_plots::copy_world_ship_files(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data"), &data).expect("copy the generated ship's files");
    let drums = std::fs::read_to_string(data.join(DRUMS_FILE)).expect("drums.ron");
    // A field no version has, in one of the file's materials rows (a RoleMaterial, where the
    // operator's `skin` was).
    let row = "(role: \"hull\", material: \"hull\")";
    let at = drums.find(row).expect("drums.ron's hull row: the test adds its unknown field there");
    let line = drums[..at].matches('\n').count() + 1;
    write(&data, DRUMS_FILE, &drums.replacen(row, "(role: \"hull\", material: \"hull\", wobble: 1.0)", 1));
    let why = ShipStructure::load_ship_file(&data).expect_err("a field this version does not know");

    let mut gui = crate::gui::GuiState::default();
    tell_ship_not_assembled(&mut gui, &why);
    assert_eq!(gui.shell.pending_toasts.len(), 1, "one toast: {:?}", gui.shell.pending_toasts.iter().map(|(w, _)| w).collect::<Vec<_>>());
    let (said, kind) = gui.shell.pending_toasts[0].clone();
    println!("the notice: {said}"); // the words as the player reads them (run with --nocapture)
    assert!(kind == crate::gui::ToastKind::Error, "an error toast: {said}");
    let place = tf("home_reload.file_line", &[("file", &DRUMS_FILE), ("line", &line)]);
    assert!(said.contains(&place), "the toast names the file and its line ({place}): {said}");
    assert!(said.contains("wobble"), "the toast gives the parser's words: {said}");
    assert!(!said.contains("{{"), "every blank in the words is filled: {said}");
    assert!(said.contains(t("home_reload.newer_data")), "the toast says an update will fix a newer file: {said}");
    assert_eq!(gui.build.construction_save_note, said, "the build editor's page keeps the same words");

    // A ship refused for another reason says nothing about an update.
    let other = ship_not_assembled_line("ship/drums.ron: patches.grid 1 is not 2 to 64");
    assert!(other.contains("ship/drums.ron: patches.grid 1 is not 2 to 64"), "{other}");
    assert!(!other.contains(t("home_reload.newer_data")), "{other}");
}

/// AN ERROR TOAST STAYS UP TO BE READ (2026-12-19): a toast that names a file and a parser's words
/// (the ship's failure above, a refused hot reload) lives as long as a notice, not the 2.6 s of a
/// confirmation, which a sentence of parser words outlasts.
#[test]
fn an_error_toast_stays_up_as_long_as_a_notice() {
    use crate::gui::{ToastKind, NOTICE_LIFE, TOAST_LIFE};
    let mut gui = crate::gui::GuiState::default();
    gui.toast("Saved", ToastKind::Success, 0.0);
    gui.toast("ship/drums.ron, line 75: Unexpected field named `wobble`", ToastKind::Error, 0.0);
    let life = |text: &str| gui.shell.toasts.iter().find(|t| t.text.starts_with(text)).map(|t| t.life);
    assert_eq!(life("Saved"), Some(TOAST_LIFE), "a confirmation stays short");
    assert_eq!(life("ship/drums.ron"), Some(NOTICE_LIFE), "an error toast stays up as long as a notice");
}
