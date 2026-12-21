//! The home's view on small worlds made here (the shipped homestead's numbers against each
//! system's own are the engine's gate, engine/home_view_tests.rs, which needs the whole world).

use super::*;
use humanity_core::ecs::components::{AutoRefine, Battery, MachineInstanceId, MachineType, PowerGenerator, SolarPanel, WaterTank};

fn solar(world: &mut hecs::World, id: &str, watts: f32) {
    world.spawn((
        PowerGenerator { output_watts: watts, fuel_per_second: 0.0, active: true },
        SolarPanel { peak_watts: 400.0 },
        MachineInstanceId(id.into()),
        MachineType("solar_panel".into()),
    ));
}

/// Like machines fold (section 4.2: "ten solar panels are one row with a count"): three panels
/// are one generator row of three making what the three make, two batteries one row with their
/// charge together, two mills on the same recipe one row naming both. Seen red 2026-11-28 with
/// the generators given a row each instead of one by type: "three panels are 3 rows".
#[test]
fn like_machines_fold_into_one_row_with_a_count() {
    let mut world = hecs::World::new();
    solar(&mut world, "solar_1", 120.0);
    solar(&mut world, "solar_2", 120.0);
    solar(&mut world, "solar_3", 120.5);
    for (id, wh) in [("bank_1", 1000.0), ("bank_2", 1500.0)] {
        world.spawn((Battery { charge_wh: wh, capacity_wh: 5000.0, max_charge_w: 1000.0, max_discharge_w: 1000.0 }, MachineInstanceId(id.into()), MachineType("battery_bank".into())));
    }
    for id in ["mill_2", "mill_1"] {
        world.spawn((AutoRefine { recipe_id: "mill_flour".into(), keep: Some(20) }, MachineInstanceId(id.into()), MachineType("grain_mill".into())));
    }
    let view = build(&world, &DataStore::new(), 100.0);
    assert_eq!(view.power.generators.len(), 1, "three panels are {} rows", view.power.generators.len());
    let g = &view.power.generators[0];
    assert_eq!((g.machine.as_str(), g.count, g.running, g.watts, g.solar), ("solar_panel", 3, 3, 361.0, true));
    assert_eq!(view.power.batteries.len(), 1, "two banks are {} rows", view.power.batteries.len());
    assert_eq!((view.power.batteries[0].count, view.power.batteries[0].charge_wh), (2, 2500.0));
    assert_eq!(view.machines.len(), 1, "two mills on one recipe are {} rows", view.machines.len());
    assert_eq!(view.machines[0].ids, vec!["mill_1".to_string(), "mill_2".to_string()], "named in order, both");
    assert_eq!(view.machines[0].state, None, "not reported by a crafting tick yet");
}

/// The version moves only with what a person would see (section 4.2's watchers; rung 6's deltas
/// read it): the same home built again later keeps it, a tank's level changed moves it by one.
/// Seen red 2026-11-28 with `same_as` comparing the clock too: "built again 30 s later: version 2".
#[test]
fn the_version_moves_only_when_something_a_person_sees_changed() {
    let mut world = hecs::World::new();
    let tank = world.spawn((WaterTank { liters: 400.0, capacity_l: 1000.0 }, MachineType("cistern".into())));
    let data = DataStore::new();
    let mut first = build(&world, &data, 10.0);
    first.version = HomeView::next_version(None, &first);
    assert_eq!(first.version, 1, "the first view");
    let again = build(&world, &data, 40.0);
    assert_eq!(HomeView::next_version(Some(&first), &again), 1, "built again 30 s later: version {}", HomeView::next_version(Some(&first), &again));
    world.get::<&mut WaterTank>(tank).unwrap().liters = 380.0;
    let changed = build(&world, &data, 41.0);
    assert_eq!(HomeView::next_version(Some(&first), &changed), 2, "the tank fell 20 L");
    assert_eq!(changed.water.tanks[0].litres, 380.0);
}

/// A generator with a dry drum is a hand job (section 3: "a generator to refuel by hand"), and the
/// view's JSON reads back as the same view (the shape a server sends in rung 6). Seen red
/// 2026-11-28 with `needs` skipping the generators: "no Refuel among []".
#[test]
fn a_dry_generator_needs_a_hand_and_the_view_reads_back_from_json() {
    let mut world = hecs::World::new();
    world.spawn((
        PowerGenerator { output_watts: 2000.0, fuel_per_second: 0.001, active: false },
        humanity_core::ecs::components::BurnsFuels(vec!["gasoline_0".into()]),
        crate::inventory::containers::Container::new("steel_fuel_drum", 200.0),
        MachineType("backup_generator".into()),
    ));
    let view = build(&world, &DataStore::new(), 0.0);
    let refuel = Need::Refuel { machine: "backup_generator".into(), count: 1 };
    assert!(view.needs.contains(&refuel), "no Refuel among {:?}", view.needs);
    assert_eq!(view.power.generators[0].running, 0);
    let back: HomeView = serde_json::from_str(&view.to_json()).expect("the view's JSON parses");
    assert_eq!(back, view, "the view read back from its JSON");
}

/// ONLY WHAT BRINGS WATER IN IS A WATER MAKER (BUG-428): of the producers PlumbingSystem counts, the
/// well pump is a maker; the air handler's coil is water given back from the air (`from_air`, and
/// running while it condenses nothing); the cistern's own rain inlet is water arriving into that
/// tank (its fold's `inflow_lpm`); the water heater heats the water it draws and makes none
/// (`treats`). Seen
/// red 2026-11-28 with the old fold, every producer a maker: "makers: [\"air_handler\",
/// \"water_heater\", \"water_pump\", \"water_tank\"]".
#[test]
fn only_what_brings_water_in_is_a_water_maker() {
    use humanity_core::ecs::components::{AirHandler, PowerConsumer, WaterConsumer, WaterProducer};
    let mut world = hecs::World::new();
    world.spawn((WaterProducer { lpm: 2.0, needs_power: true }, PowerConsumer { draw_watts: 400.0, priority: 2, enabled: true }, MachineType("water_pump".into())));
    world.spawn((
        AirHandler { airflow_m3_h: 1842.0, watts: 325.0 },
        WaterProducer { lpm: 0.0, needs_power: true },
        PowerConsumer { draw_watts: 325.0, priority: 2, enabled: true },
        MachineType("air_handler".into()),
    ));
    world.spawn((WaterTank { liters: 4000.0, capacity_l: 8000.0 }, WaterProducer { lpm: 0.1, needs_power: false }, MachineType("water_tank".into())));
    world.spawn((WaterProducer { lpm: 0.0766, needs_power: true }, WaterConsumer { lpm: 0.0766, needs_power: true }, PowerConsumer::default(), MachineType("water_heater".into())));
    let view = build(&world, &DataStore::new(), 0.0);
    let makers: Vec<&str> = view.water.makers.iter().map(|f| f.machine.as_str()).collect();
    assert_eq!(makers, vec!["water_pump"], "makers: {makers:?}");
    assert_eq!((view.water.makers[0].running, view.water.makers[0].lpm), (1, 2.0));
    let air: Vec<(&str, u32, u32, f32)> = view.water.from_air.iter().map(|f| (f.machine.as_str(), f.count, f.running, f.lpm)).collect();
    assert_eq!(air, vec![("air_handler", 1, 1, 0.0)], "the coil is water from the air, condensing none");
    let treats: Vec<&str> = view.water.treats.iter().map(|f| f.machine.as_str()).collect();
    assert_eq!(treats, vec!["water_heater"], "the heater changes water and makes none");
    assert_eq!(view.water.tanks.len(), 1);
    assert_eq!((view.water.tanks[0].machine.as_str(), view.water.tanks[0].inflow_lpm), ("water_tank", 0.1), "the cistern's inlet is on its tank");
}

/// A coil condensing a trickle under a hundredth of a litre a minute still reads as condensing:
/// only a coil condensing nothing is none.
#[test]
fn a_coil_condensing_a_trickle_is_not_none() {
    use humanity_core::ecs::components::{AirHandler, PowerConsumer, WaterProducer};
    let mut world = hecs::World::new();
    world.spawn((AirHandler { airflow_m3_h: 1842.0, watts: 325.0 }, WaterProducer { lpm: 0.003, needs_power: true }, PowerConsumer::default(), MachineType("air_handler".into())));
    world.spawn((WaterProducer { lpm: 0.002, needs_power: false }, MachineType("water_pump".into())));
    world.spawn((WaterTank { liters: 1.0, capacity_l: 2.0 }, WaterProducer { lpm: 0.004, needs_power: false }, MachineType("water_tank".into())));
    let view = build(&world, &DataStore::new(), 0.0);
    assert_eq!(view.water.from_air[0].lpm, 0.01, "a trickle is the least the page shows, not none");
    assert_eq!(view.water.makers[0].lpm, 0.01, "a maker's trickle too");
    assert_eq!(view.water.tanks[0].inflow_lpm, 0.01, "and a tank's inlet (seen red 2026-11-28 with no floor on it: 0.0)");
}

/// A crop of `plant` at `stage` tagged `area` (None: planted by hand in no machine), on place `slot`.
fn crop_in(area: Option<&str>, slot: Option<u32>, stage: &str) -> humanity_core::ecs::components::CropInstance {
    humanity_core::ecs::components::CropInstance {
        crop_def_id: "lettuce".into(),
        growth_stage: stage.into(),
        planted_at: 0.0,
        water_level: 1.0,
        health: 100.0,
        tower_id: area.map(str::to_string),
        tower_slot: slot,
        health_seconds: 0.0,
        growing_seconds: 0.0,
    }
}

/// A SHIP'S MACHINE'S CROPS ARE NOT THE HOME'S (the dashboard, rung D1, 2026-12-18): the operator's
/// page listed the ship's Commons towers and racks among his home's ("Apothecary tower" twice,
/// "Variety tower 1-9"), because the view counted every crop in the world. A crop in a machine
/// marked `ShipMachine` is left out of the areas and the tiles alike. Seen red 2026-12-18 with the
/// ship's machines let in (`HomeGrow::area_of`): "[(\"apoth_c1\", ...), (\"bed_1\", ...)]".
#[test]
fn a_ship_machines_crops_are_not_the_homes() {
    let mut world = hecs::World::new();
    world.spawn((MachineInstanceId("apoth_c1".into()), MachineType("aeroponic_tower_apothecary".into()), crate::ship_power::ShipMachine));
    world.spawn((MachineInstanceId("bed_1".into()), MachineType("warm_bed".into())));
    world.spawn((crop_in(Some("apoth_c1"), Some(0), "seedling"),));
    world.spawn((crop_in(Some("bed_1"), Some(0), "seedling"),));
    let data = DataStore::new();
    let view = build(&world, &data, 0.0);
    let areas: Vec<(&str, &str, u32)> = view.crops.iter().map(|a| (a.area.as_str(), a.machine.as_str(), a.crops)).collect();
    assert_eq!(areas, vec![("bed_1", "warm_bed", 1)], "only the home's own machine");
    let tiles: Vec<String> = tiles::build(&world, &data, 0.0).into_iter().map(|t| t.area).collect();
    assert_eq!(tiles, vec!["bed_1".to_string()], "and only its tiles");
}

/// GROW AREAS COME IN THE ORDER A PERSON COUNTS THEM (rung D1): runs of digits compare as numbers,
/// so the tenth tower follows the ninth (the operator's page put `ntower_10` before `ntower_2`),
/// and the crops in no machine come last. Seen red 2026-12-18 with plain text order: "ntower_02",
/// "ntower_1", "ntower_10", "ntower_2".
#[test]
fn grow_areas_come_in_the_order_a_person_counts_them() {
    let mut ids = vec!["ntower_10", "", "ntower_2", "apoth_1", "ntower_0", "ntower_02", "mush_1", "ntower_1"];
    ids.sort_by(|a, b| natural_order(a, b));
    assert_eq!(ids, vec!["apoth_1", "mush_1", "ntower_0", "ntower_1", "ntower_02", "ntower_2", "ntower_10", ""]);
    let mut world = hecs::World::new();
    for area in [Some("ntower_10"), None, Some("ntower_2"), Some("ntower_9")] {
        world.spawn((crop_in(area, Some(0), "seedling"),));
    }
    let view = build(&world, &DataStore::new(), 0.0);
    let areas: Vec<&str> = view.crops.iter().map(|a| a.area.as_str()).collect();
    assert_eq!(areas, vec!["ntower_2", "ntower_9", "ntower_10", ""]);
    let needs_order: Vec<String> = tiles::build(&world, &DataStore::new(), 0.0).into_iter().map(|t| t.area).collect();
    assert_eq!(needs_order, vec!["ntower_2", "ntower_9", "ntower_10", ""], "the tiles in the same order");
}

/// EVERY GROW MACHINE OF THE HOME IS AN AREA, PLANTED OR NOT (rung D1), with its type, its places
/// and what one is called, from what the farm sows by (the engine's "grow_plots" and
/// "grow_instances", `farming::sowing::places`): a crop tagged with a tower design's id counts
/// under the tower that owns it, a crop tagged with a machine the home does not have (a save's
/// older home) stays its own area with no type, the ship's tower is left out, and every crop is a
/// tile of the area it counts under. Seen red 2026-12-18 with the home's places left out of the
/// areas: no bed area, and the towers with 0 places. The bed is the catalog's grow_bed since
/// 2026-12-20: it was a made-up "warm_bed" that only the soil bed's "_bed" suffix made a soil bed,
/// the suffix BUG-573 took away.
#[test]
fn every_grow_machine_of_the_home_is_an_area_planted_or_not() {
    use crate::farming::lighting::GrowPlot;
    let mut data = DataStore::new();
    let tower = |id: &str, design: &str| GrowPlot { id: id.into(), aliases: vec![design.into()], footprint_m2: 0.09, cups: 50, ..Default::default() };
    data.insert(
        "grow_plots",
        vec![tower("tower_0", "nutrition"), tower("tower_1", "nutrition"), GrowPlot { id: "grow_bed_1".into(), footprint_m2: 2.0, ..Default::default() }, tower("ctower_0", "variety")],
    );
    let mut instances: HashMap<String, Vec<(String, u32)>> = HashMap::new();
    instances.insert("grow_bed".into(), vec![("grow_bed_1".into(), 2)]);
    data.insert("grow_instances", instances);
    let mut world = hecs::World::new();
    world.spawn((MachineInstanceId("ctower_0".into()), MachineType("aeroponic_tower_variety".into()), crate::ship_power::ShipMachine));
    world.spawn((crop_in(Some("nutrition"), Some(3), "seedling"),));
    world.spawn((crop_in(Some("tower_1"), Some(0), "seedling"),));
    world.spawn((crop_in(Some("tower_1"), Some(1), STAGE_DEAD),));
    world.spawn((crop_in(Some("ctower_0"), Some(0), "seedling"),));
    world.spawn((crop_in(Some("ntower_5"), Some(1), "seedling"),));
    world.spawn((crop_in(None, None, "seedling"),));
    let view = build(&world, &data, 0.0);
    let areas: Vec<(&str, &str, u32, &str, u32, u32)> =
        view.crops.iter().map(|a| (a.area.as_str(), a.machine.as_str(), a.places, a.unit.as_str(), a.crops, a.dead)).collect();
    assert_eq!(
        areas,
        vec![
            ("grow_bed_1", "grow_bed", 2, "plot", 0, 0),
            ("ntower_5", "", 0, "", 1, 0),
            ("tower_0", "aeroponic_tower_nutrition", 50, "cup", 1, 0),
            ("tower_1", "aeroponic_tower_nutrition", 50, "cup", 1, 1),
            ("", "", 0, "", 1, 0),
        ]
    );
    let tiles = tiles::build(&world, &data, 0.0);
    let cells: Vec<(&str, Vec<u32>)> = tiles.iter().map(|t| (t.area.as_str(), t.cells.iter().map(|c| c.slot).collect())).collect();
    assert_eq!(cells, vec![("ntower_5", vec![1]), ("tower_0", vec![3]), ("tower_1", vec![0, 1]), ("", vec![0])]);
    for a in &view.crops {
        let n = tiles.iter().find(|t| t.area == a.area).map_or(0, |t| t.cells.len()) as u32;
        assert_eq!(n, a.crops + a.dead, "every crop of {} is a tile", a.area);
    }
}
