//! The printers on the game's own data (docs/design/ore-to-parts.md rung 3): every kind of thing is
//! sorted by how it is made, everything called printed has a printer, and a day's rock becomes a hammer,
//! a pot and a chair leg with nobody touching anything, in the home and while away.

use super::*;
use crate::crafting::away::{self, AwayWork};
use crate::crafting::{CraftingSystem, RecipeRegistry};
use crate::home_actions::{self, Act, Action, Answer, Machines, Reason, Sender};
use crate::inventory::Inventory;
use crate::refining::{self, Pace};
use humanity_core::ecs::components::{AutoDefault, AutoRefine, Controllable, MachineInstanceId, MachineType};
use humanity_core::ecs::systems::System;
use humanity_core::hot_reload::data_store::DataStore;
use std::collections::{BTreeSet, HashMap};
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
    data.insert("recipe_registry", RecipeRegistry::from_csv(&read("recipes.csv")).expect("recipes.csv"));
    refining::load_into(&mut data, &data_dir());
    refining::set_pace(&mut data, pace);
    data.insert(refining::KEPT_KEY, Mutex::new(refining::Kept::default()));
    data.insert(crate::crafting::auto_lines::LINES_KEY, Mutex::new(Vec::<crate::crafting::auto_lines::AutoLine>::new()));
    data.insert("home_stock", Mutex::new(stock.iter().map(|(id, n)| (id.to_string(), *n)).collect::<HashMap<String, u32>>()));
    data.insert("home_stock_outputs", Mutex::new(Vec::<(String, u32)>::new()));
    crate::notices::register(&mut data);
    crate::crafting::register(&mut data);
    home_actions::register(&mut data);
    data
}

fn tables(data: &DataStore) -> (&PrintBook, &MadeHow, &ItemRegistry) {
    (data.get(BOOK_KEY).expect("printers.ron loads"), data.get(MADE_KEY).expect("made_how.ron loads"), data.get("item_registry").unwrap())
}

fn recipe(data: &DataStore, id: &str) -> Recipe {
    data.get::<RecipeRegistry>("recipe_registry").unwrap().recipes.get(id).unwrap_or_else(|| panic!("{id} is a recipe")).clone()
}

/// EVERY KIND OF THING IS SORTED BY HOW IT IS MADE, so its card always says so; every rule is somebody's,
/// and names only items and kinds there are.
#[test]
fn everything_is_made_some_way_and_every_rule_is_somebodys() {
    let data = store(SIMPLIFIED, &[]);
    let (_, made, items) = tables(&data);
    let words: serde_json::Value = serde_json::from_slice(&std::fs::read(data_dir().join("i18n/en.json")).unwrap()).unwrap();
    for w in &made.ways {
        let (group, key) = w.words.split_once('.').expect("a word key");
        assert!(words[group][key].is_string(), "{} has its words", w.words);
        assert!(made.rules.iter().any(|r| r.way == w.id), "nothing is made the way {:?}", w.id);
    }
    let mut unsorted: Vec<&str> = items.items.values().filter(|i| made.way_of(i).is_none()).map(|i| i.id.as_str()).collect();
    unsorted.sort_unstable();
    assert!(unsorted.is_empty(), "made_how.ron says nothing of {unsorted:?}");
    assert!(items.items.values().all(|i| !i.made.is_empty()), "and every item carries its line");
    for (n, r) in made.rules.iter().enumerate() {
        let is_first = |i: &&ItemDef| made.rules.iter().position(|q| q.fits(i)) == Some(n);
        assert!(items.items.values().any(|i| is_first(&i)), "rule {n} ({}) sorts nothing: {r:?}", r.way);
        for id in &r.items {
            assert!(items.items.contains_key(id), "rule {n} names {id}, which is no item");
        }
        for k in &r.kinds {
            let (c, s) = k.split_once('/').unwrap();
            assert!(items.items.values().any(|i| i.category == c && (s == "*" || i.subcategory == s)), "rule {n} names the kind {k}, which no item is");
        }
    }
}

/// Everything called printed has a printer that melts its material and has room for it, every feed is
/// an item counted in grams. A longsword is printed like a hammer (the operator, 2026-12-22, on what home printers
/// offer: "They'd offer everything").
#[test]
fn everything_printed_has_a_printer() {
    let data = store(SIMPLIFIED, &[]);
    let (book, made, items) = tables(&data);
    for p in &book.printers {
        for feed in p.takes.values() {
            assert!(items.items.contains_key(feed) && humanity_core::amount::in_grams(feed), "{feed} is an item counted in grams");
        }
    }
    let mut printed = 0;
    for i in items.items.values() {
        match book.printer_for(made, i) {
            // Parts for the workbench are Realistic's (kits_tests.rs).
            Ok(_) if humanity_core::amount::in_grams(&i.id) => {}
            Ok(p) => {
                printed += 1;
                assert!(recipe(&data, &print_id(&i.id)).required_station.as_deref() == Some(p.station.as_str()));
            }
            Err(NoPrint::MadeAnotherWay) => {}
            Err(why) => panic!("{} is called printed, and no printer makes it: {why:?}", i.id),
        }
    }
    assert!(printed > 250, "only {printed} things are printed");
    assert_eq!(book.printer_for(made, &items.items["longsword_0"]).map(|p| p.station.as_str()), Ok("metal_printer_0"));
    assert_eq!(book.printer_for(made, &items.items["musket_0"]).unwrap_err(), NoPrint::MadeAnotherWay, "a musket is iron and wood");
}

/// A PRINT TAKES THE PART'S OWN WEIGHT AND A SMALL LOSS: on the real machine a hammer of 0.8 kg takes 824 g
/// of steel and ten minutes, and leaves 24 g of scrap. At Simplified it takes ten seconds and 801 g, since
/// the scrap goes back in by itself and a fiftieth of it is lost in the melt.
#[test]
fn a_print_takes_its_own_weight_and_a_small_loss() {
    let (real, quick) = (store(Pace::Realistic, &[]), store(SIMPLIFIED, &[]));
    let hammer = recipe(&real, "print_hammer_0");
    assert_eq!(hammer.name, "Print Hammer");
    let one = ("hammer_0".to_string(), 1);
    assert_eq!((hammer.inputs.clone(), hammer.outputs.clone()), (vec![("steel_beads_g".to_string(), 824)], vec![one.clone(), ("steel_scrap_g".to_string(), 24)]));
    assert!((hammer.craft_time - 593.28).abs() < 0.1, "{} s", hammer.craft_time);
    let fast = recipe(&quick, "print_hammer_0");
    assert_eq!((fast.inputs.clone(), fast.outputs.clone()), (vec![("steel_beads_g".to_string(), 801)], vec![one]));
    assert!((hammer.craft_time / fast.craft_time - 60.0 * 824.0 / 801.0).abs() < 0.01);
}

/// The website's recipe list has the same prints, and the same wire from the rolling mill, as a new player
/// meets them (scripts/gen-recipes-json.js works them out from the same tables).
#[test]
fn the_website_lists_the_same_prints() {
    let data = store(SIMPLIFIED, &[]);
    let site: serde_json::Value = serde_json::from_slice(&std::fs::read(data_dir().join("recipes.json")).unwrap()).unwrap();
    let theirs: HashMap<&str, &serde_json::Value> =
        site["recipes"].as_array().unwrap().iter().filter(|r| r["category"] == CATEGORY || r["category"] == crate::feedstock::CATEGORY).map(|r| (r["id"].as_str().unwrap(), r)).collect();
    let registry = data.get::<RecipeRegistry>("recipe_registry").unwrap();
    let ours: Vec<&Recipe> = registry.recipes.values().filter(|r| (r.category == CATEGORY || r.category == crate::feedstock::CATEGORY) && !r.to_order()).collect();
    let ids = |v: Vec<&str>| v.into_iter().map(str::to_string).collect::<BTreeSet<_>>();
    assert_eq!(ids(theirs.keys().copied().collect()), ids(ours.iter().map(|r| r.id.as_str()).collect()), "run node scripts/gen-recipes-json.js");
    for r in ours {
        let t = theirs[r.id.as_str()];
        let (feed, grams) = &r.inputs[0];
        assert_eq!((t["name"].as_str(), t["inputs"][0]["id"].as_str(), t["inputs"][0]["qty"].as_u64()), (Some(r.name.as_str()), Some(feed.as_str()), Some(u64::from(*grams))), "{}", r.id);
        let secs = t["craft_time_sec"].as_f64().unwrap();
        assert!((secs - f64::from(r.craft_time)).abs() <= 1.0, "{}: {secs} s on the website, {} in the app", r.id, r.craft_time);
    }
}

/// THE DOCK'S PRINTER BUILDS WHOLE VEHICLES BY ITSELF, at 5 t an hour: every recipe of its station is one only a
/// machine makes, needs nobody's skill, and takes the time its weight does. A pickup of 2,000 kg is 24 minutes
/// on the real machine and 24 seconds sped up sixty times; the tug's 300 kg is 3.6 minutes. Everything it makes
/// fits its room, and the website lists the same.
#[test]
fn the_docks_printer_builds_vehicles_by_itself_by_their_weight() {
    let site: serde_json::Value = serde_json::from_slice(&std::fs::read(data_dir().join("recipes.json")).unwrap()).unwrap();
    for (pace, faster) in [(Pace::Realistic, 1.0), (SIMPLIFIED, 60.0)] {
        let data = store(pace, &[]);
        let (book, _, items) = tables(&data);
        let dock = book.printers.iter().find(|p| p.station == "dock_printer_0").expect("the dock's printer");
        let registry = data.get::<RecipeRegistry>("recipe_registry").unwrap();
        let built: Vec<&Recipe> = registry.recipes.values().filter(|r| r.required_station.as_deref() == Some("dock_printer_0") && !r.to_order()).collect();
        assert!(built.len() > 20, "{} vehicles", built.len());
        for r in &built {
            let made = &items.items[&r.outputs[0].0];
            assert!(r.by_machine && r.skill_required.is_none() && made.volume_l <= dock.largest_l, "{}", r.id);
            let secs = f64::from(made.mass_kg) / 5000.0 * 3600.0 / faster;
            assert!((f64::from(r.craft_time) - secs).abs() <= secs * 1e-3, "{}: {} s, not {secs}", r.id, r.craft_time);
            if pace == SIMPLIFIED {
                let theirs = site["recipes"].as_array().unwrap().iter().find(|t| t["id"] == r.id.as_str()).expect("on the website");
                assert_eq!((theirs["by_machine"].as_bool(), theirs["skill"].as_str()), (Some(true), Some("")), "{}", r.id);
                assert!((theirs["craft_time_sec"].as_f64().unwrap() - secs).abs() <= 1.0, "{} on the website", r.id);
            }
        }
        for (id, minutes) in [("assemble_truck", 24.0), ("build_mining_tug", 3.6)] {
            assert!((f64::from(recipe(&data, id).craft_time) * faster / 60.0 - minutes).abs() < 0.01, "{id}: {} s", recipe(&data, id).craft_time);
        }
    }
}

/// A table that does not hold together is refused, with what is wrong said.
#[test]
fn a_table_that_does_not_hold_together_is_refused() {
    let read = |f: &str| std::fs::read_to_string(data_dir().join(f)).unwrap();
    let (printers, made) = (read(PRINTERS_FILE), read(MADE_FILE));
    assert!(PrintBook::from_ron(&printers).is_ok() && MadeHow::from_ron(&made).is_ok());
    for (from, to, why) in [
        ("kg_an_hour: 5.0", "kg_an_hour: 0.0", "above 0"),
        ("\"plastic_printer_0\"", "\"metal_printer_0\"", "shares its station"),
        ("\"hdpe\":", "\"steel\":", "two printers take"),
    ] {
        assert!(printers.contains(from), "printers.ron still says {from}");
        let err = PrintBook::from_ron(&printers.replace(from, to)).unwrap_err();
        assert!(err.contains(why), "{to}: {err}");
    }
    for (from, to, why) in [("(way: \"found\"", "(way: \"lost\"", "names the way"), ("\"furniture/bedding\"", "\"bedding\"", "category/subcategory")] {
        assert!(made.contains(from), "made_how.ron still says {from}");
        let err = MadeHow::from_ron(&made.replace(from, to)).unwrap_err();
        assert!(err.contains(why), "{to}: {err}");
    }
}

/// A home with a refinery and a metal printer, each standing on what its data runs it on.
fn home() -> hecs::World {
    let mut world = hecs::World::new();
    world.spawn((Inventory::new(16), Controllable));
    for (id, kind, runs) in [("refinery_1", "refinery", "refine_rock"), ("printer_1", "metal_printer", "metal_prints")] {
        world.spawn((
            AutoRefine { recipe_id: runs.into(), keep: None },
            AutoDefault(runs.into()),
            MachineInstanceId(id.into()),
            MachineType(kind.into()),
        ));
    }
    world
}

fn press(world: &mut hecs::World, data: &DataStore, id: &str, act: Act) -> Answer {
    home_actions::act_here(world, data, &Sender::this_computer(), &Action { id: id.into(), seen_v: None, act }, 0, None)
}

fn order(machine: &str, recipe: &str, count: u32) -> Act {
    Act::Order { machine: machine.into(), recipe: recipe.into(), count }
}

/// What one day's rock is to become: steel on the refinery's list, and the three things on the printer's.
fn put_on_the_lists(world: &mut hecs::World, data: &DataStore) {
    for (n, act) in [order("refinery_1", "melt_steel", 1), order("printer_1", "print_hammer_0", 1), order("printer_1", "print_cooking_pot_0", 1), order("printer_1", "print_chair_leg_0", 1)]
        .into_iter()
        .enumerate()
    {
        assert_eq!(press(world, data, &format!("p{n}"), act.clone()), Answer::Done { changed: true }, "{act:?}");
    }
}

/// What was filed joins home storage (the main loop's part).
fn file(data: &DataStore) {
    let filed = std::mem::take(&mut *data.get::<Mutex<Vec<(String, u32)>>>("home_stock_outputs").unwrap().lock().unwrap());
    let mut stock = data.get::<Mutex<HashMap<String, u32>>>("home_stock").unwrap().lock().unwrap();
    for (id, n) in filed {
        *stock.entry(id).or_insert(0) += n;
    }
}

fn stock(data: &DataStore) -> HashMap<String, u32> {
    data.get::<Mutex<HashMap<String, u32>>>("home_stock").unwrap().lock().unwrap().clone()
}

/// One trip's rock (a drone brings 85 kg): stony, which holds the iron, the carbon for steel and the
/// aluminium for a chair leg.
const ROCK: &[(&str, u32)] = &[("rock_stony_g", 85_000)];

fn check_the_three(data: &DataStore) {
    let got = stock(data);
    for id in ["hammer_0", "cooking_pot_0", "chair_leg_0"] {
        assert_eq!(got.get(id), Some(&1), "one {id}: {got:?}");
    }
    assert_eq!(got.get("rock_stony_g").copied().unwrap_or(0), 0, "all the rock went through");
    assert_eq!(got.get("steel_beads_g"), Some(&(4_900 - 801 - 1_501)), "the steel they did not take");
    assert!(home_actions::orders(data).is_empty(), "both lists are done: {:?}", home_actions::orders(data));
}

/// A HAMMER, A POT AND A CHAIR LEG FROM ROCK MINED THAT DAY (the plan's own words for this rung), in the
/// home: put on the machines' lists, and then nobody touches anything.
#[test]
fn a_hammer_a_pot_and_a_chair_leg_from_a_days_rock_at_home() {
    let data = store(SIMPLIFIED, ROCK);
    let mut world = home();
    put_on_the_lists(&mut world, &data);
    let mut crafting = CraftingSystem::new();
    for _ in 0..900 {
        crafting.tick(&mut world, 1.0, &data);
        file(&data);
    }
    check_the_three(&data);
}

/// The same while the player is away: two hours, in the one tick that settles them.
#[test]
fn a_hammer_a_pot_and_a_chair_leg_from_a_days_rock_while_away() {
    let data = store(SIMPLIFIED, ROCK);
    let mut world = home();
    put_on_the_lists(&mut world, &data);
    away::hand_over(&data, Some(AwayWork { secs: 7_200.0, power_balance_w: [0.0; 2], ..Default::default() }));
    CraftingSystem::new().tick(&mut world, 0.0, &data);
    file(&data);
    check_the_three(&data);
}

/// AT THE REAL SPEED A PRINTER NEEDS THE BEAD PIPE (rung 5): one no pipe reaches starts nothing, at home or
/// while its owner is away, and says why; joined to it, the same printer prints. Simplified pays the pipe
/// no mind.
///
/// Seen red 2026-12-22 with the crafting tick not looking at the pipe: "at the real speed: it waits for its pipe".
#[test]
fn at_the_real_speed_a_printer_waits_for_its_bead_pipe() {
    use crate::crafting::auto_lines::{self, AutoState};
    use humanity_core::ecs::components::OffTheBeadPipe;
    let hammers = |data: &DataStore| stock(data).get("hammer_0").copied().unwrap_or(0);
    // Off the pipe, a hammer on its list, two hours: in the home, or in the one tick that settles them.
    let run = |pace: Pace, off_the_pipe: bool, away_too: bool| {
        let data = store(pace, &[("steel_beads_g", 50_000)]);
        let mut world = home();
        assert_eq!(press(&mut world, &data, "a", order("printer_1", "print_hammer_0", 1)), Answer::Done { changed: true });
        let printer = world.query::<(hecs::Entity, &MachineInstanceId)>().iter().find(|(_, id)| id.0 == "printer_1").map(|(e, _)| e).unwrap();
        if off_the_pipe {
            world.insert_one(printer, OffTheBeadPipe).unwrap();
        }
        let mut crafting = CraftingSystem::new();
        if away_too {
            away::hand_over(&data, Some(AwayWork { secs: 7_200.0, power_balance_w: [0.0; 2], ..Default::default() }));
        }
        for _ in 0..if away_too { 1 } else { 720 } {
            crafting.tick(&mut world, if away_too { 0.0 } else { 10.0 }, &data);
            file(&data);
        }
        let said = auto_lines::lines(&data).into_iter().find(|l| l.machine.as_deref() == Some("printer_1")).map(|l| l.state);
        (hammers(&data), said)
    };
    for away_too in [false, true] {
        let (made, said) = run(Pace::Realistic, true, away_too);
        assert_eq!(made, 0, "at the real speed: it waits for its pipe (away: {away_too})");
        assert!(away_too || said == Some(AutoState::NoPipe), "and says so: {said:?}");
        assert_eq!(run(Pace::Realistic, false, away_too).0, 1, "on the pipe it prints (away: {away_too})");
        assert_eq!(run(SIMPLIFIED, true, away_too).0, 1, "Simplified pays the pipe no mind (away: {away_too})");
    }
}

/// WHAT GOES ON A LIST: a recipe of the machine's own station and nothing else, counted as how many are
/// still to be made, so a press sent twice asks for it once; 0 takes it off. A print is nobody's hand
/// craft, and a printer with nothing on its list says so and starts nothing.
#[test]
fn a_list_takes_its_own_machines_recipes_and_a_print_is_no_hand_craft() {
    let data = store(SIMPLIFIED, &[("steel_beads_g", 50_000)]);
    let mut world = home();
    let refused = |recipe: &str| Answer::Refused { reason: Reason::NotItsRecipe { recipe: recipe.into() } };
    assert_eq!(press(&mut world, &data, "a", order("printer_1", "melt_steel", 1)), refused("melt_steel"), "the refinery's");
    assert_eq!(press(&mut world, &data, "b", order("printer_1", "metal_prints", 1)), refused("metal_prints"), "the list is no thing to make");
    assert_eq!(press(&mut world, &data, "c", order("refinery_1", "refine_rock", 1)), refused("refine_rock"), "nor is a choice of rock");
    assert_eq!(press(&mut world, &data, "d", order("printer_1", "print_hammer_0", 3)), Answer::Done { changed: true });
    assert_eq!(press(&mut world, &data, "e", order("printer_1", "print_hammer_0", 3)), Answer::Done { changed: false }, "three is what it has");
    assert_eq!(press(&mut world, &data, "f", order("printer_1", "print_hammer_0", 0)), Answer::Done { changed: true });
    assert!(home_actions::orders(&data).is_empty(), "0 takes it off");

    let person = world.query::<(hecs::Entity, &Controllable)>().iter().map(|(e, _)| e).next().unwrap();
    world.get::<&mut Inventory>(person).unwrap().add_item("steel_beads_g", 1_000, 1_000_000);
    let mut crafting = CraftingSystem::new();
    crafting.request_craft("print_hammer_0".to_string(), person);
    for _ in 0..60 {
        crafting.tick(&mut world, 1.0, &data);
        file(&data);
    }
    assert_eq!(world.get::<&Inventory>(person).unwrap().count_item("steel_beads_g"), 1_000, "no hand prints a hammer");
    assert_eq!(stock(&data).get("hammer_0"), None, "and a printer with nothing on its list starts nothing");
    let said = crate::home_view::machines(&world, &data);
    let printer = said.iter().find(|m| m.machine == "metal_printer").expect("the printer is a row");
    assert_eq!(printer.state, Some(crate::crafting::auto_lines::AutoState::NothingListed));
}

/// A printer set to keep something in stock does that when its list is done, and its list first: two pots
/// kept, a hammer asked for.
#[test]
fn a_printer_works_through_its_list_and_then_keeps_its_stock() {
    let data = store(SIMPLIFIED, &[("steel_beads_g", 50_000)]);
    let mut world = home();
    let keep = Act::Makes { machines: Machines::Ids(vec!["printer_1".into()]), recipe: "print_cooking_pot_0".into(), keep: Some(2) };
    assert_eq!(press(&mut world, &data, "a", keep), Answer::Done { changed: true });
    assert_eq!(press(&mut world, &data, "b", order("printer_1", "print_hammer_0", 1)), Answer::Done { changed: true });
    let mut crafting = CraftingSystem::new();
    let mut first = None;
    for _ in 0..200 {
        crafting.tick(&mut world, 1.0, &data);
        file(&data);
        let s = stock(&data);
        if first.is_none() {
            first = ["hammer_0", "cooking_pot_0"].into_iter().find(|id| s.contains_key(*id));
        }
    }
    let got = stock(&data);
    assert_eq!((first, got.get("hammer_0"), got.get("cooking_pot_0")), (Some("hammer_0"), Some(&1), Some(&2)), "the hammer first, then two pots and no more");
}
