//! The homestead's simulation built with no GPU at all (the headless sim runner's increment 1,
//! 2026-11-15): no wgpu Instance, no window, no EngineState. The same three startup calls the
//! windowed game makes (lib.rs `resumed`: `sim_boot::boot`, the data registries, the starter
//! vehicles, the save's progress) and the world entry's `world_sim::build`, then a check that the
//! sim holds what the windowed game holds once it has entered the world: every system, the home's
//! rooms and walls, a live entity for every machine the world load draws, the home's air, and the
//! player standing in their home.
//!
//! Seen red 2026-11-15 before the gate was trusted: with the machines' spawn loop in `build`
//! skipped (`resolved.iter().take(0)`), it failed "no machines placed" at the first machine check.
//! (Its first draft also failed, rightly: it asked for an entity for EVERY drawn machine, and a
//! machine with no simulated role, furniture, has none in the windowed game either; the check is
//! now the power and water machines, and every live machine at its drawn spot.)
use super::*;
use crate::engine::sim_boot;
use humanity_core::ecs::components::{Controllable, HomeMachine, MachineInstanceId};

/// The game's data folder, as the windowed game finds it.
fn data_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// A saves folder of this test's own, empty, so no player's save is read or written.
fn scratch_saves(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("hos-world-sim-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("scratch saves folder");
    dir
}

/// Boot the sim and enter the homestead the way the windowed game does, with no GPU (the same
/// calls the soak and the day tests make, engine/sim_home.rs `enter`).
fn enter_homestead(tag: &str) -> (sim_boot::SimBoot, GuiState, WorldSim) {
    let home = crate::engine::sim_home::enter(&data_dir(), scratch_saves(tag));
    (home.sim, home.gui, home.built)
}

#[test]
fn the_homestead_sim_builds_with_no_gpu() {
    let (sim, gui, built) = enter_homestead("homestead");

    // Every system the startup registers is registered (none skipped or conditional), in the
    // order lib.rs ticks them.
    let registrations = include_str!("sim_boot.rs").matches("system_runner.register(").count();
    assert!(registrations >= 24, "sim_boot registers {registrations} systems; the game ran 24 when this was written");
    assert_eq!(sim.system_runner.count(), registrations, "a registration in sim_boot.rs did not run");
    let ids = sim.system_runner.cost_ids();
    let unique: std::collections::BTreeSet<&str> = ids.iter().copied().collect();
    assert_eq!(unique.len(), ids.len(), "two systems share a cost id: {ids:?}");

    // The ship assembled with the home on its plot (not the legacy fallback), with rooms, a
    // spawn room and walls to collide with.
    assert!(gui.build.ship_structure.is_some(), "the ship did not assemble: {}", gui.build.construction_save_note);
    assert!(built.fallback_layout.is_none());
    assert!(built.boot_plot.is_some(), "the home stands on no plot");
    assert!(!built.room_info.is_empty(), "the home has no rooms");
    assert!(!built.wall_colliders.is_empty(), "the home has no walls to walk into");
    assert!(built.homestead_bounds.is_some());

    // The machines against what the world load draws (home_meshes::placements_of, what
    // build_machine_bodies is given): every live machine is a drawn one, standing where it is
    // drawn, and every drawn machine with a power or water role is live (a machine with no
    // simulated role, a chair or a shelf, is drawn and has no entity, in both paths).
    let placed = built.machines.as_ref().expect("the default household has a machine layout");
    assert!(!placed.world_pos.is_empty(), "no machines placed");
    let drawn: std::collections::BTreeMap<String, (f32, f32, f32)> = crate::engine::home_meshes::placements_of(&gui)
        .expect("the world load's placements")
        .into_iter()
        .map(|p| (p.id, p.pos))
        .collect();
    let world = &sim.game_world.world;
    let live: std::collections::BTreeMap<String, Vec3> = world
        .query::<(&HomeMachine, &MachineInstanceId, &humanity_core::ecs::components::Transform)>()
        .iter()
        .map(|(_, id, t)| (id.0.clone(), t.position))
        .collect();
    assert!(!live.is_empty(), "no machine is live");
    for (id, at) in &live {
        let pos = drawn.get(id).unwrap_or_else(|| panic!("machine {id} is live but the world load draws no such machine"));
        assert!(
            (at.x - pos.0).abs() < 1e-3 && (at.z - pos.2).abs() < 1e-3,
            "machine {id} is live at {at:?} but drawn at {pos:?}"
        );
    }
    let home = gui.homes.home_machines.as_ref().expect("the household's layout");
    let roles: Vec<String> = home
        .all_instances()
        .iter()
        .filter(|inst| drawn.contains_key(&inst.id))
        .filter(|inst| home.catalog.get(&inst.machine).is_some_and(|d| d.power.is_some() || d.is_water_machine()))
        .map(|inst| inst.id.clone())
        .collect();
    assert!(!roles.is_empty(), "the household draws no machine with a power or water role");
    let missing: Vec<&String> = roles.iter().filter(|id| !live.contains_key(*id)).collect();
    assert!(missing.is_empty(), "the world load draws {} powered or water machines with no live entity: {missing:?}", missing.len());

    // The home breathes its own air (the default start's `own_air`): one sealed air space.
    let air = world.query::<&humanity_systems::atmosphere::HomeAir>().iter().count();
    assert_eq!(air, 1, "the home's air spaces");

    // The player: one controllable body, arriving inside a room of their home.
    assert_eq!(world.query::<&Controllable>().iter().count(), 1, "the player's body");
    let spawn = built.spawn.expect("the home says where the player arrives");
    let inside = built.room_info.iter().any(|r| {
        let (lo, hi) = (r.center - r.dimensions * 0.5, r.center + r.dimensions * 0.5);
        spawn.position.cmpge(lo).all() && spawn.position.cmple(hi).all()
    });
    assert!(inside, "the player arrives at {:?}, inside no room", spawn.position);
}

/// THE SHIP'S AIR RUNS IN THE GAME ITSELF (2026-12-22, docs/design/ship-life-support.md section 12):
/// its model comes with the registries, its system is one of the startup's, and it follows the
/// world's clock. Nothing has stepped it before the first tick (no rings), so the tick is what
/// starts it; then an hour of the night adds carbon dioxide and an hour of the morning takes some.
#[test]
fn the_ships_air_follows_the_worlds_clock() {
    let (mut sim, _gui, _built) = enter_homestead("ship-air");
    let air = |sim: &sim_boot::SimBoot| humanity_systems::ship_air::for_save(&sim.data_store);
    assert!(air(&sim).is_empty(), "something stepped the ship's air before the first tick");
    let mut to_hour = |hour: f32| {
        *sim.data_store
            .get::<std::sync::Mutex<Option<f32>>>("time_set_hour_request")
            .expect("the clock's own request")
            .lock()
            .unwrap() = Some(hour);
        sim.system_runner.tick(&mut sim.game_world.world, 0.02, &sim.data_store);
        let ship = air(&sim);
        assert_eq!(ship.rings.len(), 2, "the steel ship's two rings");
        ship.rings[0].co2_g_m3
    };
    let (four, five) = (to_hour(4.0), to_hour(5.0));
    assert!(five > four, "an hour of the night added nothing: {four} then {five} g/m3");
    let (nine, ten) = (to_hour(9.0), to_hour(10.0));
    assert!(ten < nine, "an hour of daylight took nothing: {nine} then {ten} g/m3");
}

/// THE COMMONS BREATHES THE RING'S AIR (2026-12-22, docs/design/ship-life-support.md 12.10, rung c):
/// the survival context there is the first ring's own temperature, humidity and oxygen, as the
/// ship's air stands; it reads the ring the home is on and not the other; and foul air on the ring is
/// not the home's, which keeps its own. Seen red 2026-12-22 with the shared places given the fixed
/// good air they had until then: "left: (21.0, 0.4, true), right: (20.0, 0.5, true)".
#[test]
fn a_person_in_the_commons_breathes_the_rings_air() {
    use humanity_core::ecs::components::EnvironmentContext;
    use humanity_systems::ship_air::{self, ShipAir};
    let mut home = crate::engine::sim_home::enter(&data_dir(), scratch_saves("ring-air"));
    home.sim.system_runner.tick(&mut home.sim.game_world.world, 0.02, &home.sim.data_store);
    let commons = home.gui.build.ship_structure.as_ref().and_then(|s| s.guest_spawn()).expect("the ship has a Commons");
    let at_home = home.built.spawn.as_ref().expect("the person arrives somewhere").position;
    let mut breathe = |eye: glam::Vec3| {
        let place = home.place(eye);
        crate::engine::survival_env::publish(&home.sim.game_world.world, &mut home.sim.data_store, &mut home.gui, &place);
        let env = home.sim.data_store.get::<EnvironmentContext>("environment_context").expect("published").clone();
        (env, ship_air::ring_air(&home.sim.data_store, ship_air::HOME_RING).expect("the ring has air"))
    };
    let (env, ring) = breathe(commons);
    assert_eq!((env.ambient_temp_c, env.relative_humidity), (ring.temp_c, ring.humidity));
    assert_eq!((env.co2_ppm, env.o2_pct), (ring.co2_ppm, ring.o2_pct), "the gases a person breathes there");
    assert!(env.sealed && env.pressure_kpa > 100.0 && env.o2_kpa() > 19.0, "{env:?}");
    drop(breathe);
    // The first ring's oxygen down to a third and its water up by half; the second left alone.
    {
        let mut ship = home.sim.data_store.get::<std::sync::Mutex<ShipAir>>(ship_air::STATE_KEY).expect("registered").lock().unwrap();
        ship.rings[0].o2_g_m3 *= 0.35;
        ship.rings[0].vapour_g_m3 *= 1.6;
    }
    let mut breathe = |eye: glam::Vec3| {
        let place = home.place(eye);
        crate::engine::survival_env::publish(&home.sim.game_world.world, &mut home.sim.data_store, &mut home.gui, &place);
        home.sim.data_store.get::<EnvironmentContext>("environment_context").expect("published").clone()
    };
    let foul = breathe(commons);
    let home_air = breathe(at_home);
    let enough = humanity_systems::bad_air::numbers(&home.sim.data_store).no_oxygen.enough_kpa as f32;
    assert!(foul.o2_kpa() < enough && foul.relative_humidity > 1.5 * env.relative_humidity, "the Commons, on a ring short of oxygen: {foul:?}");
    assert!(foul.o2_pct < 10.0, "a third of the oxygen: {foul:?}");
    assert!(home_air.o2_kpa() > 19.0 && home_air.relative_humidity < foul.relative_humidity, "the home keeps its own air: {home_air:?}");
    assert!(home_air.o2_pct > 20.0 && (100.0..3000.0).contains(&home_air.co2_ppm), "and its own gases: {home_air:?}");
}

/// UNDER THE HOMES A PERSON BREATHES THE HALL'S AIR (2026-12-22, docs/design/ship-life-support.md 13): in the
/// hangar halls, which are none of the ship's zones, it is the ring's while the hall is whole, and the hall's own
/// once something holes it; the street over it keeps the ring's. The hole outlasts a data file saved while the
/// game runs. Seen red 2026-12-22 with the halls read as outside the hull, where there is none: "hall-1-14, whole:
/// EnvironmentContext { ... pressure_kpa: 0.0, co2_ppm: 420.0, o2_pct: 0.0 ... }".
#[test]
fn a_person_under_the_homes_breathes_the_halls_air() {
    use humanity_core::ecs::components::EnvironmentContext;
    use humanity_systems::sealing;
    let mut home = crate::engine::sim_home::enter(&data_dir(), scratch_saves("hall-air"));
    let tick = |home: &mut crate::engine::sim_home::Homestead, dt: f32| home.sim.system_runner.tick(&mut home.sim.game_world.world, dt, &home.sim.data_store);
    tick(&mut home, 0.02);
    let commons = home.gui.build.ship_structure.as_ref().and_then(|s| s.guest_spawn()).expect("the ship has a Commons");
    let breathe = |home: &mut crate::engine::sim_home::Homestead, eye: glam::Vec3| {
        let place = home.place(eye);
        crate::engine::survival_env::publish(&home.sim.game_world.world, &mut home.sim.data_store, &mut home.gui, &place);
        home.sim.data_store.get::<EnvironmentContext>("environment_context").expect("published").clone()
    };
    // Straight down through the Commons' deck to the first place under it that is a hall or a strip.
    let below = (1..60).map(|m| commons - glam::Vec3::Y * m as f32).find(|p| sealing::air_below(&home.sim.data_store, p.as_dvec3()).is_some()).expect("something under the Commons");
    let part = sealing::with(&home.sim.data_store, |s| s.part_name(sealing::SHIP, below.as_dvec3())).flatten().expect("its name");
    let (street, whole) = (breathe(&mut home, commons), breathe(&mut home, below));
    assert!(whole.sealed && whole.o2_kpa() > 19.0, "{part}, whole: {whole:?}");
    assert!((whole.co2_ppm / street.co2_ppm - 1.0).abs() < 1.0e-3 && whole.ambient_temp_c == street.ambient_temp_c, "the ring's air: {whole:?} and {street:?}");
    let far_below = breathe(&mut home, commons - glam::Vec3::Y * 200.0);
    assert!(far_below.pressure_kpa == 0.0, "outside the hull there is none: {far_below:?}");
    sealing::with(&home.sim.data_store, |s| s.open(sealing::SHIP, &part, sealing::SPACE, 100.0, (sealing::Cause::Attack, sealing::Maker::Attacker), sealing::Now { day: 0.0, clock_speed: 1.0 })).unwrap().expect("a hole");
    for _ in 0..600 {
        sealing::with(&home.sim.data_store, |s| s.step(1.0));
    }
    let holed = breathe(&mut home, below);
    println!("{part} with 100 m2 open for ten minutes: {:.1} kPa", holed.pressure_kpa);
    assert!((85.0..100.0).contains(&holed.pressure_kpa) && holed.o2_kpa() < whole.o2_kpa(), "{holed:?}");
    assert!((breathe(&mut home, commons).pressure_kpa - street.pressure_kpa).abs() < 0.01, "the street over it");
    let mut fresh = humanity_core::hot_reload::data_store::DataStore::new();
    crate::engine::registries::load_data_registries(&mut fresh, &data_dir());
    home.sim.data_store.absorb(fresh);
    let after = breathe(&mut home, below);
    assert_eq!(after.pressure_kpa, holed.pressure_kpa, "a data file was saved: {after:?}");
}

/// THE HOMESTEAD'S THREE HENS LIVE IN THEIR RUN (2026-12-22, data/entities/livestock.ron's
/// `Room("room-coop")`): a new home has three, standing on the coop's own floor, and two minutes of
/// their wandering keeps each one inside the run's fences, clear of them by a hen's width, and clear
/// of the composter in its corner. The home's animals page has a row for each, fed and watered from
/// the home. Until then the flock stood by the old acre's grain field, which this home does not have,
/// so the coop was empty.
///
/// Seen red 2026-12-22 with `home_content` empty: "the homestead keeps 0 hens"; and with a spread of
/// 3 m: "after 0 s a hen stands at Vec3(17.512276, 0.0, 33.511486), at or through the fence".
#[test]
fn the_homesteads_three_hens_live_in_their_run() {
    use humanity_core::ecs::components::{Creature, Transform};
    let mut home = crate::engine::sim_home::enter(&data_dir(), scratch_saves("hens"));
    // The run as the design draws it, whose edges ARE its fences. The game's own room box is found on
    // a half-metre grid and stops short of them.
    let (min, max) = {
        let ship = home.gui.build.ship_structure.as_ref().expect("the ship");
        let plot = &ship.zones[ship.home_zone_index()];
        let run = plot.body.zones.iter().find(|z| z.id == "room-coop").expect("the homestead's coop");
        let min = Vec3::from(plot.origin) + Vec3::from(run.origin);
        (min, min + Vec3::from(run.size))
    };
    let composter = home.built.machines.as_ref().expect("the household's machines").world_pos["composter_1"];
    let hens = |home: &crate::engine::sim_home::Homestead| -> Vec<(Vec3, f32)> {
        home.sim
            .game_world
            .world
            .query::<(&Creature, &Transform, &humanity_systems::livestock::HerdSlot)>()
            .iter()
            .map(|(c, t, _)| {
                assert_eq!(c.def_id, "chicken", "only hens live at this home");
                (t.position, c.body_side)
            })
            .collect()
    };
    let first = hens(&home);
    assert_eq!(first.len(), 3, "the homestead keeps {} hens", first.len());
    let mut walked = 0.0f32;
    for s in 0..120 {
        for (at, side) in hens(&home) {
            // Her body and the half of a fence that stands inside the run's edge.
            let clear = side + 0.1;
            assert!(
                (min.x + clear..=max.x - clear).contains(&at.x) && (min.z + clear..=max.z - clear).contains(&at.z),
                "after {s} s a hen stands at {at:?}, at or through the fence of {min:?} to {max:?}"
            );
            assert!((at.y - composter.y).abs() < 0.05, "a hen at height {}, the coop's floor at {}", at.y, composter.y);
            assert!(Vec3::new(at.x - composter.x, 0.0, at.z - composter.z).length() > 0.6, "a hen stands in the composter at {at:?}");
        }
        let was = hens(&home);
        home.step(1.0);
        walked += was.iter().zip(hens(&home)).map(|((a, _), (b, _))| (*a - b).length()).sum::<f32>();
    }
    assert!(walked > 3.0, "three hens walked {walked} m in two minutes");
    let rows = humanity_systems::animal_care::herd_rows(&home.sim.game_world.world, &home.sim.data_store);
    assert_eq!(rows.len(), 3, "a row for each hen: {rows:?}");
}

/// BUG-732: THE HENS GO WITH THE HOME TO THE PLOT A SERVER GIVES. The world is built with the home on
/// the default plot, and a server's welcome moves it to the plot it gave this player
/// (engine/home_plot.rs `move_home`). The hens are kept in a room (`Room("room-coop")`, 2026-12-22),
/// and the move carried only what is kept by a machine, so every player but the one holding the first
/// plot had their hens walking in that neighbour's coop, and none in their own. The move as it was,
/// by the machines alone, is made here first and carries none of them: that is the bug, and what says
/// this test can fail.
#[test]
fn the_hens_go_with_the_home_to_the_plot_a_server_gives() {
    use crate::engine::home_plot::{carry_animals, machine_shifts, Anchors};
    use humanity_core::ecs::components::{Creature, Transform};
    let mut home = crate::engine::sim_home::enter(&data_dir(), scratch_saves("hens-move"));
    let hens = |home: &crate::engine::sim_home::Homestead| -> Vec<(Vec3, Vec3)> {
        let world = &home.sim.game_world.world;
        world.query::<(&Creature, &Transform, &humanity_systems::livestock::HerdSlot)>().iter().map(|(c, t, _)| (c.anchor, t.position)).collect()
    };
    let was = hens(&home);
    assert_eq!(was.len(), 3, "the homestead's hens");
    // What `move_home` does, without the pictures: the ship with the home on the second plot, its rooms
    // found again, and then what is kept by the machines and the rooms carried.
    let before = Anchors::of(&home.gui);
    let from = home.gui.build.ship_structure.as_ref().and_then(|s| s.home_plot()).expect("the home's plot").clone();
    let moved = humanity_ship::ship_structure::ShipStructure::load_and_assemble_shipped(&data_dir(), Some("r0-30-0")).expect("the home stands on r0-30-0");
    let to = moved.home_plot().expect("r0-30-0").clone();
    assert_ne!(from.id, to.id, "the home moves");
    let rooms = humanity_ship::room_types::RoomTypeRegistry::load(&data_dir());
    home.gui.world.room_bounds = rooms.room_bounds(&moved.generate_meshes().room_info);
    home.gui.build.ship_structure = Some(moved);
    let after = Anchors::of(&home.gui);
    let by_machines = machine_shifts(&before.machines, &after.machines);
    assert!(!by_machines.is_empty(), "the home's machines moved with it");
    assert_eq!(carry_animals(&mut home.sim.game_world.world, &by_machines), 0, "no hen is kept by a machine: the move as it was left them all behind");
    let went = carry_animals(&mut home.sim.game_world.world, &before.shifts_to(&after));
    assert_eq!(went, 3, "{went} of 3 hens went with the home");
    let step = Vec3::from(to.origin) - Vec3::from(from.origin);
    for ((anchor, at), (anchor2, at2)) in was.iter().zip(hens(&home)) {
        assert!((anchor2 - *anchor - step).length() < 1e-3 && (at2 - *at - step).length() < 1e-3, "a hen at {at:?} went to {at2:?}, not by {step:?}");
    }
}

/// BUG-737: A GUEST'S HENS GO WITH THE HOME PUT AWAY. A full ship has no plot for a guest, so their home is put away off
/// the ship, and a home put away has no rooms: the hens, kept by their coop, had nothing to go with and stood on the
/// first plot, somebody else's. Out with the home, onto no plot, and back to where they were when it comes back.
#[test]
fn a_guest_s_hens_go_with_the_home_that_is_put_away_and_come_back_with_it() {
    use crate::engine::home_plot::{carry_animals, over_plot, Anchors};
    use humanity_core::ecs::components::{Creature, Transform};
    let mut home = crate::engine::sim_home::enter(&data_dir(), scratch_saves("hens-away"));
    let hens = |home: &crate::engine::sim_home::Homestead| -> Vec<(Vec3, Vec3)> {
        let world = &home.sim.game_world.world;
        world.query::<(&Creature, &Transform, &humanity_systems::livestock::HerdSlot)>().iter().map(|(c, t, _)| (c.anchor, t.position)).collect()
    };
    let was = hens(&home);
    assert_eq!(was.len(), 3, "the homestead's hens");
    let on_its_plot = home.gui.build.ship_structure.clone().expect("the ship");
    let rooms = humanity_ship::room_types::RoomTypeRegistry::load(&data_dir());
    // What `move_home` does, without the pictures.
    let mut stand = |home: &mut crate::engine::sim_home::Homestead, ship: humanity_ship::ship_structure::ShipStructure| {
        let before = Anchors::of(&home.gui);
        home.gui.world.room_bounds = rooms.room_bounds(&ship.generate_meshes().room_info);
        home.gui.build.ship_structure = Some(ship);
        carry_animals(&mut home.sim.game_world.world, &before.shifts_to(&Anchors::of(&home.gui)))
    };
    let away = on_its_plot.put_home_away().expect("the home is put away");
    assert_eq!(stand(&mut home, away), 3, "the hens go with the home that is put away");
    for (_, at) in hens(&home) {
        assert!(on_its_plot.plots.iter().all(|p| !over_plot(at, p.aabb())), "a guest's hen at {at:?} stands on a plot");
    }
    assert_eq!(stand(&mut home, on_its_plot), 3, "and come back with it");
    for ((anchor, at), (anchor2, at2)) in was.iter().zip(hens(&home)) {
        assert!((anchor2 - *anchor).length() < 1e-3 && (at2 - *at).length() < 1e-3, "a hen of {at:?} came back to {at2:?}");
    }
}

/// BUG-578: THE STARTER CAR PARKS ON ITS HOME'S STREET, at the berth its design names
/// (data/homes/shipped/homestead.ron `berth`, docs/design/home-grid.md section 12.10), not in the
/// garden. `sim_boot::starter_vehicles` stood every starter at a fixed (14, 0, 10), which on the
/// generated ship is the homestead's garden, among the beds and inside its fence. Every vehicle a
/// new home starts with must stand whole on the street the garden's gate opens onto, on the
/// street's floor, over no plot, clear of the gate's walk and of each other, with nothing standing
/// in its lane along the street, so it can be driven off either way.
#[test]
fn the_starter_car_parks_on_its_home_s_street() {
    let (sim, gui, built) = enter_homestead("berth");
    let ship = gui.build.ship_structure.as_ref().expect("the ship assembled");
    let plot = ship.home_plot().expect("the home stands on a plot");
    let street = ship.zones.iter().find(|z| z.id == plot.door.zone).expect("the plot's door opens onto a street");
    let slo = street.origin_vec();
    let shi = slo + Vec3::new(street.body.width, street.body.height, street.body.depth);
    let kits = sim
        .data_store
        .get::<humanity_systems::vehicles::VehicleKitRegistry>("vehicle_kit_registry")
        .expect("the vehicle kits");
    let world = &sim.game_world.world;
    let cars: Vec<(String, Vec3, glam::Quat)> = world
        .query::<(&humanity_core::ecs::components::Vehicle, &humanity_core::ecs::components::Transform)>()
        .iter()
        .map(|(v, t)| (v.item_id.clone(), t.position, t.rotation))
        .collect();
    assert!(!cars.is_empty(), "a new home starts with no vehicle");
    assert_eq!(cars.len(), kits.starters().count(), "a new home starts with its starter vehicles: {cars:?}");
    let gate = (plot.door.lat - plot.door.width / 2.0, plot.door.lat + plot.door.width / 2.0);
    let mut footprints: Vec<(Vec3, Vec3, String)> = Vec::new();
    for (id, at, rot) in &cars {
        let body = kits.get_vehicle(id).unwrap_or_else(|| panic!("{id} has no kit")).body_m;
        let (lo, hi) = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .iter()
            .map(|(sx, sz)| *at + *rot * Vec3::new(sx * body.0 / 2.0, 0.0, sz * body.2 / 2.0))
            .fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(lo, hi), c| (lo.min(c), hi.max(c)));
        let name = format!("the {id} at ({:.2}, {:.2}, {:.2})", at.x, at.y, at.z);
        assert!(
            lo.x >= slo.x - 1e-3 && hi.x <= shi.x + 1e-3 && lo.z >= slo.z - 1e-3 && hi.z <= shi.z + 1e-3,
            "{name} is not on its home's street {} (x {:.2} to {:.2}, z {:.2} to {:.2}): it spans x {:.2} to {:.2}, z {:.2} to {:.2}",
            street.id, slo.x, shi.x, slo.z, shi.z, lo.x, hi.x, lo.z, hi.z
        );
        assert!((at.y - slo.y).abs() < 1e-3, "{name} is not on the street's floor (y {:.2})", slo.y);
        for p in &ship.plots {
            let (plo, phi) = p.aabb();
            let over = lo.x < phi.x && hi.x > plo.x && lo.z < phi.z && hi.z > plo.z;
            assert!(!over, "{name} stands over plot {}", p.id);
        }
        assert!(hi.z <= gate.0 || lo.z >= gate.1, "{name} stands in front of the garden's gate (its walk is z {:.2} to {:.2})", gate.0, gate.1);
        footprints.push((lo, hi, name));
    }
    for (i, a) in footprints.iter().enumerate() {
        for b in &footprints[i + 1..] {
            let over = a.0.x < b.1.x && a.1.x > b.0.x && a.0.z < b.1.z && a.1.z > b.0.z;
            assert!(!over, "{} and {} overlap", a.2, b.2);
        }
    }
    // Its lane along the whole street: no wall a car's body would meet (from just over the floor
    // to 1.4 m up) stands in it. Each wall is walked in 5 cm steps, its thickness counted. The
    // street's two ends are left out: each plot's street is one 55 m cell, and the wall across
    // each end is the edge of the ship built so far (the ship generator joins the ways later).
    let floor = slo.y;
    const END_M: f32 = 0.5;
    for (lo, hi, name) in &footprints {
        for w in built.wall_colliders.iter().filter(|w| w.y0 < floor + 1.4 && w.y1 > floor + 0.05) {
            let steps = ((w.b.0 - w.a.0).hypot(w.b.1 - w.a.1) / 0.05).ceil().max(1.0) as usize;
            let t = w.half_thickness;
            let hit = (0..=steps)
                .map(|i| i as f32 / steps as f32)
                .map(|s| (w.a.0 + (w.b.0 - w.a.0) * s, w.a.1 + (w.b.1 - w.a.1) * s))
                .find(|&(x, z)| x > lo.x - t && x < hi.x + t && z > slo.z + END_M && z < shi.z - END_M);
            assert!(hit.is_none(), "{name} cannot be driven off along the street: the wall from {:?} to {:?} stands in its lane at {hit:?}", w.a, w.b);
        }
    }
}

/// WHAT THE DOCK'S PRINTER FINISHED PARKS BESIDE WHAT STANDS THERE. Two trucks arrive at a home whose starters
/// are on its berth: each takes a free place in the same row, on nobody, and the starters stay where they are. One
/// of the starters driven off, the next arrival takes its place.
///
/// The printer itself is one machine of the world, named for its type, with no pose, and no line of the home's.
#[test]
fn what_the_docks_printer_finished_parks_beside_what_stands_there() {
    use humanity_core::ecs::components::{MachineInstanceId, SharedMachine, ToPark, Transform, Vehicle};
    let (mut sim, gui, _) = enter_homestead("arrivals");
    let ship = gui.build.ship_structure.as_ref().expect("the ship assembled");
    let world = &mut sim.game_world.world;
    let shared: Vec<String> = world.query::<(&MachineInstanceId, &SharedMachine)>().without::<&Transform>().iter().map(|(i, _)| i.0.clone()).collect();
    assert_eq!(shared, ["dock_printer"]);

    let truck = (4.9, 1.9);
    let arrive = |world: &mut hecs::World| {
        let at = Transform { position: Vec3::ZERO, rotation: glam::Quat::IDENTITY, scale: Vec3::ONE };
        world.spawn((Vehicle { item_id: "truck_pickup_0".into() }, at, ToPark { size: truck }))
    };
    let places = |world: &hecs::World| world.query::<(hecs::Entity, &Vehicle, &Transform)>().iter().map(|(e, _, t)| (e, t.position)).collect::<std::collections::BTreeMap<_, _>>();
    let before = places(world);
    let new = [arrive(world), arrive(world)];
    sim_boot::park_arrivals(world, Some(ship));
    let after = places(world);
    assert!(before.iter().all(|(e, at)| after[e] == *at), "the starters stay where they are");
    assert_eq!(world.query::<&ToPark>().iter().count(), 0, "nobody waits any more");
    let (first, second) = (ship.home_berth_spots(&[truck])[0].0, ship.home_berth_spots(&[truck, truck])[1].0);
    let along = (second - first).normalize();
    for (e, at) in &after {
        let off = *at - first;
        assert!((off - along * off.dot(along)).length() < 0.1, "{at} is out of the row");
        for (o, other) in &after {
            assert!(e == o || (*other - *at).length() > truck.0, "{at} and {other} overlap");
        }
    }

    let starter = *before.keys().next().expect("a starter");
    let left = after[&starter];
    world.despawn(starter).expect("driven off");
    let next = arrive(world);
    sim_boot::park_arrivals(world, Some(ship));
    let now = places(world);
    assert!((now[&next] - left).length() < 0.2, "the next takes the place left free: {} against {left}", now[&next]);
    assert!(new.iter().all(|e| now[e] == after[e]), "and nobody else moves");
}
