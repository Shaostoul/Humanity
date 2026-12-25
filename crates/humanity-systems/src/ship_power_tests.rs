//! The ship's reactor feed (2026-09-27). Each test says how it was seen red.

use super::*;
use humanity_core::ecs::components::{Battery, PowerCircuit, PowerConsumer, PowerGenerator};
use humanity_core::ecs::systems::System;
use crate::electrical::{ElectricalSystem, PowerStatus};
use std::sync::Mutex;

/// A DataStore with the reactor registered and the Ship life support mode
/// set: `realistic` false is the default, Station-supplied.
fn store(realistic: bool) -> DataStore {
    let mut data = DataStore::new();
    data.insert("power_status", Mutex::new(PowerStatus::default()));
    crate::life_support::register(&mut data);
    crate::life_support::publish(&data, realistic);
    data
}

fn drawn(data: &DataStore) -> SupplyTally {
    tally(data, PLAYER_HOME, POWER)
}

fn status(data: &DataStore) -> PowerStatus {
    *data.get::<Mutex<PowerStatus>>("power_status").unwrap().lock().unwrap()
}

/// The shipped reactor parses and is the figure its data file quotes.
#[test]
fn the_shipped_reactor_is_the_helium_turbine_design() {
    let d = ShipPowerData::parse(SHIP_POWER_RON).expect("parses");
    assert_eq!(d.electric_watts, 302_000_000.0); // net: 50.4% of 600 MW of heat (data file)
    assert!(d.reactor.contains("GTHTR300"));
}

/// ONE REACTOR FOR EVERY 500 HOMES (master plan 1.8 and 1.24), counted ring by ring, so 16,577
/// homes a ring, the ship's until 2026-12-23, have 34 there and not 33.2. Seen red with the count rounded down.
#[test]
fn a_ship_has_a_reactor_for_every_500_homes_ring_by_ring() {
    let d = ShipPowerData::parse(SHIP_POWER_RON).expect("parses");
    let p = ShipPlant::new(&d, 16_577.0, 2);
    assert_eq!((p.reactors, p.homes), (68, 33_154.0));
    assert_eq!(p.watts(), 20.536e9);
    assert_eq!(ShipPlant::new(&d, 500.0, 1).reactors, 1, "a whole section needs one, not two");
    assert!(ShipPowerData::parse(&SHIP_POWER_RON.replace("homes_a_reactor: 500.0", "homes_a_reactor: 0.0")).is_err(), "no homes to a reactor is refused");
}

/// EVERY HOME CAN RUN EVERY MACHINE AT ONCE, AND A STOP BETWEEN THE STARS CAN HAVE AN ORDINARY DAY, WITH
/// REACTORS TO SPARE. The first is what the operator asked of them ("every home could be operating at
/// 100% with all machines running"); the second is what one for every 500 homes is still for, now that
/// a few of them carry every home (master plan 1.25): lamps as bright as the game's day over all of a
/// ring's floor. The spares are at least one in ten, so some can be down for refuelling. A reactor for
/// every 1,000 homes would not light the floor, and nor would the 30 MW reactor the ship had before (70 of
/// them for the 552 that light needs): the last lines hold the sum to both, so it can fail.
#[test]
fn the_ships_reactors_carry_every_home_at_full_power_and_a_floor_in_daylight() {
    let dir = humanity_core::storage::data_dir();
    let (ring, rings) = crate::ship_air::world_ship_rings(&dir).expect("the world ship has homes");
    let plant = ShipPlant::new(&ShipPowerData::parse(SHIP_POWER_RON).expect("parses"), ring.homes, rings);
    let home = crate::grow_machines::load_home(&dir.join("machines").join("home_cell.ron")).expect("the homestead parses");
    let home_w: f64 = home.instances.iter().filter_map(|m| home.catalog.get(&m.machine)).map(|t| f64::from(t.electrical_load_watts())).sum();
    assert!((25_000.0..70_000.0).contains(&home_w), "a homestead with everything on draws {home_w} W, within its own 69 kW line");
    // Drying the ring's air by day, its scrubbers and its workshops, a home's share (power.js, master plan 1.24).
    let ship_w = 8_100.0;
    let every_home = (plant.homes * (home_w + ship_w) / plant.watts_each).ceil();
    // Lamps for the day over a home's share of the floor (data/ship/lamps.ron; cooling.js, master plan 1.25), on
    // 38.35 km2 a ring, the herds' grass among it, beside an ordinary day's kilowatt at home.
    let lamps = humanity_ship::ship_lamps::ShipLamps::load(&dir).expect("the lamps parse");
    let day_lux = f64::from(humanity_ship::sunline::Sunline::load(&dir).expect("the sunline parses").day.lux);
    let lamps_w = lamps.whole_day_watts(38.35e6 / ring.homes, day_lux);
    let daylight = (plant.homes * (lamps_w + 1_000.0 + ship_w) / plant.watts_each).ceil();
    println!("a homestead with everything on: {home_w:.0} W; every home at once takes {every_home} reactors and daylight by lamps {daylight}, of {}", plant.reactors);
    assert!(plant.reactors as f64 >= every_home * 1.1, "{} reactors for {every_home} at full power", plant.reactors);
    assert!(plant.reactors as f64 >= daylight * 1.1, "{} reactors for the {daylight} that light the floor", plant.reactors);
    let half = ShipPowerData::parse(&SHIP_POWER_RON.replace("homes_a_reactor: 500.0", "homes_a_reactor: 1000.0")).expect("parses");
    assert!((ShipPlant::new(&half, ring.homes, rings).reactors as f64) < daylight, "half as many reactors light the floor too, so the sum proves nothing");
    let before = ShipPowerData::parse(&SHIP_POWER_RON.replace("electric_watts: 302000000.0", "electric_watts: 30000000.0")).expect("parses");
    let old = ShipPlant::new(&before, ring.homes, rings);
    assert_eq!(old.watts_each, 30_000_000.0, "the old reactor was put back");
    assert!(old.watts() < plant.homes * (lamps_w + 1_000.0 + ship_w), "the old reactors light the floor too, so the sum proves nothing");
}

/// A HOME ON THE SHIP'S REACTOR NEVER SHEDS, AND EVERY WATT-HOUR IS METERED.
/// Station-supplied: an island with 150 W of its own and 2,500 W of loads
/// (an optional 500 W and a critical 2,000 W) keeps both on for a game hour
/// of one-second ticks, and the ledger holds exactly the 2,350 Wh the reactor
/// gave, to the watt-hour; the Live power card reads 2,350 W now. Seen red
/// with the feed left out of the island's supply (the 500 W load was shed
/// and the 2,000 W one too), and with the metering on raw `f32` (the total
/// drifted).
#[test]
fn a_fed_home_never_sheds_and_is_metered_to_the_watt_hour() {
    let data = store(false);
    let mut world = hecs::World::new();
    spawn_feed_taps(&mut world, PLAYER_HOME, [0]);
    world.spawn((PowerGenerator { output_watts: 150.0, fuel_per_second: 0.0, active: true }, PowerCircuit { island: 0 }));
    let optional = world.spawn((PowerConsumer { draw_watts: 500.0, priority: 5, enabled: true }, PowerCircuit { island: 0 }));
    let critical = world.spawn((PowerConsumer { draw_watts: 2000.0, priority: 1, enabled: true }, PowerCircuit { island: 0 }));
    let mut sys = ElectricalSystem::new(&humanity_core::storage::data_dir());
    for _ in 0..3600 {
        sys.tick(&mut world, 1.0, &data);
    }
    assert!(world.get::<&PowerConsumer>(optional).unwrap().enabled, "the optional load keeps its power");
    assert!(world.get::<&PowerConsumer>(critical).unwrap().enabled, "and the critical one");
    let t = drawn(&data);
    assert!((t.drawn - 2350.0).abs() < 1.0, "metered to the watt-hour: {} Wh", t.drawn);
    assert_eq!(t.returned, 0.0);
    let s = status(&data);
    assert!(s.ship.fed && (s.ship.drawn_w - 2350.0).abs() < 0.01, "{:?}", s.ship);
    assert!((s.ship.drawn_wh - t.drawn).abs() < 1e-9, "the card reads the ledger");
    assert!((s.generation - 150.0).abs() < 1e-3, "generation stays what the home makes: {}", s.generation);
}

/// THE SHIP'S LINE KEEPS A FED ISLAND'S BATTERIES CHARGED (2026-12-19). A home's store for when the
/// ship's power is cut (the pod's battery under the cell home, home-grid.md section 3, on the trunk's
/// island with no load and no generator of its own) charges from the feed at its charge limit,
/// metered as drawn, until it is full, and then nothing more is drawn; nothing is made and nothing
/// goes back. An island whose own generation is short still runs its batteries down before it
/// draws (own generation, then batteries, then the reactor): a battery covering a load is never
/// charged from the ship in the same tick, so it does not cycle. Seen red before the feed charged
/// a battery: the store sat at its 1,000 Wh, nothing drawn.
#[test]
fn the_ships_line_keeps_a_fed_islands_batteries_charged() {
    let data = store(false);
    let mut world = hecs::World::new();
    spawn_feed_taps(&mut world, PLAYER_HOME, [0, 1]);
    let store_bank = world.spawn((
        Battery { charge_wh: 1000.0, capacity_wh: 4000.0, max_charge_w: 2000.0, max_discharge_w: 2000.0 },
        PowerCircuit { island: 0 },
    ));
    // Island 1: a 500 W load with a battery and nothing of its own.
    world.spawn((PowerConsumer { draw_watts: 500.0, priority: 2, enabled: true }, PowerCircuit { island: 1 }));
    let load_bank = world.spawn((
        Battery { charge_wh: 3000.0, capacity_wh: 4000.0, max_charge_w: 2000.0, max_discharge_w: 2000.0 },
        PowerCircuit { island: 1 },
    ));
    let mut sys = ElectricalSystem::new(&humanity_core::storage::data_dir());
    sys.tick(&mut world, 3600.0, &data);
    let s = status(&data);
    let store_wh = world.get::<&Battery>(store_bank).unwrap().charge_wh;
    assert!((store_wh - 3000.0).abs() < 0.5, "an hour at 2,000 W from the ship takes the store from 1,000 to 3,000 Wh: {store_wh}");
    let load_wh = world.get::<&Battery>(load_bank).unwrap().charge_wh;
    assert!((load_wh - 2500.0).abs() < 0.5, "the load's battery carries its hour of 500 W and is not charged from the ship: {load_wh}");
    assert!((s.ship.drawn_w - 2000.0).abs() < 0.5, "what is drawn is the store's charging: {:?}", s.ship);
    assert_eq!((s.generation, s.ship.returned_w), (0.0, 0.0), "nothing made, nothing back: {s:?}");
    // The store fills in the next half hour of the hour, and is then drawn for no more.
    sys.tick(&mut world, 3600.0, &data);
    assert!((world.get::<&Battery>(store_bank).unwrap().charge_wh - 4000.0).abs() < 0.5, "full");
    sys.tick(&mut world, 60.0, &data);
    let s = status(&data);
    assert!(s.ship.drawn_w.abs() < 0.5, "a full store draws nothing (the load's battery still carries its load): {:?}", s.ship);
    let t = drawn(&data);
    assert!((t.drawn - 3000.0).abs() < 1.0 && t.returned == 0.0, "the ledger holds the 3,000 Wh the store took: {t:?}");
}

/// REALISTIC MODE RUNS ON ITS OWN GENERATION AND BATTERIES, AS BEFORE, and the
/// same holds in the default mode on an island with no tap. With nothing of its
/// own at night, a 2,500 W load and a 1,250 Wh bank, the bank carries the load for
/// half an hour, then it is shed, and nothing is drawn from the ship. Seen
/// red with the feed ignoring the mode (`feed_watts` returning the reactor in
/// Realistic: the load stayed on past the flat bank).
#[test]
fn realistic_mode_runs_on_its_own_generation_and_batteries() {
    for (realistic, tapped) in [(true, true), (false, false)] {
        let data = store(realistic);
        let mut world = hecs::World::new();
        if tapped {
            spawn_feed_taps(&mut world, PLAYER_HOME, [0]);
        }
        world.spawn((PowerGenerator { output_watts: 0.0, fuel_per_second: 0.0, active: true }, PowerCircuit { island: 0 }));
        let load = world.spawn((PowerConsumer { draw_watts: 2500.0, priority: 2, enabled: true }, PowerCircuit { island: 0 }));
        let bank = world.spawn((
            Battery { charge_wh: 1250.0, capacity_wh: 4000.0, max_charge_w: 5000.0, max_discharge_w: 5000.0 },
            PowerCircuit { island: 0 },
        ));
        let mut sys = ElectricalSystem::new(&humanity_core::storage::data_dir());
        for _ in 0..1700 {
            sys.tick(&mut world, 1.0, &data);
        }
        assert!(world.get::<&PowerConsumer>(load).unwrap().enabled, "realistic {realistic}: the bank carries it");
        for _ in 0..200 {
            sys.tick(&mut world, 1.0, &data);
        }
        assert!(!world.get::<&PowerConsumer>(load).unwrap().enabled, "realistic {realistic}: shed once the bank is flat");
        assert!(world.get::<&Battery>(bank).unwrap().charge_wh < 1.0);
        assert_eq!(drawn(&data), SupplyTally::default(), "realistic {realistic}: nothing from the ship");
        assert!(!status(&data).ship.fed);
    }
}

/// OWN GENERATION OFFSETS THE REACTOR ONE FOR ONE. A fed 1,000 W load draws
/// 1,000 W from the reactor with nothing of its own, 700 W beside 300 W of
/// panels, and nothing beside 1,300 W, which sends 300 W back to the ship. A
/// SOLAR PANEL BUILT from the blueprint joins the fed home island and takes
/// its 400 W off the draw. Seen red with the feed left out of the island's
/// supply (nothing was drawn), and with the blueprint's `generates` dropped
/// (the built panel was never wired).
#[test]
fn own_solar_offsets_reactor_draw_one_for_one() {
    use crate::construction::{wire_built_generators, BlueprintRegistry, Structure};
    let data = store(false);
    let mut sys = ElectricalSystem::new(&humanity_core::storage::data_dir());
    for (own, want_drawn, want_back) in [(0.0, 1000.0, 0.0), (300.0, 700.0, 0.0), (1300.0, 0.0, 300.0)] {
        let mut world = hecs::World::new();
        spawn_feed_taps(&mut world, PLAYER_HOME, [0]);
        world.spawn((PowerGenerator { output_watts: own, fuel_per_second: 0.0, active: true }, PowerCircuit { island: 0 }));
        world.spawn((PowerConsumer { draw_watts: 1000.0, priority: 2, enabled: true }, PowerCircuit { island: 0 }));
        sys.tick(&mut world, 1.0, &data);
        let s = status(&data).ship;
        assert!((s.drawn_w - want_drawn).abs() < 1e-3 && (s.returned_w - want_back).abs() < 1e-3, "{own} W own: {s:?}");
    }
    // The buildable panel.
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join("blueprints").join("basic.ron");
    let reg = BlueprintRegistry::from_ron(&std::fs::read(path).unwrap()).unwrap();
    let mut world = hecs::World::new();
    spawn_feed_taps(&mut world, PLAYER_HOME, [0]);
    world.spawn((PowerGenerator { output_watts: 0.0, fuel_per_second: 0.0, active: true }, PowerCircuit { island: 0 }));
    world.spawn((PowerConsumer { draw_watts: 1000.0, priority: 2, enabled: true }, PowerCircuit { island: 0 }));
    let panel = world.spawn((Structure { blueprint_id: "solar_panel".into(), health: 1.0, max_health: 1.0, provides: None, uid: 0 },));
    wire_built_generators(&mut world, &reg);
    assert_eq!(world.get::<&PowerCircuit>(panel).unwrap().island, 0, "on the home's fed island");
    sys.tick(&mut world, 1.0, &data);
    assert!((status(&data).ship.drawn_w - 600.0).abs() < 1e-3, "{:?}", status(&data).ship);
}

/// A PLANET SITE IS NOT FED BY THE SHIP'S REACTOR. A panel built at a site on
/// Earth gets the site's own island, and the stove built beside it joins that
/// island, not the home's; at night (its panel at 0 W) the stove's 1,200 W is
/// shed even in the Station-supplied mode, while the same load aboard stays
/// on, and the ledger holds only the home's draw. Seen red with the site's
/// island numbered 0, the home's fed island (`site_island` returning 0: the
/// island check failed), and with the feed left out of the island's supply
/// (the load aboard was shed).
#[test]
fn a_planet_site_is_not_fed_by_the_ships_reactor() {
    use crate::construction::{wire_built_generators, wire_built_stations, BlueprintRegistry, PlanetSite, Structure};
    let data = store(false);
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join("blueprints").join("basic.ron");
    let reg = BlueprintRegistry::from_ron(&std::fs::read(path).unwrap()).unwrap();
    let site = PlanetSite { body: "earth".into(), origin: glam::DVec3::new(0.0, 6_371_000.0, 0.0) };
    let mut world = hecs::World::new();
    spawn_feed_taps(&mut world, PLAYER_HOME, [0]);
    world.spawn((PowerGenerator { output_watts: 0.0, fuel_per_second: 0.0, active: true }, PowerCircuit { island: 0 }));
    let aboard = world.spawn((PowerConsumer { draw_watts: 1200.0, priority: 2, enabled: true }, PowerCircuit { island: 0 }));
    let s = |id: &str| Structure { blueprint_id: id.into(), health: 1.0, max_health: 1.0, provides: None, uid: 0 };
    let panel = world.spawn((s("solar_panel"), site.clone()));
    let stove = world.spawn((s("stove"), site.clone()));
    wire_built_generators(&mut world, &reg);
    wire_built_stations(&mut world, &reg);
    let island = world.get::<&PowerCircuit>(panel).unwrap().island;
    assert_eq!(island, site_island(&site));
    assert_ne!(island, 0, "not the home's island");
    assert_eq!(world.get::<&PowerCircuit>(stove).unwrap().island, island, "the site's stove joins the site's panel");
    // Night at the site, and the stove working.
    world.get::<&mut PowerGenerator>(panel).unwrap().output_watts = 0.0;
    world.get::<&mut PowerConsumer>(stove).unwrap().draw_watts = 1200.0;
    let mut sys = ElectricalSystem::new(&humanity_core::storage::data_dir());
    for _ in 0..3600 {
        sys.tick(&mut world, 1.0, &data);
    }
    assert!(!world.get::<&PowerConsumer>(stove).unwrap().enabled, "no reactor at the site: shed");
    assert!(world.get::<&PowerConsumer>(aboard).unwrap().enabled, "aboard, the reactor carries it");
    assert!((drawn(&data).drawn - 1200.0).abs() < 1.0, "only the home's draw is metered: {:?}", drawn(&data));
}

/// The ledger is shaped for a fleet: homes kept apart, and summed per utility.
#[test]
fn the_fleet_total_sums_every_homes_lines() {
    let mut l = ShipSupplyLedger::default();
    l.record("home", POWER, 100.0, 5.0);
    l.record("home", POWER, 50.0, 0.0);
    l.record("neighbour", POWER, 30.0, 1.0);
    l.record("neighbour", "water", 12.0, 0.0);
    assert_eq!(l.tally("home", POWER), SupplyTally { drawn: 150.0, returned: 5.0 });
    let f = l.fleet_total();
    assert_eq!(f[POWER], SupplyTally { drawn: 180.0, returned: 6.0 });
    assert_eq!(f["water"].drawn, 12.0);
}

/// AN ISLAND OF THE SHIP'S OWN MACHINES IS THE SHIP'S (2026-11-21, `SHIP_MACHINES`): the ship's
/// machines a household file merges in (the Commons' tent humidifier, CO2 fan and fish tank pump)
/// are fed from the ship's bus in EITHER Ship life support mode, metered under the ship's line,
/// and left out of the household's Live power readout, while the household's own island runs as
/// before (Realistic: on what it makes, its load shed). Seen red 2026-11-21 with the ship's tap
/// fed and counted like a household's (`feed_watts`, every island in the readout): "realistic=false:
/// the household's readout leaves the ship's machines out: 124 W".
#[test]
fn an_island_of_the_ships_machines_is_fed_and_metered_as_the_ships() {
    for realistic in [false, true] {
        let data = store(realistic);
        let mut world = hecs::World::new();
        spawn_feed_taps(&mut world, PLAYER_HOME, [0]);
        spawn_feed_taps(&mut world, SHIP_MACHINES, [1]);
        let own = world.spawn((PowerConsumer { draw_watts: 100.0, priority: 5, enabled: true }, PowerCircuit { island: 0 }));
        let commons = world.spawn((PowerConsumer { draw_watts: 24.0, priority: 4, enabled: true }, PowerCircuit { island: 1 }, ShipMachine));
        let mut sys = ElectricalSystem::new(&humanity_core::storage::data_dir());
        for _ in 0..3600 {
            sys.tick(&mut world, 1.0, &data);
        }
        assert!(world.get::<&PowerConsumer>(commons).unwrap().enabled, "realistic={realistic}: the ship powers its own humidifier");
        assert_eq!(world.get::<&PowerConsumer>(own).unwrap().enabled, !realistic, "realistic={realistic}: the household's own load runs as its mode says");
        let ship = tally(&data, SHIP_MACHINES, POWER);
        assert!((ship.drawn - 24.0).abs() < 0.5, "realistic={realistic}: the ship's line meters its machines' 24 Wh: {}", ship.drawn);
        let s = status(&data);
        let household_w = if realistic { 0.0 } else { 100.0 };
        assert!((s.consumption - household_w).abs() < 0.5, "realistic={realistic}: the household's readout leaves the ship's machines out: {} W", s.consumption);
        assert!((drawn(&data).drawn - f64::from(household_w)).abs() < 0.5, "realistic={realistic}: the household's line is its own: {} Wh", drawn(&data).drawn);
    }
}
