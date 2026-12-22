//! What a person puts together from printed parts, on the game's own data (docs/design/ore-to-parts.md
//! section 6).

use super::*;
use crate::feedstock::Forms;
use crate::printing::{print_id, PrintBook};
use crate::refining::{self, Pace};
use humanity_core::amount::in_grams;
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

fn items(data: &DataStore) -> &ItemRegistry {
    data.get("item_registry").unwrap()
}

fn registry(data: &DataStore) -> &RecipeRegistry {
    data.get("recipe_registry").unwrap()
}

fn is_arms(i: &ItemDef) -> bool {
    i.category == "weapon" || i.subcategory.ends_with("_armor")
}

/// EVERY WEAPON, PIECE OF ARMOR AND ROUND IS MADE AT HOME (the operator, 2026-12-22: "They'd offer everything
/// since players need to be able to print everything at their home."): each has a recipe, at a station a home
/// has, and every one the printers can make whole is on a printer's list. Every line of the table is
/// somebody's, and every thing sorted as a kit has a line. Seen red 2026-12-22 with the guns sorted as made by
/// hand ("dory_0 is made another way: by_hand"), and with no line for the iron ones.
#[test]
fn every_weapon_and_piece_of_armor_is_made_at_home() {
    let data = store(SIMPLIFIED);
    let (book, made) = (data.get::<Kits>(BOOK_KEY).expect("put_together.ron loads"), data.get::<MadeHow>(crate::printing::MADE_KEY).unwrap());
    // What stands in the pod a person starts with: no forge.
    let at_home = ["workbench_0", "metal_printer_0", "plastic_printer_0", "ceramic_printer_0"];
    let (mut printed, mut kits) = (0, 0);
    for i in items(&data).items.values() {
        let way = made.way_of(i).unwrap();
        if way.kit {
            assert!(book.kit_of(i).is_some(), "{} is a kit, and put_together.ron says nothing of it", i.id);
        }
        if !is_arms(i) {
            continue;
        }
        assert!(way.prints || way.kit, "{} is made another way: {}", i.id, way.id);
        let by = registry(&data).recipes_producing(&i.id);
        assert!(
            by.iter().any(|r| r.required_station.as_ref().is_none_or(|s| at_home.contains(&s.as_str()))),
            "{} is made at no station a home has: {:?}",
            i.id,
            by.iter().map(|r| &r.id).collect::<Vec<_>>()
        );
        if way.prints {
            printed += 1;
            assert!(registry(&data).recipes.contains_key(&print_id(&i.id)), "{} is on a printer's list", i.id);
        } else {
            kits += 1;
        }
    }
    assert!(printed > 120 && kits > 200, "{printed} printed and {kits} put together");
    for (n, k) in book.kits.iter().enumerate() {
        let its = |i: &&ItemDef| made.way_of(i).is_some_and(|w| w.kit) && book.kit_of(i) == Some(k);
        assert!(items(&data).items.values().any(|i| its(&i)), "line {n} is nobody's: {k:?}");
        for id in &k.items {
            assert!(items(&data).items.get(id).is_some_and(|i| its(&i)), "line {n} names {id}, which it does not make");
        }
    }
    // A table that does not hold together is refused, and says why.
    let text = std::fs::read_to_string(data_dir().join(FILE)).unwrap();
    for (from, to, why) in [
        ("{\"iron\": 0.6, \"wood\": 0.4}", "{\"iron\": 0.7, \"wood\": 0.4}", "come to 1"),
        ("{\"stone\": 1.0}", "{\"granite\": 1.0}", "does not say what that is"),
        ("makes: 200", "makes: 0", "at least one"),
    ] {
        assert!(text.contains(from), "put_together.ron still says {from}");
        let err = Kits::from_ron(&text.replacen(from, to, 1)).unwrap_err();
        assert!(err.contains(why), "{to}: {err}");
    }
    for id in book.from.values().chain(book.rest.values()).chain(book.kits.iter().flat_map(|k| k.with.keys())) {
        assert!(items(&data).items.contains_key(id), "{id} is an item");
    }
}

/// A KIT WEIGHS WHAT THE THING WEIGHS, to a gram for each material: what goes in comes out, the offcuts counted.
/// A musket of 4.5 kg is 2.7 kg of iron and a plank, whose other 700 g is sawdust. Seen red 2026-12-22 with the
/// sawdust left out: "kit_arrow_stone_point_0: 2680 g in, 600 g out".
#[test]
fn a_kit_weighs_what_the_thing_weighs() {
    let data = store(SIMPLIFIED);
    let grams = |id: &str| if in_grams(id) { 1.0 } else { f64::from(items(&data).items[id].mass_kg) * 1000.0 };
    let mut checked = 0;
    for r in registry(&data).recipes.values().filter(|r| is_kit(r)) {
        checked += 1;
        let went_in: f64 = r.inputs.iter().map(|(id, n)| grams(id) * f64::from(*n)).sum();
        let came_out: f64 = r.outputs.iter().map(|(id, n)| grams(id) * f64::from(*n)).sum::<f64>() + r.parts.iter().map(|(id, n)| grams(id) * n).sum::<f64>();
        assert!((-0.01..=r.inputs.len() as f64 + 0.01).contains(&(went_in - came_out)), "{}: {went_in} g in, {came_out} g out", r.id);
        assert!(!r.by_machine && r.skill_required.is_some() && r.product() == Some(r.outputs[0].0.as_str()), "{}: a person makes it", r.id);
    }
    assert!(checked > 200, "{checked} kits");
    let musket = &registry(&data).recipes["kit_musket_0"];
    assert_eq!(musket.name, "Put Together Musket");
    assert_eq!(musket.inputs, vec![("iron_beads_g".to_string(), 2_700), ("wood_plank_0".to_string(), 1)]);
    assert_eq!(musket.outputs, vec![("musket_0".to_string(), 1)]);
    assert!(matches!(musket.parts.as_slice(), [(id, n)] if id == "sawdust_0" && (n - 0.7).abs() < 1e-6), "{:?}", musket.parts);
}

/// In Realistic the hard parts come off the printers first: a musket asks for iron PARTS, and the metal
/// printer makes those by the half kilogram. In Simplified it asks for beads, its card says the parts come
/// first, and no printer lists parts nobody asks for. What recipes.csv makes at the bench keeps its recipe.
#[test]
fn in_realistic_a_kit_asks_for_printed_parts() {
    let (real, easy) = (store(Pace::Realistic), store(SIMPLIFIED));
    let asks = |data: &DataStore, id: &str| registry(data).recipes[id].inputs[0].clone();
    assert_eq!(asks(&real, "kit_musket_0"), ("iron_parts_g".to_string(), 2_700));
    assert_eq!(asks(&easy, "kit_musket_0"), ("iron_beads_g".to_string(), 2_700));
    let first = |data: &DataStore| data.get::<Forms>(crate::feedstock::BOOK_KEY).unwrap().shaped_first(&registry(data).recipes["kit_musket_0"], items(data)).map(str::to_string);
    assert_eq!((first(&easy).as_deref(), first(&real)), (Some("parts"), None));

    let parts = &registry(&real).recipes["print_iron_parts_g"];
    assert_eq!((parts.outputs[0].clone(), parts.inputs.clone()), (("iron_parts_g".to_string(), 500), vec![("iron_beads_g".to_string(), 515)]));
    let forms = real.get::<Forms>(crate::feedstock::BOOK_KEY).unwrap();
    let made = real.get::<MadeHow>(crate::printing::MADE_KEY).unwrap();
    for m in &forms.materials {
        let Some(id) = m.forms.get(&forms.printed) else { continue };
        let p = real.get::<PrintBook>(crate::printing::BOOK_KEY).unwrap().printer_for(made, &items(&real).items[id]).expect("a printer makes it");
        assert_eq!(p.takes[&items(&real).items[id].base_material], m.beads, "{id} is printed from what its kit asks for in Simplified");
        assert!(registry(&real).recipes.contains_key(&print_id(id)) && !registry(&easy).recipes.contains_key(&print_id(id)), "{id} is printed in Realistic only");
        assert!(!registry(&real).recipes.contains_key(&format!("roll_{id}")), "and the rolling mill does not make {id}");
    }
    let has = |id: &str| registry(&easy).recipes.contains_key(id);
    assert!(has("craft_crossbow") && !has("kit_crossbow_0"), "made at the bench already");
    assert!(has("craft_sword") && has("kit_sword_0"), "forged, or put together where there is no forge");
}

/// The website's recipe book has the same kits, as a new player meets them (scripts/lib/print.js works them
/// out from the same tables). Seen red 2026-12-22 on a book without the musket, and on one that took 2,600 g of
/// iron for it.
#[test]
fn the_website_puts_together_the_same_things() {
    let data = store(SIMPLIFIED);
    let site: serde_json::Value = serde_json::from_slice(&std::fs::read(data_dir().join("recipes.json")).unwrap()).unwrap();
    let theirs: BTreeMap<&str, &serde_json::Value> = site["recipes"].as_array().unwrap().iter().map(|r| (r["id"].as_str().unwrap(), r)).filter(|(id, _)| id.starts_with(PREFIX)).collect();
    let ours: BTreeMap<&str, &Recipe> = registry(&data).recipes.values().filter(|r| is_kit(r)).map(|r| (r.id.as_str(), r)).collect();
    assert_eq!(theirs.keys().collect::<Vec<_>>(), ours.keys().collect::<Vec<_>>(), "run node scripts/gen-recipes-json.js");
    for (id, r) in ours {
        let goods = |k: &str| theirs[id][k].as_array().unwrap().iter().map(|i| (i["id"].as_str().unwrap().to_string(), i["qty"].as_f64().unwrap())).collect::<Vec<_>>();
        assert_eq!(goods("inputs"), r.inputs.iter().map(|(i, n)| (i.clone(), f64::from(*n))).collect::<Vec<_>>(), "{id} takes the same");
        let mut made: BTreeMap<String, f64> = r.outputs.iter().map(|(i, n)| (i.clone(), f64::from(*n))).collect();
        for (i, n) in &r.parts {
            *made.entry(i.clone()).or_default() += n;
        }
        for (i, n) in goods("outputs") {
            assert!((made[&i] - n).abs() <= 1e-3, "{id} makes {n} of {i} on the website and {} in the app", made[&i]);
        }
        assert_eq!(theirs[id]["name"].as_str(), Some(r.name.as_str()));
    }
}
