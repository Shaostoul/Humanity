//! ONE FILE THAT DOES NOT READ NEVER EMPTIES THE HOME (BUG-673, 2026-12-22). On that day the exe read
//! a machine catalog one release newer than itself: the catalog came back empty, and with it went
//! every bed, crop, lamp fitting and machine of the home, with nothing on the screen. A typo made in
//! Notepad does the same. Each loader below reads a folder where its file has one stray character at
//! its end, and must give what the shipped file gives.

use std::path::Path;

use humanity_core::test_log::capture;

use crate::gardens::GardenPlan;
use crate::home_variety::{Finishes, Recipe};
use crate::machines::catalog::MachineCatalog;
use crate::machines::MachineHome;
use crate::room_types::RoomTypeRegistry;

fn shipped() -> &'static Path {
    Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data"))
}

/// A data folder with `files` as shipped, but for the slip at the end of each.
fn slipped(files: &[&str]) -> humanity_core::test_temp::TempPath {
    let dir = humanity_core::test_temp::dir("unread_file");
    for rel in files {
        let path = dir.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, std::fs::read_to_string(shipped().join(rel)).unwrap() + "\n@").unwrap();
    }
    dir
}

fn same<T: std::fmt::Debug>(what: &str, slipped: T, shipped: T) {
    let (slipped, shipped) = (format!("{slipped:?}"), format!("{shipped:?}"));
    assert!(slipped == shipped, "{what}: with a slip in its file it is not the shipped one ({} characters against {})", slipped.len(), shipped.len());
}

/// Seen red 2026-12-22 with `MachineCatalog::load` giving its default on a file that does not parse,
/// as it did: "the catalog: with a slip in its file it is not the shipped one (46 characters against
/// 114670)".
#[test]
fn the_machines_stay_when_their_files_do_not_read() {
    let files = ["machines/catalog.ron", "machines/home_cell.ron", "machines/ship.ron"];
    let dir = slipped(&files);
    same("the catalog", MachineCatalog::load(Some(&dir.join("machines"))), MachineCatalog::load(Some(&shipped().join("machines"))));
    let home = |data: &Path| MachineHome::load(&data.join("machines/home_cell.ron")).expect("the household loads");
    same("the household and the ship's machines", home(&dir), home(shipped()));
}

/// Seen red 2026-12-22 with `GardenPlan::load` giving none for a plan that does not parse: "the
/// garden plans: with a slip in its file it is not the shipped one".
#[test]
fn the_gardens_the_homes_and_the_rooms_stay_when_their_files_do_not_read() {
    let plans: Vec<String> = GardenPlan::load_all(shipped()).into_iter().map(|(id, _)| format!("homes/gardens/{id}.ron")).collect();
    assert!(plans.len() > 5, "the shipped plans: {plans:?}");
    let mut files: Vec<&str> = plans.iter().map(String::as_str).collect();
    files.extend(["homes/variety/homestead.ron", "homes/finishes.ron", "homes/stones.ron", "ship/lawns.ron", "homes/greenhouses.ron", "homes/joined.ron", "rooms.ron", "rooms/room_actions.ron"]);
    let dir = slipped(&files);
    same("the garden plans", GardenPlan::load_all(&dir), GardenPlan::load_all(shipped()));
    same("the recipe of homesteads", Recipe::load(&dir, "homestead"), Recipe::load(shipped(), "homestead"));
    same("the houses' finishes", Finishes::load(&dir), Finishes::load(shipped()));
    same("how the greenhouses are built", crate::greenhouse::Builds::load(&dir), crate::greenhouse::Builds::load(shipped()));
    same("the lawns", crate::lawns::Lawns::load(&dir), crate::lawns::Lawns::load(shipped()));
    same("the rooms homes share", crate::joined::Joined::load(&dir), crate::joined::Joined::load(shipped()));
    let rooms = |data: &Path| {
        let r = RoomTypeRegistry::load(data);
        let mut names: Vec<String> = r.types.into_keys().chain(r.actions.into_keys()).collect();
        names.sort();
        names
    };
    same("the rooms and what is done in them", rooms(&dir), rooms(shipped()));
}

/// A plan or a recipe taken out of the folder is taken out of the ship: only a file that is there and
/// does not read has the built-in copy stand in for it. And a person's own plan, which the exe has no
/// copy of, is left out.
///
/// Seen red 2026-12-22 with `GardenPlan::load` not looking whether the file is there: "a plan taken
/// out stays out".
#[test]
fn a_plan_taken_out_stays_out_and_a_mods_own_broken_plan_is_left_out() {
    let dir = slipped(&["homes/gardens/orchard.ron"]);
    let own = dir.join("homes/gardens/zz_my_own_garden.ron");
    std::fs::write(own, "(name: \"Mine\", oops").unwrap();
    let ids: Vec<String> = GardenPlan::load_all(&dir).into_iter().map(|(id, _)| id).collect();
    assert_eq!(ids, ["orchard"], "a plan taken out stays out, and so does one nothing can read");
    assert!(GardenPlan::load(&dir, "kitchen_garden").is_none() && Recipe::load(&dir, "homestead").is_none(), "a plan taken out stays out");
}

/// THE LOG SAYS IT ONCE, HOWEVER OFTEN THE FILE IS READ: on 2026-12-22 the gardens read the broken
/// catalog on every frame, and game.log took 22,446 copies of one warning in two and a half minutes.
///
/// Seen red 2026-12-22 with `first_said` answering yes to every read: "said once: 50 lines".
#[test]
fn a_catalog_read_every_frame_is_said_once() {
    let dir = slipped(&["machines/catalog.ron"]);
    let ((), lines) = capture(|| (0..50).for_each(|_| assert!(!MachineCatalog::load(Some(&dir.join("machines"))).machines.is_empty())));
    assert_eq!(lines.len(), 1, "said once: {} lines", lines.len());
    assert!(lines[0].contains("data/machines/catalog.ron") && lines[0].contains(humanity_core::embedded_data::BUILTIN_COPY_MARKER), "{}", lines[0]);
}

/// A machine file someone is halfway through editing is never written over: the machines in the game
/// are then the built-in copy's, and saving them would lose the edit (BUG-615's rule for a home's
/// design).
///
/// Seen red 2026-12-22 with `write_ron` not reading the file first: "a save over a file that does
/// not read is refused".
#[test]
fn a_save_never_writes_over_a_machine_file_that_does_not_read() {
    let dir = slipped(&["machines/home_cell.ron"]);
    let path = dir.join("machines/home_cell.ron");
    let before = std::fs::read_to_string(&path).unwrap();
    let home = MachineHome::load(&path).expect("the built-in copy");
    let e = home.save(&path).expect_err("a save over a file that does not read is refused");
    assert!(e.contains("home_cell.ron"), "the refusal names the file: {e}");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), before, "the file is as the person left it");
}
