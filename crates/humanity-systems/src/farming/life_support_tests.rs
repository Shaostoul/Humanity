//! Ship life support through the real FarmingSystem tick (2026-09-26): the
//! grow rooms' and the home's air, the air handlers handing the garden's
//! water back to the tanks, the carbon dioxide and the oxygen, and both
//! shipped homes' balance. systems/life_support.rs is the model and
//! data/life_support.ron its numbers. Each test says what was broken to see
//! it red.

use std::collections::HashMap;
use std::sync::Mutex;

use super::fixtures::life_support::*;
use super::humidity::{self, GrowRoom};
use super::lighting::GrowPlot;
use super::*;
use humanity_core::ecs::components::{
    AirHandler, Co2Scrubber, CropInstance, Irrigator, PlumbingCircuit, PowerConsumer, SoilMemory, Transform,
    WaterConsumer, WaterProducer, WaterTank,
};
use humanity_core::ecs::systems::System;
use humanity_core::hot_reload::data_store::DataStore;
use crate::atmosphere::{EnclosedSpace, HomeAir};
use crate::life_support::{self};
use crate::plumbing::PlumbingSystem;

/// The clock's speed in the 20-minute day's units: 1 is 72 game seconds a
/// real second, the pace the store starts at.
fn set_scale(data: &DataStore, scale: f32) {
    data.get::<Mutex<crate::time::GameTime>>("game_time").unwrap().lock().unwrap().time_scale = scale * OLD_S as f32;
}

fn machine(world: &mut hecs::World, at: [f32; 3]) -> hecs::Entity {
    world.spawn((Transform { position: glam::Vec3::from_array(at), ..Default::default() },))
}

/// A 300 m3 greenhouse (room-a) with four 10 m2 plots of lettuce in bed_a,
/// inside a sealed home of `home_m3` (no household), an air handler in the
/// greenhouse and one in the home's own air, the irrigation, and a cistern on
/// one plumbing island with them.
fn greenhouse(home_m3: f32) -> (DataStore, hecs::World, hecs::Entity) {
    let rooms = vec![GrowRoom { id: "room-a".into(), name: "Greenhouse".into(), min: [0.0, 0.0, 0.0], max: [10.0, 3.0, 10.0], ..Default::default() }];
    let plots = vec![GrowPlot { id: "bed_a".into(), pos: [5.0, 0.0, 5.0], footprint_m2: 40.0, ..Default::default() }];
    let mut data = store(rooms, plots);
    data.insert(units::PLOT_AREA_KEY, HashMap::from([("bed_a".to_string(), 10.0_f32)]));
    let mut world = hecs::World::new();
    world.spawn((HomeAir { metabolic_kcal_per_day: 0.0, ..Default::default() }, EnclosedSpace::new_sealed(home_m3)));
    for slot in 0..4 {
        world.spawn((crop(&data, "lettuce", "bed_a", slot, 0.0),));
    }
    for at in [[5.0, 2.7, 1.0], [50.0, 2.7, 50.0]] {
        let e = machine(&mut world, at);
        world
            .insert(
                e,
                (
                    AirHandler { airflow_m3_h: 1842.0, watts: 325.0 },
                    PowerConsumer { draw_watts: 0.0, priority: 2, enabled: true },
                    WaterProducer { lpm: 0.0, needs_power: true },
                    PlumbingCircuit { island: 0 },
                ),
            )
            .unwrap();
    }
    world.spawn((Irrigator, WaterConsumer { lpm: 0.0, needs_power: false }, PlumbingCircuit { island: 0 }));
    let cistern = world.spawn((WaterTank { liters: 7000.0, capacity_l: 20000.0 }, PlumbingCircuit { island: 0 }));
    (data, world, cistern)
}

/// The litres of water vapour every air holds: each grow room's and the
/// home's own, at their volumes.
fn vapour_held_l(world: &hecs::World, data: &DataStore) -> f64 {
    let map = humidity::AirMap::new(world, data, &air());
    let m = memory(world);
    let rooms: f64 = map.rooms.iter().map(|r| m.rooms.get(&r.id).map_or(0.0, |a| a.vapour_g_m3) * r.volume_m3()).sum();
    (rooms + m.home_air.vapour_g_m3 * map.home_volume_m3) / 1000.0
}

/// THE BOUNDARY BETWEEN THE TWO CLOCKS (BUG-092 item 7, docs/PRIORITIES.md
/// blocked 3). The air runs on game hours and the tanks on real minutes, and
/// which is right is the operator's open question. The garden's water crosses
/// as litres a day on both sides, so a day's water must balance on the tank
/// side exactly as it does on the air side, whatever the clock:
///
///   litres drawn for the garden = litres the air handlers return
///                                 + litres the crops keep + litres lost
///
/// Here a greenhouse of lettuce in a sealed home runs until its air settles,
/// then for a day. On the tank side (the plumbing sim's own integration, real
/// minutes) the cistern changes by exactly what the irrigation drew less what
/// the coils returned; per day, drawn less returned is what the lettuce keeps
/// (6.25% of what it breathes out, BVAD 2022) plus what leaked overboard, to
/// within 0.5%. On the air side the ledger closes to the gram: what went into
/// the air less what left it is what it holds. And the same day's figures come
/// out at twice the game speed: the clock changes how long a day lasts, never
/// how many litres it moves. Since the one clock (2026-09-27) the tanks run
/// on game minutes too, so both sides are counted per game day. Seen red two
/// ways: by handing the condensate to the plumbing per hour instead of per
/// minute (the tanks then gained water), and by drawing the lettuce's water
/// without what it keeps (the kept 6% then vanished from the balance).
#[test]
fn the_gardens_water_balances_across_the_two_clocks() {
    let ld = life();
    let mut per_day = Vec::new();
    for scale in [1.0_f32, 2.0] {
        let (data, mut world, cistern) = greenhouse(1000.0);
        set_scale(&data, scale);
        let mut sys = FarmingSystem::new();
        let mut pipes = PlumbingSystem::new();
        let dt = 1.0_f32;
        let mut tick = |world: &mut hecs::World| -> (f64, f64) {
            advance(&data, f64::from(dt * scale));
            sys.tick(world, dt, &data);
            let (d, r) = (demand_lpm(&data), returned_lpm(world));
            pipes.tick(world, dt, &data);
            (d, r)
        };
        // Settle: two game days.
        let settle = (2.0 * 1200.0 / f64::from(scale)) as usize;
        for _ in 0..settle {
            tick(&mut world);
        }
        let (tank0, held0, ledger0) = (world.get::<&WaterTank>(cistern).unwrap().liters, vapour_held_l(&world, &data), home(&world).ledger);
        // One game day, integrated on the plumbing's game minutes.
        let span = (1200.0 / f64::from(scale)) as usize;
        let game_dt = f64::from(dt * scale) * OLD_S;
        let (mut drawn, mut returned) = (0.0f64, 0.0f64);
        for _ in 0..span {
            let (d, r) = tick(&mut world);
            drawn += d * game_dt / 60.0;
            returned += r * game_dt / 60.0;
        }
        let tank1 = world.get::<&WaterTank>(cistern).unwrap().liters;
        let (held1, ledger1) = (vapour_held_l(&world, &data), home(&world).ledger);

        // The tank side: the cistern moved by exactly what crossed.
        assert!((f64::from(tank1 - tank0) - (returned - drawn)).abs() < 0.05, "{scale}x: tank {tank0} -> {tank1}, drawn {drawn}, returned {returned}");
        // Per game day: drawn = returned + kept + lost.
        let game_days = span as f64 * game_dt / 86_400.0;
        let (drawn_d, returned_d) = (drawn / game_days, returned / game_days);
        let reg = data.get::<PlantRegistry>("plant_registry").unwrap();
        let lettuce = reg.get("lettuce").unwrap();
        let plants = f64::from(units::plants_in_plot(lettuce, Some(10.0)));
        let breathed_d = 4.0 * plants * f64::from(lettuce.water_per_day);
        let kept_d = breathed_d * ld.exchange_for("lettuce").kept_l_per_l;
        let lost_d = (ledger1.leaked_l - ledger0.leaked_l) + (ledger1.surface_l - ledger0.surface_l); // per game day
        println!("{scale}x: breathed {breathed_d:.2} L/day, drawn {drawn_d:.2}, returned {returned_d:.2}, kept {kept_d:.2}, lost {lost_d:.4}");
        assert!((drawn_d - (breathed_d + kept_d)).abs() < 1e-3 * drawn_d, "the draw is the breath and the tissue: {drawn_d} vs {}", breathed_d + kept_d);
        let gap = drawn_d - (returned_d + kept_d + lost_d);
        assert!(gap.abs() < 0.005 * drawn_d, "{scale}x: drawn {drawn_d} = returned {returned_d} + kept {kept_d} + lost {lost_d}, off by {gap}");
        // The air side, exact: in less out is what it holds.
        let d_in = (ledger1.breathed_l - ledger0.breathed_l) + (ledger1.humidified_l - ledger0.humidified_l) + (ledger1.people_l - ledger0.people_l);
        let d_out = (ledger1.condensed_l - ledger0.condensed_l) + (ledger1.surface_l - ledger0.surface_l) + (ledger1.leaked_l - ledger0.leaked_l);
        assert!(((held1 - held0) - (d_in - d_out)).abs() < 1e-6 * d_in.max(1.0), "{scale}x air ledger: held {held0} -> {held1}, in {d_in}, out {d_out}");
        assert!((d_in - breathed_d).abs() < 1e-3 * breathed_d, "a game day's breath went into the air: {d_in} vs {breathed_d}");
        per_day.push((drawn_d, returned_d));
    }
    let ((d1, r1), (d2, r2)) = (per_day[0], per_day[1]);
    assert!((d1 - d2).abs() < 1e-3 * d1 && (r1 - r2).abs() < 2e-3 * r1, "a day moves the same litres at either speed: {per_day:?}");
}

/// A long step (a catch-up of twelve game hours in one frame) is sliced and
/// keeps the air's water exact. Seen red by solving it in one slice (the
/// controllers then acted on the air as it stood twelve hours earlier and the
/// greenhouse ended the step saturated).
#[test]
fn a_catch_up_step_keeps_the_airs_water_exact() {
    let (data, mut world, _) = greenhouse(1000.0);
    let mut sys = FarmingSystem::new();
    sys.tick(&mut world, 1.0, &data);
    let (held0, l0) = (vapour_held_l(&world, &data), home(&world).ledger);
    sys.tick(&mut world, 600.0, &data); // 600 real s = 12 game hours
    let (held1, l1) = (vapour_held_l(&world, &data), home(&world).ledger);
    let d_in = (l1.breathed_l - l0.breathed_l) + (l1.humidified_l - l0.humidified_l);
    let d_out = (l1.condensed_l - l0.condensed_l) + (l1.surface_l - l0.surface_l) + (l1.leaked_l - l0.leaked_l);
    assert!(((held1 - held0) - (d_in - d_out)).abs() < 1e-6 * d_in, "held {held0} -> {held1}, in {d_in}, out {d_out}");
    let d = air();
    let rh = d.rh_of(memory(&world).rooms["room-a"].vapour_g_m3, d.room_temp_c);
    assert!((rh - life().grow_room_setpoint_rh).abs() < 0.02, "the greenhouse holds its setpoint through the catch-up: {rh}");
}

/// The air handlers hold both setpoints, return the water and draw along
/// their fan's curve; unpowered, the greenhouse's water stays in the air and
/// its humidity climbs. Seen red by leaving the coil out of the room's sinks
/// (the greenhouse then settled where its leakage alone put it).
#[test]
fn air_handlers_hold_their_setpoints_and_return_the_water() {
    let (data, mut world, _) = greenhouse(1000.0);
    let (ld, d) = (life(), air());
    let mut sys = FarmingSystem::new();
    for _ in 0..3000 {
        advance(&data, 1.0);
        sys.tick(&mut world, 1.0, &data);
    }
    let m = memory(&world);
    let gh = d.rh_of(m.rooms["room-a"].vapour_g_m3, d.room_temp_c);
    let map = humidity::AirMap::new(&world, &data, &d);
    let hm = d.rh_of(m.home_air.vapour_g_m3, map.home_temp_c);
    assert!((gh - ld.grow_room_setpoint_rh).abs() < 0.005, "greenhouse at 75%: {gh}");
    assert!((hm - ld.home_setpoint_rh).abs() < 0.01, "home at 50%: {hm}");
    let returned = returned_lpm(&world) * 1440.0;
    assert!(returned > 0.0 && m.rooms["room-a"].condensate_l_day > 0.0, "the coils hand the water back: {returned} L a day");
    let watts: f64 = world.query::<(&AirHandler, &PowerConsumer)>().iter().map(|(_, p)| f64::from(p.draw_watts)).sum();
    let want = 325.0 * (ld.fan_power_share(m.rooms["room-a"].air_handler) + ld.fan_power_share(m.home_air.air_handler));
    assert!(watts > 0.0 && (watts - want).abs() < 1e-3, "{watts} W along the fan curve, {want}");
    let view = humidity::GuiView::new(&world, &data);
    println!("{:#?}
{:#?}", view.areas, view.home);
    assert!(view.areas.iter().any(|(_, l, _)| l.contains("air handler at ") && l.contains("back to the tanks")), "{:?}", view.areas);
    assert!(view.home.first().map_or(false, |(l, _)| l.starts_with("Home air 50% humidity")), "{:?}", view.home);
    // Unpowered: no water back, and the greenhouse climbs.
    for (_, pc) in world.query_mut::<(&AirHandler, &mut PowerConsumer)>() {
        pc.enabled = false;
    }
    for _ in 0..600 {
        advance(&data, 1.0);
        sys.tick(&mut world, 1.0, &data);
    }
    assert_eq!(returned_lpm(&world), 0.0, "no power, no condensate");
    let wet = d.rh_of(memory(&world).rooms["room-a"].vapour_g_m3, d.room_temp_c);
    assert!(wet > gh + 0.03, "the greenhouse's water stays in the air: {gh} -> {wet}");
}

/// The Ship life support mode changes only who supplies the air machines
/// (2026-09-27, systems::ship_power): in the default Station-supplied mode the
/// ship's reactor feeds their island, metered, and in the Realistic one the
/// home's own generation does, so they draw the same watts along their fan
/// curve either way, and the rooms hold the same air and the same litres come
/// back. NOT yet seen red: keeping the old Station-supplied zeroing in the air
/// step (the handlers drew 0 W there, so nothing reached the meter) should
/// fail it, but that break was not run (2026-09-27, noted at merge).
#[test]
fn station_supplied_life_support_changes_only_who_pays() {
    let mut runs = Vec::new();
    for realistic in [false, true] {
        let (mut data, mut world, _) = greenhouse(1000.0);
        data.insert(life_support::MODE_KEY, Mutex::new(false));
        life_support::publish(&data, realistic);
        let mut sys = FarmingSystem::new();
        for _ in 0..1500 {
            advance(&data, 1.0);
            sys.tick(&mut world, 1.0, &data);
        }
        let watts: f64 = world.query::<(&AirHandler, &PowerConsumer)>().iter().map(|(_, p)| f64::from(p.draw_watts)).sum();
        let m = memory(&world);
        runs.push((watts, returned_lpm(&world), m.rooms["room-a"].vapour_g_m3, m.home_air.vapour_g_m3));
    }
    let ((w0, r0, g0, h0), (w1, r1, g1, h1)) = (runs[0], runs[1]);
    assert!(w0 > 0.0 && (w0 - w1).abs() < 1e-9, "the same draw in either mode: {w0} W and {w1} W");
    assert!(r0 > 0.0 && (r0 - r1).abs() < 1e-9 && (g0 - g1).abs() < 1e-12 && (h0 - h1).abs() < 1e-12, "the same air and water either way: {runs:?}");
}

/// The air machines with the ELECTRICAL SYSTEM ticking through a night
/// (2026-09-27, the critic's review of v0.1377, then the ship's reactor the
/// same day): every solar island is short at night. Here the island makes
/// 150 W against a 500 W load and two air handlers spawned drawing their 325 W
/// nameplate, and in the default Station-supplied mode the ship's reactor
/// feeds it: nothing is shed, the handlers draw what their controller runs
/// them at, the water comes back, and the reactor's share is metered. Seen
/// red with the feed left out of the island's supply (the lamp and the
/// handlers were shed and no water came back); before the reactor, with the
/// electrical sim shedding 0 W loads and with the air step writing only a
/// powered unit's draw.
#[test]
fn the_air_handlers_keep_their_power_through_a_short_night() {
    use humanity_core::ecs::components::PowerGenerator;
    use crate::electrical::{ElectricalSystem, PowerStatus};
    let (mut data, mut world, _) = greenhouse(1000.0);
    data.insert("power_status", Mutex::new(PowerStatus::default()));
    data.insert(life_support::MODE_KEY, Mutex::new(false)); // Station-supplied, the default
    crate::ship_power::register(&mut data);
    // The tap on this island (these test entities carry no circuit).
    world.spawn((crate::ship_power::ShipFeed { home: crate::ship_power::PLAYER_HOME.into() },));
    world.spawn((PowerGenerator { output_watts: 150.0, fuel_per_second: 0.0, active: true },));
    let lamp = world.spawn((PowerConsumer { draw_watts: 500.0, priority: 3, enabled: true },));
    for (_, pc) in world.query_mut::<(&AirHandler, &mut PowerConsumer)>() {
        pc.draw_watts = 325.0; // the spawn's nameplate
    }
    let mut power = ElectricalSystem::new(&humanity_core::storage::data_dir());
    let mut sys = FarmingSystem::new();
    for _ in 0..1500 {
        power.tick(&mut world, 1.0, &data);
        advance(&data, 1.0);
        sys.tick(&mut world, 1.0, &data);
    }
    assert!(world.get::<&PowerConsumer>(lamp).unwrap().enabled, "the reactor carries the 500 W load too");
    let handlers: Vec<(bool, f32)> = world.query::<(&AirHandler, &PowerConsumer)>().iter().map(|(_, p)| (p.enabled, p.draw_watts)).collect();
    assert!(handlers.iter().all(|(on, w)| *on && *w > 0.0 && *w <= 325.0), "powered, on their controller's curve: {handlers:?}");
    let t = crate::ship_power::tally(&data, crate::ship_power::PLAYER_HOME, crate::ship_power::POWER);
    assert!(t.drawn > 0.0, "the reactor's share is metered: {t:?}");
    assert!(returned_lpm(&world) > 0.0, "the coils still hand the water back");
    let d = air();
    let rh = d.rh_of(memory(&world).rooms["room-a"].vapour_g_m3, d.room_temp_c);
    assert!((rh - life().grow_room_setpoint_rh).abs() < 0.01, "the greenhouse held at 75%: {rh}");
}

/// Realistic mode on a short island (2026-09-27): the CO2 scrubber (priority
/// 1) is fed before an optional load (priority 5), so with 900 W for its
/// 860 W (about 423 W once it holds the setpoint) and a 600 W optional one it
/// keeps its power and holds the home's CO2 at its setpoint while the
/// optional load goes off. Seen red with the
/// electrical sim's old order (priority 5 fed first: the scrubber was shed and
/// the carbon dioxide climbed past 3,000 ppm).
#[test]
fn a_short_island_keeps_the_scrubber_before_an_optional_load() {
    use humanity_core::ecs::components::PowerGenerator;
    use crate::electrical::{ElectricalSystem, PowerStatus};
    let (ld, d) = (life(), air());
    let mut data = store(Vec::new(), Vec::new());
    data.insert("power_status", Mutex::new(PowerStatus::default()));
    data.insert(life_support::MODE_KEY, Mutex::new(true)); // Realistic
    let mut world = hecs::World::new();
    world.spawn((HomeAir { metabolic_kcal_per_day: 6600.0, ..Default::default() }, EnclosedSpace::new_sealed(1000.0)));
    let s = machine(&mut world, [0.0, 0.0, 0.0]);
    world.insert(s, (Co2Scrubber { rated_kg_day: 4.74, watts: 860.0 }, PowerConsumer { draw_watts: 860.0, priority: 1, enabled: true })).unwrap();
    world.spawn((PowerGenerator { output_watts: 900.0, fuel_per_second: 0.0, active: true },));
    let optional = world.spawn((PowerConsumer { draw_watts: 600.0, priority: 5, enabled: true },));
    world.spawn((Irrigator,));
    let mut power = ElectricalSystem::new(&humanity_core::storage::data_dir());
    let mut sys = FarmingSystem::new();
    sys.tick(&mut world, 0.001, &data);
    let map = humidity::AirMap::new(&world, &data, &d);
    world.query_mut::<&mut SoilMemory>().into_iter().for_each(|m| m.home_air.co2_g_m3 = life_support::co2_g_m3(&d, 2700.0, map.home_temp_c));
    for _ in 0..2400 {
        power.tick(&mut world, 1.0, &data);
        advance(&data, 1.0);
        sys.tick(&mut world, 1.0, &data);
    }
    assert!(world.get::<&PowerConsumer>(s).unwrap().enabled, "the scrubber keeps its power");
    assert!(!world.get::<&PowerConsumer>(optional).unwrap().enabled, "the optional load is shed");
    let ppm = life_support::co2_ppm(&d, home(&world).co2_g_m3, map.home_temp_c);
    assert!((ppm - ld.scrubber_setpoint_ppm).abs() < 60.0, "held at the setpoint: {ppm}");
}

/// The household breathes into the home's own air in proportion to its food
/// (three at 2,200 kcal: 1.95 kg of oxygen in, 2.33 kg of carbon dioxide and
/// 5.3 L of water out a day), and above 2,636 ppm the scrubber takes the
/// carbon dioxide overboard, running the share of the time that holds it,
/// drawing 860 W for that share. With no crops the oxygen falls by what the
/// people breathe. Seen red by counting the people's breath per real day (the
/// scrubber then ran at 1/72 of the share).
#[test]
fn the_household_breathes_and_the_scrubber_answers() {
    let (ld, d) = (life(), air());
    let data = store(Vec::new(), Vec::new());
    let mut world = hecs::World::new();
    world.spawn((HomeAir { metabolic_kcal_per_day: 6600.0, ..Default::default() }, EnclosedSpace::new_sealed(1000.0)));
    let s = machine(&mut world, [0.0, 0.0, 0.0]);
    world.insert(s, (Co2Scrubber { rated_kg_day: 4.74, watts: 860.0 }, PowerConsumer { draw_watts: 0.0, priority: 1, enabled: true })).unwrap();
    world.spawn((Irrigator,));
    let mut sys = FarmingSystem::new();
    sys.tick(&mut world, 0.001, &data);
    let map = humidity::AirMap::new(&world, &data, &d);
    // Start just under the scrubber's setpoint.
    world.query_mut::<&mut SoilMemory>().into_iter().for_each(|m| m.home_air.co2_g_m3 = life_support::co2_g_m3(&d, 2600.0, map.home_temp_c));
    let o2_start = home(&world).o2_g_m3 * map.home_volume_m3;
    for _ in 0..2400 {
        advance(&data, 1.0);
        sys.tick(&mut world, 1.0, &data);
    }
    let h = home(&world);
    let ppm = life_support::co2_ppm(&d, h.co2_g_m3, map.home_temp_c);
    assert!((ppm - ld.scrubber_setpoint_ppm).abs() < 60.0, "held at the setpoint: {ppm}");
    let b = ld.breath(6600.0);
    assert!((b.co2_g_day - 2333.0).abs() < 3.0 && (b.o2_g_day - 1952.0).abs() < 3.0, "{b:?}");
    let share = b.co2_g_day / 4740.0;
    assert!((h.scrubber - share).abs() < 0.02, "the scrubber runs {} of the time for {share}", h.scrubber);
    let draw = f64::from(world.get::<&PowerConsumer>(s).unwrap().draw_watts);
    assert!((draw - 860.0 * h.scrubber).abs() < 1e-3, "{draw} W");
    let o2_lost = o2_start - h.o2_g_m3 * map.home_volume_m3;
    assert!((o2_lost / 2.0 - b.o2_g_day).abs() < 0.03 * b.o2_g_day, "two game days of breath: {o2_lost} g of oxygen");
}

/// A HOME THAT STANDS OPEN UNDER THE SHIP'S ROOF AIRS INTO THE RING (2026-12-22,
/// docs/design/ship-life-support.md 12.9): one person in a house beside a greenhouse, both under
/// lids of their own, and a garden under none. The house settles at the ring's carbon dioxide and
/// oxygen, plus and less what the person's breath puts in 47 m3 an hour; nothing leaks overboard;
/// the garden is the ring's air, so its lettuce puts nothing in the home's; and the home's water
/// adds up: what its greenhouse and its person breathe out, its coils take or the ring gets. Seen red
/// 2026-12-22 with the airing stopped: "the airing carries 26093.697332422842 g of carbon dioxide a day,
/// the person breathes out 777.1903891708969" (its house had climbed that far over the ring).
#[test]
fn a_home_open_to_the_ring_airs_into_it() {
    use crate::ship_air::{RingAir, ShipAir, STATE_KEY};
    let (ld, d) = (life(), air());
    let rooms = vec![
        GrowRoom { id: "room-a".into(), name: "Greenhouse".into(), min: [0.0, 0.0, 0.0], max: [10.0, 3.0, 10.0], ..Default::default() },
        GrowRoom { id: "room-garden".into(), name: "Garden".into(), min: [20.0, 0.0, 0.0], max: [40.0, 5.0, 20.0], open: true, ..Default::default() },
    ];
    let bed = |id: &str, pos: [f32; 3]| GrowPlot { id: id.into(), pos, footprint_m2: 40.0, ..Default::default() };
    let mut data = store(rooms, vec![bed("bed_a", [5.0, 0.0, 5.0]), bed("bed_g", [30.0, 0.0, 10.0])]);
    data.insert(units::PLOT_AREA_KEY, HashMap::from([("bed_a".to_string(), 10.0_f32), ("bed_g".to_string(), 10.0_f32)]));
    let mut world = hecs::World::new();
    // The house's 200 m3 and the greenhouse's 300.
    world.spawn((HomeAir { metabolic_kcal_per_day: 2200.0, ..Default::default() }, EnclosedSpace::new_sealed(500.0)));
    for area in ["bed_a", "bed_g"] {
        for slot in 0..4 {
            world.spawn((crop(&data, "lettuce", area, slot, 0.0),));
        }
    }
    for at in [[5.0, 2.7, 1.0], [50.0, 2.7, 50.0]] {
        let e = machine(&mut world, at);
        let power = PowerConsumer { draw_watts: 0.0, priority: 2, enabled: true };
        world.insert(e, (AirHandler { airflow_m3_h: 1842.0, watts: 325.0 }, power, WaterProducer { lpm: 0.0, needs_power: true })).unwrap();
    }
    world.spawn((Irrigator, WaterConsumer { lpm: 0.0, needs_power: false }));
    let t = humidity::AirMap::new(&world, &data, &d).home_temp_c;
    let o2_full = life_support::pure_g_m3(&d, ld.o2_molar_mass, t);
    let ring = RingAir { co2_g_m3: life_support::co2_g_m3(&d, 500.0, t), o2_g_m3: 0.209 * o2_full, vapour_g_m3: d.vapour_at(0.6, t), ..Default::default() };
    data.insert(STATE_KEY, Mutex::new(ShipAir { at_day: 0.0, rings: vec![ring.clone()], ..Default::default() }));

    let mut sys = FarmingSystem::new();
    let mut days = |world: &mut hecs::World, n: usize| {
        for _ in 0..n * 200 {
            advance(&data, 6.0);
            sys.tick(world, 6.0, &data);
        }
    };
    days(&mut world, 5);
    let held = |world: &hecs::World| {
        let map = humidity::AirMap::new(world, &data, &d);
        assert!((map.home_volume_m3 - 200.0).abs() < 1e-6, "the house holds {} m3 of its own", map.home_volume_m3);
        let m = memory(world);
        (m.rooms["room-a"].vapour_g_m3 * 300.0 + m.home_air.vapour_g_m3 * 200.0) / 1000.0
    };
    let (l0, held0) = (home(&world).ledger, held(&world));
    days(&mut world, 1);
    let (h, held1) = (home(&world), held(&world));

    let (breath, m3_day) = (ld.breath(2200.0), ld.airing_m3_h * 24.0);
    let over = (h.co2_g_m3 - ring.co2_g_m3) * m3_day;
    assert!((over - breath.co2_g_day).abs() < 0.005 * breath.co2_g_day, "the airing carries {over} g of carbon dioxide a day, the person breathes out {}", breath.co2_g_day);
    let short = (ring.o2_g_m3 - h.o2_g_m3) * m3_day;
    assert!((short - breath.o2_g_day).abs() < 0.005 * breath.o2_g_day, "the airing brings {short} g of oxygen a day, the person takes {}", breath.o2_g_day);
    assert!((d.rh_of(h.vapour_g_m3, t) - ld.home_setpoint_rh).abs() < 0.01, "the house is held at {}", d.rh_of(h.vapour_g_m3, t));
    assert_eq!((h.leak_kg_day, h.ledger.leaked_l), (0.0, 0.0), "nothing goes overboard");

    let m = memory(&world);
    let (garden, greenhouse) = (m.rooms["room-garden"], m.rooms["room-a"]);
    assert!(garden.breathed_l_day > 1.0 && greenhouse.breathed_l_day > 1.0, "both beds are growing: {garden:?}, {greenhouse:?}");
    assert_eq!((garden.vapour_g_m3, garden.co2_g_m3), (ring.vapour_g_m3, ring.co2_g_m3), "the garden is the ring's air");
    let rh = humidity::AirMap::new(&world, &data, &d).rh_for(&d, "bed_g", &m.rooms);
    assert!((rh - d.rh_of(ring.vapour_g_m3, d.room_temp_c)).abs() < 1e-9, "its lettuce grows in {rh}");

    let l = |f: fn(&humanity_core::ecs::components::AirWaterLedger) -> f64| f(&h.ledger) - f(&l0);
    let breathed = l(|l| l.breathed_l);
    assert!((breathed - greenhouse.breathed_l_day).abs() < 0.02 * greenhouse.breathed_l_day, "{breathed} L breathed into the home, its greenhouse's {}", greenhouse.breathed_l_day);
    let put_in = breathed + l(|l| l.people_l);
    let went = l(|l| l.condensed_l) + l(|l| l.aired_l) + l(|l| l.surface_l) + held1 - held0;
    assert!((put_in - went).abs() < 1e-6, "{put_in} L put in the home's air, {went} L accounted for");
}

/// The home's animals breathe its air too (2026-12-21, docs/design/ship-life-support.md 12.4): three
/// hens in a home with nobody in it add their carbon dioxide and take their oxygen, and a home with
/// neither keeps the air it had.
#[test]
fn the_homes_hens_breathe_its_air() {
    let d = air();
    let after_two_days = |hens: usize| {
        let mut data = store(Vec::new(), Vec::new());
        let dir = std::path::Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data"));
        data.insert(crate::animal_care::DATA_KEY, crate::animal_care::CareData::load(dir));
        data.insert("creature_registry", crate::livestock::CreatureRegistry::from_csv(&std::fs::read(dir.join("creatures.csv")).unwrap()).unwrap());
        let mut world = hecs::World::new();
        world.spawn((HomeAir { metabolic_kcal_per_day: 0.0, ..Default::default() }, EnclosedSpace::new_sealed(1000.0)));
        world.spawn((Irrigator,));
        for _ in 0..hens {
            world.spawn((humanity_core::ecs::components::Creature { def_id: "chicken".into(), anchor: glam::Vec3::ZERO, range: 2.0, phase: 0.0, speed: 0.5, tint: [1.0; 3], body_side: 0.2 },));
        }
        let mut sys = FarmingSystem::new();
        sys.tick(&mut world, 0.001, &data);
        let v = humidity::AirMap::new(&world, &data, &d).home_volume_m3;
        let start = home(&world);
        for _ in 0..2400 {
            advance(&data, 1.0);
            sys.tick(&mut world, 1.0, &data);
        }
        let end = home(&world);
        ((end.co2_g_m3 - start.co2_g_m3) * v / 2.0, (start.o2_g_m3 - end.o2_g_m3) * v / 2.0)
    };
    let ((c0, o0), (c3, o3)) = (after_two_days(0), after_two_days(3));
    assert!((c3 - c0 - 336.0).abs() < 10.0, "three hens add {:.0} g of carbon dioxide a day", c3 - c0);
    assert!((o3 - o0 - 277.6).abs() < 10.0, "three hens take {:.0} g of oxygen a day", o3 - o0);
}

/// Crops take up carbon dioxide and give out oxygen in their lit hours, in
/// proportion to the water they breathe out (NASA's ratio: lettuce 5.1 g of
/// CO2 and 3.7 g of O2 a litre), twice over in daylight (the whole day's in
/// its lit half), and none at night; below the reference CO2 they take up
/// less (Kimball). Seen red by leaving out the light (uptake then ran all
/// night).
#[test]
fn crops_fix_carbon_by_day_and_not_by_night() {
    let (ld, d) = (life(), air());
    let (data, mut world, _) = greenhouse(1000.0);
    let mut sys = FarmingSystem::new();
    // Noon, with the greenhouse's air held at the reference 1,100 ppm.
    let hold = |world: &mut hecs::World| {
        world.query_mut::<&mut SoilMemory>().into_iter().for_each(|m| {
            if let Some(r) = m.rooms.get_mut("room-a") {
                r.co2_g_m3 = life_support::co2_g_m3(&d, 1100.0, d.room_temp_c);
            }
        })
    };
    advance(&data, 600.0); // hour 12
    sys.tick(&mut world, 0.001, &data);
    hold(&mut world);
    sys.tick(&mut world, 0.001, &data);
    let noon = memory(&world).rooms["room-a"];
    let reg = data.get::<PlantRegistry>("plant_registry").unwrap();
    let lettuce = reg.get("lettuce").unwrap();
    let litres = 4.0 * f64::from(units::plants_in_plot(lettuce, Some(10.0))) * f64::from(lettuce.water_per_day);
    let want = litres * ld.exchange_for("lettuce").co2_g_per_l * 2.0;
    assert!((noon.co2_uptake_g_day - want).abs() < 1e-3 * want, "{} vs {want} g a day", noon.co2_uptake_g_day);
    // Midnight: none.
    advance(&data, 600.0);
    sys.tick(&mut world, 0.001, &data);
    assert_eq!(memory(&world).rooms["room-a"].co2_uptake_g_day, 0.0, "no light, no uptake");
    // Thin air: at 400 ppm, 69% of it.
    advance(&data, 600.0);
    world.query_mut::<&mut SoilMemory>().into_iter().for_each(|m| {
        m.rooms.get_mut("room-a").unwrap().co2_g_m3 = life_support::co2_g_m3(&d, 400.0, d.room_temp_c);
    });
    sys.tick(&mut world, 0.001, &data);
    let thin = memory(&world).rooms["room-a"].co2_uptake_g_day;
    assert!((thin / want - ld.co2_factor(400.0)).abs() < 0.01, "{thin} of {want}");
}

/// A rack's shelf floor, m2: the shipped rack's 1.2 x 0.6 m footprint, which
/// every one of its five stacked shelves has whole (grow_media.ron `stacked`),
/// so a shelf holds two 5 lb oyster blocks at plants.csv's 0.36 m2 a block.
const RACK_SHELF_M2: f32 = 1.2 * 0.6;

/// Six mushroom racks in their tents in a 300 m3 room (room-m), `shelves` of
/// each rack's five shelves sown with `plant`, a tent humidifier (the shipped
/// CLOUDFORGE T3: 0.24 L/h, 24 W) in every tent, and no fans.
fn mushroom_room(plant: &str, shelves: u32) -> (DataStore, hecs::World) {
    let (data, mut world) = mushroom_room_bare(plant, shelves);
    for i in 0..6 {
        let e = machine(&mut world, [1.5 + 1.4 * i as f32, 0.0, 5.0]);
        world
            .insert(e, (humanity_core::ecs::components::Humidifier { output_l_h: 0.24, watts: 24.0 }, PowerConsumer { draw_watts: 24.0, priority: 4, enabled: true }))
            .unwrap();
    }
    (data, world)
}

/// The shipped CO2 fans in `mushroom_room`: an AC Infinity CLOUDLINE S4 on top
/// of each rack in its tent (384 m3/h, 28 W, switched at 900 ppm) and a
/// CLOUDLINE S6 high on the room's wall (722.1 m3/h, 70 W, at 600 ppm), as
/// home.ron places them. Returns (the tent fans, the room fan).
fn co2_fans(world: &mut hecs::World) -> (Vec<hecs::Entity>, hecs::Entity) {
    use humanity_core::ecs::components::Ventilator;
    let tents = (0..6)
        .map(|i| {
            let e = machine(world, [1.5 + 1.4 * i as f32, 1.6, 5.0]);
            world
                .insert(e, (Ventilator { airflow_m3_h: 384.0, watts: 28.0, co2_setpoint_ppm: 900.0 }, PowerConsumer { draw_watts: 28.0, priority: 4, enabled: true }))
                .unwrap();
            e
        })
        .collect();
    let room = machine(world, [9.5, 2.4, 9.5]);
    world
        .insert(room, (Ventilator { airflow_m3_h: 722.1, watts: 70.0, co2_setpoint_ppm: 600.0 }, PowerConsumer { draw_watts: 70.0, priority: 4, enabled: true }))
        .unwrap();
    (tents, room)
}

/// `mushroom_room` without the humidifiers.
fn mushroom_room_bare(plant: &str, shelves: u32) -> (DataStore, hecs::World) {
    let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let media = crate::grow_machines::load_grow_media(&root);
    let tent = media.iter().find(|m| m.matches("mushroom_rack")).and_then(|m| m.enclosure.clone()).unwrap();
    let rooms = vec![GrowRoom { id: "room-m".into(), name: "Mushroom room".into(), min: [0.0, 0.0, 0.0], max: [10.0, 3.0, 10.0], ..Default::default() }];
    let plots: Vec<GrowPlot> = (0..6)
        .map(|i| GrowPlot { id: format!("rack_{i}"), pos: [1.5 + 1.4 * i as f32, 0.0, 5.0], enclosure: Some(tent.clone()), ..Default::default() })
        .collect();
    let mut data = store(rooms, plots);
    data.insert(units::PLOT_AREA_KEY, (0..6).map(|i| (format!("rack_{i}"), RACK_SHELF_M2)).collect::<HashMap<String, f32>>());
    let mut world = hecs::World::new();
    world.spawn((Irrigator,));
    for i in 0..6 {
        for shelf in 0..shelves {
            world.spawn((crop(&data, plant, &format!("rack_{i}"), shelf, 0.0),));
        }
    }
    (data, world)
}

/// The mushroom room's carbon dioxide with no CO2 fans (the gap doc's first
/// known consequence): six racks' tents, every shelf sown (ten blocks a tent),
/// breathe out 148 g of CO2 an hour into a 300 m3 room that changes its air
/// half a time an hour, so the room sits about 540 ppm above the home's, and
/// each tent, whose own fresh air was sized for 400 ppm intake, sits well over
/// the 1,000 ppm the mushrooms fruit under. The Garden panel says so. Seen red
/// by leaving the tents' vented CO2 out of their room's sources (the room then
/// sat at the home's air).
#[test]
fn the_mushroom_rooms_carbon_dioxide_reaches_the_tents() {
    let d = air();
    let (data, mut world) = mushroom_room("oyster_mushroom", 5);
    let mut sys = FarmingSystem::new();
    for _ in 0..2400 {
        advance(&data, 1.0);
        sys.tick(&mut world, 1.0, &data);
    }
    let m = memory(&world);
    let map = humidity::AirMap::new(&world, &data, &d);
    let home_ppm = life_support::co2_ppm(&d, map.home_co2, map.home_temp_c);
    let room_ppm = life_support::co2_ppm(&d, m.rooms["room-m"].co2_g_m3, d.room_temp_c);
    let tent_ppm = life_support::co2_ppm(&d, m.rooms["tent:rack_0"].co2_g_m3, d.room_temp_c);
    println!("home {home_ppm:.0}, mushroom room {room_ppm:.0}, tent {tent_ppm:.0} ppm");
    assert!((room_ppm - home_ppm - 542.0).abs() < 10.0, "the room {room_ppm} over the home {home_ppm}");
    assert!((tent_ppm - room_ppm - 600.0).abs() < 10.0 && tent_ppm > d.fruiting_co2_limit_ppm, "the tent {tent_ppm}");
    let view = humidity::GuiView::new(&world, &data);
    let line = &view.areas.iter().find(|(a, _, _)| a == "rack_0").unwrap().1;
    assert!(line.contains("over the 1,000 the mushrooms fruit under"), "{line}");
}

/// A tent breathes only the blocks planted in it, each species at its own rate
/// (2026-09-27, the critic's review): one shelf of oysters (two 5 lb blocks)
/// breathes out 2 x 2.472 g an hour, 118.7 g a day, five shelves 593 g, and a
/// shelf of button mushroom its seven square feet of bed at IASRI's 10 g/h/m2,
/// 156 g. Seen red with the old charge (the tent's whole 22.7 kg load at the
/// oyster's rate, 593 g a day, as soon as any shelf held a fungus).
#[test]
fn a_tent_breathes_only_the_blocks_planted_at_each_species_rate() {
    let d = air();
    let run = |plant: &str, shelves: u32| -> f64 {
        let (data, mut world) = mushroom_room(plant, shelves);
        let mut sys = FarmingSystem::new();
        for _ in 0..20 {
            advance(&data, 1.0);
            sys.tick(&mut world, 1.0, &data);
        }
        memory(&world).rooms["tent:rack_0"].co2_out_g_day
    };
    let one = run("oyster_mushroom", 1);
    let five = run("oyster_mushroom", 5);
    let button = run("button_mushroom", 1);
    println!("one shelf {one:.1} g a day, five {five:.1}, a shelf of button mushroom {button:.1}");
    assert!((one - 2.0 * d.fungus_co2_g_h("oyster_mushroom") * 24.0).abs() < 1e-6 && (one - 118.66).abs() < 0.01, "{one}");
    assert!((five - 5.0 * one).abs() < 1e-6, "{five}");
    let feet = (RACK_SHELF_M2 / 0.0929_f32).floor() as f64;
    assert!((button - feet * 0.929 * 24.0).abs() < 1e-6 && feet == 7.0, "{button}");
    // A fungus not listed breathes the median of the rows.
    assert!((d.fungus_co2_g_h("a_new_fungus") - 2.472).abs() < 1e-12);
    assert!((d.fungus_co2_limit_ppm("button_mushroom") - 1500.0).abs() < 1e-12 && (d.fungus_co2_limit_ppm("shiitake") - 1000.0).abs() < 1e-12);
}

/// What stale air costs a fruiting fungus (2026-09-27, humidity.ron STALE AIR):
/// nothing up to its limit, then 26.7% of its crop for every 1,000 ppm over it
/// (Won 2010: 102.4 g a bottle at 1,000 ppm, 75.1 at 2,000), scaled by the
/// garden's Off / Gentle / Realistic setting and floored at the house's 20; a
/// green crop is not harmed by it (it takes the carbon dioxide up), and the
/// button mushroom starts from its own 1,500. Seen red by leaving the
/// severity out (Gentle then cost the full loss).
#[test]
fn stale_air_costs_a_fruiting_mushroom_its_crop() {
    let d = air();
    let data = store(Vec::new(), Vec::new());
    let reg = data.get::<PlantRegistry>("plant_registry").unwrap();
    let (oyster, button, lettuce) = (reg.get("oyster_mushroom"), reg.get("button_mushroom"), reg.get("lettuce"));
    assert_eq!(humidity::co2_ceiling(&d, oyster, 1000.0, 1.0), 100.0);
    assert!((humidity::co2_ceiling(&d, oyster, 2000.0, 1.0) - 73.3).abs() < 0.01, "Won's 2,000 ppm");
    assert!((humidity::co2_ceiling(&d, oyster, 2000.0, 0.5) - 86.65).abs() < 0.01, "Gentle halves it");
    assert_eq!(humidity::co2_ceiling(&d, oyster, 2000.0, 0.0), 100.0, "Off");
    assert_eq!(humidity::co2_ceiling(&d, oyster, 9000.0, 1.0), d.health_floor, "the floor");
    assert_eq!(humidity::co2_ceiling(&d, lettuce, 9000.0, 1.0), 100.0, "a green crop");
    assert_eq!(humidity::co2_ceiling(&d, button, 1500.0, 1.0), 100.0);
    assert!((humidity::co2_ceiling(&d, button, 2500.0, 1.0) - 73.3).abs() < 0.01);
}

/// Through the tick: oysters fruiting in tents at about 1,540 ppm (six full
/// racks, no CO2 fans, every tent held at 90% by its humidifier) are held to
/// about 86 health at the Realistic setting and about 93 at Gentle; with the
/// shipped CO2 fans they stay whole. Seen red by leaving `co2_ceiling` out of
/// the crop's ceiling (the oysters then kept 100 in the stale air).
#[test]
fn oysters_in_stale_air_lose_health_and_the_co2_fans_spare_them() {
    let d = air();
    let run = |severity: f32, fans: bool| -> (f32, f64, String) {
        let (data, mut world) = mushroom_room("oyster_mushroom", 5);
        *data.get::<Mutex<f32>>("garden_pest_severity").unwrap().lock().unwrap() = severity;
        if fans {
            co2_fans(&mut world);
        }
        let mut sys = FarmingSystem::new();
        for _ in 0..2400 {
            advance(&data, 1.0);
            sys.tick(&mut world, 1.0, &data);
        }
        let health = world.query::<&CropInstance>().iter().map(|c| c.health).fold(f32::INFINITY, f32::min);
        let ppm = life_support::co2_ppm(&d, memory(&world).rooms["tent:rack_0"].co2_g_m3, d.room_temp_c);
        // The crop card's air row (2026-09-27): a fungus's CO2 and its cap.
        let view = humidity::GuiView::new(&world, &data);
        let reg = data.get::<PlantRegistry>("plant_registry").unwrap();
        let row = world
            .query::<&CropInstance>()
            .iter()
            .find(|c| c.tower_id.as_deref() == Some("rack_0"))
            .map(|c| view.crop_row(c, reg.get("oyster_mushroom")))
            .unwrap();
        (health, ppm, row)
    };
    let (realistic, ppm, row) = run(1.0, false);
    let want = 100.0 * (1.0 - d.fungi_co2_loss_per_1000_ppm * (ppm - d.fruiting_co2_limit_ppm) / 1000.0);
    println!("stale: {realistic} at {ppm:.0} ppm (cap {want:.1}); the card: {row}");
    assert!(ppm > 1400.0 && (f64::from(realistic) - want).abs() < 0.5, "Realistic: {realistic} vs {want}");
    assert!(row.contains("over the 1,000 it fruits under, holds health to"), "{row}");
    let (gentle, _, _) = run(0.5, false);
    assert!((f64::from(gentle) - (100.0 - (100.0 - want) / 2.0)).abs() < 0.5, "Gentle: {gentle}");
    let (fanned, ppm, row) = run(1.0, true);
    assert!(ppm <= 900.0 + 1e-6 && fanned > 99.9, "with the fans: {fanned} at {ppm}");
    assert!(row.contains("; CO2 900 ppm") && !row.contains("over the"), "{row}");
}

/// The CO2 fans hold their airs at their setpoints (2026-09-27): each tent's
/// S4 at 900 ppm, the room's S6 at or under 600, the tents still at 90% on
/// their humidifiers, each fan drawing its watts for the share of the time it
/// runs (switched, not the cube of a speed), and the Garden panel saying so.
/// Unpowered, the tents go back over 1,000. Seen red by leaving the CO2 fans'
/// air changes out of the rooms' exchange (`base_c`; the tents then sat at
/// 1,540 with their fans "on").
#[test]
fn co2_fans_hold_the_tents_and_their_room_at_their_setpoints() {
    let d = air();
    let (data, mut world) = mushroom_room("oyster_mushroom", 5);
    let (tent_fans, room_fan) = co2_fans(&mut world);
    let mut sys = FarmingSystem::new();
    for _ in 0..2400 {
        advance(&data, 1.0);
        sys.tick(&mut world, 1.0, &data);
    }
    let m = memory(&world);
    let (tent, room) = (m.rooms["tent:rack_0"], m.rooms["room-m"]);
    let (tent_ppm, room_ppm) = (life_support::co2_ppm(&d, tent.co2_g_m3, d.room_temp_c), life_support::co2_ppm(&d, room.co2_g_m3, d.room_temp_c));
    println!("tent {tent_ppm:.1} ppm at {:.3} RH, fan on {:.3}; room {room_ppm:.1} ppm, fan on {:.3}", d.rh_of(tent.vapour_g_m3, d.room_temp_c), tent.co2_fan, room.co2_fan);
    assert!((tent_ppm - 900.0).abs() < 0.5, "the tent held at 900: {tent_ppm}");
    assert!(room_ppm <= 600.0 + 0.5, "the room at or under 600: {room_ppm}");
    assert!((d.rh_of(tent.vapour_g_m3, d.room_temp_c) - 0.9).abs() < 0.002, "and still at 90%");
    assert!(tent.co2_fan > 0.0 && tent.co2_fan < 1.0, "the tent fan on part of the time: {}", tent.co2_fan);
    let draw = f64::from(world.get::<&PowerConsumer>(tent_fans[0]).unwrap().draw_watts);
    assert!((draw - 28.0 * tent.co2_fan).abs() < 1e-3, "switched: {draw} W for {} of the time", tent.co2_fan);
    let draw = f64::from(world.get::<&PowerConsumer>(room_fan).unwrap().draw_watts);
    assert!((draw - 70.0 * room.co2_fan).abs() < 1e-3, "{draw} W");
    let view = humidity::GuiView::new(&world, &data);
    let line = &view.areas.iter().find(|(a, _, _)| a == "rack_0").unwrap().1;
    assert!(line.contains("CO2 fan on ") && !line.contains("over the 1,000"), "{line}");
    // Unpowered, the tents climb back over the limit.
    for e in tent_fans {
        world.get::<&mut PowerConsumer>(e).unwrap().enabled = false;
    }
    for _ in 0..600 {
        advance(&data, 1.0);
        sys.tick(&mut world, 1.0, &data);
    }
    let ppm = life_support::co2_ppm(&d, memory(&world).rooms["tent:rack_0"].co2_g_m3, d.room_temp_c);
    assert!(ppm > d.fruiting_co2_limit_ppm, "unpowered: {ppm}");
}

/// The CO2 controller's share over a slice lands the air on its setpoint
/// (2026-09-27): from above, the one steady share that ends the slice on it;
/// under it and staying under without the fan, off; unable to bring the air
/// down even flat out, on. A 1.73 m3 tent under a 384 m3/h fan, the case
/// judging once a slice could not hold. Seen red with the plain `fan_speed`
/// band controller (from above it ran flat out and flushed the tent far
/// under its setpoint).
#[test]
fn a_co2_controller_lands_its_air_on_the_setpoint() {
    let d = air();
    let (v, tent_fan) = (1.3 * 1.9 * 0.7, 384.0);
    let g = |ppm: f64| life_support::co2_g_m3(&d, ppm, d.room_temp_c);
    let (source, base, fan, outside, set, h) = (24.72 / v, 22.6 / v, tent_fan / v, g(600.0), g(900.0), 0.1);
    let end = |c0: f64, duty: f64| life_support::relax(c0, source, &[(base + duty * fan, outside)], h, f64::INFINITY).x;
    let from_above = humidity::co2_fan_duty(g(1500.0), source, base, fan, outside, set, h);
    assert!(from_above > 0.0 && from_above < 1.0 && (end(g(1500.0), from_above) - set).abs() < 1e-6 * set, "{from_above}");
    let at = humidity::co2_fan_duty(set, source, base, fan, outside, set, h);
    assert!((end(set, at) - set).abs() < 1e-6 * set && at < 0.2, "holding: {at}");
    assert_eq!(humidity::co2_fan_duty(g(650.0), 0.0, base, fan, outside, set, h), 0.0, "under it, off");
    assert_eq!(humidity::co2_fan_duty(g(1500.0), source, base, fan, g(950.0), set, h), 1.0, "its room over the setpoint: flat out");
}

/// The home's own air is saved with the soil memory and loads back the same.
/// Seen red by marking `SoilMemory::home_air` `#[serde(skip)]` (it then
/// came back empty).
#[test]
fn the_home_air_saves_with_the_soil_memory() {
    let (data, mut world, _) = greenhouse(1000.0);
    let mut sys = FarmingSystem::new();
    for _ in 0..50 {
        advance(&data, 1.0);
        sys.tick(&mut world, 1.0, &data);
    }
    let m = memory(&world);
    assert!(m.home_air.vapour_g_m3 > 0.0 && m.home_air.co2_g_m3 > 0.0 && m.home_air.o2_g_m3 > 0.0);
    let back: SoilMemory = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
    // JSON carries a float to its last digit or so; compare every number.
    fn close(a: &serde_json::Value, b: &serde_json::Value) -> bool {
        use serde_json::Value::*;
        match (a, b) {
            (Number(x), Number(y)) => {
                let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap());
                (x - y).abs() <= 1e-12 * x.abs().max(1.0)
            }
            (Object(x), Object(y)) => x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).map_or(false, |w| close(v, w))),
            (Array(x), Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(v, w)| close(v, w)),
            _ => a == b,
        }
    }
    let (was, now) = (serde_json::to_value(&m).unwrap(), serde_json::to_value(&back).unwrap());
    // The loaded struct itself, not two serialized forms (a skipped field
    // would be missing from both and compare equal).
    let (h0, h1) = (&m.home_air, &back.home_air);
    let near = |x: f64, y: f64| (x - y).abs() <= 1e-12 * x.abs().max(1.0);
    assert!(
        near(h0.vapour_g_m3, h1.vapour_g_m3) && near(h0.co2_g_m3, h1.co2_g_m3) && near(h0.o2_g_m3, h1.o2_g_m3)
            && near(h0.ledger.breathed_l, h1.ledger.breathed_l) && near(h0.ledger.condensed_l, h1.ledger.condensed_l),
        "the home air round-trips: {h0:?} vs {h1:?}"
    );
    assert!(close(&was["rooms"], &now["rooms"]), "the rooms' air and CO2 come back");
}

// -- The shipped homes ---------------------------------------------------------------

/// The shipped homes are built through the engine's own spawn (native only).
#[cfg(feature = "native")]
mod shipped {


    /// How a room's volume might be written in prose: whole cubic metres with
    /// and without a thousands comma, and to a tenth.
    fn volume_spellings(v: f64) -> Vec<String> {
        let whole = v.round() as i64;
        let plain = whole.to_string();
        let mut comma = String::new();
        for (i, c) in plain.chars().enumerate() {
            if i > 0 && (plain.len() - i) % 3 == 0 {
                comma.push(',');
            }
            comma.push(c);
        }
        let mut forms = vec![plain, comma, format!("{v:.1}")];
        forms.sort();
        forms.dedup();
        forms
    }

    /// Every place in `text` that quotes one of `volumes` as cubic metres
    /// ("5,607 m3"), with the volume it names.
    fn quoted_volumes(text: &str, volumes: &[(String, f64)]) -> Vec<String> {
        let mut hits = Vec::new();
        for (room, v) in volumes {
            for form in volume_spellings(*v) {
                for unit in [" m3", " m³", " cubic metre", " cubic meter"] {
                    let needle = format!("{form}{unit}");
                    // Whole numbers only: "15,607 m3" is not "5,607 m3".
                    let quoted = text.match_indices(&needle).any(|(at, _)| {
                        !text[..at].chars().next_back().is_some_and(|c| c.is_ascii_digit() || c == ',' || c == '.')
                    });
                    if quoted {
                        hits.push(format!("{needle} ({room})"));
                    }
                }
            }
        }
        hits
    }

    /// NO LIBRARY GUIDE OR DATA COMMENT QUOTES A SHIPPED ROOM'S VOLUME
    /// (2026-10-22, the operator's "Do rooms not automatically calculate their
    /// volumes on the fly?"). They do: the ship's flood fill measures every
    /// room from its walls as they stand, and the air model runs on that. A
    /// figure copied by hand into a guide or a comment goes stale the first
    /// time a room is edited, and the guides read as if the game used it (the
    /// greenhouse's 2,970 m3 zone lived on in prose for a day after the game
    /// stopped reading it). So the guides and the data say how the game
    /// measures a room, or give a worked example room by its dimensions, and
    /// this test computes every room the shipped ship publishes, and the
    /// shipped home's own air, and fails on any of their volumes quoted as
    /// cubic metres in the Library (docs/user/skills, data/library) or in the
    /// machine, garden and life support data.
    ///
    /// Seen red (2026-10-23) on the guides and data as they stood before:
    /// "docs/user/skills\extending_the_season.md: 5,607 m3 (room-greenhouse)",
    /// and the same in heating_a_home_safely.md, heat_and_how_it_moves.md and
    /// their data/library copies, in data/garden/humidity.ron, and in
    /// data/machines/home.ron and home_solo.ron, which also quoted the mushroom
    /// room's "256.5 m3 (room-mushroom)".
    ///
    /// Since 2026-12-18 the shipped ship is the generated one and its homestead the one-storey home
    /// round its lift (greenhouses room-temperate, room-tropical, room-warm and room-cool, a coop and
    /// open grass): the scan's own check quotes the first of the home's rooms, where it quoted the
    /// two-storey homestead's room-greenhouse until then.
    #[test]
    fn no_guide_or_data_comment_quotes_a_shipped_rooms_volume() {
        let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
        let data_dir = root.join("data");
        // Two columns of homes have every room there is; thousands of streets alike are the same volume over and over.
        let shipped = humanity_ship::ship_structure::HomeDesign::built_in("homestead").expect("the shipped homestead");
        let ship = humanity_ship::test_homes::ship_with_columns(2).assemble(shipped.clone(), "r0-32-0").expect("the shipped ship assembles");
        let room_types = humanity_ship::room_types::RoomTypeRegistry::load(&data_dir);
        let mut volumes: Vec<(String, f64)> = room_types
            .room_bounds(&ship.generate_meshes().room_info)
            .iter()
            .map(|r| {
                let d = r.max - r.min;
                (r.id.clone(), f64::from(d.x) * f64::from(d.y) * f64::from(d.z))
            })
            // Rooms of 100 m3 and more, the ones a guide talks about: a closet's volume is a
            // small number that turns up in prose for other reasons.
            .filter(|(_, v)| *v >= 100.0)
            .collect();
        volumes.push(("the home's own air".into(), f64::from(humanity_ship::ship_space::home_air_volume_m3(&shipped.body))));
        // The scan can fail: a sentence quoting one of the home's rooms as computed is caught.
        let (_, room) = volumes.iter().find(|(id, _)| id.starts_with("room-")).unwrap_or_else(|| panic!("the ship publishes the home's rooms: {volumes:?}"));
        let sample = format!("it rises to the roof ({} m3)", volume_spellings(*room).last().unwrap());
        assert!(!quoted_volumes(&sample, &volumes).is_empty(), "the scan finds a quoted volume in {sample:?}");

        let mut files: Vec<std::path::PathBuf> = Vec::new();
        for dir in ["docs/user/skills", "data/library", "data/machines", "data/garden"] {
            for e in std::fs::read_dir(root.join(dir)).unwrap_or_else(|e| panic!("{dir}: {e}")).flatten() {
                let p = e.path();
                if matches!(p.extension().and_then(|x| x.to_str()), Some("md" | "ron")) {
                    files.push(p);
                }
            }
        }
        files.push(data_dir.join("life_support.ron"));
        let mut found = Vec::new();
        for p in &files {
            let text = std::fs::read_to_string(p).unwrap_or_default();
            for hit in quoted_volumes(&text, &volumes) {
                found.push(format!("{}: {hit}", p.strip_prefix(root).unwrap_or(p).display()));
            }
        }
        assert!(found.is_empty(), "describe how the game measures the room instead of quoting its volume:\n{}", found.join("\n"));
    }

}
