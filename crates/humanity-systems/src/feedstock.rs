//! The forms a material comes in (docs/design/ore-to-parts.md section 4.3, 2026-12-22): beads pour to the
//! machines, wire carries power, and a smith works rod and strip.
//!
//! `data/feedstock/forms.ron` says what forms each metal has and which things want which. The home's
//! ROLLING MILL makes one form from another: its recipes are worked out here, one a form, so a new form is a
//! line in the file and an item.
//!
//! TWO MODES (section 7). In Simplified any form of a metal counts as that metal: a recipe asks for beads,
//! as recipes.csv writes it. In Realistic the recipes a person works by hand ask for the form a smith
//! would use ([`Forms::asked`], `RecipeRegistry::ask_for`): a crowbar is forged from rod, a sword from strip.
//! Wire is wire in both, because things ask for it by name.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::crafting::Recipe;
use crate::inventory::ItemRegistry;
use crate::printing::Rule;
use crate::recycling::{off_cuts, Recycler};
use crate::refining::Pace;

/// The table, relative to the data directory.
pub const FILE: &str = "feedstock/forms.ron";
/// DataStore key of the table (`Forms`).
pub const BOOK_KEY: &str = "feedstock_forms";
/// The recipe category the mill's recipes are in: its own kind on the Workshop page.
pub const CATEGORY: &str = "rolling";

/// One metal, or what else a printer lays down: its beads, and the item each other form of it is.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Material {
    pub beads: String,
    pub forms: BTreeMap<String, String>,
}

/// data/feedstock/forms.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Forms {
    /// What making a form is called, with `{item}` for it.
    pub name: String,
    pub station: String,
    /// The recipe the mill stands on (its own list): its id and name.
    pub list: (String, String),
    pub about: String,
    pub kg_an_hour: f64,
    /// Cut off the ends: this share of the form's own weight, on top of it.
    pub lost: f64,
    /// How much one go makes, grams.
    pub batch_g: u32,
    pub materials: Vec<Material>,
    /// The form the home's printers make and the mill does not: parts by weight, for what a person puts
    /// together (`crate::kits`).
    pub printed: String,
    /// What a person works soft at a station, so nothing is printed of it first: plastic at the sewing machine
    /// is thread.
    pub soft: BTreeMap<String, Vec<String>>,
    /// Forms made in Simplified as well: things ask for these by name.
    pub both: Vec<String>,
    /// Whole things it rolls one at a time, in both, and the beads each is of: sheet and rail.
    pub whole: BTreeMap<String, String>,
    /// Where a person works a metal by hand, and which things want which form there. The first line that
    /// fits a thing says its form.
    pub worked_at: Vec<String>,
    pub wants: Vec<Rule>,
}

impl Forms {
    /// Read and check the file's text: a speed and a batch, a metal in one row only, and every form asked
    /// for is a form of some metal.
    pub fn from_ron(text: &str) -> Result<Self, String> {
        let forms: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        if !(forms.kg_an_hour > 0.0 && forms.batch_g > 0 && (0.0..1.0).contains(&forms.lost)) {
            return Err("kg_an_hour and batch_g must be above 0, and lost from 0 up to 1".to_string());
        }
        for (i, m) in forms.materials.iter().enumerate() {
            if forms.materials[..i].iter().any(|o| o.beads == m.beads) {
                return Err(format!("two rows are for {:?}", m.beads));
            }
        }
        if !forms.materials.iter().any(|m| m.forms.contains_key(&forms.printed)) {
            return Err(format!("no metal has the form {:?}, which `printed` names", forms.printed));
        }
        for w in &forms.wants {
            if !forms.materials.iter().any(|m| m.forms.contains_key(&w.way)) {
                return Err(format!("no metal has the form {:?}", w.way));
            }
            if w.items.is_empty() && w.kinds.is_empty() && w.materials.is_empty() {
                return Err(format!("a line for {:?} names no items, kinds or materials", w.way));
            }
        }
        Ok(forms)
    }

    pub fn load(data_dir: &std::path::Path) -> Option<Self> {
        match humanity_core::embedded_data::load_text_or_embedded(data_dir, FILE, Self::from_ron) {
            Ok(f) => Some(f),
            Err(e) => {
                log::warn!("{e}; the rolling mill makes nothing until it is fixed");
                None
            }
        }
    }

    /// What a recipe worked by hand asks for in Realistic: its beads in the form a smith would use. None
    /// when that is what it asks for already.
    pub fn asked(&self, r: &Recipe, items: &ItemRegistry) -> Option<Vec<(String, u32)>> {
        let form = self.shaped_first(r, items)?;
        Some(r.inputs.iter().map(|(id, n)| (self.shaped(r, id, form).unwrap_or(id).clone(), *n)).collect())
    }

    /// The form a person working a recipe by hand makes of its beads before anything else: a smith welds
    /// or casts a bar, and does not hammer beads. Its card says so in Simplified
    /// (`crafting.first.<form>`). None when nothing it asks for is beads that have that form, as in
    /// Realistic, where the rolling mill made it.
    pub fn shaped_first(&self, r: &Recipe, items: &ItemRegistry) -> Option<&str> {
        let form = if crate::kits::is_kit(r) {
            self.printed.as_str()
        } else {
            if !r.required_station.as_ref().is_some_and(|s| self.worked_at.contains(s)) {
                return None;
            }
            let made = items.items.get(&r.outputs.first()?.0)?;
            self.wants.iter().find(|w| w.fits(made))?.way.as_str()
        };
        r.inputs.iter().any(|(id, _)| self.shaped(r, id, form).is_some()).then_some(form)
    }

    /// The item an ingredient of `r` is in a form, but for what is worked soft where `r` is made.
    fn shaped(&self, r: &Recipe, feed: &str, form: &str) -> Option<&String> {
        let soft = r.required_station.as_ref().and_then(|s| self.soft.get(s)).is_some_and(|s| s.iter().any(|f| f == feed));
        if soft { None } else { self.formed(feed, form) }
    }

    /// The item a metal's beads are in a form, if it comes in it.
    fn formed(&self, beads: &str, form: &str) -> Option<&String> {
        self.materials.iter().find(|m| m.beads == beads)?.forms.get(form)
    }

    /// The mill's recipes at `pace`, by name, and its own list last. What it cuts off is scrap, as a
    /// printer's is (`recycling::off_cuts`).
    pub fn recipes(&self, items: &ItemRegistry, pace: Pace, recycler: Option<&Recycler>) -> Vec<Recipe> {
        let base = |id: &str, name: String| Recipe {
            id: id.to_string(),
            name,
            required_station: Some(self.station.clone()),
            category: CATEGORY.to_string(),
            description: self.about.clone(),
            by_machine: true,
            ..Recipe::default()
        };
        let forms = self.materials.iter().flat_map(|m| m.forms.iter().filter(|(way, _)| **way != self.printed).map(move |(_, f)| (&m.beads, f)));
        let mut out: Vec<Recipe> = forms
            .filter(|(_, form)| pace == Pace::Realistic || self.both.contains(form))
            .map(|(beads, form)| (beads, form, self.batch_g))
            .chain(self.whole.iter().map(|(thing, beads)| (beads, thing, 1)))
            .filter_map(|(beads, form, n)| {
                let item = items.items.get(form)?;
                let cut = off_cuts(pace, recycler.and_then(|r| r.scrap_of(item)), f64::from(item.mass_kg) * 1000.0 * f64::from(n), self.lost);
                Some(Recipe {
                    inputs: vec![(beads.clone(), cut.takes)],
                    outputs: std::iter::once((form.clone(), n)).chain(cut.scrap).collect(),
                    parts: cut.part.into_iter().collect(),
                    craft_time: (f64::from(cut.takes) / 1000.0 / self.kg_an_hour * 3600.0 / pace.faster().max(1.0)) as f32,
                    ..base(&format!("roll_{form}"), self.name.replace("{item}", &item.name))
                })
            })
            .collect();
        out.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));
        out.push(base(&self.list.0, self.list.1.clone()));
        out
    }
}

#[cfg(test)]
#[path = "feedstock_tests.rs"]
mod tests;
