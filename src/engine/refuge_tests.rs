//! The refuge, its pod and the house over them, in the homestead as the game enters it (docs/design/ship-life-support.md
//! 13.9). What its air does is held by `humanity_systems::sealing::refuge`'s own tests.

use super::*;
use humanity_core::ecs::components::EnvironmentContext;
use humanity_core::ecs::systems::System;
use humanity_systems::sealing;

fn data_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// The homestead entered, its saves in an empty folder of this test's own.
fn enter(tag: &str) -> crate::engine::sim_home::Homestead {
    let saves = std::env::temp_dir().join(format!("hos-refuge-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&saves);
    std::fs::create_dir_all(&saves).expect("scratch saves folder");
    crate::engine::sim_home::enter(&data_dir(), saves)
}

/// THE POD BREATHES THE STRIP IT STANDS IN, AND THE REFUGE ITS OWN AIR. Whole, all of it is the ring's. With a hole in the
/// strip that its flaps cannot feed, the pod loses its air with it, the refuge at the foot of the lift keeps its
/// own, and its door says so.
#[test]
fn the_pod_loses_its_air_with_the_strip_and_the_refuge_does_not() {
    let mut home = enter("strip");
    home.sim.system_runner.tick(&mut home.sim.game_world.world, 0.02, &home.sim.data_store);
    let r = home.built.ship_air.refuge.expect("the homestead's pod has a refuge");
    let inside = (r.room.0 + r.room.1) * 0.5;
    // The door the game draws and E works is the one its air goes through: one, by hand, at a panel in reach.
    let doors: Vec<_> = humanity_ship::door_panels::ship_panel_placements(home.gui.build.ship_structure.as_ref().expect("the ship")).into_iter().filter(|p| is_its_door(&r, p.center)).collect();
    assert_eq!(doors.len(), 1, "the refuge's door among the ship's");
    assert!(doors[0].control_panel && !doors[0].auto_open && !doors[0].is_window && doors[0].locks.is_empty(), "{:?}", doors[0].center);
    // In the pod, a step outside the refuge's door.
    let pod = r.door + Vec3::new(0.0, 1.7, if inside.z > r.door.z { -1.0 } else { 1.0 });
    let breathe = |home: &mut crate::engine::sim_home::Homestead, eye: Vec3| {
        let place = home.place(eye);
        crate::engine::survival_env::publish(&home.sim.game_world.world, &mut home.sim.data_store, &mut home.gui, &place);
        home.sim.data_store.get::<EnvironmentContext>("environment_context").expect("published").clone()
    };
    for (what, eye) in [("the pod", pod), ("the refuge", inside)] {
        let env = breathe(&mut home, eye);
        assert!(env.sealed && env.o2_kpa() > 19.0, "{what}, whole: {env:?}");
    }
    let part = sealing::with(&home.sim.data_store, |s| s.part_name(sealing::SHIP, pod.as_dvec3())).flatten().expect("the strip the pod stands in");
    let now = sealing::Now { day: 0.0, clock_speed: 1.0 };
    sealing::with(&home.sim.data_store, |s| s.open(sealing::SHIP, &part, sealing::SPACE, 2000.0, (sealing::Cause::Attack, sealing::Maker::Attacker), now)).unwrap().expect("a hole");
    for _ in 0..300 {
        sealing::SealingSystem.tick(&mut home.sim.game_world.world, 1.0, &home.sim.data_store);
    }
    let (holed, kept) = (breathe(&mut home, pod), breathe(&mut home, inside));
    println!("{part} with 2,000 m2 open for five minutes: the pod {:.1} kPa, the refuge {:.1}", holed.pressure_kpa, kept.pressure_kpa);
    assert!(holed.pressure_kpa < 40.0, "the pod: {holed:?}");
    assert!(kept.pressure_kpa > 100.0 && kept.o2_kpa() > 19.0, "the refuge: {kept:?}");
    assert_eq!(refuge::hand(&home.sim.data_store, true, false), Some(Hand::LetAirOut));
}

/// THE HOUSE IS AT ITS RING'S PRESSURE: its walls hold none of their own (13.4), so a ring that has lost two fifths of its
/// air leaves the house short of oxygen too, though 21% of what is left is.
#[test]
fn the_house_loses_its_air_with_the_ring() {
    let mut home = enter("house");
    let at_home = home.built.spawn.as_ref().expect("the person arrives somewhere").position;
    let mut breathe = |missing_kpa: f64| {
        home.sim.system_runner.tick(&mut home.sim.game_world.world, 0.02, &home.sim.data_store);
        {
            let store = &home.sim.data_store;
            let mut ship = store.get::<std::sync::Mutex<humanity_systems::ship_air::ShipAir>>(humanity_systems::ship_air::STATE_KEY).expect("registered").lock().unwrap();
            ship.rings[0].missing_kpa = missing_kpa;
        }
        humanity_systems::atmosphere::AtmosphereSystem::new().tick(&mut home.sim.game_world.world, 1.0, &home.sim.data_store);
        let place = home.place(at_home);
        crate::engine::survival_env::publish(&home.sim.game_world.world, &mut home.sim.data_store, &mut home.gui, &place);
        home.sim.data_store.get::<EnvironmentContext>("environment_context").expect("published").clone()
    };
    let (whole, thin) = (breathe(0.0), breathe(40.0));
    assert!((whole.pressure_kpa - 101.3).abs() < 0.5 && whole.o2_kpa() > 19.0, "whole: {whole:?}");
    assert!((thin.pressure_kpa - 61.3).abs() < 0.5 && thin.o2_kpa() < 13.0 && thin.o2_pct > 20.0, "40 kPa gone: {thin:?}");
}

/// What the door, the gauge and the stores say.
#[test]
fn its_words_say_what_they_show() {
    assert_eq!((push(0.3, 1.8), push(-41.0, 1.8)), ("55 kg".to_string(), "7.5 t".to_string()));
    let air = |kpa: f64| sealing::Air::at(kpa, 20.95, 420.0);
    let now = refuge::Reading { inside: air(101.3), outside: air(60.3), valve_open: true, canisters_kg: 13.8, bottle_kg: 0.3 };
    let said = |kind: &str, now: &refuge::Reading| figure(kind, now, (0.65, 0.777), 0.25);
    assert_eq!(said("pressure_valve", &now), Some(("41.0 kPa more inside the refuge, valve open".to_string(), false)));
    let even = refuge::Reading { outside: air(101.2), valve_open: false, ..now };
    assert_eq!(said("pressure_valve", &even), Some((t("refuge.gauge_even").to_string(), true)));
    assert_eq!(said("co2_canisters", &now), Some(("take up 13.8 kg more: 18 days for one person".to_string(), true)));
    assert_eq!(said("oxygen_bottle", &now), Some(("0.3 kg left: 0 days for one person".to_string(), false)));
    assert_eq!(said("steel_bench", &now), None);
}
