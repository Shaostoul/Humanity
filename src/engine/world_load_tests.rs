//! What a home's start carries of the homestead's world (ship homes increment 6, lane 2A): the
//! herd and the wild spawns are spawned only for a start that lists them in data/homes/starts.ron
//! (`home_content`), and taken away for one that does not.

use super::*;
use humanity_core::hot_reload::data_store::DataStore;
use humanity_ship::starts::Starts;
use std::collections::HashMap;

fn repo_data() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// The registries the herd and the wilds are spawned from, as the world load has them
/// (engine/registries.rs): the creatures, the items, the starter herd's and the wilds' lists.
fn registries() -> DataStore {
    let root = repo_data();
    let read = |f: &str| std::fs::read(root.join(f)).unwrap_or_else(|e| panic!("{f}: {e}"));
    let mut data = DataStore::new();
    data.insert("creature_registry", humanity_systems::livestock::CreatureRegistry::from_csv(&read("creatures.csv")).unwrap());
    data.insert("item_registry", humanity_systems::inventory::ItemRegistry::from_csv(&read("items.csv")).unwrap());
    data.insert("livestock_spawn_list", humanity_systems::livestock::LivestockSpawnList::from_ron(&read("entities/livestock.ron")).unwrap());
    data.insert("wild_spawn_list", humanity_systems::livestock::WildSpawnList::from_ron(&read("entities/wild_spawns.ron")).unwrap());
    humanity_systems::livestock::register(&mut data);
    data
}

/// A CABIN HOME SPAWNS NONE OF THE HOMESTEAD'S WORLD (plan 3.7). The homestead's start carries its
/// herd, the wild spawns, the decoration plants, the showcase garden and the hologram
/// (`home_content` in data/homes/starts.ron); the Cabin's carries none of them: a cabin has no
/// fields to keep a herd near, and the wilds stand at fixed points of the homestead's acre. So the
/// world of a homestead save has its herd and its wilds, and the same spawns for a cabin save (a
/// swap into one, `refresh_home_content`, or a world load of one) leave no creature at all.
///
/// Seen red 2026-10-12 with `spawn_herd` ignoring `carries` (the herd spawned for every home, as
/// before increment 6): "a cabin home has the homestead's world: herd 7, wilds 0, creatures 7".
///
/// Since 2026-12-18 the one shipped start is the one-person Homestead on a cell of the generated
/// ship (the acre went with the seed ship, and the Cabin with it), so the home that carries all of it
/// and the one that carries none are lists made here. The shipped start carries its hens and nothing
/// else since 2026-12-22 (`the_homesteads_three_hens_live_in_their_run`, world_sim_tests.rs).
#[test]
fn a_home_that_carries_none_of_the_homesteads_world_spawns_none_of_it() {
    let starts = Starts::load(&repo_data());
    let all = vec![HomeContent::Herd, HomeContent::WildSpawns, HomeContent::Decorations, HomeContent::ShowcaseGarden, HomeContent::Hologram];
    let (homestead, cabin) = (all.clone(), Vec::<HomeContent>::new());
    assert_eq!(starts.default_start().home_content, vec![HomeContent::Herd], "the shipped start carries its hens and nothing else");
    let data = registries();
    // Every machine and every room the herd is placed at, standing in the home.
    let mut anchors: HashMap<String, Vec3> = HashMap::new();
    let mut rooms: Vec<humanity_ship::room_types::RoomBounds> = Vec::new();
    let mut heads = 0;
    for a in &data.get::<humanity_systems::livestock::LivestockSpawnList>("livestock_spawn_list").expect("the herd's list").animals {
        heads += a.count as usize;
        match &a.at {
            humanity_systems::livestock::HerdPlace::Machine(id) => {
                anchors.insert(id.clone(), Vec3::new(20.0, 0.0, 30.0));
            }
            humanity_systems::livestock::HerdPlace::Room(id) => rooms.push(room(id)),
        }
    }
    let mut world = hecs::World::new();
    let herd = spawn_herd(&mut world, &data, &anchors, &rooms, homestead.contains(&HomeContent::Herd));
    let wilds = spawn_wilds(&mut world, &data, 0.0, homestead.contains(&HomeContent::WildSpawns));
    assert!(herd > 0 && herd == heads, "a homestead home has its whole herd: {herd} of {heads}");
    assert!(wilds > 0, "a homestead home has its wilds (the berry bushes, the wild flax, the clay pit)");
    // The cabin's: the same spawns take every one of them away and put none back.
    let herd = spawn_herd(&mut world, &data, &anchors, &rooms, cabin.contains(&HomeContent::Herd));
    let wilds = spawn_wilds(&mut world, &data, 0.0, cabin.contains(&HomeContent::WildSpawns));
    let creatures = world.query::<&humanity_core::ecs::components::Creature>().iter().count();
    assert_eq!(
        (herd, wilds, creatures),
        (0, 0, 0),
        "a cabin home has the homestead's world: herd {herd}, wilds {wilds}, creatures {creatures}"
    );
}

/// TWO KINDS THAT MAY NOT SHARE A HOUSE ARE NOT PUT IN ONE (ship-animals.md rung 1): ducks written into the hens'
/// run are left out, and the person is told why; in a room of their own they are let in; and a herd whose table
/// is not there is placed as it is written. Seen red 2026-12-22 with the rule taken out of `spawn_herd`:
/// "left: ["chicken", "chicken", "duck", "duck"]".
#[test]
fn a_kind_that_may_not_share_the_coop_is_left_out() {
    use humanity_systems::livestock::{HerdPlace, LivestockPlacement, LivestockSpawnList};
    let sharing = humanity_systems::animal_sharing::Sharing::parse(&std::fs::read_to_string(repo_data().join("livestock/sharing.ron")).unwrap()).unwrap();
    let row = |creature: &str, at: &str| LivestockPlacement { creature: creature.into(), count: 2, at: HerdPlace::Room(at.into()), spread: 1.0, tint: (1.0, 1.0, 1.0) };
    let rooms = [room("room-coop"), room("room-pond")];
    let live = |ducks_at: &str, table: bool| {
        let mut data = registries();
        data.insert("livestock_spawn_list", LivestockSpawnList { animals: vec![row("chicken", "room-coop"), row("duck", ducks_at)] });
        data.insert("player_notices", std::sync::Mutex::new(Vec::<String>::new()));
        if table {
            data.insert(humanity_systems::animal_sharing::DATA_KEY, sharing.clone());
        }
        let mut world = hecs::World::new();
        spawn_herd(&mut world, &data, &HashMap::new(), &rooms, true);
        let mut kinds: Vec<String> = world.query::<&humanity_core::ecs::components::Creature>().iter().map(|c| c.def_id.clone()).collect();
        kinds.sort();
        let said = data.get::<std::sync::Mutex<Vec<String>>>("player_notices").unwrap().lock().unwrap().join(" ");
        (kinds, said)
    };
    let (kinds, said) = live("room-coop", true);
    assert_eq!(kinds, ["chicken", "chicken"], "{said}");
    assert!(said.contains("Duck") && said.contains("chicken") && said.contains("bird flu"), "{said}");
    let both = ["chicken", "chicken", "duck", "duck"];
    assert_eq!(live("room-pond", true), (both.map(String::from).to_vec(), String::new()));
    assert_eq!(live("room-coop", false).0, both);
}

/// A room of a home's, 8 x 5 m, as the world load has it.
fn room(id: &str) -> humanity_ship::room_types::RoomBounds {
    humanity_ship::room_types::RoomBounds {
        id: id.into(),
        room_type: String::new(),
        min: Vec3::new(13.0, 0.0, 34.0),
        max: Vec3::new(21.0, 3.0, 39.0),
        display_name: String::new(),
        purpose: String::new(),
        actions: Vec::new(),
        action_pages: Vec::new(),
        access: String::new(),
        fill: None,
    }
}

/// A home on the ship's ventilation has no sealed air of its own: the old space goes and none
/// comes (`replace_home_air`), while a homestead's is made again at its own size.
#[test]
fn a_home_on_the_ships_air_has_no_air_space_of_its_own() {
    use humanity_systems::atmosphere::{EnclosedSpace, HomeAir};
    let mut world = hecs::World::new();
    replace_home_air(&mut world, true, 2_000.0, 14_685.0);
    let volumes: Vec<f32> = world.query::<(&HomeAir, &EnclosedSpace)>().iter().map(|(_, s)| s.volume_m3).collect();
    assert_eq!(volumes, vec![14_685.0], "a homestead has its own air, at its own size");
    replace_home_air(&mut world, false, 0.0, 19.5);
    assert_eq!(world.query::<&HomeAir>().iter().count(), 0, "a cabin keeps the homestead's air space");
}

/// HOSTILE WILDLIFE'S LEVELS (2026-11-11, data/gameplay/levels.json): Off spawns no predator at
/// all, Few fewer than Normal (one of each pack at least), Normal every pack whole; the peaceful
/// wilds (berry bushes, flax, clay) are the same at every level.
///
/// Seen red 2026-11-11 with the share ignored (any share above 0 spawning whole packs, the old
/// switch's On): "Few spawns fewer predators than Normal (3 against 3)".
#[test]
fn hostile_wildlife_off_few_and_normal() {
    // The shipped wilds hold no pack today (the wolves wait for the predator arc), so the test
    // brings back the file's own wolf row as a pack of three.
    let mut data = registries();
    let text = std::fs::read_to_string(repo_data().join("entities/wild_spawns.ron")).unwrap();
    let with_wolves = text.replacen(r#"// (creature: "wolf", count: 2,"#, r#"(creature: "wolf", count: 3,"#, 1);
    assert_ne!(with_wolves, text, "the wolf row is in the file");
    data.insert("wild_spawn_list", humanity_systems::livestock::WildSpawnList::from_ron(with_wolves.as_bytes()).unwrap());
    let count = |share: f32| {
        let mut world = hecs::World::new();
        let all = spawn_wilds(&mut world, &data, share, true);
        let hostile = world
            .query::<&humanity_core::ecs::components::AIBehavior>()
            .iter()
            .filter(|ai| matches!(ai.behavior_type.as_str(), "predator" | "aggressive"))
            .count();
        (all - hostile, hostile)
    };
    let (calm_off, off) = count(0.0);
    let (calm_few, few) = count(0.34);
    let (calm_normal, normal) = count(1.0);
    assert_eq!(off, 0, "Off spawns no predator");
    assert!(normal > 0, "Normal spawns the packs ({normal})");
    assert!(few > 0 && few < normal, "Few spawns fewer predators than Normal ({few} against {normal})");
    assert_eq!((calm_off, calm_few), (calm_normal, calm_normal), "the peaceful wilds are the same at every level");
}

/// THE REUSE SWITCH (2026-11-13): the orbit rings are worked out once per world entry with reuse
/// on, and again every second with it off. Seen red 2026-11-13 with the rings kept for the visit
/// whatever the switch said: "reuse off kept the orbit rings".
#[test]
fn with_reuse_off_the_orbit_rings_follow_the_clock() {
    assert!(orbit_paths_due(false, ORBIT_PATHS_REUSE_OFF_S), "reuse off kept the orbit rings");
    assert!(!orbit_paths_due(false, ORBIT_PATHS_REUSE_OFF_S * 0.5), "not every frame");
    assert!(!orbit_paths_due(true, f32::MAX), "reuse on: once per world entry");
}
