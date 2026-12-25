//! Crops picked over a season (2026-09-26, picking.rs), through the pure
//! functions, the real FarmingSystem tick and the shipped data. Each test was
//! seen red first; its doc comment says what was broken to see it.

use std::collections::HashMap;
use std::sync::Mutex;

use super::fixtures::gardening::make_store;
use super::picking::{self, HarvestWindows, Plan};
use super::units::PLOT_AREA_KEY;
use super::*;
use humanity_core::ecs::components::{Controllable, CropInstance, CropPicking, CropPollination, CropSoil, SoilMemory};
use humanity_core::ecs::systems::System;
use humanity_core::hot_reload::data_store::DataStore;
use crate::inventory::Inventory;

/// The tick length, real seconds, that is `days` garden days at time speed 1
/// (the one clock, 2026-09-27).
fn dt_for(days: f64) -> f32 {
    (days * SECONDS_PER_DAY) as f32
}

/// The shipped store, with a tomato bed plot of 4.2 m2 (ten tomato plants at
/// 0.418 m2 each), a lettuce plot of 1 m2, and the notices channel.
fn store() -> DataStore {
    let mut data = make_store();
    let areas: HashMap<String, f32> =
        [("tomato_bed".to_string(), 4.2_f32), ("lettuce_bed".to_string(), 1.0)].into_iter().collect();
    data.insert(PLOT_AREA_KEY, areas);
    crate::notices::register(&mut data);
    // Pests off: a plant bearing through its window keeps ticking, and over
    // the weeks these tests jump, pests on the bed would trim its health and
    // so its picks; the picking arithmetic is what is under test here.
    data.insert("garden_pest_severity", Mutex::new(0.0_f32));
    // Time speed 1 (the one clock, 2026-09-27): a real second is a game second.
    data.get::<Mutex<crate::time::GameTime>>("game_time").unwrap().lock().unwrap().time_scale = 1.0;
    data
}

fn set_realistic(data: &mut DataStore, on: bool) {
    set_mode(data, if on { picking::Mode::Realistic } else { picking::Mode::Forgiving });
}

fn set_mode(data: &mut DataStore, mode: picking::Mode) {
    data.insert(picking::MODE_KEY, Mutex::new(mode));
}

fn last_stage(data: &DataStore, plant: &str) -> String {
    data.get::<PlantRegistry>("plant_registry").unwrap().get(plant).unwrap().last_stage().to_string()
}

/// A crop of `plant` in unit 0 of `area`, at `stage`.
fn crop(plant: &str, area: Option<&str>, stage: &str) -> CropInstance {
    CropInstance {
        crop_def_id: plant.to_string(),
        growth_stage: stage.to_string(),
        planted_at: 0.0,
        water_level: 1.0,
        health: 100.0,
        tower_id: area.map(str::to_string),
        tower_slot: area.map(|_| 0),
        health_seconds: 0.0,
        growing_seconds: 0.0,
    }
}

/// A player whose pack never fills, in a home whose irrigation runs: a plant
/// bearing through its window keeps drinking (2026-09-26), so without it the
/// days these tests jump over would dry it out and kill it.
fn player(world: &mut hecs::World) -> hecs::Entity {
    let mut inv = Inventory::new(64);
    inv.volume_capacity_l = 1.0e9;
    world.spawn((humanity_core::ecs::components::Irrigator,));
    world.spawn((inv, Controllable))
}

fn count(world: &hecs::World, who: hecs::Entity, item: &str) -> u32 {
    world.get::<&Inventory>(who).unwrap().count_item(item)
}

/// One tick `days` garden days long, pressing Harvest on `press` if given.
fn tick(sys: &mut FarmingSystem, world: &mut hecs::World, data: &DataStore, days: f64, press: Option<hecs::Entity>) {
    if let Some(e) = press {
        *data.get::<Mutex<Option<u64>>>("harvest_request").unwrap().lock().unwrap() = Some(e.to_bits().into());
    }
    sys.tick(world, dt_for(days), data);
}

fn rec(world: &hecs::World, e: hecs::Entity) -> CropPicking {
    world.get::<&CropPicking>(e).map(|r| (*r).clone()).unwrap_or_default()
}

fn tomato_plan() -> Plan {
    HarvestWindows::shipped().plan("tomato").expect("tomato is picked")
}

/// The shipped file parses; every row names a plants.csv crop; every crop
/// the homes grow (both aeroponic towers, the showcase beds and every grow
/// medium's default crop) says how it is harvested; and a picked crop has at
/// least two picks. UMN's tomato row is 36 picks, 1.75 days apart. Seen red
/// by deleting the basil row (basil is in the nutrition tower).
#[test]
fn every_crop_the_homes_grow_says_how_it_is_harvested() {
    let d = HarvestWindows::parse(picking::HARVEST_WINDOWS_RON).expect("parses");
    let data = store();
    let plants = data.get::<PlantRegistry>("plant_registry").unwrap();
    for c in &d.crops {
        assert!(plants.get(&c.plant).is_some(), "{} is not a plants.csv id", c.plant);
        if let Some(p) = d.plan(&c.plant) {
            assert!(p.picks >= 2, "{}: a picked crop is picked more than once", c.plant);
        }
    }
    let listed: std::collections::HashSet<&str> = d.crops.iter().map(|c| c.plant.as_str()).collect();
    let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let mut grown: Vec<String> = Vec::new();
    for file in ["towers/aeroponic_configs.ron", "world/showcase.ron", "garden/grow_media.ron"] {
        let text = std::fs::read_to_string(root.join(file)).unwrap();
        for key in ["plant: \"", "default_crop: Some(\""] {
            for part in text.split(key).skip(1) {
                grown.push(part.split('"').next().unwrap().to_string());
            }
        }
        if file.starts_with("world/") {
            for line in text.lines().filter(|l| l.trim_start().starts_with('"') && l.contains(':')) {
                grown.push(line.rsplit(':').next().unwrap().trim().trim_end_matches(',').trim_matches('"').to_string());
            }
        }
    }
    grown.sort();
    grown.dedup();
    assert!(grown.len() > 50, "found the homes' crops: {grown:?}");
    let missing: Vec<&String> = grown.iter().filter(|g| plants.get(g).is_some() && !listed.contains(g.as_str())).collect();
    assert!(missing.is_empty(), "grown but not in harvest_windows.ron: {missing:?}");
    assert_eq!(tomato_plan(), Plan { picks: 36, every_days: 1.75 });
}

/// A tomato bed plot of ten plants, picked at every one of its 36 picks,
/// gives its season and no more: ten plants x (yield_min + roll x (yield_max
/// - yield_min)) items, at the bottom, the top and the middle of the range.
/// The 36th pick leaves the plot empty. Seen red by giving each pick the whole
/// season (`shares / picks` dropped from what was then `pick_items`): the
/// bottom of the range gave 6,531 items against its season of 181.4.
///
/// CHANGED 2026-11-21 (basket.rs): nothing is rounded now, so the season is
/// exact: the whole items in the pack plus what the player's harvest basket
/// keeps toward the next equal the season to 1e-6 (it was "within the one item
/// the last pick rounds").
#[test]
fn a_picked_tomatos_picks_sum_to_its_season_yield() {
    let data = store();
    let def = data.get::<PlantRegistry>("plant_registry").unwrap().get("tomato").unwrap().clone();
    let ripe = last_stage(&data, "tomato");
    let plan = tomato_plan();
    for roll in [0.0_f32, 1.0, 0.37] {
        let mut sys = FarmingSystem::new();
        let mut world = hecs::World::new();
        let who = player(&mut world);
        let t = world.spawn((crop("tomato", Some("tomato_bed"), &ripe), CropPicking { roll: Some(roll), ..Default::default() }));
        let mut presses = 0;
        let mut first = true;
        while world.get::<&CropInstance>(t).is_ok() && presses < 100 {
            tick(&mut sys, &mut world, &data, if first { 0.0 } else { plan.every_days }, Some(t));
            first = false;
            presses += 1;
        }
        let season = 10.0 * (f64::from(def.yield_min) + f64::from(roll) * f64::from(def.yield_max - def.yield_min));
        let got = f64::from(count(&world, who, "vegetable_tomato_0"));
        let kept = super::basket::of_player(&world).toward("vegetable_tomato_0");
        assert_eq!(presses, plan.picks, "roll {roll}: one press a pick, and the last empties the plot");
        // 1e-4: the tick multiplies the range by the plants in f32, this test in f64.
        assert!(kept < 1.0, "roll {roll}: never a whole item left in the basket: {kept}");
        assert!((got + kept - season).abs() < 1e-4, "roll {roll}: {got} whole + {kept} kept against a season of {season:.4}");
        assert!(got <= 10.0 * f64::from(def.yield_max) + 1e-4, "never more than the top of the range");
    }
}

/// A crop harvested once is harvested once, as before: a ripe 1 m2 lettuce
/// plot (fourteen heads at 1.085 items each) gives its season in one press,
/// leaves its plot empty and never carries picking state, and a second press
/// finds nothing to pick. Seen red by making every crop picked
/// (`HarvestWindows::plan` returned two picks for a Once crop): the lettuce
/// was still standing after the first press.
#[test]
fn a_once_crop_is_harvested_once_as_before() {
    let data = store();
    let mut sys = FarmingSystem::new();
    let mut world = hecs::World::new();
    let who = player(&mut world);
    let l = world.spawn((crop("lettuce", Some("lettuce_bed"), &last_stage(&data, "lettuce")),));
    tick(&mut sys, &mut world, &data, 0.0, Some(l));
    assert!(world.get::<&CropInstance>(l).is_err(), "harvested whole and gone");
    let got = count(&world, who, "vegetable_lettuce_0");
    assert!((15..=16).contains(&got), "14 heads of 1.085 items: {got}");
    assert_eq!(world.query::<&CropPicking>().iter().count(), 0, "no picking state for a once crop");
    tick(&mut sys, &mut world, &data, 5.0, Some(l));
    assert_eq!(count(&world, who, "vegetable_lettuce_0"), got, "nothing more");
}

/// PICKING OFF HARVESTS EVERY CROP ONCE (2026-11-12, Settings > Gameplay > Picking's Off,
/// data/gameplay/levels.json): a ripe tomato bed keeps no picking clock and shows no picking
/// row while it waits, and one press gives its whole season and leaves the plot empty. A bed
/// already part picked when picking went Off (10 of its 36 shares taken) gives only the 26 it
/// had left and is done, so switching to Off never hands out a season twice.
///
/// Seen red 2026-11-12 with `HarvestWindows::plan_at` ignoring Off (Off played as Forgiving):
/// "Off: no picking clock while it waits".
#[test]
fn picking_off_harvests_every_crop_once() {
    let mut data = store();
    set_mode(&mut data, picking::Mode::Off);
    let def = data.get::<PlantRegistry>("plant_registry").unwrap().get("tomato").unwrap().clone();
    let ripe = last_stage(&data, "tomato");
    let plan = tomato_plan();
    let mut sys = FarmingSystem::new();
    let mut world = hecs::World::new();
    let who = player(&mut world);
    let t = world.spawn((crop("tomato", Some("tomato_bed"), &ripe),));
    tick(&mut sys, &mut world, &data, 1.0, None);
    assert!(world.get::<&CropPicking>(t).is_err(), "Off: no picking clock while it waits");
    assert!(picking::GuiView::new(&world, &data).row(t).is_empty(), "Off: no picking row");
    tick(&mut sys, &mut world, &data, 0.0, Some(t));
    assert!(world.get::<&CropInstance>(t).is_err(), "Off: one press harvests it whole and empties the plot");
    let got = f64::from(count(&world, who, "vegetable_tomato_0"));
    let (lo, hi) = (10.0 * f64::from(def.yield_min), 10.0 * f64::from(def.yield_max));
    assert!(got >= lo.floor() && got <= hi.ceil(), "Off: the whole season in one harvest: {got} in {lo}..{hi}");
    // Part picked before Off.
    let part = CropPicking { roll: Some(0.5), next_pick: 10, taken: 10, days_ripe: 10.0 * plan.every_days, ..Default::default() };
    let t2 = world.spawn((crop("tomato", Some("tomato_bed"), &ripe), part));
    let before = count(&world, who, "vegetable_tomato_0");
    tick(&mut sys, &mut world, &data, 0.0, Some(t2));
    assert!(world.get::<&CropInstance>(t2).is_err(), "a part-picked bed is done after one press at Off");
    let season = 10.0 * (f64::from(def.yield_min) + 0.5 * f64::from(def.yield_max - def.yield_min));
    let want = season * f64::from(plan.picks - 10) / f64::from(plan.picks);
    let got2 = f64::from(count(&world, who, "vegetable_tomato_0") - before);
    assert!((got2 - want).abs() <= 1.5, "only the shares it had left: {got2} against {want:.1}");
}

/// Picking before the next pick is ripe gives nothing: a tomato bed picked
/// the day it ripens, then pressed again a garden day later (the interval is
/// 1.75), gives no items and takes no share; at 1.75 days it gives the next.
/// The same in Realistic mode. Seen red by letting `ready` ignore `next_pick`
/// in Forgiving mode (the second press took the ripe share again).
#[test]
fn picking_before_the_interval_gives_nothing() {
    for realistic in [false, true] {
        let mut data = store();
        set_realistic(&mut data, realistic);
        let mut sys = FarmingSystem::new();
        let mut world = hecs::World::new();
        let who = player(&mut world);
        let ripe = last_stage(&data, "tomato");
        let t = world.spawn((crop("tomato", Some("tomato_bed"), &ripe), CropPicking { roll: Some(0.5), ..Default::default() }));
        tick(&mut sys, &mut world, &data, 0.0, Some(t));
        let after_first = count(&world, who, "vegetable_tomato_0");
        assert!(after_first >= 8, "the first pick is a 36th of ten plants' season: {after_first}");
        assert_eq!(rec(&world, t).taken, 1);
        tick(&mut sys, &mut world, &data, 1.0, Some(t));
        assert_eq!(count(&world, who, "vegetable_tomato_0"), after_first, "realistic {realistic}: too soon, nothing");
        assert_eq!(rec(&world, t).taken, 1, "realistic {realistic}: no share taken");
        tick(&mut sys, &mut world, &data, 0.75, Some(t));
        assert!(count(&world, who, "vegetable_tomato_0") > after_first, "realistic {realistic}: the next pick came ripe");
        assert_eq!(rec(&world, t).taken, 2);
    }
}

/// A spent plant leaves its plot empty, and the plot keeps its soil. In
/// Forgiving mode the press after the whole window takes every share left
/// (the plant waited) and the plant is gone, its soil remembered for the next
/// crop sown there. In Realistic mode a plant nobody picks is cleared when
/// its window ends, with a notice, and its passed-over shares are lost. And
/// Clear empties a plot at once. Seen red by not emptying the unit when the
/// last pick ends the plant (the `taken.ends_plant` branch in the harvest did
/// nothing): the Forgiving tomato was still standing.
#[test]
fn a_spent_plant_leaves_the_plot_empty() {
    let ripe = {
        let data = store();
        last_stage(&data, "tomato")
    };
    let plan = tomato_plan();
    // Forgiving: one press after the window takes the season and ends it.
    let data = store();
    let mut sys = FarmingSystem::new();
    let mut world = hecs::World::new();
    let who = player(&mut world);
    // Soil to spare (2026-10-31): the press now meets the plant after the window it waited
    // through (docs/design/farm-clock.md rung 2), so a starved unit would have cut its health,
    // and so the season, before the press.
    let soil = CropSoil { store: Npk::new(10_000.0, 20_000.0, 30_000.0), uptake: 1.0 };
    let t = world.spawn((crop("tomato", Some("tomato_bed"), &ripe), soil, CropPicking { roll: Some(0.0), ..Default::default() }));
    tick(&mut sys, &mut world, &data, plan.window_days() + 5.0, Some(t));
    assert!(world.get::<&CropInstance>(t).is_err(), "Forgiving: the last share picked, the plot is empty");
    assert!(count(&world, who, "vegetable_tomato_0") >= 181, "the whole season came at once");
    let kept = world.query::<&SoilMemory>().iter().next().map(|m| m.units.get("tomato_bed").and_then(|u| u.get(&0)).copied());
    assert_eq!(kept.flatten(), Some(Npk::new(10_000.0, 20_000.0, 30_000.0)), "the unit remembers its soil");
    // Realistic: nobody picks, the window ends, the plant is cleared.
    let mut data = store();
    set_realistic(&mut data, true);
    let mut sys = FarmingSystem::new();
    let mut world = hecs::World::new();
    let who = player(&mut world);
    let t = world.spawn((crop("tomato", Some("tomato_bed"), &ripe),));
    tick(&mut sys, &mut world, &data, 0.0, None);
    assert!(world.get::<&CropPicking>(t).is_ok(), "seen ripe: its window started");
    tick(&mut sys, &mut world, &data, plan.window_days() - 1.0, None);
    assert!(world.get::<&CropInstance>(t).is_ok(), "still bearing");
    tick(&mut sys, &mut world, &data, 2.0, None);
    assert!(world.get::<&CropInstance>(t).is_err(), "Realistic: its window ended, the plot is empty");
    assert_eq!(count(&world, who, "vegetable_tomato_0"), 0, "nothing was picked");
    let said = crate::notices::take_said(&data);
    assert!(said.iter().any(|s| s.contains("Finished bearing") && s.contains("tomato")), "{said:?}");
    assert!(said.iter().any(|s| s.contains("past its best")), "told produce passed over: {said:?}");
    // Clear: the player pulls a ripe plant early (the crop card's button).
    let mut data = store();
    picking::register(&mut data);
    let mut sys = FarmingSystem::new();
    let mut world = hecs::World::new();
    player(&mut world);
    let t = world.spawn((crop("tomato", Some("tomato_bed"), &ripe),));
    sys.tick(&mut world, 0.0, &data);
    assert!(world.get::<&CropInstance>(t).is_ok(), "ripe and bearing");
    picking::publish(&data, picking::Mode::Forgiving, Some(t.to_bits().into()));
    sys.tick(&mut world, 0.0, &data);
    assert!(world.get::<&CropInstance>(t).is_err(), "Clear empties the plot");
}

/// Seed follows the harvest (survival mode). A zucchini that flowered indoors
/// with nothing to pollinate it sets no fruit and returns no seed over its
/// whole season; 200 pollinated every day return about the 2 each of a full
/// season; and 200 ripe lettuces that spent their season at half health
/// return exactly 1 each (half a full harvest of 2). Seen red by returning
/// SEEDS_PER_FULL_HARVEST whatever was harvested (the rule before
/// 2026-09-26): the unpollinated zucchini gave 2.
#[test]
fn seed_return_follows_the_harvest() {
    let data = store();
    let ripe = last_stage(&data, "zucchini");
    let flowered = |pollinated: f64| CropPollination { flowering_days: 10.0, pollinated_days: pollinated, hand_days_left: 0.0 };
    let long_ripe = || CropPicking { days_ripe: 1000.0, ..Default::default() };
    let seeds = |world: &hecs::World, who: hecs::Entity, plant: &str| count(world, who, &format!("seed_{plant}_0"));
    // Unpollinated: no fruit, no seed.
    let mut sys = FarmingSystem::new();
    let mut world = hecs::World::new();
    let who = player(&mut world);
    let z = world.spawn((crop("zucchini", Some("ntower_3"), &ripe), flowered(0.0), long_ripe()));
    tick(&mut sys, &mut world, &data, 0.0, Some(z));
    assert!(world.get::<&CropInstance>(z).is_err(), "its whole season in one press");
    assert_eq!(count(&world, who, "vegetable_zucchini_0"), 0, "no fruit set");
    assert_eq!(seeds(&world, who, "zucchini"), 0, "and no seed");
    // Pollinated every day: about two seeds each.
    let bits: Vec<u64> = (0..200)
        .map(|_| world.spawn((crop("zucchini", Some("ntower_3"), &ripe), flowered(10.0), long_ripe())).to_bits().into())
        .collect();
    *data.get::<Mutex<Vec<u64>>>("harvest_many_request").unwrap().lock().unwrap() = bits;
    sys.tick(&mut world, 0.0, &data);
    let got = seeds(&world, who, "zucchini");
    assert!((360..=440).contains(&got), "200 full seasons return about 400 seeds: {got}");
    // Half a season's health: half the seed.
    let lettuce_ripe = last_stage(&data, "lettuce");
    let half = |c: CropInstance| CropInstance { health_seconds: 500.0, growing_seconds: 1000.0, ..c };
    let bits: Vec<u64> =
        (0..200).map(|_| world.spawn((half(crop("lettuce", None, &lettuce_ripe)),)).to_bits().into()).collect();
    *data.get::<Mutex<Vec<u64>>>("harvest_many_request").unwrap().lock().unwrap() = bits;
    sys.tick(&mut world, 0.0, &data);
    assert_eq!(seeds(&world, who, "lettuce"), 200, "one seed each at half health");
}

/// A mushroom harvest hands back no spawn (2026-09-27): spawn is grown on
/// sterilised grain from a culture, never from the mushrooms picked, so 60
/// ripe oyster blocks give their mushrooms and not one spawn, while 60 ripe
/// lettuces beside them still give their seed. The rule reads the fungi off
/// plants.csv (`needs_light` false), and every edible fungus's spawn is
/// kept by the ship's stores, so a rack can still be restocked. Seen red by dropping the
/// `harvest_returns_seed` check from the harvest in farming/mod.rs (the
/// oysters returned 120 spawn).
#[test]
fn a_mushroom_harvest_returns_no_spawn_and_spawn_is_sold() {
    let data = store();
    let mut sys = FarmingSystem::new();
    let mut world = hecs::World::new();
    let who = player(&mut world);
    let long_ripe = || CropPicking { days_ripe: 1000.0, ..Default::default() };
    let oyster_ripe = last_stage(&data, "oyster_mushroom");
    let lettuce_ripe = last_stage(&data, "lettuce");
    let bits: Vec<u64> = (0..60)
        .flat_map(|_| {
            [
                u64::from(world.spawn((crop("oyster_mushroom", None, &oyster_ripe), long_ripe())).to_bits()),
                u64::from(world.spawn((crop("lettuce", None, &lettuce_ripe),)).to_bits()),
            ]
        })
        .collect();
    *data.get::<Mutex<Vec<u64>>>("harvest_many_request").unwrap().lock().unwrap() = bits;
    sys.tick(&mut world, 0.0, &data);
    assert!(count(&world, who, "vegetable_oyster_mushroom_0") >= 60, "the mushrooms were picked");
    assert_eq!(count(&world, who, "seed_oyster_mushroom_0"), 0, "and no spawn came back");
    assert!(count(&world, who, "seed_lettuce_0") >= 60, "the lettuces still seed");

    let plants = data.get::<PlantRegistry>("plant_registry").unwrap();
    let fungi: Vec<&str> = ["oyster_mushroom", "shiitake", "button_mushroom", "shadow_fungi", "phase_mushroom"].into();
    for id in &fungi {
        assert!(!picking::harvest_returns_seed(plants.get(id)), "{id} is a fungus");
    }
    for id in ["lettuce", "tomato", "wheat", "rice"] {
        assert!(picking::harvest_returns_seed(plants.get(id)), "{id} sets seed");
    }
    assert!(picking::harvest_returns_seed(None), "an unknown plant keeps the rule");
    // The edible fungi (the ship's stores keep none of the fictional alien ones, like every
    // alien plant) come from the stores instead.
    let stores = crate::stores::Stores::load(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).unwrap();
    for id in &fungi[..3] {
        assert!(stores.keep(&format!("seed_{id}_0")), "the ship's stores keep {id} spawn");
    }
}

/// The bulk "Harvest N ready" button picks what is ready. The Garden panel's
/// view counts a ripe tomato with a pick waiting as ready and one between
/// picks as not, and passes a once crop's `mature` through; sending the ready
/// set through harvest_many_request (as the button does) picks each of those
/// and leaves the rest. Seen red by having the view report a ripe picked
/// crop's `mature` (the tomato between picks was then counted ready).
#[test]
fn the_bulk_harvest_picks_ready_picked_crops() {
    let data = store();
    let mut sys = FarmingSystem::new();
    let mut world = hecs::World::new();
    let who = player(&mut world);
    let ripe = last_stage(&data, "tomato");
    let fresh = world.spawn((crop("tomato", Some("tomato_bed"), &ripe), CropPicking::default()));
    let waiting = world.spawn((
        crop("tomato", Some("tomato_bed"), &ripe),
        CropPicking { days_ripe: 0.5, next_pick: 1, taken: 1, roll: Some(0.5) },
    ));
    let due = world.spawn((
        crop("tomato", Some("tomato_bed"), &ripe),
        CropPicking { days_ripe: 1.8, next_pick: 1, taken: 1, roll: Some(0.5) },
    ));
    let lettuce = world.spawn((crop("lettuce", Some("lettuce_bed"), &last_stage(&data, "lettuce")),));
    let view = picking::GuiView::new(&world, &data);
    assert!(view.ready(fresh, true) && view.ready(due, true) && view.ready(lettuce, true));
    assert!(!view.ready(waiting, true), "between picks: not ready");
    assert!(view.row(waiting).card.contains("next in"), "{}", view.row(waiting).card);
    assert!(view.row(lettuce).is_empty(), "a once crop has no picking row");
    let ready: Vec<u64> =
        [fresh, waiting, due, lettuce].into_iter().filter(|e| view.ready(*e, true)).map(|e| e.to_bits().into()).collect();
    *data.get::<Mutex<Vec<u64>>>("harvest_many_request").unwrap().lock().unwrap() = ready;
    sys.tick(&mut world, 0.0, &data);
    assert_eq!(rec(&world, fresh).taken, 1, "the fresh tomato gave its first pick");
    assert_eq!(rec(&world, due).taken, 2, "the due one its second");
    assert_eq!(rec(&world, waiting).taken, 1, "the waiting one untouched");
    assert!(world.get::<&CropInstance>(lettuce).is_err(), "the lettuce harvested whole");
    assert!(count(&world, who, "vegetable_tomato_0") > 0);
}

/// A plant between picks says it is bearing and when its next pick comes, not
/// "ripe" (2026-09-27). The Garden panel's slot tile and the card's Stage row
/// read `picking::stage_word` with what the crop bridge passes it (dead, the
/// view's `ready`, the stage, the view's row), done here the same way: a
/// tomato picked 0.25 garden days ago (the interval is 1.75) reads "bearing"
/// with its next pick 1.5 garden days off, in Forgiving and Realistic mode
/// alike; one with a pick due reads "ready"; a ripe lettuce (harvested once)
/// reads "ready"; a tomato still flowering reads its stage; a dead one
/// "dead". Before the fix the plant between picks read its growth stage,
/// "ripe", though nothing on it could be harvested. Seen red on the code
/// before the fix (`stage_word` without its bearing branch: "ripe"), and
/// again by leaving `bearing_next_in` unset in `GuiView::new`.
#[test]
fn a_plant_between_picks_reads_bearing_not_ripe() {
    for realistic in [false, true] {
        let mut data = store();
        set_realistic(&mut data, realistic);
        let mut world = hecs::World::new();
        let ripe = last_stage(&data, "tomato");
        assert_eq!(ripe, "ripe", "the tomato's last plants.csv stage is the word the tile used to show");
        let waiting = world.spawn((
            crop("tomato", Some("tomato_bed"), &ripe),
            CropPicking { days_ripe: 0.25, next_pick: 1, taken: 1, roll: Some(0.5) },
        ));
        let due = world.spawn((
            crop("tomato", Some("tomato_bed"), &ripe),
            CropPicking { days_ripe: 1.8, next_pick: 1, taken: 1, roll: Some(0.5) },
        ));
        let flowering = world.spawn((crop("tomato", Some("tomato_bed"), "flower"),));
        let lettuce = world.spawn((crop("lettuce", Some("lettuce_bed"), &last_stage(&data, "lettuce")),));
        let dead = world.spawn((crop("tomato", Some("tomato_bed"), humanity_core::ecs::components::STAGE_DEAD),));
        let view = picking::GuiView::new(&world, &data);
        // What the crop bridge passes: `mature` is "at its last stage and alive".
        let word = |e: hecs::Entity, long: bool| {
            let c = world.get::<&CropInstance>(e).unwrap();
            let is_dead = c.growth_stage == humanity_core::ecs::components::STAGE_DEAD;
            let mature = !is_dead && c.growth_stage == last_stage(&data, &c.crop_def_id);
            picking::stage_word(is_dead, view.ready(e, mature), &c.growth_stage, &view.row(e), long)
        };
        let tile = word(waiting, false);
        assert!(!tile.contains("ripe") && !tile.contains("ready"), "realistic {realistic}: between picks is not ripe: {tile:?}");
        assert_eq!(tile, "bearing\nnext 1.5d", "realistic {realistic}");
        assert_eq!(word(waiting, true), "bearing, next pick in 1.5 garden days", "realistic {realistic}");
        assert_eq!(view.row(waiting).bearing_next_in, Some(1.5), "realistic {realistic}");
        assert_eq!(word(due, false), "ready", "realistic {realistic}: a pick is due");
        assert_eq!(view.row(due).bearing_next_in, None);
        assert_eq!(word(lettuce, false), "ready", "a ripe once crop");
        assert_eq!(word(flowering, false), "flower", "not ripe yet: its stage");
        assert_eq!(view.row(flowering).bearing_next_in, None);
        assert_eq!(word(dead, false), "dead");
    }
    // Under a garden day to go: the tile still fits.
    let row = picking::PickRow { card: String::new(), bearing_next_in: Some(0.4) };
    assert_eq!(picking::stage_word(false, false, "ripe", &row, false), "bearing\nnext <1d");
    assert_eq!(picking::stage_word(false, false, "ripe", &row, true), "bearing, next pick in less than a garden day");
    // A stage is said in words, never as the id the data writes ("root_fill"); a mod's own as written.
    let growing = picking::PickRow { card: String::new(), bearing_next_in: None };
    assert_eq!(picking::stage_word(false, false, "root_fill", &growing, false), "root fill");
    assert_eq!(picking::stage_word(false, false, "my mod's stage", &growing, false), "my mod's stage");
}

/// The tile's number printed onto the stack (2026-10-31, `write_stage_word`, which the Garden page
/// also hashes every frame) reads exactly as the String it replaced: "2" for 2.0, "3" for 2.96
/// (rounded to one place first), and a number too long for its 32 bytes still prints, through the
/// String fallback.
#[test]
fn the_tile_word_prints_its_number_as_before() {
    let word = |d: f64| {
        picking::stage_word(false, false, "ripe", &picking::PickRow { card: String::new(), bearing_next_in: Some(d) }, false)
    };
    assert_eq!(word(1.5), "bearing\nnext 1.5d");
    assert_eq!(word(2.0), "bearing\nnext 2d");
    assert_eq!(word(2.96), "bearing\nnext 3d");
    let huge = format!("{:.1}", 1e40_f64);
    assert!(huge.len() > 32, "the fallback is exercised");
    assert_eq!(word(1e40), format!("bearing\nnext {}d", huge.strip_suffix(".0").unwrap()));
}

/// Realistic mode, through the pure functions: a share not picked before the
/// next comes ripe passes over and is lost, the card says so, and the plant
/// is spent when its window ends however little was picked; Forgiving keeps
/// every share waiting. Seen red by making `frontier` ignore `due` in
/// Realistic mode (nothing ever passed over).
#[test]
fn realistic_picking_loses_what_is_not_picked_in_time() {
    let plan = Plan { picks: 4, every_days: 2.0 };
    let mut r = CropPicking::default();
    assert_eq!(picking::take(&mut r, &plan, true), 1, "pick 0 the day it ripens");
    r.days_ripe = 6.5; // picks 1 and 2 came and went; 3 is ripe
    assert_eq!(picking::passed_over(&r, &plan, true), 2);
    assert_eq!(picking::left(&r, &plan, true), 1);
    assert!(picking::card_row(&plan, Some(&r), true, true).contains("2 went past their best unpicked"));
    assert_eq!(picking::take(&mut r, &plan, true), 1, "only the ripe one");
    assert!(picking::spent(&r, &plan, true), "its last share taken");
    let mut f = CropPicking { next_pick: 1, taken: 1, days_ripe: 6.5, ..Default::default() };
    assert_eq!(picking::passed_over(&f, &plan, false), 0, "Forgiving loses nothing");
    assert_eq!(picking::take(&mut f, &plan, false), 3, "Forgiving takes every waiting share");
    assert!(picking::spent(&f, &plan, false));
    let idle = CropPicking { days_ripe: 8.0, ..Default::default() };
    assert!(picking::spent(&idle, &plan, true), "Realistic: the window is over");
    assert!(!picking::spent(&idle, &plan, false), "Forgiving: it waits for the last pick");
}

/// The home's food model counts a picked crop's season once per window, not
/// once per growth_days: a tower basil cup supplies its season per 30 + 266
/// garden days, and a potato (harvested once) per its growth days as before.
/// Seen red by dividing by `growth_days` again in
/// `self_sufficiency::food_supply_kcal_per_day`: the basil cup counted about
/// ten times as much.
#[test]
fn the_food_model_counts_a_picked_season_once_per_window() {
    use crate::self_sufficiency::{food_supply_kcal_per_day, CropNutrition};
    let nutrition = CropNutrition::load(
        &std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join("food").join("crop_nutrition.ron"),
    )
    .unwrap();
    let data = store();
    let plants = data.get::<PlantRegistry>("plant_registry").unwrap();
    let items = data.get::<crate::inventory::ItemRegistry>("item_registry").unwrap();
    for (plant, window) in [("basil", 266.0), ("potato", 0.0)] {
        let Some(n) = nutrition.get(plant) else { continue };
        let def = plants.get(plant).unwrap();
        let kg = units::plot_harvest_kg(plant, None, Some(plants), Some(items));
        let want = kg * 10.0 * f64::from(n.calories_per_100g) / (f64::from(def.growth_days) + window);
        let got = f64::from(food_supply_kcal_per_day(&[(plant.to_string(), None, 1.0)], &nutrition, plants, items));
        assert!((got - want).abs() < 1e-3 * want.max(1e-6), "{plant}: {got} kcal/day, want {want}");
    }
    assert!(nutrition.get("basil").is_some(), "basil is in the food table, so the picked case ran");
}

/// The whole-number bookkeeping: each pick picks its share of the season, the
/// harvest basket hands over the whole items with the fraction kept, and seed
/// follows the share harvested. Seen red by resetting the carry on every pick
/// (a season of 36 picks of 0.9 items then gave nothing).
///
/// CHANGED 2026-11-21 (basket.rs): the carry moved from each plant to the
/// player's harvest basket and the last pick no longer rounds, so 36 picks of
/// 0.9 give 32 whole items and keep 0.4 toward the next (it was 32 or 33 by a
/// draw), and one take of the whole season does the same.
#[test]
fn picks_carry_their_fractions_into_the_basket() {
    let mut basket = super::basket::HarvestBasket::default();
    let mut total = 0;
    for _ in 0..36 {
        total += basket.add("tomato", picking::pick_share(32.4, 1, 36));
    }
    assert_eq!(total, 32, "36 picks of 0.9 items give the season's 32 whole");
    assert!((basket.toward("tomato") - 0.4).abs() < 1e-9, "and keep 0.4: {}", basket.toward("tomato"));
    let mut basket = super::basket::HarvestBasket::default();
    assert_eq!(basket.add("tomato", picking::pick_share(32.4, 36, 36)), 32, "one take of it all: the same 32");
    assert!((basket.toward("tomato") - 0.4).abs() < 1e-9);
    assert_eq!(picking::pick_share(32.4, 1, 0), 0.0, "no picks, nothing");
    assert_eq!(picking::seed_count(0.0, 10.0, 0.0), 0);
    assert_eq!(picking::seed_count(10.0, 10.0, 0.99), 2, "a full season, 2");
    assert_eq!(picking::seed_count(5.0, 10.0, 0.99), 1, "half, 1");
}
