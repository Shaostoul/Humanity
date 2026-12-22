//! The home's 3D printers, and how every kind of thing is made (docs/design/ore-to-parts.md sections 5
//! and 6, 2026-12-22).
//!
//! NOBODY WRITES A RECIPE FOR A HAMMER. A printer makes a part from the part's own weight of its own
//! material and a small loss, so this module works a recipe out for everything the data calls printed:
//! `data/printing/made_how.ron` sorts every kind of thing by how it is made, and
//! `data/printing/printers.ron` says what each printer melts, how fast, and how big a part it has room
//! for. The answers are ordinary [`Recipe`]s, put in the recipe registry beside the ones recipes.csv
//! lists and the refinery's (`crate::refining`), so the crafting system, the time away, Your home and
//! the Crafting page run and show them like any other. A mod adds a printable thing by adding an item.
//!
//! ONLY A MACHINE PRINTS. A print is `by_machine`: the Crafting page puts it on the printer's list
//! (`home_actions::Act::Order`) and nobody makes one by hand. It comes out a sound standard thing every
//! time, never a better grade, so the hand crafts stay worth learning.
//!
//! The pace is the refinery's own (Settings > Gameplay > Machine speed, `refining::set_pace`). What the
//! printer mills off is the same at both. At the real pace it comes out as scrap, which the recycler turns
//! back into beads (`crate::recycling`); in Simplified it goes back in by itself, so a print takes the
//! part's weight and only what melting the scrap again would lose.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::crafting::Recipe;
use crate::inventory::{ItemDef, ItemRegistry};
use crate::recycling::{off_cuts, Recycler};
use crate::refining::Pace;

/// The two tables, relative to the data directory.
pub const PRINTERS_FILE: &str = "printing/printers.ron";
pub const MADE_FILE: &str = "printing/made_how.ron";
/// DataStore keys of the two (`PrintBook`, `MadeHow`).
pub const BOOK_KEY: &str = "print_book";
pub const MADE_KEY: &str = "made_how";
/// The recipe category every print is in: its own kind on the Crafting page.
pub const CATEGORY: &str = "printing";
/// How many grams of parts for the workbench are printed at a time.
const PARTS_G: u32 = 500;

/// One printer: what it melts and how much of it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Printer {
    /// The station its recipes ask for: the machine's type and `_0`.
    pub station: String,
    /// The recipe it stands on when nobody set it to keep something in stock: its id and name.
    pub list: (String, String),
    pub about: String,
    /// What it melts for each material (items.csv `base_material`).
    pub takes: BTreeMap<String, String>,
    pub kg_an_hour: f64,
    /// The most room one part may take, litres.
    pub largest_l: f32,
    /// Milled off or spattered: this share of the part's own weight, on top of it.
    pub lost: f64,
}

/// data/printing/printers.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrintBook {
    /// What a print is called, with `{item}` for the thing.
    pub name: String,
    pub printers: Vec<Printer>,
}

/// One way a thing is made: the key of its line, whether a printer makes it, and whether a person puts it
/// together from printed parts (`crate::kits`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Way {
    pub id: String,
    pub words: String,
    #[serde(default)]
    pub prints: bool,
    #[serde(default)]
    pub kit: bool,
}

/// Which things go a way: those that fit everything it names.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    /// The way's id; in data/feedstock/forms.ron, the form's.
    #[serde(alias = "form")]
    pub way: String,
    #[serde(default)]
    pub items: Vec<String>,
    /// "category/subcategory", or "category/*".
    #[serde(default)]
    pub kinds: Vec<String>,
    #[serde(default)]
    pub materials: Vec<String>,
}

impl Rule {
    pub(crate) fn fits(&self, item: &ItemDef) -> bool {
        fits(&self.items, &self.kinds, &self.materials, item)
    }
}

/// Whether `item` fits everything a line names: its ids, its kinds and its materials, each of which may be left out.
pub(crate) fn fits(items: &[String], kinds: &[String], materials: &[String], item: &ItemDef) -> bool {
    let kind = |k: &String| k.split_once('/').is_some_and(|(c, s)| c == item.category && (s == "*" || s == item.subcategory));
    (items.is_empty() || items.contains(&item.id)) && (kinds.is_empty() || kinds.iter().any(kind)) && (materials.is_empty() || materials.contains(&item.base_material))
}

/// data/printing/made_how.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MadeHow {
    pub ways: Vec<Way>,
    pub rules: Vec<Rule>,
}

impl MadeHow {
    /// Read and check the file's text: every rule names a way there is, and something to fit.
    pub fn from_ron(text: &str) -> Result<Self, String> {
        let made: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        for r in &made.rules {
            if !made.ways.iter().any(|w| w.id == r.way) {
                return Err(format!("a rule names the way {:?}, which `ways` does not have", r.way));
            }
            if r.items.is_empty() && r.kinds.is_empty() && r.materials.is_empty() {
                return Err(format!("a rule for {:?} names no items, kinds or materials", r.way));
            }
            if let Some(k) = r.kinds.iter().find(|k| !k.contains('/')) {
                return Err(format!("the kind {k:?} is not written category/subcategory"));
            }
        }
        Ok(made)
    }

    pub fn load(data_dir: &std::path::Path) -> Option<Self> {
        load_table(data_dir, MADE_FILE, Self::from_ron)
    }

    /// How `item` is made: the way of the first rule that fits it. None when none does.
    pub fn way_of(&self, item: &ItemDef) -> Option<&Way> {
        let rule = self.rules.iter().find(|r| r.fits(item))?;
        self.ways.iter().find(|w| w.id == rule.way)
    }
}

/// Why a thing is not on a printer's list, for a line that says so.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NoPrint {
    /// It is not made by printing.
    MadeAnotherWay,
    /// No printer melts its material.
    NoPrinterTakesIt,
    /// It is bigger than the printer has room for.
    TooBig { litres: f32, largest_l: f32 },
}

impl PrintBook {
    /// Read and check the file's text: every printer has a station, a speed and room, and no two take
    /// the same material.
    pub fn from_ron(text: &str) -> Result<Self, String> {
        let book: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        for (i, p) in book.printers.iter().enumerate() {
            if !(p.kg_an_hour > 0.0 && p.largest_l > 0.0 && (0.0..1.0).contains(&p.lost)) {
                return Err(format!("the printer {:?} needs kg_an_hour and largest_l above 0, and lost from 0 up to 1", p.station));
            }
            for o in &book.printers[..i] {
                if o.station == p.station || o.list.0 == p.list.0 {
                    return Err(format!("the printer {:?} shares its station or its list with another", p.station));
                }
                if let Some(m) = p.takes.keys().find(|m| o.takes.contains_key(*m)) {
                    return Err(format!("two printers take {m:?}"));
                }
            }
        }
        Ok(book)
    }

    pub fn load(data_dir: &std::path::Path) -> Option<Self> {
        load_table(data_dir, PRINTERS_FILE, Self::from_ron)
    }

    /// The printer that makes `item`, or why none does.
    pub fn printer_for(&self, made: &MadeHow, item: &ItemDef) -> Result<&Printer, NoPrint> {
        if !made.way_of(item).is_some_and(|w| w.prints) {
            return Err(NoPrint::MadeAnotherWay);
        }
        let p = self.printers.iter().find(|p| p.takes.contains_key(&item.base_material)).ok_or(NoPrint::NoPrinterTakesIt)?;
        if item.volume_l > p.largest_l {
            return Err(NoPrint::TooBig { litres: item.volume_l, largest_l: p.largest_l });
        }
        Ok(p)
    }

    /// Have the printers make every recipe of recipes.csv whose station is one of theirs (the dock's: whole
    /// vehicles): only the machine makes one, in the time it takes to lay down what comes out, and nobody needs
    /// a skill for it.
    pub fn take_on(&self, registry: &mut crate::crafting::RecipeRegistry, items: &ItemRegistry, pace: Pace) {
        for r in registry.recipes.values_mut().filter(|r| r.category != CATEGORY) {
            let Some(p) = self.printers.iter().find(|p| Some(&p.station) == r.required_station.as_ref()) else { continue };
            let kg: f64 = r.outputs.iter().filter_map(|(id, n)| Some(f64::from(items.items.get(id)?.mass_kg) * f64::from(*n))).sum();
            r.by_machine = true;
            r.skill_required = None;
            r.craft_time = (kg / p.kg_an_hour * 3600.0 / pace.faster().max(1.0)) as f32;
        }
    }

    /// The print of every item a printer makes, by name, then each printer's own list, at `pace`.
    /// `recycler` says what the scrap of each material is and what melting it loses; without it the
    /// scrap is lost. Parts for the workbench are counted in grams and come [`PARTS_G`] at a time, in
    /// Realistic only: in Simplified nothing asks for them (`crate::kits`).
    pub fn recipes(&self, made: &MadeHow, items: &ItemRegistry, pace: Pace, recycler: Option<&Recycler>) -> Vec<Recipe> {
        let mut out: Vec<Recipe> = items
            .items
            .values()
            .filter_map(|item| {
                let p = self.printer_for(made, item).ok()?;
                let by_weight = humanity_core::amount::in_grams(&item.id);
                if by_weight && pace != Pace::Realistic {
                    return None;
                }
                let n = if by_weight { PARTS_G } else { 1 };
                let cut = off_cuts(pace, recycler.and_then(|r| r.scrap_of(item)), f64::from(item.mass_kg) * 1000.0 * f64::from(n), p.lost);
                Some(Recipe {
                    id: print_id(&item.id),
                    name: self.name.replace("{item}", &item.name),
                    inputs: vec![(p.takes[&item.base_material].clone(), cut.takes)],
                    outputs: std::iter::once((item.id.clone(), n)).chain(cut.scrap).collect(),
                    parts: cut.part.into_iter().collect(),
                    craft_time: (f64::from(cut.takes) / 1000.0 / p.kg_an_hour * 3600.0 / pace.faster().max(1.0)) as f32,
                    required_station: Some(p.station.clone()),
                    category: CATEGORY.to_string(),
                    description: p.about.clone(),
                    by_machine: true,
                    ..Recipe::default()
                })
            })
            .collect();
        out.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));
        out.extend(self.printers.iter().map(|p| Recipe {
            id: p.list.0.clone(),
            name: p.list.1.clone(),
            required_station: Some(p.station.clone()),
            category: CATEGORY.to_string(),
            description: p.about.clone(),
            by_machine: true,
            ..Recipe::default()
        }));
        out
    }
}

/// The recipe id of the print of an item.
pub fn print_id(item: &str) -> String {
    format!("print_{item}")
}

/// Disk first (modding), the copy built into the game when the disk copy is missing or this version
/// cannot read it.
fn load_table<T>(data_dir: &std::path::Path, file: &str, read: fn(&str) -> Result<T, String>) -> Option<T> {
    match humanity_core::embedded_data::load_text_or_embedded(data_dir, file, read) {
        Ok(t) => Some(t),
        Err(e) => {
            log::warn!("{e}; the printers have nothing to make until it is fixed");
            None
        }
    }
}

#[cfg(test)]
#[path = "printing_tests.rs"]
mod tests;
