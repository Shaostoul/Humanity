//! What a person makes by hand out of several materials, on the game's own data
//! (docs/design/ore-to-parts.md section 6).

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
/// somebody's. Seen red 2026-12-22 with no line for the iron guns.
#[test]
fn every_weapon_and_piece_of_armor_is_made_at_home() {
    let data = store(SIMPLIFIED);
    let (book, made) = (data.get::<Kits>(BOOK_KEY).expect("put_together.ron loads"), data.get::<MadeHow>(crate::printing::MADE_KEY).unwrap());
    // No forge: its fire has no place in the pod a person starts with.
    let at_home = ["workbench_0", "sewing_machine_0", "metal_printer_0", "plastic_printer_0", "ceramic_printer_0"];
    let (mut printed, mut kits) = (0, 0);
    for i in items(&data).items.values() {
        let way = made.way_of(i).unwrap();
        if !is_arms(i) {
            continue;
        }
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
        let its = |i: &&ItemDef| registry(&data).recipes.contains_key(&kit_id(&i.id)) && book.kit_of(i) == Some(k);
        assert!(items(&data).items.values().any(|i| its(&i)), "line {n} is nobody's: {k:?}");
        for id in &k.items {
            assert!(items(&data).items.get(id).is_some_and(|i| its(&i)), "line {n} names {id}, which it does not make");
        }
    }
    // A table that does not hold together is refused, and says why.
    let text = std::fs::read_to_string(data_dir().join(FILE)).unwrap();
    for (from, to, why) in [
        ("{\"iron\": 0.6, \"wood\": 0.4}", "{\"iron\": 0.7, \"wood\": 0.4}", "come to 1"),
        ("{\"stone\": 1.0}", "{\"cheese\": 1.0}", "does not say what that is"),
        ("station: Some(\"loom_0\")", "station: Some(\"stove_0\")", "does not describe it"),
        ("(of: {}, with: {\"silk_thread_0\": 4}", "(of: {}, with: {}", "come to 1"),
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

/// EVERYTHING HAS A RECIPE, OR ITS CARD SAYS WHY NOT (the Orchestrator's brief of 2026-12-22: "If something truly
/// can't be made at home, list it with the reason instead of leaving it out quietly"). A way of making marked
/// `not_made` has no recipe, and every other has one or comes off another's (whey off cheese). What such a card says the trading post sells, it sells.
/// Seen red 2026-12-22 with no line for the toaster ("1 things have no recipe, and nothing says why"), and with
/// toothpaste off the trading post's list.
#[test]
fn everything_has_a_recipe_or_says_why_not() {
    // Realistic, where the mill and the printers list the forms and the parts as well.
    let data = store(Pace::Realistic);
    let made = data.get::<MadeHow>(crate::printing::MADE_KEY).unwrap();
    // Taking rock apart gives mostly slag, and nobody does it for the slag.
    let made_for: HashSet<&str> = registry(&data).recipes.values().filter_map(|r| r.product()).filter(|id| *id != "slag_g").collect();
    let comes_off: HashSet<&str> = registry(&data).recipes.values().flat_map(|r| r.outputs.iter().map(|(id, _)| id).chain(r.parts.iter().map(|(id, _)| id))).map(String::as_str).collect();
    // The items a way says one thing of and the recipes another, by name.
    let wrong = |not_made: bool, recipes: &HashSet<&str>| {
        let mut found: Vec<&str> = items(&data).items.values().filter(|i| made.way_of(i).unwrap().not_made == not_made && recipes.contains(i.id.as_str()) == not_made).map(|i| i.id.as_str()).collect();
        found.sort_unstable();
        found
    };
    let (neither, both) = (wrong(false, &comes_off), wrong(true, &made_for));
    assert!(neither.is_empty(), "{} things have no recipe, and nothing says why: {neither:?}", neither.len());
    assert!(both.is_empty(), "the card says nobody makes these, and a recipe does: {both:?}");

    let words: serde_json::Value = serde_json::from_slice(&std::fs::read(data_dir().join("i18n/en.json")).unwrap()).unwrap();
    let goods = std::fs::read_to_string(data_dir().join("trade_goods.ron")).unwrap();
    let mut sold = 0;
    for i in items(&data).items.values() {
        let (group, key) = made.way_of(i).unwrap().words.split_once('.').unwrap();
        if words[group][key].as_str().unwrap().contains("The trading post sells it") {
            sold += 1;
            assert!(goods.contains(&format!("id: \"{}\"", i.id)), "the card of {} says the trading post sells it", i.id);
        }
    }
    assert!(sold > 10, "{sold} things only the post has");
}

/// A thing is made on the machine that really makes it, and teaches that machine's skill: a coat at the
/// sewing machine, a blanket on the loom out of thread, a mug's enamel in the kiln. Thread is spun out of
/// fiber and cloth woven out of thread (the brief, 2026-12-22). Seen red 2026-12-22 with the clothes at
/// the workbench, and with thread spun out of cloth.
#[test]
fn a_thing_is_made_where_it_really_is() {
    let data = store(SIMPLIFIED);
    let r = |id: &str| registry(&data).recipes.get(id).unwrap_or_else(|| panic!("{id} is a recipe"));
    for (id, station, skill, of) in [
        ("kit_coat_winter_0", "sewing_machine_0", "tailoring", "cloth_g"),
        ("kit_wool_blanket_0", "loom_0", "textiles", "thread_g"),
        ("kit_enamel_camp_mug_0", "kiln_0", "ceramics", "steel_beads_g"),
        ("kit_kitchen_scale_0", "electronics_bench_0", "electronics", "plastic_pellets_g"),
        ("kit_drill_electric_0", "workbench_0", "mechanics", "steel_beads_g"),
        ("weave_cloth", "loom_0", "textiles", "thread_g"),
        ("build_rug", "loom_0", "textiles", "thread_g"),
    ] {
        assert_eq!((r(id).required_station.as_deref(), r(id).skill_required.as_deref(), r(id).inputs[0].0.as_str()), (Some(station), Some(skill), of), "{id}");
    }
    assert_eq!((r("spin_thread").inputs[0].0.as_str(), r("spin_thread").product()), ("fiber_g", Some("thread_g")));
    assert_eq!(r("weave_cloth").product(), Some("cloth_g"));
    // Knitting is done by hand, and out of thread: nothing is knitted from finished cloth.
    assert_eq!((r("sew_hat_beanie").required_station.as_deref().unwrap_or(""), r("sew_hat_beanie").inputs[0].0.as_str()), ("", "thread_g"));
    // The rolling mill rolls sheet and rail whole, and for its own weight.
    let sheet = r("roll_steel_plate_0");
    assert_eq!((sheet.required_station.as_deref(), sheet.outputs[0].1), (Some("rolling_mill_0"), 1));
    assert!((5_000..5_100).contains(&sheet.inputs[0].1), "{:?}", sheet.inputs);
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
    assert_eq!(musket.name, "Make Musket");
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
    // Nylon is thread, not a printed part, while a space suit's hard frame is one.
    assert_eq!(asks(&real, "kit_jacket_light_0").0, "plastic_pellets_g");
    assert!(registry(&real).recipes["kit_spacesuit_0"].inputs.iter().any(|(id, _)| id == "aluminum_parts_g"));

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
