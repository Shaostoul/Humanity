//! The picture each thing, plant and animal has on its tiles (2027-01-02, docs/design/emoji.md, "Pictures of things"): a
//! newcomer's backpack was a wall of colored squares with a letter in each.
//!
//! Which picture is data, for the 1,594 items and for what a mod adds: data/inventory/item_pictures.json (its `_comment`
//! says how a thing finds its picture) and, for everything that is a plant, data/garden/plant_icons.json, so a tomato looks
//! the same in the garden and in the backpack. The website's example asks the same two files with the same rule
//! (scripts/lib/item-pictures.js); `item_pictures_tests.rs` holds the two to the same answers.
//!
//! `widgets::thing_tile` draws it.

use std::collections::HashMap;
use std::sync::Arc;

use serde::Deserialize;

use crate::gui::kept_json::KeptJson;
use humanity_systems::inventory::ItemRegistry;

/// data/garden/plant_icons.json.
#[derive(Debug, Default, Deserialize)]
pub struct PlantIcons {
    #[serde(default)]
    pub fallback: String,
    #[serde(default)]
    pub dead: String,
    #[serde(default)]
    pub plants: HashMap<String, String>,
}

/// data/inventory/item_pictures.json as it is written: `words` by picture, each with the words that have it.
#[derive(Deserialize)]
struct Written {
    plants: Vec<String>,
    marks: HashMap<String, String>,
    words: HashMap<String, String>,
    kinds: HashMap<String, String>,
    animals: HashMap<String, String>,
    abilities: HashMap<String, String>,
    slots: HashMap<String, String>,
}

/// The same, with `words` by word.
#[derive(Debug, Default, Deserialize)]
#[serde(from = "Written")]
struct Book {
    plants: Vec<String>,
    marks: HashMap<String, String>,
    words: HashMap<String, String>,
    kinds: HashMap<String, String>,
    animals: HashMap<String, String>,
    abilities: HashMap<String, String>,
    slots: HashMap<String, String>,
}

impl From<Written> for Book {
    fn from(w: Written) -> Book {
        let words = w.words.iter().flat_map(|(picture, words)| words.split_whitespace().map(|word| (word.to_string(), picture.clone()))).collect();
        Book { plants: w.plants, marks: w.marks, words, kinds: w.kinds, animals: w.animals, abilities: w.abilities, slots: w.slots }
    }
}

// reuse: site: kept only while the file's modified time matches (gui/kept_json.rs); with all reuse off, read every frame.
static BOOK: KeptJson<Book> = KeptJson::new("inventory/item_pictures.json");
// reuse: site: kept only while the file's modified time matches (gui/kept_json.rs); with all reuse off, read every frame.
static PLANTS: KeptJson<PlantIcons> = KeptJson::new("garden/plant_icons.json");

/// The plants' pictures, None when the file does not read.
pub fn plants() -> Option<Arc<PlantIcons>> {
    PLANTS.get()
}

/// A thing's picture and the small one in its corner ("" for none), both emoji.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shown<'a> {
    pub picture: &'a str,
    pub mark: &'a str,
}

/// Every picture, as the two files say this frame.
#[derive(Clone)]
pub struct Pictures {
    book: Arc<Book>,
    plants: Arc<PlantIcons>,
}

impl Pictures {
    /// This frame's: asked of the disk once a frame, not once a tile.
    pub fn now(ctx: &egui::Context) -> Pictures {
        let id = egui::Id::unique("item_pictures");
        let frame = ctx.cumulative_pass_nr();
        if let Some((at, kept)) = ctx.data(|d| d.get_temp::<(u64, Pictures)>(id)) {
            if at == frame {
                return kept;
            }
        }
        let read = Pictures { book: BOOK.get().unwrap_or_default(), plants: plants().unwrap_or_default() };
        ctx.data_mut(|d| d.insert_temp(id, (frame, read.clone())));
        read
    }

    /// An item's, by its id and what the item list says of its kind. None: nothing says it, and the tile shows the first
    /// letter of its name.
    pub fn item(&self, items: &ItemRegistry, id: &str) -> Option<Shown<'_>> {
        self.of(id, items.items.get(id).map(|d| (d.category.as_str(), d.subcategory.as_str())))
    }

    fn of(&self, id: &str, kind: Option<(&str, &str)>) -> Option<Shown<'_>> {
        let bare = bare(id);
        let whole = kind.map(|(category, sub)| format!("{category}/{sub}")).unwrap_or_default();
        let category = kind.map_or("", |k| k.0);
        let grown = self.book.plants.iter().any(|p| *p == whole || p == category);
        let picture = self
            .book
            .words
            .get(&bare)
            .or_else(|| grown.then(|| named(&self.plants.plants, &bare)).flatten())
            .or_else(|| named(&self.book.words, &bare))
            .or_else(|| self.book.kinds.get(&whole))
            .or_else(|| self.book.kinds.get(category))?;
        let mark = self.book.marks.get(&whole).filter(|m| *m != picture).map_or("", String::as_str);
        Some(Shown { picture, mark })
    }

    /// A plant's, by its id or its name.
    pub fn plant(&self, id: &str) -> Option<Shown<'_>> {
        let fallback = Some(&self.plants.fallback).filter(|f| !f.is_empty());
        named(&self.plants.plants, &bare(id)).or(fallback).map(|picture| Shown { picture, mark: "" })
    }

    /// An animal's, by its id in data/creatures.csv.
    pub fn animal(&self, id: &str) -> Option<Shown<'_>> {
        self.book.animals.get(id).map(|picture| Shown { picture, mark: "" })
    }

    /// An ability's, by its id in data/abilities.csv: on Avatar's list, and in the bar at the bottom of the game.
    pub fn ability(&self, id: &str) -> Option<Shown<'_>> {
        self.book.abilities.get(id).map(|picture| Shown { picture, mark: "" })
    }

    /// What goes in a place you wear something, by the slot's id in data/inventory/equipment_slots.json.
    pub fn slot(&self, id: &str) -> Option<Shown<'_>> {
        self.book.slots.get(id).map(|picture| Shown { picture, mark: "" })
    }
}

/// An id without the number or the `_g` at its end: "chef_knife_0" is "chef_knife". A name is read the same way, up to its
/// first bracket, comma, plus, slash or times sign, in small letters, with `_` for what is neither a letter nor a number:
/// "Ice axe (65 cm)" is "ice_axe".
fn bare(id: &str) -> String {
    let lower = id.split(['(', ',', '+', '/', '×']).next().unwrap_or_default().to_lowercase();
    let mut words: Vec<&str> = lower.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    if words.len() > 1 && words.last().is_some_and(|w| *w == "g" || w.bytes().all(|b| b.is_ascii_digit())) {
        words.pop();
    }
    words.join("_")
}

/// What `table` has for the last words of `id`, the longest first, and then for it without its last word, and so on:
/// "chef_knife" has a knife's, "lamp_floor" a lamp's.
fn named<'a>(table: &'a HashMap<String, String>, id: &str) -> Option<&'a String> {
    let mut head = id;
    loop {
        let mut tail = head;
        loop {
            if let Some(p) = table.get(tail) {
                return Some(p);
            }
            match tail.split_once('_') {
                Some((_, rest)) => tail = rest,
                None => break,
            }
        }
        head = head.rsplit_once('_')?.0;
    }
}

#[cfg(test)]
#[path = "item_pictures_tests.rs"]
mod tests;
