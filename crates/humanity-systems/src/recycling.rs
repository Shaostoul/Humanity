//! The home's recycler: a thing back into what it was made of (docs/design/ore-to-parts.md sections 6 and
//! 7, 2026-12-22).
//!
//! THE PRINTERS' WORK IN REVERSE, so nobody writes a recipe for it either: `data/printing/recycler.ron`
//! says what each material comes back as and what the melt loses, `data/printing/made_how.ron` how each
//! thing was made, and this module works a recipe out for everything the machine has room for. A thing of
//! one material comes back as its own weight of it. A thing put together comes apart into what its recipe
//! took: parts that are still whole are lifted off whole, the rest is melted, each material by itself.
//!
//! NOTHING IS GAINED BY TAKING A THING APART. Where several recipes make it, only what every one of them
//! took comes back, and never more than the thing weighs (`Recycler::apart`).
//!
//! IT NEVER EATS A GOOD HAMMER. By itself the machine melts scrap and nothing else: what is left of a
//! worn-out tool ([`worn_out`]) and, at the real pace, what the printers mill off (`crate::printing`).
//! Anything whole goes in when a person puts it on the machine's list.

use std::collections::{BTreeMap, HashMap};

use humanity_core::hot_reload::data_store::DataStore;
use serde::Deserialize;

use crate::crafting::{Recipe, RecipeRegistry};
use crate::inventory::{Inventory, ItemDef, ItemRegistry};
use crate::printing::{self, MadeHow};
use crate::refining::Pace;
use crate::words;

/// The table, relative to the data directory.
pub const FILE: &str = "printing/recycler.ron";
/// DataStore key of the table (`Recycler`).
pub const BOOK_KEY: &str = "recycler_book";
/// The recipe category everything taken apart is in: its own kind on the Workshop page.
pub const CATEGORY: &str = "recycling";

/// One material: what it comes back as.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Row {
    /// The items.csv `base_material`s it stands for.
    pub of: Vec<String>,
    pub into: String,
    /// Broken pieces of it, waiting for the machine.
    pub scrap: String,
    /// The share lost in the melt.
    pub lost: f64,
    /// What that share is found as; nothing named has gone up the flue.
    #[serde(default)]
    pub left: String,
}

/// data/printing/recycler.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recycler {
    /// What taking a thing apart is called, with `{item}` for the thing.
    pub name: String,
    pub station: String,
    /// The recipe the machine stands on (whichever scrap is on hand): its id and name, and what it says
    /// it waits for.
    pub scrap: (String, String),
    pub scrap_words: String,
    pub about: String,
    pub about_scrap: String,
    pub kg_an_hour: f64,
    /// The most room a thing may take, litres.
    pub largest_l: f32,
    /// The scrap it melts at a time, grams.
    pub batch_g: u32,
    /// Ways of making (`MadeHow`) whose things are one material.
    pub whole: Vec<String>,
    /// Ways whose things come apart by their recipe.
    pub apart: Vec<String>,
    /// Ways whose parts are lifted off whole.
    pub comes_off: Vec<String>,
    pub materials: Vec<Row>,
}

/// What a thing comes apart into, before anything is melted.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Apart {
    /// Parts lifted off whole: (item, how many), the heaviest first.
    pub parts: Vec<(String, u32)>,
    /// Grams of each material, by its row in [`Recycler::materials`].
    pub melts: Vec<(usize, f64)>,
}

/// An amount as its whole ones and the part under one that is left (`Recipe::parts`). A hair under a whole
/// one is the sum's rounding, not a part.
pub(crate) fn whole_and_part(n: f64) -> (u32, f64) {
    let whole = (n + 1e-9).floor().max(0.0);
    let part = n - whole;
    (whole as u32, if part > 1e-9 { part } else { 0.0 })
}

/// What a machine takes and leaves for the thing it cuts out of one material ([`off_cuts`]).
pub(crate) struct OffCuts {
    /// Whole grams that go in.
    pub takes: u32,
    /// The scrap beside the thing: whole grams, and the part of one.
    pub scrap: Option<(String, u32)>,
    pub part: Option<(String, f64)>,
}

/// Making `grams` of a thing when `lost` of that, on top of it, is milled or cut off. At the real pace that
/// comes out as `scrap` (its item, and the share a melt loses: [`Recycler::scrap_of`]). In Simplified it goes
/// back in by itself, all but what the melt loses.
pub(crate) fn off_cuts(pace: Pace, scrap: Option<(&str, f64)>, grams: f64, lost: f64) -> OffCuts {
    let over = match (pace, scrap) {
        (Pace::Simplified { .. }, Some((_, melted_away))) => lost * melted_away,
        _ => lost,
    };
    // A millionth over a whole gram is the sum's rounding, not a gram more.
    let takes = (grams * (1.0 + over) * (1.0 - 1e-6)).ceil().max(1.0);
    let (mut whole, mut part) = (0, 0.0);
    if pace == Pace::Realistic {
        // A 32-bit weight in kilograms is not exact in grams: a thousandth is as near as it is.
        (whole, part) = whole_and_part(((takes - grams) * 1000.0).round() / 1000.0);
    }
    let of = scrap.map(|(id, _)| id.to_string());
    OffCuts { takes: takes as u32, scrap: of.clone().filter(|_| whole > 0).map(|id| (id, whole)), part: of.filter(|_| part > 0.0).map(|id| (id, part)) }
}

impl Recycler {
    /// Read and check the file's text: a speed, room and a batch above 0, and no material, feedstock or
    /// scrap in two rows.
    pub fn from_ron(text: &str) -> Result<Self, String> {
        let book: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        if !(book.kg_an_hour > 0.0 && book.largest_l > 0.0 && book.batch_g > 0) {
            return Err("kg_an_hour, largest_l and batch_g must be above 0".to_string());
        }
        for (i, r) in book.materials.iter().enumerate() {
            if !(0.0..1.0).contains(&r.lost) {
                return Err(format!("{:?} needs lost from 0 up to 1", r.into));
            }
            for o in &book.materials[..i] {
                if o.into == r.into || o.scrap == r.scrap {
                    return Err(format!("two rows give {:?} or take {:?}", r.into, r.scrap));
                }
                if let Some(m) = r.of.iter().find(|m| o.of.contains(m)) {
                    return Err(format!("two rows are for {m:?}"));
                }
            }
        }
        Ok(book)
    }

    pub fn load(data_dir: &std::path::Path) -> Option<Self> {
        match humanity_core::embedded_data::load_text_or_embedded(data_dir, FILE, Self::from_ron) {
            Ok(b) => Some(b),
            Err(e) => {
                log::warn!("{e}; the recycler takes nothing until it is fixed");
                None
            }
        }
    }

    /// The row of a base material.
    pub fn row_of(&self, base_material: &str) -> Option<usize> {
        self.materials.iter().position(|r| r.of.iter().any(|m| m == base_material))
    }

    /// What `item` comes apart into, `made_by` being the recipes that make it; None for a thing the
    /// recycler does not take, whatever its size.
    pub fn apart(&self, made: &MadeHow, items: &ItemRegistry, made_by: &[&Recipe], item: &ItemDef) -> Option<Apart> {
        let is = |ways: &[String], item: &ItemDef| made.way_of(item).is_some_and(|w| ways.contains(&w.id));
        let grams = f64::from(item.mass_kg) * 1000.0;
        let one_material = || self.row_of(&item.base_material).map(|row| Apart { parts: Vec::new(), melts: vec![(row, grams)] });
        if is(&self.whole, item) {
            return one_material();
        }
        if !is(&self.apart, item) {
            return None;
        }
        let weight = |id: &str| if humanity_core::amount::in_grams(id) { 1.0 } else { items.items.get(id).map_or(0.0, |d| f64::from(d.mass_kg) * 1000.0) };
        // What every one of its recipes took for one of it: the least of each.
        let mut least: Option<(BTreeMap<&str, f64>, BTreeMap<usize, f64>)> = None;
        for r in made_by {
            let out: f64 = r.outputs.iter().map(|(id, n)| weight(id) * f64::from(*n)).sum();
            let share = grams / out.max(1e-9);
            let (mut parts, mut melts) = (BTreeMap::new(), BTreeMap::new());
            for (id, n) in &r.inputs {
                let Some(d) = items.items.get(id) else { continue };
                let n = f64::from(*n) * share;
                if humanity_core::amount::in_grams(id) {
                    if let Some(row) = self.row_of(&d.base_material) {
                        *melts.entry(row).or_insert(0.0) += n;
                    }
                } else if is(&self.comes_off, d) {
                    *parts.entry(id.as_str()).or_insert(0.0) += n;
                }
            }
            least = Some(match least {
                None => (parts, melts),
                Some((p, m)) => (
                    p.into_iter().filter_map(|(k, a)| parts.get(k).map(|b| (k, a.min(*b)))).collect(),
                    m.into_iter().filter_map(|(k, a)| melts.get(&k).map(|b| (k, a.min(*b)))).collect(),
                ),
            });
        }
        let Some((parts, melts)) = least else { return one_material() };
        // Never more than it weighs: the parts that fit, the heaviest first, then the materials in what
        // weight is left (what was milled and trimmed off when it was made is not in it).
        let mut left = grams;
        let mut lifted: Vec<(String, u32)> = Vec::new();
        let mut parts: Vec<(&str, f64)> = parts.into_iter().collect();
        parts.sort_by(|a, b| weight(b.0).total_cmp(&weight(a.0)).then_with(|| a.0.cmp(b.0)));
        for (id, n) in parts {
            let w = weight(id);
            // A 32-bit weight in kilograms is not exact in grams: a hair over still fits.
            let n = whole_and_part(n.min((left + 1e-3) / w.max(1e-9))).0;
            if n > 0 {
                left -= w * f64::from(n);
                lifted.push((id.to_string(), n));
            }
        }
        let total: f64 = melts.values().sum();
        let fits = (left.max(0.0) / total.max(1e-9)).min(1.0);
        let melts: Vec<(usize, f64)> = melts.into_iter().map(|(row, g)| (row, g * fits)).filter(|(_, g)| *g > 1e-6).collect();
        (!lifted.is_empty() || !melts.is_empty()).then_some(Apart { parts: lifted, melts })
    }

    /// The recipe of taking `n` of `item`, of `grams` in all, apart into `apart`.
    fn recipe(&self, item: &ItemDef, n: u32, grams: f64, apart: &Apart, about: &str, faster: f64) -> Recipe {
        let mut outputs = apart.parts.clone();
        let mut parts: Vec<(String, f64)> = Vec::new();
        let mut poured: Vec<(&String, f64)> = Vec::new();
        for (row, g) in &apart.melts {
            let r = &self.materials[*row];
            for (id, g) in [(&r.into, g * (1.0 - r.lost)), (&r.left, g * r.lost)].into_iter().filter(|(id, _)| !id.is_empty()) {
                match poured.iter_mut().find(|(i, _)| *i == id) {
                    Some((_, all)) => *all += g,
                    None => poured.push((id, g)),
                }
            }
        }
        for (id, g) in poured {
            let (whole, part) = whole_and_part(g);
            if whole > 0 {
                outputs.push((id.clone(), whole));
            }
            if part > 0.0 {
                parts.push((id.clone(), part));
            }
        }
        Recipe {
            id: recycle_id(&item.id),
            name: self.name.replace("{item}", &item.name),
            inputs: vec![(item.id.clone(), n)],
            outputs,
            parts,
            craft_time: (grams / 1000.0 / self.kg_an_hour * 3600.0 / faster.max(1.0)) as f32,
            required_station: Some(self.station.clone()),
            category: CATEGORY.to_string(),
            description: about.to_string(),
            by_machine: true,
            ..Recipe::default()
        }
    }

    /// The recipe of everything the machine takes, by name, then each kind of scrap's and other form's (a
    /// rod nobody wants any more, `crate::feedstock`), and the one it stands on, which is only the scrap's. `registry` holds the recipes the things are made by; `faster` is how many times quicker
    /// than the real machine it runs.
    pub fn recipes(&self, made: &MadeHow, items: &ItemRegistry, registry: &RecipeRegistry, faster: f64) -> Vec<Recipe> {
        let mut made_by: HashMap<&str, Vec<&Recipe>> = HashMap::new();
        for r in registry.recipes.values().filter(|r| counts(r)) {
            for (id, _) in &r.outputs {
                made_by.entry(id.as_str()).or_default().push(r);
            }
        }
        let mut out: Vec<Recipe> = items
            .items
            .values()
            .filter(|i| i.volume_l <= self.largest_l && !humanity_core::amount::in_grams(&i.id))
            .filter_map(|i| {
                let apart = self.apart(made, items, made_by.get(i.id.as_str()).map_or(&[], Vec::as_slice), i)?;
                Some(self.recipe(i, 1, f64::from(i.mass_kg) * 1000.0, &apart, &self.about, faster))
            })
            .collect();
        out.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));
        let grams = f64::from(self.batch_g);
        let melt = |id: &str| {
            let item = items.items.get(id)?;
            let apart = Apart { parts: Vec::new(), melts: vec![(self.row_of(&item.base_material)?, grams)] };
            Some(self.recipe(item, self.batch_g, grams, &apart, &self.about_scrap, faster))
        };
        let scrap: Vec<Recipe> = self.materials.iter().filter_map(|r| melt(&r.scrap)).collect();
        let form = |i: &&ItemDef| humanity_core::amount::in_grams(&i.id) && made.way_of(i).is_some_and(|w| self.whole.contains(&w.id));
        let mut forms: Vec<Recipe> = items.items.values().filter(form).filter_map(|i| melt(&i.id)).collect();
        forms.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));
        out.extend(forms);
        let any = Recipe {
            id: self.scrap.0.clone(),
            name: self.scrap.1.clone(),
            required_station: Some(self.station.clone()),
            category: CATEGORY.to_string(),
            description: self.about_scrap.clone(),
            one_of: scrap.iter().map(|r| r.id.clone()).collect(),
            one_of_words: self.scrap_words.clone(),
            ..Recipe::default()
        };
        out.extend(scrap);
        out.push(any);
        out
    }

    /// Broken pieces of `item`'s own material, and the share of them the melt loses, for what a printer
    /// mills off a part.
    pub fn scrap_of(&self, item: &ItemDef) -> Option<(&str, f64)> {
        self.row_of(&item.base_material).map(|row| (self.materials[row].scrap.as_str(), self.materials[row].lost))
    }
}

/// Does `r` say what the thing it makes is made of? Not a print (a thing's own weight, which `whole` says
/// already) and not another thing taken apart.
fn counts(r: &Recipe) -> bool {
    !r.takes_apart() && r.category != printing::CATEGORY
}

/// The recipe id of taking an item apart.
pub fn recycle_id(item: &str) -> String {
    format!("recycle_{item}")
}

/// A tool has worn out in `inv`'s hands, and `inv` holds what is left of it: its material as scrap, and the
/// parts still whole. The sentence that says so. A thing the recycler does not take leaves nothing.
pub fn worn_out(data: &DataStore, inv: &mut Inventory, item: &str) -> String {
    let items = data.get::<ItemRegistry>("item_registry");
    let name = |id: &str| items.and_then(|r| r.items.get(id)).map_or_else(|| id.replace('_', " "), |d| d.name.clone());
    let mut said = words::tf("crafting.tool_wore_out", &[("tool", &name(item).to_lowercase())]);
    let left = left_of(data, item);
    if left.is_empty() {
        return said;
    }
    let mut pieces = Vec::new();
    for (id, n) in left {
        inv.add_item(&id, n, crate::inventory::stack_limit(items, &id));
        pieces.push(humanity_core::amount::named(&id, n, &name(&id)));
    }
    said.push(' ');
    said.push_str(&words::tf("recycling.left_of_it", &[("pieces", &words::list_and(&pieces))]));
    said
}

/// What a worn-out `item` leaves: (item, how many or how many grams).
pub fn left_of(data: &DataStore, item: &str) -> Vec<(String, u32)> {
    let tables = (
        data.get::<Recycler>(BOOK_KEY),
        data.get::<MadeHow>(printing::MADE_KEY),
        data.get::<ItemRegistry>("item_registry"),
        data.get::<RecipeRegistry>("recipe_registry"),
    );
    let (Some(book), Some(made), Some(items), Some(recipes)) = tables else { return Vec::new() };
    let Some(def) = items.items.get(item) else { return Vec::new() };
    let made_by: Vec<&Recipe> = recipes.recipes_producing(item).into_iter().filter(|r| counts(r)).collect();
    let Some(apart) = book.apart(made, items, &made_by, def) else { return Vec::new() };
    let scrap = apart.melts.iter().map(|(row, g)| (book.materials[*row].scrap.clone(), whole_and_part(*g).0));
    apart.parts.into_iter().chain(scrap).filter(|(_, n)| *n > 0).collect()
}

#[cfg(test)]
#[path = "recycling_tests.rs"]
mod tests;
