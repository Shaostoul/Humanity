//! The mining drone's running costs (first-hour audit S5, 2026-10-12): its energy from
//! the home's grid, its wear and service, the two modes, and the time away. Each test
//! names the deliberate break it was seen failing against.

use super::*;
use humanity_core::ecs::components::Battery;
use crate::electrical::ElectricalSystem;
use std::collections::HashMap;
use std::sync::Mutex;

type Order = Option<String>;

/// One hold of the shipped drone, in grams of rock.
const LOAD: u32 = 85_000;

fn data_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// Every craft as shipped (data/mining/drones.ron).
fn all_craft() -> Drones {
    Drones::from_ron(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/mining/drones.ron"))).expect("the shipped drone data parses")
}

/// The drone a home comes with, as shipped.
fn shipped() -> DroneSpec {
    all_craft().drones[0].clone()
}

/// A DataStore with the drone's data registered, in Realistic or Simplified, holding `unit`, which flies. The
/// file's other craft are there to be built.
fn store(spec: DroneSpec, realistic: bool, unit: DroneUnit) -> DataStore {
    let mut data = DataStore::new();
    let items = ItemRegistry::from_csv(include_bytes!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/items.csv"))).expect("items.csv");
    data.insert("item_registry", items);
    data.insert(BOOK_KEY, RockBook::from_ron(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/asteroids/rock.ron"))).expect("rock.ron"));
    data.insert("commission_drone", Mutex::new(Order::None));
    data.insert("auto_mine_order", Mutex::new(Order::None));
    crate::notices::register(&mut data);
    data.insert(HANGAR_KEY, Mutex::new(Hangar::with(&spec, unit)));
    let mut all = all_craft();
    let slot = all.drones.iter().position(|s| s.id == spec.id).expect("a craft of the file");
    all.drones[slot] = spec;
    data.insert(CRAFT_KEY, all);
    data.insert(REQUEST_KEY, Mutex::new(Option::<DroneRequest>::None));
    data.insert(READOUT_KEY, Mutex::new(Option::<DroneReadout>::None));
    data.insert(MODE_KEY, Mutex::new(if realistic { Mode::Realistic } else { Mode::Simplified }));
    data
}

/// MINING DRONE OFF MEANS OFF (2026-11-11, Settings > Gameplay > Mining drone, Off): with a flat
/// battery, no home power at all and a two-trip service interval, Keep mining flies trip after
/// trip: the drone is never held for a charge, adds no wear, and a drone already due for its
/// service flies too.
///
/// Seen red 2026-11-11 with the tick's Off top-up taken out (Off charging as Simplified, from a
/// grid that is not there): "with the drone off it flies three trips or more from a flat battery
/// and no power, past its service: 0 loads".
#[test]
fn the_drone_off_flies_free() {
    let mut spec = shipped();
    spec.service_trips = 2.0;
    let worn = DroneUnit { pack_wh: 0.0, wear_trips: 2.0, ..DroneUnit::new(&spec) };
    let data = store(spec.clone(), false, worn);
    *data.get::<Mutex<Mode>>(MODE_KEY).unwrap().lock().unwrap() = Mode::Off;
    keep_mining(&data);
    let mut world = hecs::World::new();
    let player = world.spawn((Inventory::new(16), Controllable));
    world.spawn((rock(),));
    let mut sys = DroneSystem::new();
    for _ in 0..400 {
        sys.tick(&mut world, 1.0, &data);
    }
    let loads = loads(&world, player);
    assert!(loads >= 3, "with the drone off it flies three trips or more from a flat battery and no power, past its service: {loads} loads");
    let u = unit_now(&data);
    assert_eq!(u.wear_trips, 2.0, "no wear added");
    assert!(notices(&data).iter().all(|n| !n.contains("due for its service") && !n.contains("cannot take off")), "never held: {:?}", notices(&data));
}

/// A drone with an empty battery.
fn flat(spec: &DroneSpec) -> DroneUnit {
    DroneUnit { pack_wh: 0.0, ..DroneUnit::new(spec) }
}

/// One of the home's battery banks (data/machines/home.ron's figures) on island 0.
fn bank(world: &mut hecs::World, charge_wh: f32) -> hecs::Entity {
    world.spawn((
        Battery { charge_wh, capacity_wh: 4000.0, max_charge_w: 2000.0, max_discharge_w: 2000.0 },
        PowerCircuit { island: 0 },
    ))
}

/// An asteroid no test here gets to the end of.
fn rock() -> AsteroidBody {
    AsteroidBody {
        id: "rock".into(),
        name: "Asteroid R-1".into(),
        kind: "metallic".into(),
        diameter_m: 100.0,
        rock_t: 2.0e6,
        position: [0.0, 0.0, 0.0],
    }
}

fn commission(data: &DataStore) {
    *data.get::<Mutex<Order>>("commission_drone").unwrap().lock().unwrap() = Some("rock".into());
}

fn keep_mining(data: &DataStore) {
    *data.get::<Mutex<Order>>("auto_mine_order").unwrap().lock().unwrap() = Some("rock".into());
}

fn notices(data: &DataStore) -> Vec<String> {
    crate::notices::said(&data)
}

fn unit_now(data: &DataStore) -> DroneUnit {
    unit(data).expect("the drone's state is registered")
}

fn shown(data: &DataStore) -> DroneReadout {
    readout(data).expect("the drone system showed the panel something")
}

fn flying(world: &hecs::World) -> usize {
    world.query::<&Drone>().iter().count()
}

fn banks_wh(world: &hecs::World) -> f32 {
    world.query::<&Battery>().iter().map(|b| b.charge_wh).sum()
}

/// How many whole holds of rock have come home.
fn loads(world: &hecs::World, player: hecs::Entity) -> u32 {
    world.get::<&Inventory>(player).unwrap().count_item("rock_metal_g") / LOAD
}

/// The game's order: the ElectricalSystem ticks before the DroneSystem.
struct Home {
    electrical: ElectricalSystem,
    drones: DroneSystem,
}

impl Home {
    fn new() -> Self {
        Home { electrical: ElectricalSystem::new(&data_dir()), drones: DroneSystem::new() }
    }
    fn step(&mut self, world: &mut hecs::World, data: &DataStore, dt: f32) {
        self.electrical.tick(world, dt, data);
        self.drones.tick(world, dt, data);
    }
}

/// A TRIP'S ENERGY COMES OUT OF THE HOME. A flat drone at its dock charges from the
/// home's batteries through the electrical sim (two banks, 4 kW of discharge, the
/// dock's 3 kW): 4,264 Wh at 3 kW is 85 minutes, and the banks give up what the
/// battery took. Then it takes off, the trip takes the whole charge, and it wears one
/// trip.
///
/// Seen red 2026-10-12 with `set_charger_draw` asking the grid for 0 W always: "the
/// dock charged it from the home: 0 Wh" (the battery never charged).
#[test]
fn a_trip_takes_its_charge_from_the_home_batteries() {
    let spec = shipped();
    let data = store(spec.clone(), true, flat(&spec));
    let mut world = hecs::World::new();
    world.spawn((Inventory::new(16), Controllable));
    world.spawn((rock(),));
    bank(&mut world, 4000.0);
    bank(&mut world, 4000.0);
    let mut home = Home::new();
    for _ in 0..600 {
        home.step(&mut world, &data, 10.0);
    }
    let u = unit_now(&data);
    assert!(u.charged(&spec), "the dock charged it from the home: {} Wh", u.pack_wh);
    let paid = 8000.0 - banks_wh(&world);
    assert!((paid - spec.trip_wh).abs() < 40.0, "the home's batteries paid for the charge: {paid} Wh");
    assert!(shown(&data).power_line.contains("Charged: ready"), "{}", shown(&data).power_line);

    commission(&data);
    home.step(&mut world, &data, 1.0);
    assert_eq!(flying(&world), 1, "a charged drone takes off");
    let u = unit_now(&data);
    assert!(u.pack_wh < 1.0, "the trip took the whole charge: {} Wh left", u.pack_wh);
    assert_eq!(u.wear_trips, 1.0, "and wore it one trip");
}

/// REALISTIC: A FLAT HOME KEEPS THE DRONE DOCKED, AND SAYS WHY. The banks are empty and
/// nothing generates, so the grid sheds the dock, the battery gets nothing, and a Launch
/// is refused with the reason; the panel says it too. Two hours later it is still
/// docked.
///
/// Seen red 2026-10-12 with `commission_with_costs` skipping its charge check: "a drone
/// without a trip's charge stays docked" (left: 1, right: 0).
#[test]
fn realistic_a_flat_home_keeps_the_drone_docked_and_says_why() {
    let spec = shipped();
    let data = store(spec.clone(), true, flat(&spec));
    let mut world = hecs::World::new();
    world.spawn((Inventory::new(16), Controllable));
    world.spawn((rock(),));
    bank(&mut world, 0.0);
    let mut home = Home::new();
    for _ in 0..3 {
        home.step(&mut world, &data, 1.0);
    }
    commission(&data);
    home.step(&mut world, &data, 1.0);
    assert_eq!(flying(&world), 0, "a drone without a trip's charge stays docked");
    let said = notices(&data);
    assert!(
        said.iter().any(|n| n.contains("cannot take off yet") && n.contains("no power to spare")),
        "the player is told why: {said:?}"
    );
    let r = shown(&data);
    assert!(r.power_line.starts_with("Not charging: the home has no power to spare"), "{}", r.power_line);
    assert_eq!(r.blocked.as_deref(), Some("It holds 0.0 kWh of the 4.3 kWh a trip needs."));
    for _ in 0..720 {
        home.step(&mut world, &data, 10.0);
    }
    assert_eq!(flying(&world), 0, "still docked two hours on");
    assert_eq!(unit_now(&data).pack_wh, 0.0, "and still flat");
}

/// SIMPLIFIED: A FLAT HOME ONLY DELAYS THE TRIP. The same flat home: the Launch waits
/// for the battery, the dock charges it anyway at its 3 kW, and the drone takes off by
/// itself 85 minutes later, wearing half a trip. The home's empty banks gave nothing.
///
/// Seen red 2026-10-12 with `charge_at_dock` charging nothing when the grid shed the
/// dock in Simplified too: "it took off by itself once charged" (left: 0, right: 1).
#[test]
fn simplified_a_flat_home_only_delays_the_trip() {
    let spec = shipped();
    let data = store(spec.clone(), false, flat(&spec));
    let mut world = hecs::World::new();
    world.spawn((Inventory::new(16), Controllable));
    world.spawn((rock(),));
    bank(&mut world, 0.0);
    let mut home = Home::new();
    for _ in 0..3 {
        home.step(&mut world, &data, 1.0);
    }
    commission(&data);
    home.step(&mut world, &data, 1.0);
    assert_eq!(flying(&world), 0, "not yet");
    assert!(unit_now(&data).waiting_for.is_some(), "the Launch waits for the battery");
    let said = notices(&data);
    assert!(said.iter().any(|n| n.contains("takes off when it holds a trip's 4.3 kWh")), "{said:?}");
    assert_eq!(shown(&data).held_target.as_deref(), Some("Asteroid R-1"));
    // 4,264 Wh at 3 kW: 5,117 s.
    let mut waited = 0.0;
    while flying(&world) == 0 && waited < 6000.0 {
        home.step(&mut world, &data, 10.0);
        waited += 10.0;
    }
    assert_eq!(flying(&world), 1, "it took off by itself once charged");
    assert!((5110.0..5140.0).contains(&waited), "after a trip's charge at 3 kW: {waited} s");
    let u = unit_now(&data);
    assert_eq!((u.wear_trips, u.waiting_for.is_none()), (0.5, true), "half a trip's wear, nothing waiting");
    assert_eq!(banks_wh(&world), 0.0, "the empty banks gave nothing");
}

/// WEAR: A FULL TRIP EACH IN REALISTIC, HALF IN SIMPLIFIED, AND A DRONE DUE FOR ITS
/// SERVICE STAYS DOCKED. With a two-trip service interval (and a charger quick enough
/// that the test need not wait 85 minutes a trip), Keep mining flies two trips in
/// Realistic and four in Simplified, then the drone stays home: told once, and the
/// panel says why.
///
/// Seen red 2026-10-12 with `pay_for_trip` adding no wear: "two trips, then it stays
/// docked" (left: 140, right: 20: it kept flying).
#[test]
fn the_drone_wears_per_trip_and_stays_docked_when_due_for_its_service() {
    for (realistic, trips) in [(true, 2u32), (false, 4u32)] {
        let mut spec = shipped();
        spec.service_trips = 2.0;
        spec.charger_w = 3_600_000.0; // 1,000 Wh a second
        let data = store(spec.clone(), realistic, DroneUnit::new(&spec));
        keep_mining(&data);
        let mut world = hecs::World::new();
        let player = world.spawn((Inventory::new(16), Controllable));
        world.spawn((rock(),));
        bank(&mut world, 4000.0); // the dock needs a home grid; no ElectricalSystem here, so it is always fed
        let mut sys = DroneSystem::new();
        for _ in 0..200 {
            sys.tick(&mut world, 1.0, &data);
        }
        assert_eq!(loads(&world, player), trips, "{trips} trips, then it stays docked (realistic: {realistic})");
        assert_eq!(flying(&world), 0);
        let u = unit_now(&data);
        assert_eq!(u.wear_trips, 2.0, "worn to its service");
        let told = notices(&data).iter().filter(|n| n.contains("due for its service")).count();
        assert_eq!(told, 1, "told once");
        assert_eq!(shown(&data).blocked.as_deref(), Some("Due for its service: it stays docked until it is repaired."));
        assert_eq!(shown(&data).trips_left, 0);
    }
}

/// A SERVICE TAKES ITS PARTS, THE BACKPACK FIRST AND THEN HOME STORAGE, AND ONLY WHEN
/// EVERY PART IS THERE. Missing the rubber: nothing is taken and the player is told
/// what is missing. With it: one carbon fibre sheet from the backpack, the other and the
/// rubber from home storage, and the wear is gone.
///
/// Seen red 2026-10-12 with `service` not taking from home storage: "the rest from home
/// storage" (left: 5, right: 4).
#[test]
fn a_service_takes_its_parts_from_the_backpack_then_home_storage() {
    let spec = shipped();
    let worn = DroneUnit { wear_trips: spec.service_trips, told_worn: true, ..DroneUnit::new(&spec) };
    let mut data = store(spec.clone(), true, worn);
    let stock: HashMap<String, u32> = [("carbon_fiber_sheet_0".to_string(), 5)].into_iter().collect();
    data.insert("home_stock", Mutex::new(stock));
    let mut world = hecs::World::new();
    let mut pack = Inventory::new(16);
    pack.add_item("carbon_fiber_sheet_0", 1, 10);
    let player = world.spawn((pack, Controllable));
    let mut sys = DroneSystem::new();
    let home = |data: &DataStore, id: &str| data.get::<Mutex<HashMap<String, u32>>>("home_stock").unwrap().lock().unwrap().get(id).copied().unwrap_or(0);

    request(&data, DroneRequest::Repair);
    sys.tick(&mut world, 1.0, &data);
    assert_eq!(unit_now(&data).wear_trips, spec.service_trips, "no service without the rubber");
    assert_eq!(world.get::<&Inventory>(player).unwrap().count_item("carbon_fiber_sheet_0"), 1, "nothing taken");
    assert_eq!(home(&data, "carbon_fiber_sheet_0"), 5, "nothing taken");
    assert!(notices(&data).iter().any(|n| n.contains("needs 1 kg Rubber Pellets more")), "{:?}", notices(&data));
    assert!(!shown(&data).can_service, "the panel's Repair is off");

    data.get::<Mutex<HashMap<String, u32>>>("home_stock").unwrap().lock().unwrap().insert("rubber_pellets_g".into(), 1000);
    sys.tick(&mut world, 1.0, &data);
    let r = shown(&data);
    assert!(r.can_service, "every part is on hand now");
    assert_eq!(r.service_parts.iter().map(|p| (p.need, p.have)).collect::<Vec<_>>(), vec![(2, 6), (1000, 1000)]);

    request(&data, DroneRequest::Repair);
    sys.tick(&mut world, 1.0, &data);
    let u = unit_now(&data);
    assert_eq!((u.wear_trips, u.told_worn), (0.0, false), "serviced");
    assert_eq!(world.get::<&Inventory>(player).unwrap().count_item("carbon_fiber_sheet_0"), 0, "the backpack's first");
    assert_eq!(home(&data, "carbon_fiber_sheet_0"), 4, "the rest from home storage");
    assert_eq!(home(&data, "rubber_pellets_g"), 0);
    assert!(notices(&data).iter().any(|n| n.contains("The drone is serviced")), "{:?}", notices(&data));
}

/// THE SHIPPED DATA FITS THE GAME. A hold is what the real drone lifts (data/mining/drones.ron), the
/// data folder's copy is the one built in, and every service part, and every craft a person has to build, is
/// an item a recipe makes.
#[test]
fn a_hold_is_what_the_shipped_drone_lifts_and_its_parts_can_be_made() {
    let spec = shipped();
    let all = all_craft();
    assert_eq!(Drones::load(&data_dir()), Some(all.clone()), "the data folder's copy loads");
    let items_csv = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/items.csv"));
    assert_eq!([0.0, 68.0, 5000.0].map(|km| spec.load_g(km)), [LOAD; 3], "one hold, in grams, however far");
    assert_eq!(load_g(&DataStore::new(), 68.0), LOAD, "and with no drone data, the same");
    let items = ItemRegistry::from_csv(items_csv.as_bytes()).unwrap();
    let recipes = crate::crafting::RecipeRegistry::from_csv(include_bytes!(concat!(
        env!("HUMANITY_REPO_ROOT"),
        "/data/recipes.csv"
    )))
    .unwrap();
    for id in all.drones.iter().flat_map(|s| s.service_parts.iter().map(|(id, _)| id).chain(&s.item)) {
        assert!(items.items.contains_key(id), "{id} is an item");
        assert!(recipes.recipes.values().any(|r| r.outputs.iter().any(|(o, _)| o == id)), "{id} can be made");
    }
}

/// THE TIME AWAY CHARGES ON THE POWER THE HOME COULD SPARE, AND THAT PACES THE TRIPS.
/// Eight hours away with Keep mining, the home sparing 1.5 kW (half the dock's 3 kW): a
/// trip's charge takes 10,234 s, so a full drone flies three trips and is charging the
/// fourth when the player comes back, and the home gave it two trips' charge and the
/// rest. With nothing to spare only the trip already charged flies; in Simplified the
/// dock charges at its own rate anyway and the home pays nothing.
///
/// Seen red 2026-10-12 with `advance_away` launching without charging (the old free
/// drone): "three trips in eight hours" (left: 100, right: 3).
#[test]
fn away_the_dock_charges_on_the_power_the_home_could_spare() {
    let spec = shipped();
    let data = store(spec.clone(), true, DroneUnit::new(&spec));
    keep_mining(&data);
    let mut world = hecs::World::new();
    world.spawn((Inventory::new(16), Controllable));
    world.spawn((rock(),));
    let away = advance_away(&mut world, &data, 8.0 * 3600.0, 1500.0);
    assert_eq!(away.hauls.len(), 3, "three trips in eight hours");
    let wait = f64::from(spec.trip_wh) * 3600.0 / 1500.0;
    let times: Vec<f64> = away.hauls.iter().map(|(t, _)| *t).collect();
    for (got, want) in times.iter().zip([9.0, 9.0 + wait + 9.0, 9.0 + 2.0 * (wait + 9.0)]) {
        assert!((got - want).abs() < 0.01, "home at {times:?}");
    }
    let rest = 8.0 * 3600.0 - times[2];
    let u = unit_now(&data);
    assert!((f64::from(u.pack_wh) - rest * 1500.0 / 3600.0).abs() < 1.0, "charging the fourth: {} Wh", u.pack_wh);
    assert_eq!(u.wear_trips, 3.0);
    let drawn_want = 2.0 * f64::from(spec.trip_wh) + rest * 1500.0 / 3600.0;
    assert!((away.drawn_wh - drawn_want).abs() < 1.0, "the home gave {} Wh, not {drawn_want}", away.drawn_wh);

    // Nothing to spare: the trip already charged, and no more.
    let data = store(spec.clone(), true, DroneUnit::new(&spec));
    keep_mining(&data);
    let mut world = hecs::World::new();
    world.spawn((Inventory::new(16), Controllable));
    world.spawn((rock(),));
    let away = advance_away(&mut world, &data, 8.0 * 3600.0, 0.0);
    assert_eq!((away.hauls.len(), away.drawn_wh), (1, 0.0), "only the trip already charged");

    // Simplified: the dock's own 3 kW, paid by nobody.
    let data = store(spec.clone(), false, DroneUnit::new(&spec));
    keep_mining(&data);
    let mut world = hecs::World::new();
    world.spawn((Inventory::new(16), Controllable));
    world.spawn((rock(),));
    let away = advance_away(&mut world, &data, 8.0 * 3600.0, 0.0);
    assert_eq!((away.hauls.len(), away.drawn_wh), (6, 0.0), "a 5,117 s charge and a 9 s trip each, paid by nobody");
}

/// The Settings hint reads its numbers from the data it describes. Seen red 2026-10-12
/// with `hint_text` given no data: "the hint names a trip's energy".
#[test]
fn the_mode_hint_reads_its_numbers_from_the_data() {
    let spec = shipped();
    let hint = hint_text(Some(&spec));
    assert!(hint.contains("4.3 kWh"), "the hint names a trip's energy: {hint}");
    assert!(hint.contains("3.0 kW") && hint.contains("86 min"), "{hint}");
    assert!(hint.contains("Every 100 trips") && hint.contains("half as fast (200 trips a service)"), "{hint}");
}

/// The tug as shipped.
fn tug() -> DroneSpec {
    all_craft().of("tug").clone()
}

/// THE FURTHER THE ROCK, THE LESS THE TUG BRINGS HOME, by the rocket equation. Each number here is worked
/// from the file's own sizes (300 kg dry, 200 kg of propellant thrown at 2,942 m/s, a tenth kept, 40 minutes
/// a leg): from 60 km, 25 m/s, so 50 m/s of change a leg and 1.0171 times the mass before as after,
/// (500 / 1.0171 - 1.0171 x 320) / 0.0171 = 9.7 t; from 68 km 8.4 t; from 100 km 5.5 t. Close by the
/// hold is the limit, and past some 790 km it can only bring itself.
#[test]
fn the_tug_brings_less_from_further_away() {
    let tug = tug();
    let t = |km: f32| f64::from(tug.load_g(km)) / 1e6;
    for (km, tonnes) in [(10.0, 10.0), (60.0, 9.69), (68.0, 8.44), (100.0, 5.46)] {
        assert!((t(km) - tonnes).abs() < 0.06, "{km} km: {} t, not {tonnes}", t(km));
    }
    assert!(t(300.0) > 1.0 && t(800.0) == 0.0, "{} t from 300 km, {} t from 800 km", t(300.0), t(800.0));
}

/// ONE TUG BUILT IS BROUGHT INTO SERVICE ONCE, AND EACH CRAFT KEEPS ITS OWN CHARGE. Without the item the
/// drone goes on flying and the person is told where to build one. With it in home storage the tug takes over,
/// the item is gone, and it starts with no charge; back to the drone, which is as full as it was, and to the
/// tug again with no second item.
#[test]
fn a_tug_is_brought_into_service_once_and_each_craft_keeps_its_charge() {
    let spec = shipped();
    let mut data = store(spec.clone(), true, DroneUnit { wear_trips: 7.0, ..DroneUnit::new(&spec) });
    data.insert("home_stock", Mutex::new(HashMap::<String, u32>::new()));
    let mut world = hecs::World::new();
    world.spawn((Inventory::new(16), Controllable));
    let mut sys = DroneSystem::new();
    let tugs = |data: &DataStore| data.get::<Mutex<HashMap<String, u32>>>("home_stock").unwrap().lock().unwrap().get("mining_tug_0").copied().unwrap_or(0);
    let mut choose = |world: &mut hecs::World, id: &str| {
        request(&data, DroneRequest::Fly(id.to_string()));
        sys.tick(world, 1.0, &data);
        let r = shown(&data);
        r.craft.iter().map(|c| (c.id.clone(), c.flies, c.owned, c.built)).collect::<Vec<_>>()
    };
    let rows = |tug: (bool, bool, bool)| vec![("drone".to_string(), !tug.0, true, false), ("tug".to_string(), tug.0, tug.1, tug.2)];
    assert_eq!(choose(&mut world, "tug"), rows((false, false, false)), "there is none to fly");
    assert!(notices(&data).iter().any(|n| n.contains("You have no Mining tug yet")), "{:?}", notices(&data));

    data.get::<Mutex<HashMap<String, u32>>>("home_stock").unwrap().lock().unwrap().insert("mining_tug_0".into(), 1);
    assert_eq!(choose(&mut world, "drone"), rows((false, false, true)), "one is built");
    assert_eq!(choose(&mut world, "tug"), rows((true, true, false)), "and brought into service");
    assert_eq!((tugs(&data), unit_now(&data).pack_wh, unit_now(&data).wear_trips), (0, 0.0, 0.0), "out of its item, new and empty");
    assert_eq!(choose(&mut world, "drone"), rows((false, true, false)));
    assert_eq!((unit_now(&data).pack_wh, unit_now(&data).wear_trips), (spec.pack_wh, 7.0), "the drone is as it was left");
    assert_eq!(choose(&mut world, "tug"), rows((true, true, false)), "and the tug needs no second item");
}

/// THE TUG'S FUEL IS THE HOME'S WATER, IN REALISTIC. Charged, with 150 L in the tanks, it stays docked and says
/// what is short; with 500 L it takes off and 300 L are left. In Simplified the ship's stores fill it: it takes
/// off beside empty tanks. Its trip brings home what the rocket equation gives it for the distance.
#[test]
fn the_tugs_fuel_is_the_homes_water_in_realistic() {
    use humanity_core::ecs::components::WaterTank;
    let spec = tug();
    for (realistic, litres, flies, left) in [(true, 150.0, 0, 150.0), (true, 500.0, 1, 300.0), (false, 0.0, 1, 0.0)] {
        let data = store(spec.clone(), realistic, DroneUnit::new(&spec));
        let mut world = hecs::World::new();
        world.spawn((Inventory::new(16), Controllable));
        world.spawn((rock(),));
        world.spawn((WaterTank { liters: litres, capacity_l: 1000.0 },));
        let mut sys = DroneSystem::new();
        commission(&data);
        sys.tick(&mut world, 1.0, &data);
        assert_eq!(flying(&world), flies, "with {litres} L (realistic: {realistic}): {:?}", notices(&data));
        assert!((crate::fluids::tank_litres(&world) - left).abs() < 0.01, "{} L left", crate::fluids::tank_litres(&world));
        if flies == 0 {
            assert!(notices(&data).iter().any(|n| n.contains("out of 200 L of water")), "{:?}", notices(&data));
            assert!(shown(&data).blocked.is_some_and(|b| b.contains("200 L")), "and the panel says it too");
        }
    }
}
