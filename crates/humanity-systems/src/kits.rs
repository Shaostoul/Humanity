//! Things a person makes by hand out of several materials (docs/design/ore-to-parts.md section 6,
//! 2026-12-22; the operator, that day: "They'd offer everything since players need to be able to print
//! everything at their home.").
//!
//! NOBODY WRITES A RECIPE FOR A MUSKET OR A JACKET. A thing of one metal or plastic comes off a printer whole
//! (`crate::printing`). One of several materials, or of something no printer takes, is a KIT: its metal, plastic
//! and ceramic parts are printed, its wood, cloth and leather are cut to fit, and a person makes it at the
//! workbench, or at the machine it is really made on: a coat at the sewing machine, a blanket on the loom. This
//! module works that recipe out for everything a line of data/printing/put_together.ron fits, from the thing's own
//! weight and what the line says it is made of. A mod adds one by adding an item.
//!
//! It takes the thing's own weight, no more: what the milling loses was lost where the parts were printed. A
//! thing recipes.csv has a recipe for keeps that one. One that is only forged gets a kit as well, because the
//! home a person starts in has no forge.
//!
//! The two modes are the forms' (`crate::feedstock`): Realistic asks for printed parts, and Simplified for the
//! material they are printed from, the card saying the parts come first.

use std::collections::{BTreeMap, HashSet};

use serde::Deserialize;

use crate::crafting::{Recipe, RecipeRegistry};
use crate::inventory::{ItemDef, ItemRegistry};
use crate::printing::{self, MadeHow};

/// The table, relative to the data directory.
pub const FILE: &str = "printing/put_together.ron";
/// DataStore key of [`Kits`].
pub const BOOK_KEY: &str = "kits";

/// A station things are put together at.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Station {
    /// The skill a line that names none takes and teaches.
    pub skill: String,
    /// The recipe category.
    pub category: String,
    /// What the card says.
    pub about: String,
}

/// What one kind of thing is made of.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kit {
    /// Its materials, as shares of its weight that come to 1; none where the whole things are all of it.
    pub of: BTreeMap<String, f64>,
    /// Whole things that go in as well, for however many it makes; their weight comes off first.
    #[serde(default)]
    pub with: BTreeMap<String, u32>,
    /// How many are made at a time.
    #[serde(default = "one")]
    pub makes: u32,
    /// Where it is made, when that is not the table's own station.
    #[serde(default)]
    pub station: Option<String>,
    /// The skill it takes and teaches, when it is not the station's own.
    #[serde(default)]
    pub skill: Option<String>,
    #[serde(default)]
    pub items: Vec<String>,
    #[serde(default)]
    pub kinds: Vec<String>,
    #[serde(default)]
    pub materials: Vec<String>,
}

fn one() -> u32 {
    1
}

/// data/printing/put_together.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kits {
    /// What one is called, with `{item}` for the thing.
    pub name: String,
    /// Where a line that names no station is made.
    pub station: String,
    pub stations: BTreeMap<String, Station>,
    /// Stations the home a person starts in has not: what is only made there can be put together as well.
    pub not_at_home: Vec<String>,
    pub seconds: f32,
    /// What each material goes in as.
    pub from: BTreeMap<String, String>,
    /// What is left of a thing that only comes whole.
    pub rest: BTreeMap<String, String>,
    pub kits: Vec<Kit>,
}

impl Kits {
    /// Read and check the file's text: shares that come to 1, of materials it says how to get, at a station it
    /// describes, and something to fit.
    pub fn from_ron(text: &str) -> Result<Self, String> {
        let book: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        for (n, k) in book.kits.iter().enumerate() {
            if !book.stations.contains_key(book.station_of(k)) {
                return Err(format!("line {n} is made at {:?}, and `stations` does not describe it", book.station_of(k)));
            }
            if let Some(m) = k.of.keys().find(|m| !book.from.contains_key(*m)) {
                return Err(format!("line {n} is of {m:?}, and `from` does not say what that is"));
            }
            let only_whole = k.of.is_empty() && !k.with.is_empty();
            if k.of.values().any(|s| *s <= 0.0) || (!only_whole && (k.of.values().sum::<f64>() - 1.0).abs() > 1e-6) || k.makes == 0 {
                return Err(format!("line {n} needs shares above 0 that come to 1, and to make at least one"));
            }
            if k.items.is_empty() && k.kinds.is_empty() && k.materials.is_empty() {
                return Err(format!("line {n} names no items, kinds or materials"));
            }
        }
        Ok(book)
    }

    pub fn load(data_dir: &std::path::Path) -> Option<Self> {
        match humanity_core::embedded_data::load_text_or_embedded(data_dir, FILE, Self::from_ron) {
            Ok(book) => Some(book),
            Err(e) => {
                log::warn!("{e}; nothing is put together from parts until it is fixed");
                None
            }
        }
    }

    /// What `item` is made of: the first line that fits it.
    pub fn kit_of(&self, item: &ItemDef) -> Option<&Kit> {
        self.kits.iter().find(|k| printing::fits(&k.items, &k.kinds, &k.materials, item))
    }

    /// The station a line's things are made at.
    pub fn station_of<'a>(&'a self, kit: &'a Kit) -> &'a str {
        kit.station.as_deref().unwrap_or(&self.station)
    }

    /// The recipe of everything a line fits that a home can make, that no printer makes whole and that no recipe
    /// in `registry` makes already, by name. One that is only made at a station a new home has not gets one too.
    pub fn recipes(&self, made: &MadeHow, items: &ItemRegistry, registry: &RecipeRegistry) -> Vec<Recipe> {
        let at_home = |r: &&Recipe| r.required_station.as_ref().is_none_or(|s| !self.not_at_home.contains(s));
        let has_one: HashSet<&str> = registry.recipes.values().filter(at_home).filter_map(|r| r.product()).collect();
        let mut out: Vec<Recipe> = items
            .items
            .values()
            .filter(|i| !made.way_of(i).is_some_and(|w| w.prints || w.not_made) && !has_one.contains(i.id.as_str()))
            .filter_map(|i| self.recipe(i, items))
            .collect();
        out.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));
        out
    }

    fn recipe(&self, item: &ItemDef, items: &ItemRegistry) -> Option<Recipe> {
        let kit = self.kit_of(item)?;
        let at = self.station_of(kit);
        let station = self.stations.get(at)?;
        let grams_of = |id: &str| items.items.get(id).map_or(0.0, |d| whole_grams(f64::from(d.mass_kg)));
        let parts_weigh: f64 = kit.with.iter().map(|(id, n)| grams_of(id) * f64::from(*n)).sum();
        let left = (whole_grams(f64::from(item.mass_kg)) * f64::from(kit.makes) - parts_weigh).max(0.0);
        let mut inputs: Vec<(String, u32)> = Vec::new();
        let (mut outputs, mut parts) = (vec![(item.id.clone(), kit.makes)], Vec::new());
        for (material, share) in &kit.of {
            let feed = &self.from[material];
            // A millionth over a whole gram is the sum's rounding, not a gram more.
            let grams = (left * share * (1.0 - 1e-6)).ceil().max(1.0);
            if humanity_core::amount::in_grams(feed) {
                inputs.push((feed.clone(), grams as u32));
                continue;
            }
            // It only comes whole: enough of them, and the rest of the last one is left over.
            let each = grams_of(feed).max(1.0);
            let n = (grams / each).ceil();
            inputs.push((feed.clone(), n as u32));
            if let Some(rest) = self.rest.get(feed) {
                let over = (n * each - grams) / grams_of(rest).max(1.0);
                if over >= 1.0 {
                    outputs.push((rest.clone(), over.floor() as u32));
                }
                if over.fract() > 1e-9 {
                    parts.push((rest.clone(), over.fract()));
                }
            }
        }
        inputs.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        inputs.extend(kit.with.iter().map(|(id, n)| (id.clone(), *n)));
        Some(Recipe {
            id: kit_id(&item.id),
            name: self.name.replace("{item}", &item.name),
            inputs,
            outputs,
            parts,
            craft_time: self.seconds,
            required_station: Some(at.to_string()),
            skill_required: Some(kit.skill.clone().unwrap_or_else(|| station.skill.clone())),
            skill_level: 1,
            category: station.category.clone(),
            description: station.about.clone(),
            ..Recipe::default()
        })
    }
}

/// Grams, to a tenth of a milligram: a weight the items keep in 32 bits is not exact.
fn whole_grams(kg: f64) -> f64 {
    (kg * 1e7).round() / 1e4
}

const PREFIX: &str = "kit_";

/// The recipe id of putting an item together.
pub fn kit_id(item: &str) -> String {
    format!("{PREFIX}{item}")
}

/// Is this recipe one of these?
pub fn is_kit(recipe: &Recipe) -> bool {
    recipe.id.starts_with(PREFIX)
}

#[cfg(test)]
#[path = "kits_tests.rs"]
mod tests;
