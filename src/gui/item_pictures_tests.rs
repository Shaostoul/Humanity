//! gui/item_pictures.rs: every thing has a picture the pack draws, the website's example the same one, and a thing with
//! none its letter.

use super::*;
use crate::gui::widgets::emoji::{pieces, EmojiIndex, Piece};

fn read(rel: &str) -> String {
    std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn shipped() -> Pictures {
    Pictures {
        book: Arc::new(serde_json::from_str(&read("data/inventory/item_pictures.json")).expect("item_pictures.json reads")),
        plants: Arc::new(serde_json::from_str(&read("data/garden/plant_icons.json")).expect("plant_icons.json reads")),
    }
}

fn items() -> ItemRegistry {
    ItemRegistry::from_csv(read("data/items.csv").as_bytes()).expect("items.csv reads")
}

/// The pack's file for `picture`, as the website names it ("openmoji/1F345"); None when it is not one picture of the pack, or
/// is drawn as text for want of a U+FE0F after it.
fn file(index: &EmojiIndex, picture: &str) -> Option<String> {
    match pieces(picture, index).as_slice() {
        [Piece::Picture { set, file, .. }] => Some(format!("{set}/{file}")),
        _ => None,
    }
}

/// Every item the game has shows a picture, and every picture the two files name is one the pack draws.
#[test]
fn every_item_has_a_picture_the_pack_draws() {
    let (pictures, items) = (shipped(), items());
    let index = EmojiIndex::from_json(&read("assets/emoji/index.json")).unwrap();
    let none: Vec<&String> = items.items.keys().filter(|id| pictures.item(&items, id).is_none()).collect();
    assert!(none.is_empty(), "no picture for {none:?}: give it words or its kind one in data/inventory/item_pictures.json");
    let b = &pictures.book;
    let named = b.words.values().chain(b.kinds.values()).chain(b.marks.values()).chain(b.animals.values()).chain(b.abilities.values()).chain(b.slots.values()).chain(pictures.plants.plants.values());
    let mut unknown: Vec<&String> = named.filter(|p| file(&index, p).is_none()).collect();
    unknown.dedup();
    assert!(unknown.is_empty(), "the pack (assets/emoji/index.json) has no {unknown:?}, or a U+FE0F is missing after it");
}

/// Every place you wear something shows what goes there.
#[test]
fn every_slot_has_a_picture() {
    let pictures = shipped();
    let slots = crate::gui::load_equipment_slots(std::path::Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data")));
    assert!(slots.len() >= 8, "the shipped slots are read: {slots:?}");
    let none: Vec<&String> = slots.iter().map(|(id, _)| id).filter(|id| pictures.slot(id).is_none()).collect();
    assert!(none.is_empty(), "no picture for {none:?} in data/inventory/item_pictures.json");
}

/// Every ability has its own, so none is two bare letters in the bar ("FA" for first aid), and each names an ability.
#[test]
fn every_ability_has_a_picture() {
    let pictures = shipped();
    let text = read("data/abilities.csv");
    let ids: Vec<&str> = text.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).skip(1).filter_map(|l| l.split(',').next()).collect();
    let none: Vec<&&str> = ids.iter().filter(|id| pictures.ability(id).is_none()).collect();
    assert!(none.is_empty(), "no picture for {none:?} in data/inventory/item_pictures.json");
    let unknown: Vec<&String> = pictures.book.abilities.keys().filter(|k| !ids.contains(&k.as_str())).collect();
    assert!(unknown.is_empty(), "no ability is called {unknown:?}");
}

/// A word stands under one picture only: under two, which one a thing shows would change from run to run.
#[test]
fn a_word_has_one_picture() {
    let w: serde_json::Value = serde_json::from_str(&read("data/inventory/item_pictures.json")).unwrap();
    let mut seen: HashMap<&str, &str> = HashMap::new();
    for (picture, words) in w["words"].as_object().unwrap() {
        for word in words.as_str().unwrap().split_whitespace() {
            if let Some(other) = seen.insert(word, picture) {
                panic!("{word} stands under {other} and {picture}");
            }
        }
    }
}

/// The rule, on things everybody knows: a name's last words, a plant as the garden shows it, its seeds with a mark, a thing
/// known by its name alone, and a kind for what has no word.
#[test]
fn a_thing_finds_its_picture() {
    let (pictures, items) = (shipped(), items());
    let of = |id: &str| pictures.item(&items, id).unwrap_or_else(|| panic!("{id} has none"));
    assert_eq!(of("chef_knife_0"), Shown { picture: "🔪", mark: "" });
    let tomato = pictures.plant("tomato").unwrap().picture;
    assert_eq!(of("vegetable_tomato_0"), Shown { picture: tomato, mark: "" }, "as the garden shows it");
    assert_eq!(of("seed_tomato_0"), Shown { picture: tomato, mark: "🌰" }, "its seeds are told apart");
    assert_eq!(pictures.plant("Sweet Potato"), pictures.plant("sweet_potato"), "by its name as by its id");
    assert_eq!(of("Ice axe (65 cm)").picture, of("axe_0").picture, "what stands in storage by its name alone");
    assert_eq!(pictures.of("a_mods_new_thing_0", Some(("food", "cooked"))).unwrap().picture, pictures.book.kinds["food"], "a mod's thing has its kind's");
    assert_eq!(pictures.of("a_mods_new_thing_0", None), None, "nothing says what it is: its letter");
}

/// The website's example shows every thing as the desktop does (scripts/lib/item-pictures.js has the same rule).
#[test]
fn the_website_shows_the_same_pictures() {
    let (pictures, items) = (shipped(), items());
    let index = EmojiIndex::from_json(&read("assets/emoji/index.json")).unwrap();
    let example: serde_json::Value = serde_json::from_str(&read("data/game_example.json")).unwrap();
    fn things<'a>(at: &'a serde_json::Value, out: &mut Vec<&'a serde_json::Value>) {
        out.extend(at["items"].as_array().into_iter().flatten());
        at["children"].as_array().into_iter().flatten().for_each(|c| things(c, out));
    }
    let mut all: Vec<&serde_json::Value> = example["pack"].as_array().unwrap().iter().collect();
    things(&example["storage"], &mut all);
    example["vehicles"].as_array().unwrap().iter().for_each(|v| things(v, &mut all));
    assert!(all.len() > 80, "the example's things: {}", all.len());
    for thing in all {
        let id = thing["id"].as_str().or(thing["name"].as_str()).unwrap();
        let shown = pictures.item(&items, id);
        let want = |p: Option<&str>| p.filter(|p| !p.is_empty()).and_then(|p| file(&index, p));
        assert_eq!(want(shown.map(|s| s.picture)).as_deref(), thing["pic"].as_str(), "{id}'s picture");
        assert_eq!(want(shown.map(|s| s.mark)).as_deref(), thing["mark"].as_str(), "{id}'s mark");
    }
}

/// What the tile draws: a thing with a picture shows it and no letter, a thing with none the first letter of its name.
#[test]
fn a_thing_without_a_picture_shows_its_letter() {
    let drawn = |shown: Option<Shown<'static>>| {
        let (ctx, theme) = (crate::gui::ui_snapshots::snapshot_ctx(), crate::gui::theme::load_theme());
        let out = ctx.run_ui(egui::RawInput::default(), |ui| crate::gui::widgets::thing_tile::thing_tile(ui, &theme, 40.0, "food", "zither", shown));
        crate::gui::pages::chat::inline_video::tests::texts_of(&out)
    };
    assert_eq!(drawn(None), ["Z"]);
    assert_eq!(drawn(Some(Shown { picture: "🍅", mark: "🌰" })), ["🍅", "🌰"], "its picture and its mark");
}
