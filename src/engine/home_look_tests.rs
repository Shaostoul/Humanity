//! Looking round a copy of a home: what stands there, that nothing of it is kept, and that you come back to your own.

use super::*;
use crate::config::{stands_the_default_home, PlayMode};
use crate::engine::save_slot::{slot_ready, wanted};
use humanity_ship::ship_structure::ShipStructure;
use humanity_systems::persistence::live_save::{set_active_home, ActiveHome};

fn data() -> PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// Your own home on a server, left for the example home.
fn looking() -> GuiState {
    let mut gui = GuiState::default();
    let starts = Starts::load(&data());
    let own = SaveSlot::Server { server: "https://a.example".into(), identity: "ab".repeat(32) };
    gui.player.save_slot = own.clone();
    gui.player.launcher_last_world = "server:here".into();
    let save = fresh_save(&data(), &starts, "homestead", "", "https://a.example", &Look { name: "Ada".into(), ..Default::default() });
    let back = Back { slot: own, save, at: glam::Vec3::new(1.0, 2.0, 3.0), pairing: "server:here".into(), solo: false };
    gui.homes.look.now = Some(Looking { copy: example(&data()).expect("the example can be shown"), n: 1, back });
    gui.world_people.copresence_solo = true;
    gui
}

/// THE EXAMPLE HOME IS WHOLE, AND THE VISITOR BRINGS NOTHING BUT THEIR LOOK: its house and machines stand, everything that
/// grows in it grows, every door is open, and the visitor's hands and errands are empty.
#[test]
fn the_example_home_stands_whole_and_the_visitor_brings_only_their_look() {
    let gui = looking();
    let slot = gui.homes.look.slot().expect("a copy is looked round");
    let look = Look { name: "Ada".into(), ..Default::default() };
    let (save, path) = held(&gui, Path::new("saves"), &data(), &slot, &look).expect("the copy's world");
    let home = save.home.as_ref().expect("the copy's home");
    assert!(home.design.body.has_a_house() && !home.machines.instances.is_empty() && !save.crops.is_empty(), "an empty home");
    assert!(home.design.body.walls.iter().flat_map(|w| &w.openings).all(|o| !o.is_locked()), "a door is locked");
    // Every bed and every tower of the example is planted (data/homes/example.ron): no place of any is left bare.
    let household = humanity_ship::machines::home_ron_path(&data(), "homestead", "");
    let food = humanity_systems::grow_machines::GrowFoodModel::load(&data()).expect("the plants load");
    let placed = humanity_systems::grow_machines::load_home(&household).expect("the household").all_instances();
    let bare = |id: &str, places: usize| save.crops.iter().filter(|c| c.tower_id.as_deref() == Some(id)).count() != places;
    let bare: Vec<&String> = placed.iter().filter(|m| m.zone.starts_with("home") && bare(&m.id, food.places(&m.machine).len())).map(|m| &m.id).collect();
    assert!(bare.is_empty(), "nothing grows, or not everywhere, in {bare:?}");
    assert!(save.inventory.is_empty() && save.placed_items.as_ref().is_some_and(|p| p.is_empty()), "things came along");
    assert!(save.quests.as_ref().is_some_and(|q| q.active_quests.is_empty()), "an errand came along");
    assert_eq!((save.character_name.as_str(), save.server.as_str()), ("Ada", ""));
    assert!(!path.exists());
    // And its house goes on the ship.
    let ship = ShipStructure::load_ship_file(&data()).expect("the ship");
    let plot = ship.default_plot_of_kind(&home.design.kind).expect("a plot for it");
    ship.assemble(home.design.clone(), &plot).expect("the example goes on a plot");
}

/// NOTHING DONE IN A COPY IS WRITTEN: with a copy live, a save writes no file.
///
/// The same call with your own home live does write one, so the check can fail.
#[test]
fn a_copy_looked_round_is_never_written() {
    let dir = std::env::temp_dir().join(format!("hos_home_look_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut world = hecs::World::new();
    crate::save_load::spawn_player_of_start(&mut world, Starts::load(&data()).default_start());
    let store = humanity_core::hot_reload::data_store::DataStore::new();
    let mut written = |slot: SaveSlot| {
        let path = slot_path(&dir, &slot);
        set_active_home(ActiveHome { slot, path: path.clone(), ..ActiveHome::offline() });
        crate::save_load::save_active_home(&mut world, &[], &store, true, None);
        path.exists()
    };
    assert!(!written(SaveSlot::Shown { n: 7 }), "a copy was written to disk");
    assert!(written(SaveSlot::Offline), "your own home was not");
    set_active_home(ActiveHome::offline());
    let _ = std::fs::remove_dir_all(&dir);
}

/// WHILE YOU LOOK, the copy goes before the world picked, the shared world is not joined, and nothing built there is the
/// home everyone starts with, in the Dev mode too. Back again, your own world is the one you left, as you left it.
#[test]
fn a_copy_goes_before_your_own_world_until_you_go_back() {
    let mut gui = looking();
    let own = gui.player.save_slot.clone();
    gui.prefs.settings.play_mode = PlayMode::Dev;
    gui.prefs.settings.dev_own_home = false;
    assert!(stands_the_default_home(&gui));
    let shown = SaveSlot::Shown { n: 1 };
    assert_eq!(wanted(&gui), shown);
    gui.player.save_slot = shown.clone(); // the copy stands
    assert!(!slot_ready(&gui), "the shared world would be joined from a copy");
    assert!(!stands_the_default_home(&gui) && !crate::config::authors_data_files(&gui), "building in a copy would write the shared home");

    leave(&mut gui, false);
    assert_eq!(wanted(&gui), shown, "it ended by itself");
    leave(&mut gui, true);
    assert!(gui.homes.look.slot().is_none() && !gui.world_people.copresence_solo, "you left the shared world for good");
    let (save, _) = held(&gui, Path::new("saves"), &data(), &own, &Look::default()).expect("the world you left");
    assert_eq!((save.server.as_str(), save.character_name.as_str()), ("https://a.example", "Ada"));
    assert!(held(&gui, Path::new("saves"), &data(), &SaveSlot::Offline, &Look::default()).is_none(), "another world is read from disk");

    // Another world picked while looking: out of the copy into that one, never back into the first.
    let mut gui = looking();
    gui.player.launcher_last_world = "home:Mine".into();
    leave(&mut gui, false);
    assert!(gui.homes.look.now.is_none() && gui.homes.look.returning.is_none() && gui.world_people.copresence_solo);
}

/// THE COPY DOES NOT SAY WHERE THE HOME IS: the same house on two plots of the ship, one across the ring from the other,
/// makes the same copy to the byte, and neither plot's name is in it.
#[test]
fn the_same_home_on_two_plots_makes_the_same_copy() {
    let ship = ShipStructure::load_ship_file(&data()).expect("the ship");
    let design = HomeDesign::built_in("homestead").expect("the homestead");
    let kind = design.kind.clone();
    let homes: Vec<&str> = ship.plots.iter().filter(|p| p.kind == kind).map(|p| p.id.as_str()).collect();
    let (here, there) = (homes[0].to_string(), homes[homes.len() / 2].to_string());
    let starts = Starts::load(&data());
    let start = starts.default_start();
    let path = humanity_ship::machines::home_ron_path(&data(), &start.id, &start.households[0].id);
    let machines = humanity_systems::grow_machines::load_home(&path).expect("the household");
    let copy = |plot: &str| {
        let ship = ship.clone().assemble(design.clone(), plot).expect("it goes on the plot");
        let home = crate::engine::own_home::capture(Some(&ship), Some(&machines)).expect("a home stands there");
        String::from_utf8(HomeCopy::of("", &start.id, &home, &[]).expect("a copy").to_bytes()).unwrap()
    };
    let (one, two) = (copy(&here), copy(&there));
    assert_eq!(one, two, "the copy tells {here} from {there}");
    assert!(!one.contains(&here) && !one.contains(&there));
}
