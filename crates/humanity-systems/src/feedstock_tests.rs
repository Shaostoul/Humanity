//! The rolling mill and the forms, on the game's own data (docs/design/ore-to-parts.md rung 4).

use super::*;
use crate::crafting::RecipeRegistry;
use crate::recycling;
use crate::refining;
use humanity_core::hot_reload::data_store::DataStore;

/// A new player's speed (data/gameplay/levels.json, `making`).
const SIMPLIFIED: Pace = Pace::Simplified { faster: 60.0 };

fn data_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn store(pace: Pace) -> DataStore {
    let mut data = DataStore::new();
    let read = |f: &str| std::fs::read(data_dir().join(f)).unwrap_or_else(|e| panic!("data/{f}: {e}"));
    data.insert("item_registry", ItemRegistry::from_csv(&read("items.csv")).expect("items.csv"));
    data.insert("recipe_registry", RecipeRegistry::from_csv(&read("recipes.csv")).expect("recipes.csv"));
    refining::load_into(&mut data, &data_dir());
    refining::set_pace(&mut data, pace);
    data
}

fn registry(data: &DataStore) -> &RecipeRegistry {
    data.get("recipe_registry").unwrap()
}

fn inputs(data: &DataStore, id: &str) -> Vec<(String, u32)> {
    registry(data).recipes.get(id).unwrap_or_else(|| panic!("{id} is a recipe")).inputs.clone()
}

fn one(id: &str, n: u32) -> Vec<(String, u32)> {
    vec![(id.to_string(), n)]
}

/// A smith does not hammer beads: where a recipe worked by hand takes them, its card says the bar, the flat
/// bar or the wire comes first, in the app and in the website's book alike. In Realistic the mill made it, so
/// nothing is said. Seen red 2026-12-22 with the "is it beads" check taken out (craft_crowbar in Realistic: "rod"),
/// and on a website book made before the notes (craft_hammer: nothing there, "rod" in the app).
#[test]
fn the_smiths_bar_comes_first() {
    let (easy, real) = (store(SIMPLIFIED), store(Pace::Realistic));
    let first = |data: &DataStore, id: &str| {
        let (forms, items) = (data.get::<Forms>(BOOK_KEY).unwrap(), data.get::<ItemRegistry>("item_registry").unwrap());
        forms.shaped_first(&registry(data).recipes[id], items).map(str::to_string)
    };
    for (id, form) in [("craft_crowbar", "rod"), ("craft_sword", "strip"), ("craft_nails", "wire"), ("craft_ring_gold", "wire")] {
        assert_eq!(first(&easy, id).as_deref(), Some(form), "{id}");
        assert_eq!(first(&real, id), None, "{id}: the mill's {form} is what it asks for");
    }
    // An anvil is cast, a printer pours its beads, and a chair has no metal.
    for id in ["craft_anvil", "print_wrench_adjustable_0", "build_chair"] {
        assert_eq!(first(&easy, id), None, "{id}");
    }
    let book: serde_json::Value = serde_json::from_slice(&std::fs::read(data_dir().join("recipes.json")).unwrap()).unwrap();
    let mut said = 0;
    for r in book["recipes"].as_array().unwrap() {
        let id = r["id"].as_str().unwrap();
        let web = r["notes"].as_array().into_iter().flatten().find_map(|n| n.as_str()?.strip_prefix("crafting.first."));
        said += usize::from(web.is_some());
        assert_eq!(web.map(str::to_string), first(&easy, id), "{id}, on the website and in the app");
    }
    assert!(said > 40, "{said} recipes start from a bar");
}

/// Every form is an item counted in grams, of its beads' own metal; every line of `wants` sorts some recipe
/// a person works at one of the stations named; and a table that does not hold together is refused.
#[test]
fn every_form_is_an_item_and_every_line_is_somebodys() {
    let data = store(Pace::Realistic);
    let (forms, items) = (data.get::<Forms>(BOOK_KEY).expect("forms.ron loads"), data.get::<ItemRegistry>("item_registry").unwrap());
    for m in &forms.materials {
        let metal = &items.items[&m.beads].base_material;
        for f in m.forms.values() {
            assert!(humanity_core::amount::in_grams(f) && items.items.get(f).is_some_and(|i| i.base_material == *metal), "{f} is {metal} counted in grams");
        }
    }
    for id in &forms.both {
        assert!(forms.materials.iter().any(|m| m.forms.values().any(|f| f == id)), "{id} is a form of something");
    }
    let made: Vec<&crate::inventory::ItemDef> = registry(&data)
        .recipes
        .values()
        .filter(|r| r.required_station.as_ref().is_some_and(|s| forms.worked_at.contains(s)))
        .filter_map(|r| items.items.get(&r.outputs.first()?.0))
        .collect();
    for (n, w) in forms.wants.iter().enumerate() {
        assert!(made.iter().any(|i| forms.wants.iter().position(|q| q.fits(i)) == Some(n)), "line {n} ({}) sorts nothing anybody makes: {w:?}", w.way);
    }
    let text = std::fs::read_to_string(data_dir().join(FILE)).unwrap();
    for (from, to, why) in [
        ("kg_an_hour: 20.0", "kg_an_hour: 0.0", "above 0"),
        ("(beads: \"iron_beads_g\"", "(beads: \"steel_beads_g\"", "two rows are for"),
        ("(form: \"strip\", items", "(form: \"ribbon\", items", "no metal has the form"),
    ] {
        assert!(text.contains(from), "forms.ron still says {from}");
        let err = Forms::from_ron(&text.replacen(from, to, 1)).unwrap_err();
        assert!(err.contains(why), "{to}: {err}");
    }
}

/// IN REALISTIC A SMITH ASKS FOR THE FORM A SMITH WOULD USE, the same weight of it; in Simplified any form of
/// a metal is that metal; and going back and forth leaves every recipe as it was written.
#[test]
fn a_smith_asks_for_rod_and_strip_in_realistic_only() {
    let written = RecipeRegistry::from_csv(&std::fs::read(data_dir().join("recipes.csv")).unwrap()).unwrap();
    let mut data = store(Pace::Realistic);
    assert_eq!(inputs(&data, "craft_crowbar"), one("steel_rod_g", 2_100), "a crowbar is a bent rod");
    assert_eq!(inputs(&data, "craft_nails"), one("iron_wire_g", 2_100), "nails are cut from wire");
    assert_eq!(inputs(&data, "craft_ring_gold"), one("gold_wire_g", 21));
    assert_eq!(inputs(&data, "craft_sword")[0], ("steel_strip_g".to_string(), 1_400));
    assert_eq!(inputs(&data, "craft_anvil"), one("steel_beads_g", 31_500), "an anvil is cast");
    let changed = registry(&data).written.keys().filter(|id| written.recipes.contains_key(*id)).count();
    assert!((40..100).contains(&changed), "{changed} recipes ask for a form");
    for pace in [SIMPLIFIED, Pace::Realistic, SIMPLIFIED] {
        refining::set_pace(&mut data, pace);
    }
    for (id, r) in &written.recipes {
        assert_eq!(inputs(&data, id), r.inputs, "{id} is as it was written");
    }
}

/// Every form a recipe asks for is one the mill makes at that pace; a kilogram takes its own weight and
/// the ends cut off, which are scrap; and a form nobody wants melts back into its beads, in both modes.
#[test]
fn the_mill_makes_what_is_asked_and_no_form_is_a_dead_end() {
    for pace in [Pace::Realistic, SIMPLIFIED] {
        let data = store(pace);
        let (reg, forms) = (registry(&data), data.get::<Forms>(BOOK_KEY).unwrap());
        for m in &forms.materials {
            for (way, f) in &m.forms {
                let asked = reg.recipes.values().any(|r| !r.takes_apart() && r.inputs.iter().any(|(id, _)| id == f));
                // The printers make the parts a person puts together (kits_tests.rs), and the mill the rest.
                let maker = if *way == forms.printed { crate::printing::print_id(f) } else { format!("roll_{f}") };
                assert!(!asked || reg.recipes.contains_key(&maker), "{pace:?}: something asks for {f}, and nothing makes it");
                let back = &reg.recipes[&recycling::recycle_id(f)];
                assert!(back.outputs.iter().any(|(id, _)| *id == m.beads), "{f} melts back into {}: {back:?}", m.beads);
            }
        }
        let standing = &reg.recipes["recycle_scrap"].one_of;
        assert!(!standing.iter().any(|id| id == "recycle_steel_rod_g"), "and the recycler never eats rod by itself");
    }
    let (real, quick) = (store(Pace::Realistic), store(SIMPLIFIED));
    let rod = &registry(&real).recipes["roll_steel_rod_g"];
    assert_eq!((rod.name.as_str(), &rod.inputs, rod.craft_time), ("Make Steel Rod", &one("steel_beads_g", 1_020), 183.6), "at 20 kg an hour");
    assert_eq!(rod.outputs, vec![("steel_rod_g".to_string(), 1_000), ("steel_scrap_g".to_string(), 20)]);
    assert!(!registry(&quick).recipes.contains_key("roll_steel_rod_g"), "nothing asks for rod in Simplified");
    let wire = &registry(&quick).recipes["roll_copper_wire_g"];
    assert_eq!((&wire.inputs, &wire.outputs), (&one("copper_beads_g", 1_001), &one("copper_wire_g", 1_000)), "wire is wire in both");
}
