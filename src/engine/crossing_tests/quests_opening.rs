//! THE OPENING (2026-10-04): a new player's first ten minutes, as the quest
//! data in data/quests/getting_started.ron, played on the shipped data with
//! the real systems. "Check your vitals, eat, plant, craft a tool, send the
//! drone for iron, smelt it, build one thing, and end at your front door
//! looking out on the Commons" (the operator, docs/design/first-hour-audit-
//! 2026-10-04.md).
//!
//! Each new objective kind has its test against the system that reports it
//! (the food system for Eat, the farming system for Plant, the Avatar page
//! and the frame glue for View, the ship for the own front door), then the
//! walk through the whole opening, the HUD's 64 characters for every step of
//! every shipped quest, and a returning player who finished the old two-step
//! First Steps. Native only: it reads the starting kit and the tower designs
//! through the app's own loaders, and draws the Avatar page.
//!
//! Since the seed ship and its homes were deleted on 2026-12-18 (the operator's
//! "Yes, delete them"), the whole opening is walked in the frozen two-storey
//! homestead (crates/humanity-ship/src/test_homes.rs), whose households have
//! the workshop its steps use; the shipped Homestead's household
//! (data/machines/home_cell.ron) has no workbench or smelter, and the walk in
//! it is `the_shipped_start_walks_its_opening_in_its_own_home`, ignored until
//! it has.
//!
//! THE CABIN'S OPENING (2026-10-12, ship homes increment 6, lane 1G): each
//! start gives a new character its own opening (data/homes/starts.ron). The
//! Cabin's, Settling In, was walked here too, until the Cabin start went with
//! the seed ship on 2026-12-18; what it checked that still holds (a trip to
//! the mess hall nearest your door, a meal from its counter eaten, the
//! recreation room, home) is walked on a quest of the same shape written in
//! the test (`a_trip_to_the_mess_hall_walks_on_this_data`).

//!
//! AROUND THE SHIP COMES FIRST (2027-01-02, docs/design/first-hour-2027-01.md): the opening everybody is given is eight things one
//! does in the first town, home or no home (`everybody_walks_around_the_ship_first`), and finishing it starts First Steps.

use humanity_core::ecs::systems::System;
use humanity_systems::quests::*;
use humanity_core::ecs::components::{AsteroidBody, Controllable, StatusEffects, Transform, Vitals};
use humanity_ship::ship_structure::{HomeDesign, ShipStructure};
use humanity_ship::starts::Starts;
use humanity_systems::construction::{placement, BlueprintRegistry, BuildRequest, ConstructionSystem};
use humanity_systems::crafting::{CraftingSystem, RecipeRegistry};
use humanity_systems::farming::{FarmingSystem, PlantRegistry};
use humanity_systems::food::FoodSystem;
use humanity_systems::inventory::ItemRegistry;
use humanity_systems::mining::DroneSystem;
use humanity_systems::skills::SkillRegistry;
use glam::Vec3;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use humanity_core::hot_reload::data_store::DataStore;
use humanity_systems::inventory::Inventory;
use humanity_systems::quests::PLANT_EVENT;
use humanity_systems::quests::counted;
use std::collections::HashMap;

fn data_dir() -> PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn read(rel: &str) -> Vec<u8> {
    std::fs::read(data_dir().join(rel)).unwrap_or_else(|e| panic!("data/{rel}: {e}"))
}

/// The shipped quests, destinations and registries, and every channel the
/// opening's systems read, registered as lib.rs registers them.
fn opening_store() -> DataStore {
    let dir = data_dir();
    let mut data = DataStore::new();
    data.insert("quest_registry", QuestRegistry::from_ron_dir(&dir.join("quests")));
    data.insert("quest_destinations", DestinationList::from_ron(&read("entities/destinations.ron")).expect("destinations parse"));
    data.insert("item_registry", ItemRegistry::from_csv(&read("items.csv")).expect("items.csv"));
    data.insert("skill_registry", SkillRegistry::from_csv(&read("skills/skills.csv")).expect("skills.csv"));
    let tools = humanity_systems::crafting::tools::load(&dir);
    data.insert("recipe_registry", RecipeRegistry::from_csv(&read("recipes.csv")).expect("recipes.csv").with_tools(&tools));
    // The refinery at the speed a new player starts with (data/gameplay/levels.json, `making`).
    humanity_systems::refining::load_into(&mut data, &dir);
    let (level, faster) = ("simplified", crate::gui::gameplay_levels::number_of("making", "simplified").expect("levels.json has the machine speed"));
    humanity_systems::refining::set_pace(&mut data, humanity_systems::refining::Pace::from_level(level, faster).expect("a pace"));
    data.insert(humanity_systems::refining::KEPT_KEY, Mutex::new(humanity_systems::refining::Kept::default()));
    data.insert("blueprint_registry", BlueprintRegistry::from_ron(&read("blueprints/basic.ron")).expect("basic.ron"));
    data.insert("plant_registry", PlantRegistry::from_csv(&read("plants.csv")).expect("plants.csv"));
    data.insert(
        "status_effect_registry",
        humanity_systems::status_effects::StatusEffectRegistry::from_csv(&read("status_effects.csv")).expect("status_effects.csv"),
    );
    data.insert("quest_events", humanity_systems::quests::QuestEvents::default());
    humanity_systems::notices::register(&mut data);
    data.insert("xp_grants", Mutex::new(Vec::<humanity_systems::skills::SkillXPEvent>::new()));
    for key in ["consume_request", "drink_request", "plant_request", "craft_request"] {
        data.insert(key, Mutex::new(Option::<String>::None));
    }
    data.insert("plant_tower_request", Mutex::new(Option::<(String, Vec<String>)>::None));
    data.insert("plant_bed_request", Mutex::new(Option::<(String, String, u32)>::None));
    data.insert("showcase_tower_request", Mutex::new(Option::<(String, String)>::None));
    data.insert("commission_drone", Mutex::new(Option::<String>::None));
    data.insert("build_request", Mutex::new(Vec::<BuildRequest>::new()));
    data.insert("build_status", Mutex::new(String::new()));
    data.insert("creative_mode", Mutex::new(false));
    // The home's storage as a new home holds it (data/places/seed.json, the
    // Barn), and the channel what lands in it rides until the main loop files it.
    data.insert("home_stock", Mutex::new(barn()));
    data.insert("home_stock_outputs", Mutex::new(Vec::<(String, u32)>::new()));
    data
}

/// The machine types a home layout places (data/machines/<file>), as the
/// game publishes them for the station gate (`placed_machine_types`,
/// engine::built_uses::publish_stations: every placed row and array cell).
fn placed_in(home_file: &str) -> std::collections::HashSet<String> {
    let home = humanity_systems::grow_machines::load_home(&data_dir().join("machines").join(home_file)).unwrap_or_else(|| panic!("{home_file} parses"));
    home.all_instances().into_iter().map(|i| i.machine).collect()
}

/// What the home's Barn holds at the start (data/places/seed.json).
fn barn() -> HashMap<String, u32> {
    let out = stored_in("places/seed.json");
    assert!(out.get("wood_plank_0").copied().unwrap_or(0) > 0, "the Barn parsed: {out:?}");
    out
}

/// What a home's storage holds at the start: every item under the "home"
/// entity of the places file `rel` (a start's `storage`).
fn stored_in(rel: &str) -> HashMap<String, u32> {
    fn walk(v: &serde_json::Value, out: &mut HashMap<String, u32>) {
        if let (Some(item), Some(qty)) = (v.get("item").and_then(|i| i.as_str()), v.get("qty").and_then(|q| q.as_u64())) {
            *out.entry(item.to_string()).or_insert(0) += qty as u32;
        }
        for c in v.get("children").and_then(|c| c.as_array()).into_iter().flatten() {
            walk(c, out);
        }
    }
    let seed: serde_json::Value = serde_json::from_slice(&read(rel)).unwrap_or_else(|e| panic!("{rel} parses: {e}"));
    let mut out = HashMap::new();
    for e in seed["entities"].as_array().unwrap_or_else(|| panic!("{rel} lists entities")) {
        if e["id"] == "home" {
            walk(e, &mut out);
        }
    }
    out
}

/// The shipped ship file: since 2026-12-18 the generated ship
/// (crates/humanity-ship/src/ring_plots.rs), its plots in a row along its
/// length, each with a street of its own, the Commons (with its mess hall and
/// recreation room), General Services and the South Commons (with the second
/// mess hall) between them. (From increment 6's ship lane until then, the seed
/// ship with its cabin row, which this helper checked was there.)
/// Two columns of homes are open on it: tests here go home by home, and the shipped file opens thousands.
fn ship_file() -> ShipStructure {
    let ship = humanity_ship::test_homes::ship_with_columns(2);
    ship.validate().unwrap_or_else(|e| panic!("the shipped ship: {e}"));
    ship
}

/// The household a new character of the default start lives in (data/homes/starts.ron:
/// the Homestead's, data/machines/home_cell.ron, since 2026-12-18).
fn shipped_household() -> String {
    Starts::load(&data_dir()).default_start().households[0].machines.clone()
}

/// The ship a new player boots, with the shipped home of `plot`'s kind on
/// `plot` (`HomeDesign::built_in`, never data/homes/<kind>.ron, which in a
/// repo checkout is the developer's own home).
fn ship_on(plot: &str) -> ShipStructure {
    home_on(&ship_file(), plot)
}

/// The shipped home of `plot`'s kind on `plot` of the ship `file`.
fn home_on(file: &ShipStructure, plot: &str) -> ShipStructure {
    let kind = file.plots.iter().find(|p| p.id == plot).unwrap_or_else(|| panic!("the ship has no plot {plot}")).kind.clone();
    let design = HomeDesign::built_in(&kind).unwrap_or_else(|| panic!("no {kind} design is built in"));
    file.clone().assemble(design, plot).unwrap_or_else(|e| panic!("the home assembles on {plot}: {e}"))
}

/// The world lib.rs spawns for a new player: the starting kit, fresh vitals,
/// the wallet, and First Steps accepted. Standing where they wake up.
fn new_player(world: &mut hecs::World, ship: &ShipStructure) -> hecs::Entity {
    let mut inv = Inventory::new(36);
    for (id, qty) in crate::save_load::starting_kit(&data_dir(), "homestead") {
        inv.add_item(&id, qty, 99);
    }
    let mut tracker = QuestTracker::default();
    tracker.accept_quest("gs_first_steps");
    let spawn = ship.home_spawn_world().expect("the home has a spawn");
    world.spawn((
        Transform { position: spawn, ..Default::default() },
        Controllable,
        inv,
        Vitals::default(),
        StatusEffects::default(),
        humanity_systems::skills::PlayerSkills::new(),
        tracker,
    ))
}

/// The game's systems of the opening, ticked in lib.rs's order, with the main
/// loop's two parts that matter here: the camera published where the player
/// stands, and what landed in home storage filed after the tick.
struct Game {
    data: DataStore,
    world: hecs::World,
    player: hecs::Entity,
    ship: ShipStructure,
    farming: FarmingSystem,
    crafting: CraftingSystem,
    construction: ConstructionSystem,
    food: FoodSystem,
    drones: DroneSystem,
    quests: QuestSystem,
    /// The opening this player was given (a quest id).
    quest: String,
}

impl Game {
    /// The shipped home on `plot`, its household the default start's, in the Normal play mode.
    /// (The family home, data/machines/home.ron, until 2026-12-18.)
    fn new(plot: &str) -> Self {
        Self::on(&shipped_household(), ship_on(plot), false)
    }

    /// A new player in the home laid out by `home_file` (its placed machines
    /// are the stations), on `ship` (with its home assembled), in the Dev play
    /// mode when `dev` (its free resources: crafting and planting take nothing)
    /// or else Normal.
    fn on(home_file: &str, ship: ShipStructure, dev: bool) -> Self {
        let mut world = hecs::World::new();
        let player = new_player(&mut world, &ship);
        Self::around(home_file, "places/seed.json", ship, world, player, "gs_first_steps", dev)
    }

    /// A new character of the start that lives on `plot`'s kind of plot
    /// (data/homes/starts.ron), spawned as every new character of a start is
    /// (`save_load::spawn_player_of_start`: its kit, its opening), in its
    /// first household's home and its own storage, in the Normal play mode, who
    /// has walked round the ship (the opening) and begins on what it starts.
    fn starting_on(plot: &str) -> Self {
        let ship = ship_on(plot);
        let kind = ship.home_plot().expect("the home stands on a plot").kind.clone();
        let starts = Starts::load(&data_dir());
        let start = starts.for_plot_kind(&kind).unwrap_or_else(|| panic!("no offered start lives on a {kind} plot")).clone();
        let opening = start.opening.clone().unwrap_or_else(|| panic!("the {} start has no opening", start.id));
        let mut world = hecs::World::new();
        let player = crate::save_load::spawn_player_of_start(&mut world, &start);
        assert!(world.get::<&QuestTracker>(player).unwrap().is_active(&opening), "a new character is given the {} start's opening", start.id);
        let next = follows(&opening);
        let mut been_round = QuestTracker { completed_quests: vec![opening], ..Default::default() };
        been_round.accept_quest(&next);
        *world.get::<&mut QuestTracker>(player).unwrap() = been_round;
        Self::around(&start.households[0].machines, &start.storage, ship, world, player, &next, false)
    }

    fn around(
        home_file: &str,
        storage: &str,
        ship: ShipStructure,
        mut world: hecs::World,
        player: hecs::Entity,
        quest: &str,
        dev: bool,
    ) -> Self {
        let mut data = opening_store();
        data.insert("home_stock", Mutex::new(stored_in(storage)));
        data.insert("placed_machine_types", Mutex::new(placed_in(home_file)));
        *data.get::<Mutex<bool>>("creative_mode").unwrap().lock().unwrap() = dev;
        // The game publishes the front door and the ship's places (engine::quest_hooks).
        publish_front_door(&mut data, Some(&ship));
        publish_ship_places(&mut data, Some(&ship));
        publish_ship_spots(&mut data, &data_dir(), Some(&ship));
        data.insert("camera_position", ship.home_spawn_world().unwrap());
        // The asteroid the drone goes to first (data/asteroids/belt.ron).
        world.spawn((AsteroidBody {
            id: "m12".to_string(),
            name: "Asteroid M-12".to_string(),
            kind: "metallic".to_string(),
            diameter_m: 100.0,
            rock_t: 2.2e6,
            position: [60.0, 12.0, -30.0],
        },));
        Game {
            data,
            world,
            player,
            ship,
            farming: FarmingSystem::new(),
            crafting: CraftingSystem::new(),
            construction: ConstructionSystem::new(),
            food: FoodSystem::new(&data_dir()),
            drones: DroneSystem::new(),
            quests: QuestSystem::new(),
            quest: quest.to_string(),
        }
    }

    fn tick(&mut self) {
        let dt = 1.0;
        self.farming.tick(&mut self.world, dt, &self.data);
        self.crafting.tick(&mut self.world, dt, &self.data);
        self.construction.tick(&mut self.world, dt, &self.data);
        self.food.tick(&mut self.world, dt, &self.data);
        self.drones.tick(&mut self.world, dt, &self.data);
        self.quests.tick(&mut self.world, dt, &self.data);
        // engine::stock_piles::receive_machine_outputs: what landed is filed.
        let landed: Vec<(String, u32)> =
            std::mem::take(&mut *self.data.get::<Mutex<Vec<(String, u32)>>>("home_stock_outputs").unwrap().lock().unwrap());
        let mut stock = self.data.get::<Mutex<HashMap<String, u32>>>("home_stock").unwrap().lock().unwrap();
        for (id, q) in landed {
            *stock.entry(id).or_insert(0) += q;
        }
    }

    /// The opening's step the player is on (its length once it is done).
    fn step(&self) -> usize {
        let t = self.world.get::<&QuestTracker>(self.player).unwrap();
        match t.active_quests.iter().find(|q| q.quest_id == self.quest) {
            Some(q) => q.current_step,
            None if t.is_completed(&self.quest) => quest_def(&self.quest).steps.len(),
            None => panic!("{} is neither under way nor done", self.quest),
        }
    }

    /// Put the player on step `i` of their opening (0-based).
    fn put_on_step(&mut self, i: usize) {
        let mut t = self.world.get::<&mut QuestTracker>(self.player).unwrap();
        let quest = t.active_quests.iter_mut().find(|q| q.quest_id == self.quest).expect("the opening is under way");
        quest.current_step = i;
    }

    /// Where the place `id` (data/entities/destinations.ron) is a volume
    /// aboard now, as the quests resolve it for this player standing where
    /// they stand (`DestinationDef::volume`).
    fn volume_of(&self, id: &str) -> Option<ShipVolume> {
        let dests = self.data.get::<DestinationList>("quest_destinations").expect("the destinations are loaded");
        let dest = dests.destinations.iter().find(|d| d.id == id).unwrap_or_else(|| panic!("no destination {id}"));
        let at = self.data.get::<Vec3>("camera_position").copied().unwrap_or(Vec3::new(0.0, 1.7, 0.0));
        dest.volume(Aboard::of(&self.data), at).cloned()
    }

    fn notices(&self) -> Vec<String> {
        humanity_systems::notices::take_said(&self.data)
    }

    fn request(&self, key: &str, value: &str) {
        *self.data.get::<Mutex<Option<String>>>(key).unwrap().lock().unwrap() = Some(value.to_string());
    }

    fn stand_at(&mut self, xz: (f32, f32)) {
        self.data.insert("camera_position", Vec3::new(xz.0, 1.7, xz.1));
    }

    fn doorstep(&self) -> (f32, f32) {
        let door = self.data.get::<FrontDoor>(FRONT_DOOR_KEY).expect("the front door is published");
        door.doorstep(DOORSTEP_OUT_M)
    }

    /// Tick until the opening leaves step `from`, at most `max` ticks, and
    /// return the notices it posted on the way.
    fn until_past(&mut self, from: usize, max: usize, what: &str) -> Vec<String> {
        let mut said = Vec::new();
        for _ in 0..max {
            self.tick();
            said.extend(self.notices());
            if self.step() != from {
                assert_eq!(self.step(), from + 1, "{what}: the opening moved on by exactly one step");
                return said;
            }
        }
        panic!("{what}: the opening stayed on step {} for {max} ticks (notices: {said:?})", from + 1);
    }
}

/// First Steps: the first ten minutes at home.
fn opening() -> QuestDef {
    quest_def("gs_first_steps")
}

/// The one quest that finishing `id` starts.
fn follows(id: &str) -> String {
    let reg = QuestRegistry::from_ron_dir(&data_dir().join("quests"));
    let mut next: Vec<String> = reg.quests.values().filter(|q| q.after == After::Quest(id.into())).map(|q| q.id.clone()).collect();
    assert_eq!(next.len(), 1, "{id} leads on to one quest: {next:?}");
    next.remove(0)
}

/// A shipped quest.
fn quest_def(id: &str) -> QuestDef {
    QuestRegistry::from_ron_dir(&data_dir().join("quests")).get(id).unwrap_or_else(|| panic!("{id} ships")).clone()
}

/// How far out of the door the shipped front-door destination stands.
const DOORSTEP_OUT_M: f32 = 1.5;

/// What the player reads for step `i` of `game`'s opening on its plot.
fn line(game: &Game, i: usize) -> String {
    step_text(&quest_def(&game.quest).steps[i].description, &game.data)
}

// ── Eat ────────────────────────────────────────────────────────────────

/// AN EAT STEP COUNTS WHAT THE PLAYER EATS (2026-10-04). The food system
/// reports an item as eaten where it leaves the backpack; a click on food the
/// player does not carry, and a drink, count nothing.
///
/// Red, run with the food system's report taken out: "eating a ration
/// finishes the Eat step".
#[test]
fn eating_counts_only_what_the_player_really_eats() {
    /// A world with one player carrying `carried`, on a one-step Eat quest
    /// naming `item` (None: any food), and the food and quest systems.
    struct Meal {
        data: DataStore,
        world: hecs::World,
        player: hecs::Entity,
        food: FoodSystem,
        quests: QuestSystem,
    }
    impl Meal {
        fn new(item: Option<&str>, carried: &[&str]) -> Self {
            let mut data = opening_store();
            let mut reg = QuestRegistry::default();
            let objective = QuestObjective::Eat { item_id: item.map(String::from), quantity: 1 };
            reg.quests.insert(
                "q_eat".into(),
                QuestDef {
                    id: "q_eat".into(),
                    name: "Eat".into(),
                    description: String::new(),
                    steps: vec![QuestStep { description: "Eat".into(), objective, place: None }],
                    rewards: vec![],
                    xp_rewards: vec![],
                    after: After::None,
                    starts: vec![],
                    needs_home: false,
                    shows_way: false,
                },
            );
            data.insert("quest_registry", reg);
            let mut tracker = QuestTracker::default();
            tracker.accept_quest("q_eat");
            let mut inv = Inventory::new(16);
            for id in carried {
                inv.add_item(id, 1, 99);
            }
            let mut world = hecs::World::new();
            let player = world.spawn((inv, Vitals::default(), StatusEffects::default(), Controllable, tracker));
            Meal { data, world, player, food: FoodSystem::new(&data_dir()), quests: QuestSystem::new() }
        }
        /// Press Eat (or Drink) on `id`, and run a frame.
        fn press(&mut self, channel: &str, id: &str) {
            *self.data.get::<Mutex<Option<String>>>(channel).unwrap().lock().unwrap() = Some(id.to_string());
            self.food.tick(&mut self.world, 1.0, &self.data);
            self.quests.tick(&mut self.world, 1.0, &self.data);
        }
        fn carries(&self, id: &str) -> u32 {
            self.world.get::<&Inventory>(self.player).unwrap().count_item(id)
        }
        fn done(&self) -> bool {
            self.world.get::<&QuestTracker>(self.player).unwrap().is_completed("q_eat")
        }
    }

    let mut meal = Meal::new(None, &["water_purified_0"]);
    meal.press("consume_request", "ration_basic_0");
    assert!(!meal.done(), "a click on food the player does not carry is not eating");
    meal.press("drink_request", "water_purified_0");
    assert_eq!(meal.carries("water_purified_0"), 0, "the water was drunk");
    assert!(!meal.done(), "drinking is not eating");
    meal.world.get::<&mut Inventory>(meal.player).unwrap().add_item("ration_basic_0", 1, 99);
    meal.press("consume_request", "ration_basic_0");
    assert_eq!(meal.carries("ration_basic_0"), 0, "the ration was eaten");
    assert!(meal.done(), "eating a ration finishes the Eat step");

    // An Eat step that names an item counts only that item.
    let mut meal = Meal::new(Some("canned_food_0"), &["ration_basic_0", "canned_food_0"]);
    meal.press("consume_request", "ration_basic_0");
    assert!(!meal.done(), "a ration is not the canned food asked for");
    meal.press("consume_request", "canned_food_0");
    assert!(meal.done(), "the canned food finishes it");
}

// ── Plant ──────────────────────────────────────────────────────────────

/// A PLANT STEP COUNTS EVERY CROP THE PLAYER SOWS (2026-10-04), by any of the
/// three ways the game plants: a seed from the backpack, a tower design's
/// Plant button, a bed's. The showcase garden filling a tower is not the
/// player planting, and a Plant step naming a crop counts only that crop.
///
/// Red, run with the farming system's reports taken out: "a seed from the
/// backpack counts as planting" (left: 0, right: 1).
#[test]
fn planting_counts_every_way_the_player_sows_and_nothing_else() {
    let data = opening_store();
    let mut world = hecs::World::new();
    let mut tracker = QuestTracker::default();
    // Progress of an active quest records every event; a Plant step that is
    // never done keeps the quest open while the counts are read.
    let mut reg = QuestRegistry::default();
    for (id, crop) in [("q_any", None), ("q_tomato", Some("tomato"))] {
        reg.quests.insert(
            id.into(),
            QuestDef {
                id: id.into(),
                name: id.into(),
                description: String::new(),
                steps: vec![QuestStep { description: String::new(), objective: QuestObjective::Plant { crop_id: crop.map(String::from), quantity: 99 }, place: None }],
                rewards: vec![],
                xp_rewards: vec![],
                after: After::None,
                starts: vec![],
                needs_home: false,
                shows_way: false,
            },
        );
        tracker.accept_quest(id);
    }
    let mut data = data;
    data.insert("quest_registry", reg);
    // A two-plot bed beside the player: a seed from the backpack is sown into
    // a grow machine within reach (farming::sowing, 2026-10-12).
    data.insert(
        "grow_plots",
        vec![humanity_systems::farming::lighting::GrowPlot { id: "oilseed_bed_1".into(), footprint_m2: 2.0, ..Default::default() }],
    );
    data.insert("grow_instances", HashMap::from([("oilseed_bed".to_string(), vec![("oilseed_bed_1".to_string(), 2u32)])]));
    data.insert("camera_position", Vec3::new(0.0, 1.7, 1.0));
    let mut inv = Inventory::new(36);
    for seed in ["seed_lettuce_0", "seed_tomato_0", "seed_potato_0", "seed_wheat_0"] {
        inv.add_item(seed, 5, 99);
    }
    let player = world.spawn((inv, Controllable, tracker));
    let mut farming = FarmingSystem::new();
    let mut quests = QuestSystem::new();
    let mut run = |world: &mut hecs::World| {
        farming.tick(world, 1.0, &data);
        quests.tick(world, 1.0, &data);
    };
    let planted = |world: &hecs::World, quest: &str| {
        let t = world.get::<&QuestTracker>(player).unwrap();
        let q = t.active_quests.iter().find(|q| q.quest_id == quest).unwrap();
        counted(&q.progress, PLANT_EVENT, None)
    };

    // A seed from the backpack.
    *data.get::<Mutex<Option<String>>>("plant_request").unwrap().lock().unwrap() = Some("seed_lettuce_0".into());
    run(&mut world);
    assert_eq!(planted(&world, "q_any"), 1, "a seed from the backpack counts as planting");
    // A tower design: one crop per cup the player has a seed for.
    *data.get::<Mutex<Option<(String, Vec<String>)>>>("plant_tower_request").unwrap().lock().unwrap() =
        Some(("nutrition".into(), vec!["lettuce".into(), "tomato".into(), "kale".into()]));
    run(&mut world);
    assert_eq!(planted(&world, "q_any"), 3, "the tower planted the lettuce and the tomato, not the kale it had no seed for");
    // A bed of potatoes, two plots.
    *data.get::<Mutex<Option<(String, String, u32)>>>("plant_bed_request").unwrap().lock().unwrap() =
        Some(("grow_bed".into(), "potato".into(), 2));
    run(&mut world);
    assert_eq!(planted(&world, "q_any"), 5, "the bed planted its two plots");
    // The showcase fills a tower: not the player planting.
    *data.get::<Mutex<Option<(String, String)>>>("showcase_tower_request").unwrap().lock().unwrap() =
        Some(("apothecary".into(), "basil".into()));
    run(&mut world);
    assert!(world.query::<&humanity_core::ecs::components::CropInstance>().iter().count() > 50, "the showcase filled its tower");
    assert_eq!(planted(&world, "q_any"), 5, "the showcase's crops are not counted");
    // A Plant step naming a crop counts only that crop.
    assert_eq!(
        counted(&world.get::<&QuestTracker>(player).unwrap().active_quests[1].progress, PLANT_EVENT, Some("tomato")),
        1,
        "one tomato was planted"
    );
}

/// A PLANT BUTTON THAT PLANTS NOTHING SAYS WHY (2026-10-04). It was only in
/// the log, so the opening's plant step could sit on a button that did
/// nothing and no reason on screen.
///
/// Red, run without the notice: "a tower press with no seed for its plants
/// says so" (left: [], right: the line below).
#[test]
fn a_plant_button_that_plants_nothing_says_why() {
    let data = opening_store();
    let mut world = hecs::World::new();
    world.spawn((Inventory::new(16), Controllable));
    let mut farming = FarmingSystem::new();
    let notices = |data: &DataStore| humanity_systems::notices::take_said(&data);
    *data.get::<Mutex<Option<(String, Vec<String>)>>>("plant_tower_request").unwrap().lock().unwrap() =
        Some(("apothecary".into(), vec!["basil".into(), "mint".into()]));
    farming.tick(&mut world, 1.0, &data);
    assert_eq!(
        notices(&data),
        vec!["Nothing planted: your backpack holds no seed for what this grows (harvesting most ripe plants gives their seed back).".to_string()],
        "a tower press with no seed for its plants says so"
    );
    // Every cup taken: in Dev's free planting the tower fills, and a second press says it is full.
    *data.get::<Mutex<bool>>("creative_mode").unwrap().lock().unwrap() = true;
    for _ in 0..2 {
        *data.get::<Mutex<Option<(String, Vec<String>)>>>("plant_tower_request").unwrap().lock().unwrap() =
            Some(("apothecary".into(), vec!["basil".into(), "mint".into()]));
        farming.tick(&mut world, 1.0, &data);
    }
    assert_eq!(
        notices(&data),
        vec!["Nothing planted: every cup of this tower already has a plant. Harvest what is ripe to make room.".to_string()],
        "a press on a full tower says so, and the first press planted without a word"
    );
}

// ── View ───────────────────────────────────────────────────────────────

/// A VIEW STEP IS DONE BY OPENING THE VIEW (2026-10-04). "Check your
/// vitals": the Avatar page, drawn with the vitals synced, marks them on
/// screen in its Status section (I opens it at the You column, Status on top); the frame glue (engine::quest_hooks) turns
/// that into one quest event; the step is done. Before the world syncs the
/// vitals (the menus) the page shows none, and nothing counts.
///
/// Why opening the view and not a timer on the HUD's rows: with the HUD's
/// default "When low", a healthy player has no survival rows on screen at all,
/// so a timer keyed to them would never fire, or would have to force the rows
/// on and then finish on its own whether or not anyone looked.
///
/// Red, run with the page's mark taken out: "opening Avatar > Status
/// finishes the View step" (left: 0, right: 1).
#[test]
fn opening_play_status_finishes_the_vitals_step() {
    let mut data = opening_store();
    let mut world = hecs::World::new();
    let mut tracker = QuestTracker::default();
    tracker.accept_quest("gs_first_steps");
    let player = world.spawn((Controllable, tracker, Inventory::new(8)));
    let mut quests = QuestSystem::new();
    let mut gui = crate::gui::GuiState::default();
    gui.shell.active_page = crate::gui::GuiPage::Avatar;
    let draw = |gui: &mut crate::gui::GuiState| {
        let ctx = crate::gui::headless::context();
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        for _ in 0..2 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1200.0, 3000.0))),
                ..Default::default()
            };
            let _ = ctx.run_pass(input, |ctx| crate::gui::pages::avatar::draw(ctx, &theme, gui));
        }
    };
    let frame = |gui: &mut crate::gui::GuiState, data: &mut DataStore| {
        for view in crate::engine::quest_hooks::views_that_came_on_screen(gui) {
            push_quest_event(data, view_event_key(view));
        }
    };

    // The menus: no vitals synced, none shown, nothing counts.
    draw(&mut gui);
    frame(&mut gui, &mut data);
    quests.tick(&mut world, 1.0, &data);
    assert_eq!(world.get::<&QuestTracker>(player).unwrap().active_quests[0].current_step, 0, "no vitals on screen before the world");
    // In the world: the vitals synced (lib.rs's bridge), the page drawn.
    gui.world.vitals.satiation_max = 100.0;
    gui.world.vitals.satiation = 80.0;
    gui.world.vitals.hydration_max = 100.0;
    gui.world.vitals.hydration = 80.0;
    draw(&mut gui);
    frame(&mut gui, &mut data);
    quests.tick(&mut world, 1.0, &data);
    assert_eq!(world.get::<&QuestTracker>(player).unwrap().active_quests[0].current_step, 1, "opening Avatar > Status finishes the View step");
}

// ── The own front door ─────────────────────────────────────────────────

/// THE FRONT DOOR IS THE DOOR OF THE PLOT YOU WERE GIVEN (2026-10-04), never a
/// fixed coordinate. For every plot of the shipped ship, with the shipped
/// home of its kind on it: the door is where that plot's corridor leaves the
/// home, it opens on that plot's door zone (each plot's own street since
/// 2026-12-18; the Commons for r0-32-0, First Street for r0-30-0 and a cabin's block hall
/// for a cabin on the seed ship before), the doorstep the opening's last
/// step asks for is a step out of it, the spot the player wakes up in is
/// not, and standing on the doorstep finishes the step. Each plot is played
/// by a new character of the start that lives on its kind of plot, with that
/// start's own opening (both openings end at the door, since 2026-10-12). A
/// guest, whose home is put away, has no front door aboard.
///
/// Red, run with the destination as the fixed point outside r0-32-0's door,
/// (56.5, 40): "on plot p2, standing on its own doorstep finishes the step"
/// (left: 7, right: 8).
#[test]
fn the_front_door_is_the_door_of_the_plot_you_were_given() {
    let file = ship_file();
    assert!(file.plots.len() >= 2, "the ship has more than one plot");
    let mut opens_on = Vec::new();
    for plot in &file.plots {
        let design = HomeDesign::built_in_on(&plot.kind, plot).unwrap_or_else(|| panic!("the {} design is built in", plot.kind));
        let ship = ship_on(&plot.id);
        let door = front_door_of(&ship).unwrap_or_else(|| panic!("plot {} has a front door", plot.id));
        let expected = (plot.origin.0 + design.door.0, plot.origin.2 + design.door.1);
        assert!(
            (door.door.0 - expected.0).abs() < 1e-3 && (door.door.1 - expected.1).abs() < 1e-3,
            "plot {}: the door is the home's own, at {expected:?}, got {:?}",
            plot.id,
            door.door
        );
        let zone = ship.zones.iter().find(|z| z.id == plot.door.zone).expect("the door zone exists");
        assert_eq!(door.opens_on, zone.label, "plot {}: it opens on its door zone", plot.id);
        // The way out leads toward that zone.
        let to_zone = (zone.origin.0 + zone.body.width * 0.5 - door.door.0, zone.origin.2 + zone.body.depth * 0.5 - door.door.1);
        assert!(door.outward.0 * to_zone.0 + door.outward.1 * to_zone.1 > 0.0, "plot {}: out of the door is toward {}", plot.id, zone.label);
        // Each home a start offers opens on its own side of its part of a street; the parks and commons
        // (2026-12-20) are nobody's home.
        if Starts::load(&data_dir()).for_plot_kind(&plot.kind).is_some() {
            opens_on.push(format!("{} ({}), the {} side", door.opens_on, plot.door.zone, if plot.half_turn() { "aft" } else { "fore" }));
        }
        // A draft for developers (`Start::dev`, 2026-11-13; none ships since the room program's
        // six were deleted on 2026-12-11) has no opening yet: its door is checked above, its quest
        // when it has one.
        if Starts::load(&data_dir()).for_plot_kind(&plot.kind).is_none() {
            continue;
        }

        let mut game = Game::starting_on(&plot.id);
        let steps = quest_def(&game.quest).steps.len();
        assert!(
            matches!(&quest_def(&game.quest).steps[steps - 1].objective, QuestObjective::Travel { destination } if destination == "front_door"),
            "plot {}: {} ends at the front door",
            plot.id,
            game.quest
        );
        game.put_on_step(steps - 1);
        game.tick();
        assert_eq!(game.step(), steps - 1, "plot {}: waking up just inside the door is not stepping out of it", plot.id);
        let at = game.doorstep();
        game.stand_at(at);
        game.tick();
        assert_eq!(game.step(), steps, "on plot {}, standing on its own doorstep finishes the step", plot.id);
    }
    let streets: std::collections::BTreeSet<&String> = opens_on.iter().collect();
    // Two homes face each other over a street, and a street goes on past Main Street in another part.
    assert_eq!(streets.len(), opens_on.len(), "each home has its own side of its part of a street: {opens_on:?}");
    assert!(opens_on.len() >= 12, "the ring's homes: {opens_on:?}");

    // A guest: the home put away, no door aboard, the step stays.
    let away = ship_on("r0-32-0").put_home_away().expect("a home can be put away");
    assert!(front_door_of(&away).is_none(), "a guest has no front door aboard");
    let mut data = DataStore::new();
    publish_front_door(&mut data, Some(&ship_on("r0-32-0")));
    assert!(data.contains(FRONT_DOOR_KEY));
    publish_front_door(&mut data, Some(&away));
    assert!(!data.contains(FRONT_DOOR_KEY), "the door is taken away when the home is put away");
}

/// TRAVEL COUNTS ONLY ON ITS OWN STEP (2026-10-04). A curious player looks
/// out of the front door before they have eaten; the opening must still end
/// at the door, not the moment the chest is built in the workshop.
///
/// Red, run with Travel counted from the quest's acceptance (an event for
/// each place the player stood in, as before): "passing the door early does
/// not end the opening when the chest is built" (left: 8, right: 7).
#[test]
fn passing_the_door_early_does_not_end_the_opening() {
    let mut game = Game::new("r0-32-0");
    let inside = game.ship.home_spawn_world().map(|p| (p.x, p.z)).unwrap();
    let steps = opening().steps.len();
    // Out of the door and back, on step 1.
    let at = game.doorstep();
    game.stand_at(at);
    game.tick();
    game.stand_at(inside);
    game.tick();
    // On to the build step, and the chest built, standing inside.
    let build = opening().steps.iter().position(|s| matches!(s.objective, QuestObjective::Build { .. })).expect("the opening builds");
    game.world.get::<&mut QuestTracker>(game.player).unwrap().active_quests[0].current_step = build;
    push_quest_event(&game.data, format!("build_{}", "storage_chest"));
    game.tick();
    assert_eq!(game.step(), steps - 1, "the chest is built: on to the door");
    // The door step is checked from the next frame on; still standing inside.
    game.tick();
    game.tick();
    assert_eq!(game.step(), steps - 1, "passing the door early does not end the opening when the chest is built");
    let at = game.doorstep();
    game.stand_at(at);
    game.tick();
    assert_eq!(game.step(), steps, "stepping out now does");
}

// ── The whole opening ──────────────────────────────────────────────────

/// THE OPENING, WALKED (2026-10-04): a new player with the starting kit, the
/// home's Barn and the shipped data does what each step's line says, and the
/// systems that really do it (food, farming, crafting with the home's
/// coal, the drone, construction, the quests) take the opening from waking up
/// to the front door: every step done in order, each with its notice, the last
/// with the quest's and the next quest's. On the way the player looks out of
/// the door early, which must not end it. Walked three times in the frozen
/// two-storey homestead (test_homes.rs), whose households have its workshop:
/// the family home in the Normal play mode, nothing free; the one-person home
/// in Normal; and the family home in the Dev play mode, where crafting and
/// planting take nothing. (Until 2026-12-18 the family home was the shipped one
/// on the default plot, and the one-person home stood on a First Street plot,
/// what a server handed the second player. The walk in the shipped Homestead's
/// own household is `the_shipped_start_walks_its_opening_in_its_own_home`.)
///
/// Red, run on the shipped two-step First Steps of before: "the opening's
/// steps are the eight the operator accepted, in his order" (left: ["gather",
/// "smelt"], right: the eight).
#[test]
fn the_opening_walks_from_waking_up_to_the_front_door() {
    let kinds: Vec<&str> = opening()
        .steps
        .iter()
        .map(|s| match &s.objective {
            QuestObjective::View { .. } => "view",
            QuestObjective::Eat { .. } => "eat",
            QuestObjective::Plant { .. } => "plant",
            QuestObjective::Make { item_id, .. } if item_id == "iron_beads_g" => "smelt",
            QuestObjective::Make { .. } => "make",
            QuestObjective::Gather { .. } => "gather",
            QuestObjective::Build { .. } => "build",
            QuestObjective::Travel { destination } if destination == "front_door" => "front door",
            _ => "other",
        })
        .collect();
    assert_eq!(
        kinds,
        ["view", "eat", "plant", "make", "gather", "smelt", "build", "front door"],
        "the opening's steps are the eight the operator accepted, in his order"
    );
    let [family, solo] = humanity_ship::test_homes::TWO_STOREY_HOUSEHOLDS;
    for (home_file, dev) in [(family, false), (solo, false), (family, true)] {
        let mode = if dev { "Dev" } else { "Normal" };
        let game = Game::on(home_file, humanity_ship::test_homes::two_storey_ship(), dev);
        // The chest in the two-storey homestead's workshop.
        walk_the_opening(game, &format!("{home_file} in the two-storey homestead in {mode}"), (27.0, 40.0));
    }
}

/// THE SHIPPED START WALKS ITS OPENING IN ITS OWN HOME: a new character of the default start
/// (data/homes/starts.ron, the Homestead), in its own household on r0-32-0 of the shipped ship, walks
/// First Steps as `the_opening_walks_from_waking_up_to_the_front_door` does in the two-storey
/// homestead. Until 2026-12-18 that walk was in the shipped household itself.
///
/// Its workbench and smelter are in the home pod below deck (zone `home-pod`, since 2026-12-18);
/// until the pod came the walk was ignored, First Steps stopping at "Craft a tool".
#[test]
fn the_shipped_start_walks_its_opening_in_its_own_home() {
    let game = Game::starting_on("r0-32-0");
    assert_eq!(game.quest, opening().id, "the walk round the ship leads on to First Steps");
    walk_the_opening(game, "the shipped Homestead on r0-32-0", (10.0, 10.0));
}

/// One walk through First Steps (`the_opening_walks_from_waking_up_to_the_front_door`), by
/// `game`'s player, named `walk` in the failures: the chest built at `chest_at` (metres in from
/// the corner of the plot the home stands on).
fn walk_the_opening(mut game: Game, walk: &str, chest_at: (f32, f32)) {
    let walk = walk.to_string();
    let n = opening().steps.len();
    game.tick();
    assert_eq!(game.step(), 0, "{walk}: nothing is done by waking up");
    assert!(game.notices().is_empty(), "{walk}: no notice for waking up");
    let expect_step_notice = |game: &Game, said: &[String], done: usize| {
        let want = step_notice("First Steps", done, n, &line(game, done));
        assert!(said.contains(&want), "{walk}: step {done} posts its notice {want:?}, got {said:?}");
    };

    // 1. Check your vitals: press I, see Avatar > Status. The page marks
    //    the view and the frame glue reports it (both tested above).
    push_quest_event(&game.data, view_event_key("vitals"));
    let said = game.until_past(0, 2, &format!("{walk}: the vitals"));
    expect_step_notice(&game, &said, 1);

    // A curious player looks out of the front door before eating.
    let inside = game.ship.home_spawn_world().map(|p| (p.x, p.z)).unwrap();
    let at = game.doorstep();
    game.stand_at(at);
    game.tick();
    game.stand_at(inside);
    assert!(game.notices().is_empty(), "{walk}: looking out of the door early finishes nothing");

    // 2. Eat something: press I, click a Basic Ration, then Eat.
    game.request("consume_request", "ration_basic_0");
    let said = game.until_past(1, 2, &format!("{walk}: eating a ration"));
    expect_step_notice(&game, &said, 2);

    // 3. Plant: Your home > Garden > Variety Greens and Beans > Plant. The
    //    button sends the tower design and one plant per cup (inventory.rs).
    let towers = crate::gui::load_tower_configs(&data_dir());
    let greens = towers.iter().find(|t| line(&game, 2).contains(&t.name)).expect("the step names a tower design");
    let cups: Vec<String> = greens.plantings.iter().flat_map(|p| std::iter::repeat(p.plant.clone()).take(p.slots.max(1) as usize)).collect();
    *game.data.get::<Mutex<Option<(String, Vec<String>)>>>("plant_tower_request").unwrap().lock().unwrap() = Some((greens.id.clone(), cups));
    let said = game.until_past(2, 2, &format!("{walk}: planting the tower"));
    expect_step_notice(&game, &said, 3);

    // 4. Craft a tool: I > Workshop > Carve Fishing Rod > Craft. A plank
    //    and a wire from the Barn, at the workbench, 30 seconds.
    game.request("craft_request", "craft_fishing_rod");
    let said = game.until_past(3, 40, &format!("{walk}: carving the fishing rod"));
    expect_step_notice(&game, &said, 4);
    assert_eq!(game.world.get::<&Inventory>(game.player).unwrap().count_item("fishing_rod_0"), 1, "{walk}: the rod is in the backpack");

    // 5. Get rock: Your home > Mining > M-12 > Launch drone. The drone's
    //    15-second trip lands its 85 kg of rock in home storage.
    game.request("commission_drone", "m12");
    let said = game.until_past(4, 30, &format!("{walk}: the drone's rock"));
    expect_step_notice(&game, &said, 5);

    // 6. Get iron: Workshop > Refine Metallic Rock, at the home's refinery, which takes the rock from
    //    home storage: 5 kg in half a minute, and nothing to burn (first-hour audit Friction 4).
    game.request("craft_request", "refine_metal");
    let said = game.until_past(5, 40, &format!("{walk}: refining the rock"));
    expect_step_notice(&game, &said, 6);

    // 7. Build a chest: Workshop > Structures > Build, aim, then E. Eight
    //    planks from the Barn, placed in the workshop of this plot's home.
    {
        let origin = game.ship.home_plot().expect("the home stands on a plot").origin;
        let reg = game.data.get::<BlueprintRegistry>("blueprint_registry").unwrap();
        let chest = reg.get("storage_chest").expect("the storage chest ships").clone();
        let ghost = placement::placement_pose(&chest, Vec3::new(origin.0 + chest_at.0, 0.0, origin.2 + chest_at.1), 0, &game.world, reg, None);
        game.data.get::<Mutex<Vec<BuildRequest>>>("build_request").unwrap().lock().unwrap().push(BuildRequest::new("storage_chest", ghost));
    }
    let said = game.until_past(6, 10, &format!("{walk}: building the chest"));
    expect_step_notice(&game, &said, 7);
    let opens_on = front_door_of(&game.ship).expect("the home has a front door").opens_on_in_a_sentence();
    assert!(line(&game, 7).ends_with(&format!("look out on {opens_on}")), "{walk}: the last line names what this plot's door opens on: {}", line(&game, 7));

    // Still inside: not done.
    game.tick();
    assert_eq!(game.step(), n - 1, "{walk}: the opening ends at the door, not in the workshop");

    // 8. Step out your front door and look out on what it opens on.
    let at = game.doorstep();
    game.stand_at(at);
    game.tick();
    assert_eq!(game.step(), n, "{walk}: out of the front door, the opening is done");
    assert_eq!(
        game.notices(),
        vec![
            "Quest complete: First Steps. You received 6 kg Iron Beads and 30 Smelting and metallurgy XP.".to_string(),
            "New quest: Toolsmith. Forge a hammer: I > Workshop > Craft Hammer > Craft.".to_string(),
        ],
        "{walk}: the end of the opening says what it gave and what comes next"
    );
    let t = game.world.get::<&QuestTracker>(game.player).unwrap();
    assert!(t.is_active("gs_toolsmith"), "{walk}: the chain runs on into Toolsmith");
}

// ── A trip to the mess hall (the Cabin's opening, 2026-10-12) ──────────

/// A TRIP TO THE MESS HALL, WALKED ON THIS DATA (the Cabin's opening, ship
/// homes increment 6, 2026-10-12): a new character on r0-32-0 of the shipped ship,
/// given a quest of the Cabin's opening's five steps (Settling In,
/// `gs_first_steps_cabin`; written here since the Cabin start went with the
/// seed ship on 2026-12-18, when this test walked that opening on the first
/// cabin plot), does what each line says, and the real systems take it from
/// waking up to its own front door: the vitals; the mess hall nearest its
/// door, stood in at its stores' end, where a meal is taken; a meal, eaten;
/// the recreation room; its front door. Each step done in order with its
/// notice, the last with the quest's, and nothing after it. On the way the
/// player looks into the recreation room before the mess hall, which must not
/// count.
///
/// THE MEAL is eaten as a meal from the mess hall's counter is today
/// (engine::fleet `on_meal`, for the meal the server's `take_meal` serves):
/// the fleet ledger's meal good goes into the backpack through
/// `engine::fleet::feed` and is eaten through the Eat button's path (lib.rs
/// hands `pending_consume_item` to the food system's `consume_request`); the
/// food system reports it eaten (`eat_event_key`), and that is what the Eat
/// step counts. The counter's own button (increment 6's lane 1D) must serve
/// its meal, online and offline, through that same path to count here.
///
/// Red, run 2026-10-12 on the Cabin's own opening with `NearestVolume`
/// unresolved (`distance_from` answering None for it): "the Cabin's opening on
/// c1: walking into the mess hall: the opening stayed on step 2 for 2 ticks
/// (notices: [])".
#[test]
fn a_trip_to_the_mess_hall_walks_on_this_data() {
    let walk = "the trip to the mess hall from r0-32-0".to_string();
    let def: QuestDef = humanity_core::data_parse::parse_ron(
        br#"(
            id: "test_trip_to_the_mess_hall",
            name: "A Trip to the Mess Hall",
            description: "Check on yourself, find the mess hall and eat, see where people meet, then head home.",
            steps: [
                (description: "Check your vitals: press I, see Avatar > Status", objective: View(view: "vitals")),
                (description: "Walk to the mess hall, in the Commons", objective: Travel(destination: "mess_hall")),
                (description: "Take a meal: E at the serving counter, then Take a meal", objective: Eat(quantity: 1)),
                (description: "Visit the recreation room in the Commons", objective: Travel(destination: "recreation")),
                (description: "Head home to your front door on {front_door_opens_on}", objective: Travel(destination: "front_door")),
            ],
            rewards: [("ration_basic_0", 1)],
        )"#,
    )
    .expect("the trip's quest parses");
    let mut game = Game::starting_on("r0-32-0");
    let player = game.player;
    let mut reg = QuestRegistry::from_ron_dir(&data_dir().join("quests"));
    reg.quests.insert(def.id.clone(), def.clone());
    game.data.insert("quest_registry", reg);
    *game.world.get::<&mut QuestTracker>(player).unwrap() = {
        let mut t = QuestTracker::default();
        t.accept_quest(&def.id);
        t
    };
    game.quest = def.id.clone();
    let n = def.steps.len();
    let line = |game: &Game, i: usize| step_text(&def.steps[i].description, &game.data);
    let meal = crate::relay::handlers::fleet_ledger::LedgerData {
        file: crate::relay::handlers::fleet_ledger::LedgerData::load_file(&data_dir().join("ship/fleet_ledger.ron")),
        items: Default::default(),
    }
    .meal_item()
    .expect("the fleet ledger weighs a meal as an item")
    .to_string();
    let carries = |game: &Game, id: &str| game.world.get::<&Inventory>(player).unwrap().count_item(id);

    game.tick();
    assert_eq!(game.step(), 0, "{walk}: nothing is done by waking up");
    assert!(game.notices().is_empty(), "{walk}: no notice for waking up");
    let expect_step_notice = |game: &Game, said: &[String], done: usize| {
        let want = step_notice(&def.name, done, n, &line(game, done));
        assert!(said.contains(&want), "{walk}: step {done} posts its notice {want:?}, got {said:?}");
    };

    // 1. Check your vitals: press I, see Avatar > Status.
    push_quest_event(&game.data, view_event_key("vitals"));
    let said = game.until_past(0, 2, &format!("{walk}: the vitals"));
    expect_step_notice(&game, &said, 1);

    // The places, as this player is sent to them: the Commons'.
    let hall = game.volume_of("mess_hall").expect("a mess hall is aboard");
    let rec = game.volume_of("recreation").expect("a recreation room is aboard");
    for (place, step) in [(&hall, 1), (&rec, 3)] {
        assert!(line(&game, step).contains(&place.zone_in_a_sentence()), "{walk}: step {} names {}", step + 1, place.zone_label);
    }
    let middle = |v: &ShipVolume| ((v.min.0 + v.max.0) * 0.5, (v.min.1 + v.max.1) * 0.5);

    // A curious player looks into the recreation room first: not the mess hall.
    game.stand_at(middle(&rec));
    game.tick();
    assert_eq!(game.step(), 1, "{walk}: the recreation room is not the mess hall");
    assert!(game.notices().is_empty(), "{walk}: looking into the recreation room early finishes nothing");

    // 2. Walk to the mess hall, in the Commons: to the ship's stores at its
    //    end (data/food/ship_stores.ron), where a meal is taken.
    let provisions = crate::relay::handlers::ship_stores::Provisions::parse(&String::from_utf8(read("food/ship_stores.ron")).unwrap())
        .expect("ship_stores.ron parses");
    let store = provisions.stores.iter().find(|s| s.place == hall.id).unwrap_or_else(|| panic!("{walk}: the ship's stores stand in {}", hall.id));
    let at_stores = (hall.min.0 + store.spot.0, hall.min.1 + store.spot.1);
    game.stand_at(at_stores);
    let said = game.until_past(1, 2, &format!("{walk}: walking into the mess hall"));
    expect_step_notice(&game, &said, 2);

    // 3. Take a meal: E at the serving counter, then Take a meal. The meal
    //    goes into the backpack and is eaten through the Eat button's path.
    let had = carries(&game, &meal);
    let before = game.world.get::<&Vitals>(player).unwrap().satiation;
    game.world.get::<&mut Vitals>(player).unwrap().satiation = before * 0.5;
    let hungry = before * 0.5;
    let mut gui = crate::gui::GuiState::default();
    assert!(crate::engine::fleet::feed(&mut game.world, &mut gui, &meal, 99), "{walk}: the meal goes into the backpack");
    assert_eq!(carries(&game, &meal), had + 1, "{walk}: the meal is in the backpack");
    let eat = gui.acting.pending_consume_item.take().expect("the meal is sent to be eaten");
    game.request("consume_request", &eat);
    let said = game.until_past(2, 2, &format!("{walk}: eating the meal"));
    expect_step_notice(&game, &said, 3);
    assert_eq!(carries(&game, &meal), had, "{walk}: the meal was eaten");
    assert!(game.world.get::<&Vitals>(player).unwrap().satiation > hungry, "{walk}: the meal fed the player");

    // 4. Visit the recreation room in the Commons.
    game.stand_at(middle(&rec));
    let said = game.until_past(3, 2, &format!("{walk}: the recreation room"));
    expect_step_notice(&game, &said, 4);
    let opens_on = front_door_of(&game.ship).expect("the home has a front door").opens_on_in_a_sentence();
    assert!(line(&game, 4).ends_with(&format!("front door on {opens_on}")), "{walk}: the last line names what the door opens on: {}", line(&game, 4));

    // Still in the recreation room: not home.
    game.tick();
    assert_eq!(game.step(), n - 1, "{walk}: the trip ends at the front door");

    // 5. Head home to your front door.
    let rations = carries(&game, "ration_basic_0");
    let at = game.doorstep();
    game.stand_at(at);
    game.tick();
    {
        let t = game.world.get::<&QuestTracker>(player).unwrap();
        assert!(t.is_completed(&def.id), "{walk}: at the front door, the trip is done");
        assert!(t.active_quests.is_empty(), "{walk}: no quest follows it");
    }
    assert_eq!(
        game.notices(),
        vec![format!("Quest complete: {}. You received 1 Basic Ration.", def.name)],
        "{walk}: the end of the trip says what it gave, and nothing follows it"
    );
    assert_eq!(carries(&game, "ration_basic_0"), rations + 1, "{walk}: the reward is in the backpack");
}

/// THE MESS HALL IS THE NEAREST ONE (2026-10-12, ship homes increment 6): the
/// mess hall a player is sent to is the one nearest their own front door. For
/// every plot of the ship with the shipped home of its kind on it, the place
/// the quests resolve (published by the game with the front door, read
/// through the destination) is the mess hall the ship file's own geometry
/// puts nearest that plot's door; r0-32-0 is served by the Commons' mess hall, and
/// the plot farthest along the row from it by the South Commons' (until
/// 2026-12-18, on the seed ship, the first cabin and the homestead farthest
/// down First Street). So both are someone's, and the choice is really made.
///
/// Red, run 2026-10-12 with the first volume of the type taken instead of the
/// nearest (`ShipPlaces::nearest` as a `find`): "assertion `left == right`
/// failed: from p5's door the nearest mess hall is mess-hall-2 in The South
/// Commons, got mess-hall in The Commons".
#[test]
fn the_mess_hall_is_the_nearest_one() {
    let file = ship_file();
    let dests = DestinationList::from_ron(&read("entities/destinations.ron")).expect("destinations parse");
    let mess_hall = dests.destinations.iter().find(|d| d.id == "mess_hall").expect("the mess hall is a destination");
    // Every mess hall of the ship, from the file itself: (id, zone label, floor min, floor max).
    let halls: Vec<(String, String, (f32, f32), (f32, f32))> = file
        .zones
        .iter()
        .flat_map(|z| {
            z.body.zones.iter().filter(|v| v.type_id == "mess_hall").map(move |v| {
                let min = (z.origin.0 + v.origin.0, z.origin.2 + v.origin.2);
                (v.id.clone(), z.label.clone(), min, (min.0 + v.size.0, min.1 + v.size.2))
            })
        })
        .collect();
    assert!(halls.len() >= 2, "the ship has the Commons' mess hall and the South Commons': {halls:?}");
    let far = |h: &(String, String, (f32, f32), (f32, f32)), p: (f32, f32)| {
        let dx = (h.2 .0 - p.0).max(p.0 - h.3 .0).max(0.0);
        let dz = (h.2 .1 - p.1).max(p.1 - h.3 .1).max(0.0);
        dx.hypot(dz)
    };
    let mut served: HashMap<String, String> = HashMap::new(); // plot -> the mess hall's id
    for plot in &file.plots {
        let mut data = DataStore::new();
        let ship = ship_on(&plot.id);
        publish_front_door(&mut data, Some(&ship));
        publish_ship_places(&mut data, Some(&ship));
        let door = data.get::<FrontDoor>(FRONT_DOOR_KEY).unwrap_or_else(|| panic!("{} has a front door", plot.id)).door;
        let got = mess_hall.volume(Aboard::of(&data), Vec3::new(0.0, 1.7, 0.0)).unwrap_or_else(|| panic!("a mess hall resolves from {}'s door", plot.id));
        let want = halls.iter().min_by(|a, b| far(a, door).total_cmp(&far(b, door))).unwrap();
        assert_eq!(
            got.id, want.0,
            "from {}'s door the nearest mess hall is {} in {}, got {} in {}",
            plot.id, want.0, want.1, got.id, got.zone_label
        );
        served.insert(plot.id.clone(), got.id.clone());
    }
    let far_plot = file.plots.iter().max_by(|a, b| a.origin.0.total_cmp(&b.origin.0)).expect("the ship has plots");
    let commons = &halls.iter().find(|h| h.1 == "The Commons").expect("the Commons has a mess hall").0;
    assert_eq!(&served["r0-32-0"], commons, "from r0-32-0, the Commons' mess hall");
    let south = &halls.iter().find(|h| h.1 == "The South Commons").expect("the South Commons has a mess hall").0;
    assert_eq!(&served[&far_plot.id], south, "from {}, the far end of the row, the South Commons'", far_plot.id);
}

// ── The HUD's line, and the names in it ────────────────────────────────

/// EVERY STEP OF EVERY SHIPPED QUEST FITS THE HUD'S QUEST LINE (2026-10-04):
/// the line is the step as the player reads it with its "(2/8)", cut at 64
/// characters (src/gui/pages/hud.rs `quest_line`, `QUEST_LINE_CHARS`). A step
/// naming what the front door opens on is read on every plot of the ship (the
/// cabin row's too, whose doors open on their block's hall), and with no door
/// at all ("the ship").
///
/// Red, run on a draft of the last step, "Step out your front door, by the
/// Entry, to see {front_door_opens_on}": 64 on the Commons, 65 on First
/// Street: "the HUD's quest line cuts these: First Steps, step 8, on plot p2 is
/// 65 characters: Step out your front door, by the Entry, to see First Street
/// (8/8)".
#[test]
fn every_step_of_every_shipped_quest_fits_the_hud_line() {
    use crate::gui::pages::hud::{quest_line, QUEST_LINE_CHARS};
    let reg = QuestRegistry::from_ron_dir(&data_dir().join("quests"));
    let file = ship_file();
    // Every way a front door can read: each plot's, and none.
    let mut doors: Vec<(String, DataStore)> = vec![("no plot".to_string(), DataStore::new())];
    // And, of all the streets of the shipped file, one with the longest name.
    let shipped = ShipStructure::load_ship_file(&data_dir()).expect("the ship file loads");
    let long = |p: &&humanity_ship::ship_structure::Plot| shipped.zones.iter().find(|z| z.id == p.door.zone).map_or(0, |z| z.label.chars().count());
    let longest = shipped.plots.iter().filter(|p| p.kind == "homestead").max_by_key(long).expect("the ship has homes");
    for (file, plot) in file.plots.iter().map(|p| (&file, p)).chain([(&shipped, longest)]) {
        let mut data = DataStore::new();
        let ship = home_on(file, &plot.id);
        publish_front_door(&mut data, Some(&ship));
        publish_ship_places(&mut data, Some(&ship));
        doors.push((format!("plot {}", plot.id), data));
    }
    let mut checked = 0;
    let mut over = Vec::new();
    for q in reg.quests.values() {
        for (i, s) in q.steps.iter().enumerate() {
            for (where_, data) in &doors {
                let hud = quest_line(&step_text(&s.description, data), i, q.steps.len());
                checked += 1;
                if hud.chars().count() > QUEST_LINE_CHARS {
                    over.push(format!("{}, step {}, on {where_} is {} characters: {hud}", q.name, i + 1, hud.chars().count()));
                }
            }
        }
    }
    assert!(checked > 30, "every shipped step was read, {checked}");
    assert!(over.is_empty(), "the HUD's quest line cuts these:\n  {}", over.join("\n  "));
}

/// EVERY STEP OF THE OPENING NAMES WHAT THE GAME SHOWS (2026-10-04): the
/// keys, pages, sections, buttons, recipes and items its lines name are the
/// ones the game really has, so a rename cannot leave the opening pointing at
/// nothing. Each name is read from where the game takes it (the page sources,
/// recipes.csv, items.csv, the tower designs, the blueprints).
///
/// Red, run with the tool step reading "Carve a Fishing Rod": "the opening's
/// line \"Craft a tool: Esc > Workshop > Carve a Fishing Rod > Craft\" names
/// none of the recipes that make fishing_rod_0".
///
/// EVERY START'S OPENING (2026-10-12, ship homes increment 6): each offered
/// start with an opening is read, against its own kit and the plots its homes
/// stand on. A place aboard (the mess hall, the recreation room) is named by
/// its label and by the zone it stands in, for every plot of the start's kind:
/// the place is the one nearest that plot's door, so a line naming the
/// Commons must be true from every plot. A start whose kit carries no food
/// eats at the mess hall: its Eat line names the serving counter and its Take
/// a meal button, after a step that walks to the mess hall, and the ship's
/// stores stand in the mess hall each of its homes is sent to
/// (data/food/ship_stores.ron). The counter itself and its button come with
/// the ship lane and the mess hall lane of increment 6 (1A, 1D); this reads
/// their words from the line only. (The Cabin's opening, Settling In, was read
/// here too until the Cabin start went with the seed ship on 2026-12-18; no
/// offered start's kit has carried no food since.)
///
/// Red, run 2026-10-12 with the Cabin's mess hall step reading "Walk to the
/// mess hall, in the South Commons": "the opening's line \"Walk to the mess
/// hall, in the South Commons\" names \"the Commons\": the zone of the
/// mess_hall nearest c1's door".
#[test]
fn every_step_of_the_opening_names_what_the_game_shows() {
    let root = Path::new(env!("HUMANITY_REPO_ROOT"));
    let src = |rel: &str| std::fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"));
    let inventory = src("src/gui/pages/inventory.rs");
    let crafting = src("src/gui/pages/crafting.rs");
    let keys = String::from_utf8(read("keymaps.ron")).unwrap();
    let recipes = RecipeRegistry::from_csv(&read("recipes.csv")).unwrap();
    // The refinery's recipes, which rock.ron gives, not recipes.csv.
    let refined = humanity_systems::refining::RockBook::load(&data_dir()).expect("rock.ron").recipes(humanity_systems::refining::Pace::Realistic, &|_| 1000.0);
    let items = ItemRegistry::from_csv(&read("items.csv")).unwrap();
    let blueprints = BlueprintRegistry::from_ron(&read("blueprints/basic.ron")).unwrap();
    let towers = crate::gui::load_tower_configs(&data_dir());
    let dests = DestinationList::from_ron(&read("entities/destinations.ron")).expect("destinations parse");
    let stores = crate::relay::handlers::ship_stores::Provisions::parse(&String::from_utf8(read("food/ship_stores.ron")).unwrap())
        .expect("ship_stores.ron parses");
    let file = ship_file();
    let has = |text: &str, part: &str, why: &str| assert!(text.contains(part), "the opening's line {text:?} names {part:?}: {why}");
    // The keys it names are the World keys. Since 2026-12-08 data/keymaps.ron names each key by
    // its action's id (`{inventory}`) and data/keybinds.toml holds the default key for that id, so
    // both are read: the F1 list shows that action, and that action's default key, as a person
    // reads it (`key_words`: "I", "Esc", "E"), is the key the opening's words name.
    use humanity_core::input::bindings::{GameAction, Keybinds};
    let defaults = humanity_core::input::keymap_file::parse_defaults(&String::from_utf8(read("keybinds.toml")).unwrap())
        .expect("data/keybinds.toml reads");
    let kb = Keybinds::from_defaults(std::sync::Arc::new(defaults));
    assert!(keys.contains("(action: \"Inventory\", keys: \"{inventory}\")"), "the F1 list shows the Inventory key");
    assert_eq!(kb.key_words(GameAction::Inventory), "I", "I opens Avatar at what you carry");
    assert!(keys.contains("(action: \"Menu / back\", keys: \"{menu_back}\")"), "the F1 list shows the menu key");
    assert_eq!(kb.key_words(GameAction::MenuBack), "Esc", "Esc opens the menu");
    assert!(keys.contains("keys: \"{interact} (look at a target)\""), "the F1 list shows the interact key");
    assert_eq!(kb.key_words(GameAction::Interact), "E", "E opens what the player looks at");
    // Things are made on the Workshop page since 2026-12-24 (Avatar's Crafting column before): I opens Avatar, and
    // the Workshop is one of Play's pages beside it.
    let menu: serde_json::Value = serde_json::from_slice(&read("gui/navigation.json")).expect("the menu reads");
    let play = menu["realms"]["list"].as_array().unwrap().iter().find(|r| r["id"] == "play").expect("the Play corner");
    let shows = |page: &str| play["groups"].as_array().unwrap().iter().flat_map(|g| g["items"].as_array().unwrap()).any(|i| i == page || i["id"] == page);
    assert!(shows("workshop") && shows("your_home"), "Play's pages: {play}");
    assert_eq!((humanity_core::i18n::t("nav.workshop"), humanity_core::i18n::t("nav.your_home")), ("Workshop", "Home"), "the words the steps name");
    let starts = Starts::load(&data_dir());
    let mut read_openings = Vec::new();
    let given = starts.offered().filter_map(|s| s.opening.clone().map(|id| (s, id)));
    for (start, id) in given.flat_map(|(s, id)| [(s, follows(&id)), (s, id)]) {
        read_openings.push(id.clone());
        let def = quest_def(&id);
        let kit: Vec<String> = start.kit.iter().map(|(id, _)| id.clone()).collect();
        let food = kit.iter().find(|id| humanity_systems::food::consume_kinds().get(*id) == Some(&false));
        // Each plot this start's homes stand on, as the quests see it from there.
        let plots: Vec<(String, DataStore)> = file
            .plots
            .iter()
            .filter(|p| p.kind == start.plot_kind)
            .map(|p| {
                let mut data = DataStore::new();
                let ship = ship_on(&p.id);
                publish_front_door(&mut data, Some(&ship));
                publish_ship_places(&mut data, Some(&ship));
                publish_ship_spots(&mut data, &data_dir(), Some(&ship));
                (p.id.clone(), data)
            })
            .collect();
        assert!(!plots.is_empty(), "the {} start has plots aboard", start.id);
        // The place a step goes to, from each plot.
        let places_of = |destination: &str| -> Vec<(String, ShipVolume)> {
            let dest = dests.destinations.iter().find(|d| d.id == destination).unwrap_or_else(|| panic!("no destination {destination}"));
            plots
                .iter()
                .map(|(plot, data)| {
                    let v = dest.volume(Aboard::of(data), Vec3::new(0.0, 1.7, 0.0)).unwrap_or_else(|| panic!("{destination} resolves from {plot}'s door"));
                    (plot.clone(), v.clone())
                })
                .collect()
        };
        let mut walked_to_mess_hall = false;
        for s in &def.steps {
            let t = &s.description;
            // Where it is done stands aboard, whichever home they have.
            if let Some(place) = &s.place {
                let dest = dests.destinations.iter().find(|d| d.id == *place).unwrap_or_else(|| panic!("no destination {place}"));
                for (plot, data) in &plots {
                    assert!(dest.target(Vec3::new(0.0, 1.7, 0.0), Aboard::of(data)).is_some(), "{place} stands aboard for {plot}");
                }
            }
            match &s.objective {
                QuestObjective::Do { act } => match act.as_str() {
                    ACT_LOOK => has(t, "turn all the way", "what counts (data/world/doings.ron)"),
                    ACT_MIRROR => has(t, "mirror and press E", "what it is, and the key"),
                    ACT_HELLO => {
                        has(t, "Alt+C", "the chat box's key");
                        has(t, "E beside one of the crew", "and the other way");
                    }
                    ACT_SKY => has(t, "Sit down on a bench there with E, and look up", "the key, and what counts"),
                    ACT_TRAM => has(t, "tram", "what they ride"),
                    other => panic!("nothing here knows how a person does {other}"),
                },
                // The food hall's free meal.
                QuestObjective::Eat { .. } if s.place.is_some() => {
                    has(t, "E at the food hall's counter", "where the meal is taken, and the key");
                    has(t, "Take a meal", "the counter card's button");
                    for (plot, hall) in places_of(s.place.as_ref().unwrap()) {
                        assert!(stores.stores.iter().any(|st| st.place == hall.id), "{} that {plot}'s door is sent to has no ship's stores", hall.id);
                    }
                }
                QuestObjective::Travel { destination } if destination == "roof_garden" => has(t, "the garden on the town hall's roof", "where"),
                QuestObjective::Travel { destination } if destination == "a_home" => has(t, "walk to a home", "where"),
                QuestObjective::View { view } => {
                    assert_eq!(view, "vitals");
                    has(t, "press I", "the key");
                    has(t, "Avatar > Status", "the section");
                    // Its words by key since 2026-11-11 (`inventory.status` in data/i18n/en.json).
                    assert!(inventory.contains("(\"inv_sec\", \"status\"), t(\"inventory.status\")"), "the Avatar page has the inventory's Status section");
                    assert_eq!(humanity_core::i18n::t("inventory.status"), "Status", "and it reads Status, the word the step names");
                }
                QuestObjective::Eat { .. } if food.is_some() => {
                    has(t, "press I", "the key");
                    has(t, "then Eat", "the button");
                    // Its words by key since 2026-12-21, like the sections' own.
                    assert!(inventory.contains("t(\"inventory.act_eat\")"), "food in the backpack has an Eat button");
                    assert_eq!(humanity_core::i18n::t("inventory.act_eat"), "Eat", "and it reads Eat, the word the step names");
                    has(t, &items.items[food.unwrap()].name, "the food in the starting kit");
                }
                // No food carried: the meal is the mess hall's.
                QuestObjective::Eat { .. } => {
                    assert!(walked_to_mess_hall, "{}: the Eat step comes after the walk to the mess hall, since the kit holds no food", def.id);
                    has(t, "E at the serving counter", "where the meal is taken, and the key");
                    has(t, "Take a meal", "the counter card's button");
                    for (plot, hall) in places_of("mess_hall") {
                        assert!(
                            stores.stores.iter().any(|st| st.place == hall.id),
                            "the mess hall {} that {plot}'s door is sent to has no ship's stores (data/food/ship_stores.ron)",
                            hall.id
                        );
                    }
                }
                QuestObjective::Plant { .. } => {
                    has(t, "I > Home > Garden", "the key, the page and the section");
                    assert!(inventory.contains("t(\"inventory.garden_plant_tower\")"), "a tower design's button plants it");
                    let tower = towers.iter().find(|tw| t.contains(&tw.name)).unwrap_or_else(|| panic!("the opening's line {t:?} names a tower design"));
                    assert!(
                        tower.plantings.iter().any(|p| kit.contains(&format!("seed_{}_0", p.plant))),
                        "the {} tower grows something the starting kit has a seed for",
                        tower.name
                    );
                }
                QuestObjective::Make { item_id, .. } => {
                    has(t, "Workshop > ", "the page things are made on");
                    let mut makers = recipes.recipes_producing(item_id);
                    makers.extend(refined.iter().filter(|r| r.outputs.iter().any(|(id, _)| id == item_id)));
                    let named: Vec<&str> = makers.iter().map(|r| r.name.as_str()).filter(|n| t.contains(n)).collect();
                    assert!(!named.is_empty(), "the opening's line {t:?} names none of the recipes that make {item_id}");
                }
                QuestObjective::Gather { .. } => {
                    has(t, "I > Home > Mining", "the key, the page and the section");
                    has(t, humanity_core::i18n::t("inventory.launch_drone"), "the button that sends the drone");
                    // The asteroid it names is one a new world has, by the short of its name.
                    let belt = String::from_utf8(read("asteroids/belt.ron")).unwrap();
                    assert!(t.contains("M-12") && belt.contains("name: \"Asteroid M-12\""), "the opening's line {t:?} names an asteroid of the belt");
                }
                QuestObjective::Build { blueprint_id } => {
                    has(t, "Workshop > Structures", "the kind it is under");
                    has(t, "then E", "the key that builds it");
                    // The word is shown by key since the 2026-10-23 accessibility pass: the page draws
                    // t("crafting.structures"), and data/i18n/en.json says what that key reads.
                    let en = src("data/i18n/en.json");
                    assert!(
                        crafting.contains("RichText::new(\"Structures\")")
                            || (crafting.contains("t(\"crafting.structures\")") && en.contains("\"structures\": \"Structures\"")),
                        "the recipe book's kinds have Structures"
                    );
                    assert!(blueprints.blueprints.contains_key(blueprint_id), "the blueprint ships");
                }
                QuestObjective::Travel { destination } if destination == "front_door" => {
                    has(t, "door", "where");
                    has(t, FRONT_DOOR_OPENS_ON, "what it opens on, for the plot the player was given");
                }
                // A shared place aboard: its own label, and the zone it stands
                // in as seen from every one of this start's plots.
                QuestObjective::Travel { destination } => {
                    let lower = t.to_lowercase();
                    for (plot, place) in places_of(destination) {
                        assert!(!place.label.is_empty(), "the {} volume {} has a label to name it by", place.type_id, place.id);
                        assert!(
                            lower.contains(&place.label.to_lowercase()),
                            "the opening's line {t:?} names {:?}: the {destination} {plot}'s door is sent to",
                            place.label
                        );
                        has(t, &place.zone_in_a_sentence(), &format!("the zone of the {destination} nearest {plot}'s door"));
                    }
                    walked_to_mess_hall |= destination == "mess_hall";
                }
                other => panic!("the opening has a step the game cannot see done: {other:?}"),
            }
        }
    }
    for want in ["gs_aboard", "gs_first_steps"] {
        assert!(read_openings.iter().any(|id| id == want), "{want} was read, as an offered start's opening or the quest after it: {read_openings:?}");
    }
}

/// A QUEST STEP SENDS THE PLAYER TO THE PAGE THE THING IS ON (BUG-617, 2026-12-22): every section a
/// step of any shipped quest names stands on the page its words say. The garden, the mining drone and
/// the storage left Avatar for Your home on 2026-12-20, and four steps went on naming them there:
/// "every_step_of_the_opening_names_what_the_game_shows" looked for the sections in the source, not on
/// the page. Read from the two pages' own layout files (data/gui/avatar.ron, data/gui/your_home.ron).
///
/// Seen red 2026-12-22 on the steps as they were: "Plant: press I, Garden > Variety Greens and Beans >
/// Plant: Garden is on the Home page".
#[test]
fn every_quest_step_names_the_page_its_section_is_on() {
    use crate::gui::pages::{avatar, your_home};
    let text = |rel: &str| String::from_utf8(read(rel)).unwrap();
    let you = avatar::layout::parse(&text("gui/avatar.ron")).expect("avatar.ron reads");
    let on_avatar: Vec<&str> = you.columns.iter().flat_map(|c| &c.sections).map(|s| avatar::layout::name(s)).collect();
    let home = your_home::layout::parse(&text("gui/your_home.ron")).expect("your_home.ron reads");
    let at_home: Vec<&str> = home.things.iter().map(|s| humanity_core::i18n::t_dyn(&format!("inventory.{s}"))).collect();
    assert!(on_avatar.contains(&"Status") && at_home.contains(&"Garden") && at_home.contains(&"Mining"), "{on_avatar:?} {at_home:?}");
    // (By its name in the menu, which is what a person presses.)
    let page = humanity_core::i18n::t("nav.your_home");
    let reg = QuestRegistry::from_ron_dir(&data_dir().join("quests"));
    let (mut wrong, mut named) = (Vec::new(), 0);
    for s in reg.quests.values().flat_map(|q| &q.steps) {
        // The way a step says it: "I > Home > Mining > M-12", "press I, Avatar > Status".
        let way: Vec<&str> = s.description.split([':', '>', ',']).map(str::trim).collect();
        for (i, w) in way.iter().enumerate() {
            let before = i.checked_sub(1).map_or("", |j| way[j]);
            if at_home.contains(w) {
                named += 1;
                if before != page {
                    wrong.push(format!("{}: {w} is on {page}", s.description));
                }
            } else if on_avatar.contains(w) && before == page {
                wrong.push(format!("{}: {w} is on Avatar", s.description));
            }
        }
    }
    assert!(named >= 4, "the garden's and the drone's steps were read, {named}");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// ── A returning player ─────────────────────────────────────────────────

/// A PLAYER WHO FINISHED THE OLD FIRST STEPS IS NOT SENT BACK (2026-10-04).
/// First Steps was two steps (iron ore, some iron); it is now the eight-step
/// opening under the same id. A save from before, with First Steps finished
/// and Toolsmith under way, is applied the way a launch applies it (the
/// fresh player accepts First Steps, then the save replaces their quests),
/// and the quests run: First Steps stays finished and the HUD's line is
/// Toolsmith's.
///
/// Red, run with the save's quests not applied: "a player who finished the
/// old First Steps is not sent back to its first step".
#[test]
fn a_player_who_finished_the_old_first_steps_is_not_sent_back() {
    let data = opening_store();
    let ship = ship_on("r0-32-0");
    let mut world = hecs::World::new();
    let player = new_player(&mut world, &ship);
    world
        .insert(
            player,
            (
                humanity_core::ecs::components::Name("Returning".into()),
                humanity_core::ecs::components::Appearance::default(),
                humanity_core::ecs::components::Outfit::default(),
            ),
        )
        .unwrap();
    let mut save = humanity_systems::persistence::WorldSave::new_offline("My Homestead", "homestead");
    let mut before = QuestTracker::default();
    before.completed_quests.push("gs_first_steps".into());
    before.accept_quest("gs_toolsmith");
    save.quests = Some(before);
    crate::save_load::apply_save_to_world(&mut world, &save);
    let mut quests = QuestSystem::new();
    for _ in 0..3 {
        quests.tick(&mut world, 1.0, &data);
    }
    let t = world.get::<&QuestTracker>(player).unwrap();
    assert!(!t.is_active("gs_first_steps"), "a player who finished the old First Steps is not sent back to its first step");
    assert!(t.is_completed("gs_first_steps"), "First Steps stays finished");
    assert_eq!(t.active_quests.first().map(|q| q.quest_id.as_str()), Some("gs_toolsmith"), "the HUD's quest line is Toolsmith's");
    assert!(
        QuestRegistry::from_ron_dir(&data_dir().join("quests")).get("gs_toolsmith").unwrap().after == After::Quest("gs_first_steps".into()),
        "Toolsmith still follows First Steps, by the id the old saves hold"
    );
}

/// EVERYBODY'S FIRST MINUTES ARE DONE IN THE WORLD, HOME OR NO HOME (docs/design/first-hour-2027-01.md, 2027-01-02: "walk to the
/// square, get a free meal there, ride the tram ... It works for a visitor too, who has no home"). The opening every new character
/// is given, walked twice from where a newcomer stands: by somebody in a world of their own, and by a guest on a server, with no
/// home aboard. Each step's place is aboard for both, and each is done by what the game itself reports of it, and not before.
/// Then First Steps, at home: it starts for the one, and for the guest it waits, says nothing and is not lost.
#[test]
fn everybody_walks_around_the_ship_first() {
    use crate::engine::quest_hooks;
    use crate::gui::{GuiQuest, GuiState};
    let starts = Starts::load(&data_dir());
    let quest = starts.default_start().opening.clone().expect("everybody is given a quest");
    let def = quest_def(&quest);
    assert!(!def.needs_home && def.shows_way, "{quest} needs no home and shows the way");
    assert!(opening().needs_home && follows(&quest) == opening().id, "First Steps comes after it, and waits for a home");
    let rule = humanity_ship::arrivals::Rule::load(&data_dir()).expect("data/ship/newcomers.ron");
    let map = humanity_ship::floor_map::FloorMapFile::load(&data_dir()).expect("the floor map");
    let machines = humanity_ship::machines::MachineHome::load_ship(&data_dir());

    for at_home in [true, false] {
        let who = if at_home { "somebody in a world of their own" } else { "a guest with no home aboard" };
        let ship = ship_on("r0-32-0");
        let ship = if at_home { ship } else { ship.put_home_away().expect("a home can be put away") };
        let arrivals = humanity_ship::arrivals::Arrivals::of(&ship, machines.as_ref(), &data_dir(), Some(&map), &rule);
        let arrival = if at_home { arrivals.alone(&ship, &map, &rule.alone).expect("a spot for one alone") } else { arrivals.spots[0] };
        let mut data = opening_store();
        publish_front_door(&mut data, Some(&ship));
        publish_ship_places(&mut data, Some(&ship));
        publish_ship_spots(&mut data, &data_dir(), Some(&ship));
        data.insert("camera_position", arrival);

        let mut world = hecs::World::new();
        let player = crate::save_load::spawn_player_of_start(&mut world, starts.default_start());
        let mut gui = GuiState::default();
        gui.servers.server_url = "https://recording.invalid".to_string();
        gui.chat.ws_client = Some(crate::net::ws_client::WsClient::recording().0);
        gui.chat.ws_identified = true;
        gui.chat.chat_active_channel = "general".into();
        let (mut food, mut quests) = (FoodSystem::new(&data_dir()), QuestSystem::new());
        let mut step = |gui: &mut GuiState, world: &mut hecs::World, data: &DataStore| {
            quest_hooks::report(gui, data);
            food.tick(world, 1.0, data);
            quests.tick(world, 1.0, data);
            let t = world.get::<&QuestTracker>(player).unwrap();
            t.active_quests.iter().find(|q| q.quest_id == quest).map_or(def.steps.len(), |q| q.current_step)
        };

        let mut stands = arrival;
        for (i, s) in def.steps.iter().enumerate() {
            assert_eq!(step(&mut gui, &mut world, &data), i, "{who}: {:?} is not done before they do it", s.description);
            // To where the line on the floor leads.
            if let Some(id) = s.goes_to() {
                let dests = data.get::<DestinationList>("quest_destinations").unwrap();
                let dest = dests.destinations.iter().find(|d| d.id == id).unwrap_or_else(|| panic!("no destination {id}"));
                let to = dest.target(stands, Aboard::of(&data)).unwrap_or_else(|| panic!("{who}: {id} is not aboard"));
                let at = to + Vec3::Y * 1.7;
                assert_eq!(dest.distance_from(at, Aboard::of(&data)), Some(0.0), "{who}: {id} is where the way leads");
                let walk = Vec3::new(at.x - stands.x, 0.0, at.z - stands.z).length();
                // Everything but the home is round the square.
                assert!(walk < if id == "a_home" { 400.0 } else { 130.0 }, "{who}: {id} is {walk:.0} m from the step before");
                if let QuestObjective::Eat { .. } = s.objective {
                    let hall = dest.volume(Aboard::of(&data), stands).expect("a hall");
                    let stores = crate::relay::handlers::ship_stores::Provisions::parse(&String::from_utf8(read("food/ship_stores.ron")).unwrap()).unwrap();
                    assert!(stores.stores.iter().any(|st| st.place == hall.id), "{} has no food store", hall.id);
                }
                data.insert("camera_position", at);
                if s.place.is_some() {
                    assert_eq!(step(&mut gui, &mut world, &data), i, "{who}: being there is not doing it: {:?}", s.description);
                }
                stands = at;
            }
            match &s.objective {
                QuestObjective::Travel { .. } => {}
                QuestObjective::Eat { .. } => {
                    world.get::<&mut Inventory>(player).unwrap().add_item("ration_basic_0", 1, 99);
                    *data.get::<Mutex<Option<String>>>("consume_request").unwrap().lock().unwrap() = Some("ration_basic_0".into());
                }
                // Hello by a line in the chat; to one of the crew in the test below.
                QuestObjective::Do { act } if act == ACT_HELLO => {
                    assert!(crate::gui::pages::chat::send_composed_content(&mut gui, "hello"), "the line goes out");
                }
                // engine/doings_tests.rs looks round and up, engine/trams_tests.rs rides, and the mirror is the test below.
                QuestObjective::Do { act } => gui.player.quest_acts.push(*ACTS.iter().find(|a| **a == act.as_str()).expect("an act the game tells of")),
                other => panic!("{:?}: nothing here shows that {who} can do {other:?}", s.description),
            }
            assert_eq!(step(&mut gui, &mut world, &data), i + 1, "{who}: {:?} is done by doing it", s.description);
        }

        let first_steps = |world: &hecs::World| world.get::<&QuestTracker>(player).unwrap().active_quests.iter().find(|q| q.quest_id == "gs_first_steps").map(|q| q.current_step);
        assert!(world.get::<&QuestTracker>(player).unwrap().is_completed(&quest), "{who}: all of it is done");
        assert_eq!(first_steps(&world), Some(0), "{who}: First Steps is theirs");
        let said = data.get::<Mutex<Vec<String>>>("player_notices").expect("the game's notices").lock().unwrap().clone();
        assert!(said.iter().any(|n| n.contains(&def.name)), "{who}: the steps are told: {said:?}");
        // Seen in the game 2026-12-28: a guest was told "Next: Plant: I > Home > Garden".
        assert_eq!(said.iter().any(|n| n.contains(&opening().name)), at_home, "{who}: First Steps is announced to whoever can do it: {said:?}");
        gui.on_screen("vitals");
        step(&mut gui, &mut world, &data);
        assert_eq!(first_steps(&world), Some(usize::from(at_home)), "{who}: at home it goes on, and a guest's waits");
        if !at_home {
            // The day they have a home, it goes on from where it was.
            publish_front_door(&mut data, Some(&ship_on("r0-32-0")));
            step(&mut gui, &mut world, &data);
            gui.on_screen("vitals");
            step(&mut gui, &mut world, &data);
            assert_eq!(first_steps(&world), Some(1), "with a home, First Steps goes on");
        }
    }

    // On the HUD: the quest that can be done, and never the one that waits for a home.
    let waits = GuiQuest { id: "gs_first_steps".into(), name: "First Steps".into(), waits_for_home: true, ..Default::default() };
    let aboard = GuiQuest { id: quest.clone(), name: def.name.clone(), ..Default::default() };
    let hud = |quests: &[GuiQuest]| crate::gui::pages::hud::hud_quest(quests).map(|q| q.id.clone());
    assert_eq!(hud(&[waits.clone(), aboard.clone()]), Some(quest.clone()));
    assert_eq!(hud(&[aboard.clone(), waits.clone()]), Some(quest.clone()));
    // On the Avatar page: what can be done now first, though the one that waits was taken first; the rest as they were taken.
    let mine = GuiQuest { id: "mine".into(), ..Default::default() };
    let mut listed = [waits.clone(), aboard.clone(), mine];
    GuiQuest::waiting_last(&mut listed);
    assert_eq!(listed.map(|q| q.id), [quest.clone(), "mine".to_string(), waits.id.clone()]);
    assert_eq!(hud(&[waits]), None, "nothing about a home they do not have");
}

/// HELLO IS HELLO, to whoever it is said (2027-01-02): a word with one of the crew counts as a line in the chat does, for somebody
/// with no server has nobody in the chat.
#[test]
fn a_word_with_one_of_the_crew_is_a_hello() {
    let talk = std::fs::read_to_string(Path::new(env!("HUMANITY_REPO_ROOT")).join("src/gui/talk/mod.rs")).unwrap();
    let open = &talk[talk.find("pub fn open_for(").expect("talk::open_for")..];
    assert!(open[..open.find("\n}").unwrap()].contains("quests::ACT_HELLO"), "a talk card that opens says hello");
    // And a mirror, when it opens the looks.
    let lib = std::fs::read_to_string(Path::new(env!("HUMANITY_REPO_ROOT")).join("src/lib.rs")).unwrap();
    let open = &lib[lib.find("fn open_showroom(").expect("open_showroom")..];
    assert!(open[..open.find("\n    }\n").unwrap()].contains("quests::ACT_MIRROR"), "a mirror that opens is looked into");
}

/// THE WAY THERE, AND ITS SWITCH: a line starts once for each step that is done somewhere, never over a way of their own; stopped, it
/// stays stopped. Switched off (Avatar > Quests) none starts and the step's own goes, and nothing else changes.
#[test]
fn the_line_on_the_floor_leads_once_and_can_be_switched_off() {
    use crate::engine::quest_hooks::show_the_way;
    use crate::gui::{Guide, GuideTo, GuiState};
    let step = |n: usize, place: &str| Some((("q".to_string(), n), Some((place.to_string(), format!("the {place}")))));
    let leads = |gui: &GuiState| match &gui.world.guide {
        Some(g) => match &g.to {
            GuideTo::Place(id) => Some(id.clone()),
            other => panic!("not to a place: {other:?}"),
        },
        None => None,
    };
    let mut gui = GuiState::default();
    assert!(gui.prefs.settings.quest_way, "it is on until somebody switches it off");
    show_the_way(&mut gui, step(1, "food_hall"));
    assert_eq!(leads(&gui).as_deref(), Some("food_hall"));
    gui.world.guide = None;
    show_the_way(&mut gui, step(1, "food_hall"));
    assert_eq!(leads(&gui), None, "a guide they stopped stays stopped");
    let own = || Some(Guide::to(GuideTo::Place("recreation".into()), "the recreation room".into()));
    gui.world.guide = own();
    show_the_way(&mut gui, step(4, "town_hall"));
    assert_eq!(leads(&gui).as_deref(), Some("recreation"), "their own guide stays");

    // Off: the line the step began goes at once, and the next step starts none.
    gui.world.guide = None;
    show_the_way(&mut gui, step(5, "tram"));
    assert_eq!(leads(&gui).as_deref(), Some("tram"));
    gui.prefs.settings.quest_way = false;
    show_the_way(&mut gui, step(5, "tram"));
    assert_eq!(leads(&gui), None, "switched off, it goes");
    show_the_way(&mut gui, step(6, "a_home"));
    assert_eq!(leads(&gui), None, "and none starts");
    // One they asked for themselves is theirs, to the same place as a step's too.
    gui.world.guide = Some(Guide::to(GuideTo::Place("a_home".into()), "a home".into()));
    show_the_way(&mut gui, step(6, "a_home"));
    assert_eq!(leads(&gui).as_deref(), Some("a_home"), "one they asked for stays");
    gui.world.guide = None;
    // On again: this step's line starts.
    gui.prefs.settings.quest_way = true;
    show_the_way(&mut gui, step(6, "a_home"));
    assert_eq!(leads(&gui).as_deref(), Some("a_home"));
}
