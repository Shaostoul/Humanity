//! Rock and the refinery on the game's own data (docs/design/ore-to-parts.md section 4.2): the sums
//! add up, the two speeds change the recipes and not the amounts, and a trip to M-12 comes home as
//! rock and leaves the refinery as metal.

use super::*;
use crate::crafting::CraftingSystem;
use crate::inventory::{Inventory, ItemRegistry};
use crate::mining::DroneSystem;
use humanity_core::ecs::components::{AsteroidBody, AutoRefine, Controllable};
use humanity_core::ecs::systems::System;
use std::collections::HashMap;

/// A new player's speed (data/gameplay/levels.json, `making`).
const SIMPLIFIED: Pace = Pace::Simplified { faster: 60.0 };

fn data_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// The shipped items, recipes and rock table, the refinery at `pace`, and an empty home storage.
fn store(pace: Pace) -> DataStore {
    let mut data = DataStore::new();
    let read = |f: &str| std::fs::read(data_dir().join(f)).unwrap_or_else(|e| panic!("data/{f}: {e}"));
    data.insert("item_registry", ItemRegistry::from_csv(&read("items.csv")).expect("items.csv"));
    data.insert("recipe_registry", RecipeRegistry::from_csv(&read("recipes.csv")).expect("recipes.csv"));
    load_into(&mut data, &data_dir());
    set_pace(&mut data, pace);
    data.insert(KEPT_KEY, Mutex::new(Kept::default()));
    data.insert("home_stock", Mutex::new(HashMap::<String, u32>::new()));
    data.insert("home_stock_outputs", Mutex::new(Vec::<(String, u32)>::new()));
    data
}

fn book(data: &DataStore) -> &RockBook {
    data.get::<RockBook>(BOOK_KEY).expect("rock.ron loads")
}

/// What a recipe makes in all, its parts under one included.
fn makes(r: &Recipe) -> BTreeMap<String, f64> {
    let mut all: BTreeMap<String, f64> = r.outputs.iter().map(|(id, n)| (id.clone(), f64::from(*n))).collect();
    for (id, part) in &r.parts {
        *all.entry(id.clone()).or_insert(0.0) += part;
    }
    all
}

/// NOTHING IS MADE OUT OF NOTHING: a tonne of every kind of rock comes apart into exactly a tonne of
/// metals, water, slag and gas, with the light metals and without, and every product is an item.
///
/// Seen red 2026-12-22 with what stays in the slag counted as gas too: "stony, light false: 1000000 g of
/// rock came apart into 1656092 g".
#[test]
fn a_tonne_of_rock_comes_apart_into_a_tonne() {
    let data = store(SIMPLIFIED);
    let items = data.get::<ItemRegistry>("item_registry").unwrap();
    for k in &book(&data).kinds {
        assert!(items.items.contains_key(&k.item), "{} is an item", k.item);
        for light in [false, true] {
            let a = book(&data).apart(k, light);
            let sum = a.taken.iter().map(|(_, g)| g).sum::<f64>() + a.slag_g + a.gas_g;
            assert!((sum - 1e6).abs() < 1.0, "{}, light {light}: 1000000 g of rock came apart into {sum:.0} g", k.id);
            for (id, _) in &a.taken {
                assert!(items.items.contains_key(id), "{id}, from {}, is an item", k.id);
            }
        }
    }
}

/// TWO SPEEDS, ONE CHEMISTRY. At Simplified each kind of rock has one recipe that gives everything,
/// sixty times faster than the real machine; at Realistic the machine takes its real half hour for 5 kg,
/// and the light metals are a second recipe with the seventeen hours more their electricity takes. The
/// iron out of a batch is the same in all of them. A batch of the light recipe under way when the level
/// changes back goes on as the kind's ordinary one.
#[test]
fn the_speed_changes_the_hours_and_never_the_amounts() {
    let (easy, real) = (store(SIMPLIFIED), store(Pace::Realistic));
    let recipes = |d: &DataStore| d.get::<RecipeRegistry>("recipe_registry").unwrap().clone();
    let (easy_r, real_r) = (recipes(&easy), recipes(&real));
    for k in &book(&easy).kinds {
        let (e, r) = (&easy_r.recipes[&k.recipe.0], &real_r.recipes[&k.recipe.0]);
        assert_eq!((e.craft_time, r.craft_time), (30.0, 1800.0), "{}", k.id);
        assert!((makes(e)["iron_beads_g"] - makes(r)["iron_beads_g"]).abs() < 1e-6, "{}: the same iron", k.id);
        assert_eq!(e.inputs, vec![(k.item.clone(), 5000)], "5 kg of {}", k.id);
        let Some(light) = &k.light else { continue };
        assert!(makes(e).contains_key("aluminum_beads_g") && !makes(r).contains_key("aluminum_beads_g"), "{}: the light metals", k.id);
        assert!(!easy_r.recipes.contains_key(&light.0));
        let l = &real_r.recipes[&light.0];
        assert_eq!(makes(l), makes(e), "{}: with the light metals too, all that Simplified gives", k.id);
        assert!((l.craft_time - 63_024.0).abs() < 60.0, "{}: {} s", k.id, l.craft_time);
        assert_eq!(easy_r.running(&light.0).map(|r| r.id.as_str()), Some(k.recipe.0.as_str()), "a batch under way is never lost");
    }
}

/// A TRIP TO M-12 COMES HOME AS ROCK AND LEAVES THE REFINERY AS IRON, NICKEL, SLAG AND A TRACE OF
/// PLATINUM THAT ADDS UP (the plan's own words for this rung). The real asteroid, drone and refinery:
/// one Launch, then nobody touches anything. Every gram is accounted for, the parts of a gram kept
/// for the next load among them.
///
/// Seen red 2026-12-22 with `goods_of` leaving the kept parts out: "2 g of platinum" (left: 0, right: 2).
#[test]
fn a_trip_to_m12_leaves_the_refinery_as_metal() {
    let mut data = store(SIMPLIFIED);
    data.insert("commission_drone", Mutex::new(Some("m12".to_string())));
    let mut world = hecs::World::new();
    let player = world.spawn((Inventory::new(16), Controllable));
    let kind = book(&data).kind("metallic").unwrap().clone();
    let rock_t = kind.tonnes(100.0);
    assert!((rock_t - 2_209_587.0).abs() < 1000.0, "a hundred metres of metal: {rock_t} t");
    world.spawn((AsteroidBody { id: "m12".into(), name: "Asteroid M-12".into(), kind: kind.id, diameter_m: 100.0, rock_t, position: [60.0, 12.0, -30.0] },));
    world.spawn((AutoRefine { recipe_id: book(&data).refinery.any_rock.0.clone(), keep: None },));
    let (mut drones, mut crafting) = (DroneSystem::new(), CraftingSystem::new());
    let mut most_rock = 0;
    for _ in 0..700 {
        drones.tick(&mut world, 1.0, &data);
        crafting.tick(&mut world, 1.0, &data);
        // The main loop's part: what was filed joins home storage.
        let filed = std::mem::take(&mut *data.get::<Mutex<Vec<(String, u32)>>>("home_stock_outputs").unwrap().lock().unwrap());
        let mut stock = data.get::<Mutex<HashMap<String, u32>>>("home_stock").unwrap().lock().unwrap();
        for (id, n) in filed {
            *stock.entry(id).or_insert(0) += n;
        }
        most_rock = most_rock.max(stock.get("rock_metal_g").copied().unwrap_or(0));
    }
    assert!(most_rock >= 80_000, "the drone's 85 kg of rock lay in home storage: {most_rock} g at most");
    let stock = data.get::<Mutex<HashMap<String, u32>>>("home_stock").unwrap().lock().unwrap().clone();
    let has = |id: &str| stock.get(id).copied().unwrap_or(0);
    assert_eq!(has("rock_metal_g"), 0, "all of it went through the refinery");
    assert!((76_900..77_100).contains(&has("iron_beads_g")), "{} g of iron", has("iron_beads_g"));
    assert!((6_700..6_730).contains(&has("nickel_beads_g")), "{} g of nickel", has("nickel_beads_g"));
    assert!((1_250..1_270).contains(&has("slag_g")), "{} g of slag", has("slag_g"));
    assert_eq!(has("platinum_beads_g"), 2, "2 g of platinum");
    let kept = kept(&data);
    assert!((kept.toward("gold_beads_g") - 0.051).abs() < 1e-6, "the gold's part of a gram is kept: {kept:?}");
    let all: f64 = stock.values().map(|n| f64::from(*n)).sum::<f64>() + kept.toward.values().sum::<f64>();
    assert!((all - 85_000.0).abs() < 1.0, "85 kg in, {all} g out");
    assert_eq!(world.get::<&Inventory>(player).unwrap().slots.iter().flatten().count(), 0, "the backpack was never touched");
}

/// The website's recipe list has the refinery's recipes as a new player meets them: the same names,
/// time and amounts (scripts/gen-recipes-json.js works them out from the same table; three figures).
#[test]
fn the_website_lists_the_refinerys_own_recipes() {
    let data = store(SIMPLIFIED);
    let registry = data.get::<RecipeRegistry>("recipe_registry").unwrap();
    let site: serde_json::Value = serde_json::from_slice(&std::fs::read(data_dir().join("recipes.json")).unwrap()).unwrap();
    let listed = site["recipes"].as_array().unwrap();
    for k in &book(&data).kinds {
        let ours = &registry.recipes[&k.recipe.0];
        let theirs = listed.iter().find(|r| r["id"] == k.recipe.0.as_str()).unwrap_or_else(|| panic!("{} is on the website: run node scripts/gen-recipes-json.js", k.recipe.0));
        assert_eq!(theirs["name"], ours.name.as_str());
        assert_eq!(theirs["craft_time_sec"].as_f64(), Some(f64::from(ours.craft_time)), "{}", ours.id);
        let mut want = makes(ours);
        for o in theirs["outputs"].as_array().unwrap() {
            let (id, n) = (o["id"].as_str().unwrap(), o["qty"].as_f64().unwrap());
            let w = want.remove(id).unwrap_or_else(|| panic!("{}: the website lists {id}, which it does not make", ours.id));
            assert!((n - w).abs() <= w * 0.006, "{}: {n} {id} on the website, {w} in the app", ours.id);
        }
        assert!(want.is_empty(), "{}: missing on the website: {want:?}", ours.id);
    }
}

/// A rock table that does not add up is refused, with what is wrong said.
#[test]
fn a_table_that_does_not_add_up_is_refused() {
    let text = std::fs::read_to_string(data_dir().join(FILE)).unwrap();
    assert!(RockBook::from_ron(&text).is_ok());
    for (from, to, why) in [
        ("\"Fe\": 906000.0", "\"Fe\": 990000.0", "g in a tonne"),
        ("density_t_m3: 4.22", "density_t_m3: 0.0", "needs a density above 0"),
        ("\"O\": 337400.0", "\"O\": 1000.0", "does not hold the oxygen"),
        ("batch_kg: 5.0", "batch_kg: 0.0", "must be above 0"),
        ("id: \"stony\"", "id: \"metallic\"", "shares its id"),
    ] {
        assert!(text.contains(from), "rock.ron still says {from}");
        let err = RockBook::from_ron(&text.replace(from, to)).unwrap_err();
        assert!(err.contains(why), "{to}: {err}");
    }
}
