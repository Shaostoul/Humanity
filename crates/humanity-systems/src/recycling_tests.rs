//! The recycler on the game's own data (docs/design/ore-to-parts.md rung 4): what it takes, what comes
//! back, that nothing is gained, and that what a printer mills off goes round again.

use super::*;
use crate::crafting::CraftingSystem;
use crate::home_actions::{self, Act, Action, Answer, Machines, Reason, Sender};
use crate::refining::{self, Pace};
use humanity_core::ecs::components::{AutoDefault, AutoRefine, Controllable, MachineInstanceId, MachineType};
use humanity_core::ecs::systems::System;
use std::sync::Mutex;

/// A new player's speed (data/gameplay/levels.json, `making`).
const SIMPLIFIED: Pace = Pace::Simplified { faster: 60.0 };

fn data_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// The shipped items, recipes and tables, the machines at `pace`, a home storage of `stock` and the
/// home's judge.
fn store(pace: Pace, stock: &[(&str, u32)]) -> DataStore {
    let mut data = DataStore::new();
    let read = |f: &str| std::fs::read(data_dir().join(f)).unwrap_or_else(|e| panic!("data/{f}: {e}"));
    data.insert("item_registry", ItemRegistry::from_csv(&read("items.csv")).expect("items.csv"));
    let tools = crate::crafting::tools::load(&data_dir());
    data.insert("recipe_registry", RecipeRegistry::from_csv(&read("recipes.csv")).expect("recipes.csv").with_tools(&tools));
    refining::load_into(&mut data, &data_dir());
    refining::set_pace(&mut data, pace);
    data.insert(refining::KEPT_KEY, Mutex::new(refining::Kept::default()));
    data.insert("home_stock", Mutex::new(stock.iter().map(|(id, n)| (id.to_string(), *n)).collect::<HashMap<String, u32>>()));
    data.insert("home_stock_outputs", Mutex::new(Vec::<(String, u32)>::new()));
    crate::notices::register(&mut data);
    crate::crafting::register(&mut data);
    home_actions::register(&mut data);
    data
}

fn registry(data: &DataStore) -> &RecipeRegistry {
    data.get("recipe_registry").unwrap()
}

fn items(data: &DataStore) -> &ItemRegistry {
    data.get("item_registry").unwrap()
}

fn book(data: &DataStore) -> &Recycler {
    data.get(BOOK_KEY).expect("recycler.ron loads")
}

/// What one of an item weighs, in grams.
fn weight(data: &DataStore, id: &str) -> f64 {
    if humanity_core::amount::in_grams(id) { 1.0 } else { f64::from(items(data).items[id].mass_kg) * 1000.0 }
}

/// Everything a recipe makes, its parts under one included.
fn made(r: &Recipe) -> Vec<(&str, f64)> {
    r.outputs.iter().map(|(id, n)| (id.as_str(), f64::from(*n))).chain(r.parts.iter().map(|(id, n)| (id.as_str(), *n))).collect()
}

fn amount_of(r: &Recipe, id: &str) -> f64 {
    made(r).iter().filter(|(i, _)| *i == id).map(|(_, n)| n).sum()
}

fn recipe(data: &DataStore, id: &str) -> Recipe {
    registry(data).recipes.get(id).unwrap_or_else(|| panic!("{id} is a recipe")).clone()
}

/// A table that does not hold together is refused, with what is wrong said; and the shipped one names only
/// ways, materials and items there are, each scrap an item of its row's own material.
#[test]
fn the_table_holds_together_and_a_broken_one_is_refused() {
    let data = store(SIMPLIFIED, &[]);
    let (book, made, items) = (book(&data), data.get::<MadeHow>(printing::MADE_KEY).unwrap(), items(&data));
    for w in book.whole.iter().chain(&book.apart).chain(&book.comes_off) {
        assert!(made.ways.iter().any(|m| m.id == *w), "recycler.ron names the way {w:?}, which made_how.ron does not have");
    }
    for r in &book.materials {
        for id in [&r.into, &r.scrap, &r.left].into_iter().filter(|id| !id.is_empty()) {
            assert!(items.items.contains_key(id) && humanity_core::amount::in_grams(id), "{id} is an item counted in grams");
        }
        assert!(r.of.contains(&items.items[&r.scrap].base_material), "{} is of its own row's material", r.scrap);
        for m in &r.of {
            assert!(items.items.values().any(|i| i.base_material == *m), "nothing is made of {m:?}");
        }
    }
    let text = std::fs::read_to_string(data_dir().join(FILE)).unwrap();
    for (from, to, why) in [
        ("kg_an_hour: 10.0", "kg_an_hour: 0.0", "above 0"),
        ("into: \"iron_beads_g\"", "into: \"steel_beads_g\"", "two rows give"),
        ("\"hdpe\"", "\"glass\"", "two rows are for"),
        ("lost: 0.04", "lost: 1.0", "needs lost"),
    ] {
        assert!(text.contains(from), "recycler.ron still says {from}");
        let err = Recycler::from_ron(&text.replace(from, to)).unwrap_err();
        assert!(err.contains(why), "{to}: {err}");
    }
}

/// A HAMMER COMES BACK AS ITS OWN WEIGHT OF STEEL, less what the melt loses, and a thing put together comes
/// apart into its panes and its metals.
#[test]
fn a_thing_comes_back_as_what_it_was_made_of() {
    let data = store(SIMPLIFIED, &[]);
    let hammer = recipe(&data, "recycle_hammer_0");
    assert_eq!(hammer.name, "Recycle Hammer");
    assert_eq!(hammer.inputs, vec![("hammer_0".to_string(), 1)]);
    assert!((amount_of(&hammer, "steel_beads_g") - 784.0).abs() < 0.01 && (amount_of(&hammer, "slag_g") - 16.0).abs() < 0.01, "{hammer:?}");
    // 0.8 kg at 10 kg an hour is 288 s on the real machine, sixty times less at Simplified.
    assert!((hammer.craft_time - 4.8).abs() < 0.01, "{} s", hammer.craft_time);
    let panel = recipe(&data, "recycle_solar_panel_0");
    assert_eq!(amount_of(&panel, "glass_pane_0"), 4.0, "the panes come off whole: {panel:?}");
    assert!(amount_of(&panel, "aluminum_beads_g") > 0.0 && amount_of(&panel, "copper_beads_g") > 0.0, "the frame and the wire are melted: {panel:?}");
    for no in ["recycle_canned_food_0", "recycle_iron_ore_0", "recycle_t_shirt_0", "recycle_steel_beads_g"] {
        assert!(!registry(&data).recipes.contains_key(no), "{no} is nothing for the recycler");
    }
}

/// A metal by its element: steel is iron.
fn metal(material: &str) -> &str {
    match material {
        "steel" | "cast_iron" | "enameled_steel" | "aluminized_steel" => "iron",
        "plastic" | "abs_plastic" => "hdpe",
        m => m,
    }
}

/// NOTHING IS GAINED BY TAKING A THING APART: what comes back never weighs more than the thing, and never
/// holds more of a material than any recipe that makes the thing took. Without this a person could make a
/// thing of iron and planks and take steel out of it, over and over.
#[test]
fn nothing_is_gained_by_taking_a_thing_apart() {
    let data = store(SIMPLIFIED, &[]);
    let (reg, items) = (registry(&data), items(&data));
    // Grams of each material in an amount of things: a thing counts as its own material.
    let holds = |list: &[(&str, f64)]| {
        let mut all: BTreeMap<String, f64> = BTreeMap::new();
        for (id, n) in list {
            *all.entry(metal(&items.items[*id].base_material).to_string()).or_insert(0.0) += n * weight(&data, id);
        }
        all
    };
    // Glass is melted out of sand and ceramic fired from clay and sand: a kilogram of sand counts as the
    // glass the home's own recipe makes of it.
    let melt = recipe(&data, "smelt_glass_beads");
    let glass_of_sand = amount_of(&melt, "glass_beads_g") / holds(&[("sand_0", f64::from(melt.inputs.iter().find(|(id, _)| id == "sand_0").unwrap().1))])["sand"];
    let (mut taken, mut wrong) = (0, Vec::new());
    for r in reg.recipes.values().filter(|r| r.takes_apart() && r.one_of.is_empty()) {
        taken += 1;
        let (thing, n) = (&r.inputs[0].0, f64::from(r.inputs[0].1));
        let back = holds(&made(r));
        let (sum, own) = (back.values().sum::<f64>(), weight(&data, thing) * n);
        if sum > own * 1.0001 + 0.01 {
            wrong.push(format!("{thing} weighs {own:.1} g and comes back as {sum:.1} g"));
        }
        for by in reg.recipes_producing(thing).into_iter().filter(|b| !b.takes_apart()) {
            let made_n = amount_of(by, thing);
            let took: Vec<(&str, f64)> = by.inputs.iter().map(|(id, k)| (id.as_str(), f64::from(*k) / made_n * n)).collect();
            let took = holds(&took);
            for (m, g) in back.iter().filter(|(m, _)| *m != "stone") {
                let raw = |id: &str| took.get(id).copied().unwrap_or(0.0);
                let had = raw(m)
                    + match m.as_str() {
                        "glass" => raw("sand") * glass_of_sand,
                        "ceramic" => raw("clay") + raw("sand"),
                        _ => 0.0,
                    };
                if *g > had * 1.0001 + 0.01 {
                    wrong.push(format!("{thing} gives {g:.0} g of {m}, and {} took {had:.0} g", by.id));
                }
            }
        }
    }
    assert!(taken > 400, "only {taken} things can be taken apart");
    wrong.sort_unstable();
    assert!(wrong.is_empty(), "{} gained:\n{}", wrong.len(), wrong.join("\n"));
}

/// WHAT A PRINTER MILLS OFF GOES ROUND AGAIN. At the real pace it comes out as scrap beside the part, and
/// what the recycler makes of that leaves exactly what a print takes in Simplified, where it goes back in by
/// itself.
#[test]
fn the_printers_scrap_goes_round_again() {
    let (real, quick) = (store(Pace::Realistic, &[]), store(SIMPLIFIED, &[]));
    let hammer = recipe(&real, "print_hammer_0");
    assert_eq!(hammer.inputs, vec![("steel_beads_g".to_string(), 824)]);
    assert_eq!(hammer.outputs, vec![("hammer_0".to_string(), 1), ("steel_scrap_g".to_string(), 24)]);
    let melt = recipe(&real, "recycle_steel_scrap_g");
    let back = 24.0 * amount_of(&melt, "steel_beads_g") / f64::from(melt.inputs[0].1);
    let simple = recipe(&quick, "print_hammer_0");
    assert_eq!(simple.outputs, vec![("hammer_0".to_string(), 1)], "no scrap to see to");
    assert_eq!(f64::from(simple.inputs[0].1), (824.0 - back).ceil(), "the same steel in the end: {back} g came back");
}

/// A home with a recycler and a person in it.
fn home() -> hecs::World {
    let mut world = hecs::World::new();
    world.spawn((Inventory::new(16), Controllable));
    world.spawn((
        AutoRefine { recipe_id: "recycle_scrap".into(), keep: None },
        AutoDefault("recycle_scrap".into()),
        MachineInstanceId("recycler_1".into()),
        MachineType("recycler".into()),
    ));
    world
}

/// The machines run `secs`, and what they make joins home storage.
fn run(world: &mut hecs::World, data: &DataStore, secs: u32) {
    let mut crafting = CraftingSystem::new();
    for _ in 0..secs {
        crafting.tick(world, 1.0, data);
        let filed = std::mem::take(&mut *data.get::<Mutex<Vec<(String, u32)>>>("home_stock_outputs").unwrap().lock().unwrap());
        let mut stock = data.get::<Mutex<HashMap<String, u32>>>("home_stock").unwrap().lock().unwrap();
        for (id, n) in filed {
            *stock.entry(id).or_insert(0) += n;
        }
    }
}

fn stock(data: &DataStore, id: &str) -> u32 {
    data.get::<Mutex<HashMap<String, u32>>>("home_stock").unwrap().lock().unwrap().get(id).copied().unwrap_or(0)
}

/// BY ITSELF IT MELTS SCRAP AND NOTHING ELSE: a kilogram of steel scrap goes, five good hammers stay, until
/// a person puts two on its list, and then two go.
#[test]
fn it_melts_scrap_by_itself_and_a_whole_thing_only_when_asked() {
    let data = store(SIMPLIFIED, &[("steel_scrap_g", 1_050), ("hammer_0", 5)]);
    let mut world = home();
    run(&mut world, &data, 60);
    assert_eq!((stock(&data, "steel_scrap_g"), stock(&data, "steel_beads_g"), stock(&data, "slag_g")), (50, 980, 20), "all but the last half batch");
    assert_eq!(stock(&data, "hammer_0"), 5, "and it never touches a whole thing by itself");
    let mut press = |id: &str, act: Act| home_actions::act_here(&mut world, &data, &Sender::this_computer(), &Action { id: id.into(), seen_v: None, act }, 0, None);
    let hammers = "recycle_hammer_0".to_string();
    let set = Act::Makes { machines: Machines::Ids(vec!["recycler_1".into()]), recipe: hammers.clone(), keep: None };
    assert_eq!(press("a", set), Answer::Refused { reason: Reason::NotItsRecipe { recipe: hammers.clone() } }, "nobody can set it to eat every hammer");
    assert_eq!(press("b", Act::Order { machine: "recycler_1".into(), recipe: hammers, count: 2 }), Answer::Done { changed: true });
    run(&mut world, &data, 60);
    assert_eq!((stock(&data, "hammer_0"), stock(&data, "steel_beads_g")), (3, 980 + 2 * 784));
}

/// A WORN-OUT TOOL IS NOT GONE. A hammer on its last use leaves its own weight in steel scrap in the
/// backpack, and the person is told; a bar of soap, used up, leaves nothing.
#[test]
fn a_worn_out_tool_leaves_its_scrap() {
    let data = store(SIMPLIFIED, &[]);
    let mut world = home();
    let person = world.query::<(hecs::Entity, &Controllable)>().iter().map(|(e, _)| e).next().unwrap();
    let uses = items(&data).items["hammer_0"].durability;
    {
        let mut inv = world.get::<&mut Inventory>(person).unwrap();
        for (id, n) in [("hammer_0", 1), ("saw_hand_0", 1), ("wood_plank_0", 20), ("nail_box_0", 5)] {
            inv.add_item(id, n, 99);
        }
        let worn = inv.slots.iter_mut().flatten().find(|s| s.item_id == "hammer_0").unwrap();
        worn.wear = uses - 1;
    }
    let mut crafting = CraftingSystem::new();
    crafting.request_craft("build_chair".to_string(), person);
    crafting.tick(&mut world, 1.0, &data);
    let inv = world.get::<&Inventory>(person).unwrap();
    assert_eq!((inv.count_item("hammer_0"), inv.count_item("steel_scrap_g")), (0, 800), "the hammer went, its steel stayed");
    let said = crate::notices::take_said(&data).join("\n");
    assert!(said.contains("Your hammer wore out.") && said.contains("800 g Steel Scrap"), "the person is told: {said:?}");
    assert!(left_of(&data, "soap_bar_0").is_empty(), "soap is used up");
}
