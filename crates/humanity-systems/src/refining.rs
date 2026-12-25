//! Rock and the refinery (docs/design/ore-to-parts.md sections 4.1 and 4.2, 2026-12-22).
//!
//! An asteroid is rock, and `data/asteroids/rock.ron` says what a tonne of each kind holds. This
//! module reads that table and works out from it what the refinery makes of a batch: grams of iron,
//! nickel, water, carbon and sulfur, a trace of copper, platinum and gold, and the slag that is left,
//! which together never weigh more than the rock did. The answers are ordinary [`Recipe`]s, put in the
//! recipe registry beside the ones recipes.csv lists ([`set_pace`]), so the crafting system,
//! the time away, Your home and the Workshop page run and show them like any other.
//!
//! TWO MODES (Settings > Gameplay > Machine speed, [`Pace`]). The amounts are the same in both.
//! Simplified: one setting, everything out, as many times faster than real as
//! `data/gameplay/levels.json` says. Realistic: the machine's real hours, and the light metals
//! (aluminium, titanium, chromium) are a second setting with the long hours their electricity takes.
//! The level changes the RECIPES, so nothing that runs one has to know about it.
//!
//! LESS THAN A GRAM IS KEPT, NOT LOST. Five kilograms of stony rock hold a thousandth of a gram of
//! gold. A recipe's [`Recipe::parts`] are such parts of a whole item; a finished batch puts them in the
//! home's [`Kept`] store, and out comes a gram when a gram is there ([`goods_of`]), the way the garden's
//! basket keeps a part of a radish (`farming::basket`).

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::Mutex;

use humanity_core::hot_reload::data_store::DataStore;
use serde::Deserialize;

use crate::crafting::{Recipe, RecipeRegistry};
use crate::farming::basket::HarvestBasket;
use crate::crafting::losses;
use crate::{feedstock, kits, printing, recycling};

/// The rock table, relative to the data directory.
pub const FILE: &str = "asteroids/rock.ron";
/// How far over a tonne a kind's figures may add, grams: a published table rounds each of them.
const ROUNDING_G: f64 = 1_000.0;
/// DataStore key of the table (`RockBook`).
pub const BOOK_KEY: &str = "rock_book";
/// DataStore key of the parts of a whole item the home's machines have made so far (`Mutex<Kept>`).
pub const KEPT_KEY: &str = "machine_parts_kept";
/// DataStore key of the pace the machines' recipes were worked out for (`Pace`).
pub const PACE_KEY: &str = "machine_pace";
/// DataStore key of how much slag a home keeps (`SlagKept`, Settings > Gameplay > Leftover slag).
pub const SLAG_KEY: &str = "slag_kept";
/// The parts of a whole item kept until they make one, by item: the garden basket's own rule.
pub type Kept = HarvestBasket;

/// A recipe's id and its name.
type Named = (String, String);

/// One kind of rock.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RockKind {
    pub id: String,
    /// The spectral class astronomers give an asteroid of this kind: "S", "C", "M".
    pub class: String,
    /// The word key of its name.
    pub words: String,
    /// The rock as an item, counted in grams.
    pub item: String,
    /// Tonnes in a cubic metre of an asteroid of it.
    pub density_t_m3: f64,
    /// The recipe that takes its metals.
    pub recipe: Named,
    /// The recipe that takes its light metals too, where it holds any.
    #[serde(default)]
    pub light: Option<Named>,
    /// Grams of each element in a tonne.
    pub holds: BTreeMap<String, f64>,
}

impl RockKind {
    /// What an asteroid of this kind and this many metres across weighs, in tonnes.
    pub fn tonnes(&self, diameter_m: f64) -> f64 {
        let d = diameter_m.max(0.0);
        std::f64::consts::PI / 6.0 * d * d * d * self.density_t_m3
    }
}

/// An element the refinery takes, and what it comes out as.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Take {
    pub element: String,
    pub item: String,
    /// Grams of the item one gram of the element makes: hydrogen leaves as water.
    #[serde(default = "one")]
    pub makes: f64,
    /// Grams of the rock's other elements that go into it with each gram: salt is chlorine and its sodium.
    /// Oxygen is not named: what an item needs of it comes out of what the rock frees.
    #[serde(default)]
    pub binds: BTreeMap<String, f64>,
}

/// Grams of `element` left in a tonne once everything that binds it has its share: lye is made of the sodium
/// that salt leaves, and water of the hydrogen that lye leaves. Two that bind each other never settle, which
/// `deep` turns into a number [`RockBook::from_ron`] refuses.
fn left_of(takes: &[&Take], holds: &dyn Fn(&str) -> f64, element: &str, deep: usize) -> f64 {
    let bound = |t: &&Take| Some(t.binds.get(element)? * if deep == 0 { f64::INFINITY } else { left_of(takes, holds, &t.element, deep - 1) });
    holds(element) - takes.iter().filter_map(bound).sum::<f64>()
}

fn one() -> f64 {
    1.0
}

/// The refinery's own rules.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Refinery {
    pub station: String,
    /// The recipe that runs whichever rock is on hand, and what it says it waits for.
    pub any_rock: Named,
    pub any_rock_words: String,
    pub about: String,
    pub about_light: String,
    pub skill: String,
    pub skill_level: u32,
    pub batch_kg: f64,
    pub kg_an_hour: f64,
    pub light_kg_an_hour: f64,
    pub takes: Vec<Take>,
    pub takes_light: Vec<Take>,
    pub slag: String,
    pub slag_oxygen: BTreeMap<String, f64>,
    pub gases: Vec<String>,
}

/// data/asteroids/rock.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RockBook {
    pub kinds: Vec<RockKind>,
    pub refinery: Refinery,
}

/// How a machine that works at a real speed is run: the level of Settings > Gameplay > Machine speed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pace {
    /// This many times faster than the real machine, with one setting that takes everything out.
    Simplified { faster: f32 },
    /// The real machine's hours, setting by setting.
    Realistic,
}

impl Pace {
    /// How many times faster than the real machine.
    pub fn faster(self) -> f64 {
        match self {
            Pace::Simplified { faster } => f64::from(faster),
            Pace::Realistic => 1.0,
        }
    }

    /// The pace a level of data/gameplay/levels.json names, with its number; None for one this
    /// module does not know.
    pub fn from_level(level: &str, value: f32) -> Option<Self> {
        match level {
            "simplified" if value.is_finite() && value >= 1.0 => Some(Pace::Simplified { faster: value }),
            "realistic" => Some(Pace::Realistic),
            _ => None,
        }
    }
}

/// What becomes of a refinery's slag: a level of Settings > Gameplay > Leftover slag.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SlagKept {
    /// The home keeps this many grams for its own printing and building; what comes on top leaves by the
    /// freight door for the district's plant, which sends back the light metals in it.
    Pooled { keep_g: u32 },
    /// All of it stays.
    All,
}

impl SlagKept {
    /// The rule a level of data/gameplay/levels.json names, with its number (kilograms); None for one
    /// this module does not know.
    pub fn from_level(level: &str, value: f32) -> Option<Self> {
        match level {
            "pooled" if value.is_finite() && value >= 0.0 => Some(SlagKept::Pooled { keep_g: (value * 1000.0) as u32 }),
            "kept" => Some(SlagKept::All),
            _ => None,
        }
    }
}

/// What a tonne of rock comes apart into, in grams.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Apart {
    /// (item, grams), the refinery's order.
    pub taken: Vec<(String, f64)>,
    pub slag_g: f64,
    /// Oxygen and nitrogen, to the ship's air.
    pub gas_g: f64,
}

/// What a batch of rock gives besides what its recipe says, once the slag has somewhere to go.
#[derive(Debug, Clone, Default, PartialEq)]
struct Batch {
    /// The light metals the district's plant takes out of its slag and sends back, (item, grams): none
    /// when the refinery took them itself.
    sent_back: Vec<(String, f64)>,
    /// Oxygen it frees to the ship's air, grams: the home's own, and with the plant's.
    oxygen_g: (f64, f64),
}

impl RockBook {
    /// Read and check the file's text: every kind is named once and has a density, nothing holds more
    /// than a tonne in a tonne, and the refinery's sums come out for all of them.
    pub fn from_ron(text: &str) -> Result<Self, String> {
        let book: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        if book.kinds.is_empty() {
            return Err("no kind of rock is listed".to_string());
        }
        let r = &book.refinery;
        if !(r.batch_kg > 0.0 && r.kg_an_hour > 0.0 && r.light_kg_an_hour > 0.0) {
            return Err("the refinery's batch_kg, kg_an_hour and light_kg_an_hour must be above 0".to_string());
        }
        for (i, k) in book.kinds.iter().enumerate() {
            if book.kinds[..i].iter().any(|o| o.id == k.id || o.item == k.item || o.recipe.0 == k.recipe.0) {
                return Err(format!("the rock {:?} shares its id, item or recipe with another kind", k.id));
            }
            if !(k.density_t_m3 > 0.0) {
                return Err(format!("the rock {:?} needs a density above 0", k.id));
            }
            let sum: f64 = k.holds.values().sum();
            if k.holds.values().any(|g| !g.is_finite() || *g < 0.0) || sum > 1_000_000.0 + ROUNDING_G {
                return Err(format!("the rock {:?} holds {sum:.0} g in a tonne", k.id));
            }
            for light in [false, true] {
                for t in book.takes(light) {
                    for e in t.binds.keys().chain([&t.element]) {
                        let g = left_of(&book.takes(light), &|e| k.holds.get(e).copied().unwrap_or(0.0), e, r.takes.len());
                        if !(g.is_finite() && g >= 0.0) {
                            return Err(format!("the rock {:?} does not hold the {e} its {} would need", k.id, t.item));
                        }
                    }
                }
                let a = book.apart(k, light);
                if a.slag_g < 0.0 || a.gas_g < -0.5 {
                    return Err(format!("the rock {:?} does not hold the oxygen its water and slag would need", k.id));
                }
            }
        }
        Ok(book)
    }

    /// Disk first (modding), the copy built into the game when the disk copy is missing or this
    /// version cannot read it.
    pub fn load(data_dir: &std::path::Path) -> Option<Self> {
        match humanity_core::embedded_data::load_text_or_embedded(data_dir, FILE, Self::from_ron) {
            Ok(b) => Some(b),
            Err(e) => {
                log::warn!("{e}; there is no rock to mine and nothing to refine until it is fixed");
                None
            }
        }
    }

    pub fn kind(&self, id: &str) -> Option<&RockKind> {
        self.kinds.iter().find(|k| k.id == id)
    }

    /// What the refinery takes, with the light metals too when `light`.
    fn takes(&self, light: bool) -> Vec<&Take> {
        self.refinery.takes.iter().chain(self.refinery.takes_light.iter().filter(|_| light)).collect()
    }

    /// A tonne of `kind` taken apart, with the light metals too when `light`.
    pub fn apart(&self, kind: &RockKind, light: bool) -> Apart {
        let r = &self.refinery;
        // Rounded figures may name a few grams over the tonne: every one is then that hair smaller.
        let named: f64 = kind.holds.values().sum();
        let fit = (1_000_000.0 / named).min(1.0);
        let holds = |e: &str| kind.holds.get(e).copied().unwrap_or(0.0) * fit;
        let takes = self.takes(light);
        let left = |e: &str| left_of(&takes, &holds, e, takes.len());
        let taken: Vec<(String, f64)> = takes.iter().map(|t| (t.item.clone(), left(&t.element) * t.makes)).filter(|(_, g)| *g > 0.0).collect();
        // What is neither taken nor a gas stays in the slag with the oxygen it is bound to; the rock's
        // own oxygen covers that, the water's and the salts', and the rest of it is freed.
        let left: f64 = kind
            .holds
            .iter()
            .filter(|(e, _)| !r.gases.contains(e) && !takes.iter().any(|t| t.element == **e))
            .map(|(e, _)| left(e) * (1.0 + r.slag_oxygen.get(e).copied().unwrap_or(0.0)))
            .sum();
        let out: f64 = taken.iter().map(|(_, g)| g).sum();
        // Where the table names less than the tonne, what it does not name is in the slag.
        let named = named * fit;
        Apart { taken, slag_g: left + (1_000_000.0 - named), gas_g: named - out - left }
    }

    /// The recipes the refinery runs at `pace`. `grams` is what one of an item weighs: an item counted
    /// in grams is one gram, a lump of sulfur half a kilogram.
    pub fn recipes(&self, pace: Pace, grams: &dyn Fn(&str) -> f64) -> Vec<Recipe> {
        let r = &self.refinery;
        let seconds = |kg_an_hour: f64| r.batch_kg / kg_an_hour * 3600.0;
        let batch = |kind: &RockKind, named: &Named, light: bool, about: &str, craft_time: f64| {
            let a = self.apart(kind, light);
            let share = r.batch_kg / 1000.0;
            let (mut outputs, mut parts) = (Vec::new(), Vec::new());
            for (item, g) in a.taken.iter().map(|(i, g)| (i, *g)).chain([(&r.slag, a.slag_g)]) {
                let n = g * share / grams(item).max(1e-9);
                let (whole, part) = recycling::whole_and_part(n);
                if whole > 0 {
                    outputs.push((item.clone(), whole));
                }
                if part > 0.0 {
                    parts.push((item.clone(), part));
                }
            }
            Recipe {
                id: named.0.clone(),
                name: named.1.clone(),
                inputs: vec![(kind.item.clone(), (r.batch_kg * 1000.0).round() as u32)],
                outputs,
                parts,
                craft_time: craft_time as f32,
                required_station: Some(r.station.clone()),
                skill_required: Some(r.skill.clone()).filter(|s| !s.is_empty()),
                skill_level: r.skill_level,
                category: "refining".to_string(),
                description: about.to_string(),
                ..Recipe::default()
            }
        };
        let mut out = Vec::new();
        for k in &self.kinds {
            match pace {
                Pace::Simplified { faster } => out.push(batch(k, &k.recipe, true, &r.about, seconds(r.kg_an_hour) / f64::from(faster.max(1.0)))),
                Pace::Realistic => {
                    out.push(batch(k, &k.recipe, false, &r.about, seconds(r.kg_an_hour)));
                    if let Some(light) = &k.light {
                        out.push(batch(k, light, true, &r.about_light, seconds(r.kg_an_hour) + seconds(r.light_kg_an_hour)));
                    }
                }
            }
        }
        out.push(Recipe {
            id: r.any_rock.0.clone(),
            name: r.any_rock.1.clone(),
            required_station: Some(r.station.clone()),
            category: "refining".to_string(),
            description: r.about.clone(),
            one_of: self.kinds.iter().map(|k| k.recipe.0.clone()).collect(),
            one_of_words: r.any_rock_words.clone(),
            ..Recipe::default()
        });
        out
    }

    /// The oxygen a tonne of `kind` frees, taken apart as `a`, grams. Nitrogen is a gas of the rock's own: the rest
    /// of what is freed is oxygen.
    fn oxygen_g(&self, kind: &RockKind, a: &Apart) -> f64 {
        let nitrogen: f64 = self.refinery.gases.iter().filter(|g| *g != "O").filter_map(|g| kind.holds.get(g)).sum();
        (a.gas_g - nitrogen).max(0.0)
    }

    /// The rest of what a batch of `recipe` gives; None for a recipe that takes no rock apart.
    fn batch(&self, recipe: &Recipe, light_too: bool) -> Option<Batch> {
        let (kind, light) = self.kinds.iter().find_map(|k| match &k.light {
            _ if k.recipe.0 == recipe.id => Some((k, light_too)),
            Some(l) if l.0 == recipe.id => Some((k, true)),
            _ => None,
        })?;
        let share = self.refinery.batch_kg / 1000.0;
        let (home, all) = (self.apart(kind, light), self.apart(kind, true));
        let oxygen = |a: &Apart| self.oxygen_g(kind, a) * share;
        Some(Batch {
            sent_back: all.taken.iter().filter(|(id, _)| !home.taken.iter().any(|(h, _)| h == id)).map(|(id, g)| (id.clone(), g * share)).collect(),
            oxygen_g: (oxygen(&home), oxygen(&all)),
        })
    }

    /// Put the refinery's recipes for `pace` in the registry. A batch of a setting the new pace does not
    /// have (the light metals' own, back at Simplified) finishes as the kind's ordinary one, so no rock
    /// is ever lost to a changed setting.
    fn put_in(&self, registry: &mut RecipeRegistry, pace: Pace, items: Option<&crate::inventory::ItemRegistry>) {
        registry.work_out(self.recipes(pace, &|id: &str| grams_of(items, id)));
        for k in &self.kinds {
            if let Some(light) = k.light.as_ref().filter(|l| !registry.recipes.contains_key(&l.0)) {
                registry.became.insert(light.0.clone(), k.recipe.0.clone());
            }
        }
    }
}

/// What one of an item weighs, in grams: one, for an item counted in them.
fn grams_of(items: Option<&crate::inventory::ItemRegistry>, id: &str) -> f64 {
    match items.and_then(|r| r.items.get(id)) {
        _ if humanity_core::amount::in_grams(id) => 1.0,
        Some(d) => f64::from(d.mass_kg) * 1000.0,
        None => 1000.0,
    }
}

/// The kind of rock `kind`, and what the refinery makes of `grams` of it at the pace in play: how many
/// of each item, in its own order, the slag last. None for a kind the table does not have.
pub fn makes_of<'a>(data: &'a DataStore, kind: &str, grams: f64) -> Option<(&'a RockKind, Vec<(String, f64)>)> {
    let book = data.get::<RockBook>(BOOK_KEY)?;
    let kind = book.kind(kind)?;
    let a = book.apart(kind, !matches!(pace(data), Some(Pace::Realistic)));
    let items = data.get::<crate::inventory::ItemRegistry>("item_registry");
    let all = a.taken.into_iter().chain([(book.refinery.slag.clone(), a.slag_g)]);
    Some((kind, all.map(|(id, g)| (id.clone(), g * grams / 1e6 / grams_of(items, &id).max(1e-9))).collect()))
}

/// Where the asteroids a new world starts with are listed, under data/.
pub const BELT_FILE: &str = "asteroids/belt.ron";

/// The asteroids a NEW world starts with (data/asteroids/belt.ron, disk first, else the copy built
/// into the exe; ship homes increment 6 moved them there from lib.rs's startup, so a server's
/// fresh save starts with the same belt). None at all when neither copy reads, which is logged:
/// the world then has nothing to mine, and everything else goes on. Each says which kind of rock it is
/// (data/asteroids/rock.ron) and how many metres across; its tonnes follow from the kind's density.
pub fn asteroid_belt(data_dir: &std::path::Path) -> Vec<humanity_core::ecs::components::AsteroidBody> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Row {
        id: String,
        name: String,
        kind: String,
        diameter_m: f64,
        position: [f32; 3],
    }
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Belt {
        asteroids: Vec<Row>,
    }
    let Some(book) = RockBook::load(data_dir) else { return Vec::new() };
    humanity_core::embedded_data::load_data_or_embedded(data_dir, BELT_FILE, |bytes| {
        let belt: Belt = humanity_core::data_parse::parse_ron(bytes)?;
        let mut ids = std::collections::HashSet::new();
        if let Some(a) = belt.asteroids.iter().find(|a| a.id.trim().is_empty() || !ids.insert(a.id.as_str())) {
            return Err(format!("the asteroid '{}' has an empty or repeated id", a.name));
        }
        belt.asteroids
            .into_iter()
            .map(|a| {
                let kind = book.kind(&a.kind).ok_or_else(|| format!("the asteroid '{}' is made of '{}', which asteroids/rock.ron does not have", a.name, a.kind))?;
                let rock_t = kind.tonnes(a.diameter_m);
                Ok(humanity_core::ecs::components::AsteroidBody { id: a.id, name: a.name, kind: a.kind, diameter_m: a.diameter_m, rock_t, position: a.position })
            })
            .collect()
    })
    .unwrap_or_else(|e| {
        log::warn!("{e}; a new world starts with no asteroids to mine");
        Vec::new()
    })
}

/// Put the rock table, the printers' two (`crate::printing`), the rolling mill's (`crate::feedstock`), the
/// recycler's (`crate::recycling`) and the workbench's (`crate::kits`) in the store, and what they make (at
/// the machines' real pace) in the recipe registry; and beside them where a recipe's lost weight goes
/// (`crafting::losses`). The items and the recipes must be loaded first. Run where the registries load;
/// `set_pace` then follows the person's level.
pub fn load_into(data: &mut DataStore, data_dir: &std::path::Path) {
    if let Some(book) = RockBook::load(data_dir) {
        data.insert(BOOK_KEY, book);
    }
    if let Some(book) = printing::PrintBook::load(data_dir) {
        data.insert(printing::BOOK_KEY, book);
    }
    if let Some(forms) = feedstock::Forms::load(data_dir) {
        data.insert(feedstock::BOOK_KEY, forms);
    }
    if let Some(book) = recycling::Recycler::load(data_dir) {
        data.insert(recycling::BOOK_KEY, book);
    }
    if let Some(book) = kits::Kits::load(data_dir) {
        data.insert(kits::BOOK_KEY, book);
    }
    data.insert(losses::KEY, losses::Losses::load(data_dir));
    if let Some(made) = printing::MadeHow::load(data_dir) {
        if let Some(mut items) = data.get::<crate::inventory::ItemRegistry>("item_registry").cloned() {
            for item in items.items.values_mut() {
                item.made = made.way_of(item).map(|w| w.words.clone()).unwrap_or_default();
            }
            data.insert("item_registry", items);
        }
        data.insert(printing::MADE_KEY, made);
    }
    set_pace(data, Pace::Realistic);
}

/// The pace the machines' recipes are at now; None before they are loaded.
pub fn pace(data: &DataStore) -> Option<Pace> {
    data.get::<Pace>(PACE_KEY).copied()
}

/// Whether machines work as they really do: the real hours, and beads only by pipe.
pub fn at_the_real_speed(data: &DataStore) -> bool {
    matches!(pace(data), Some(Pace::Realistic))
}

/// Work the refinery's, the workbench's, the printers', the rolling mill's and the recycler's recipes out anew
/// for `pace`, and have what a person makes ask for the form it wants at the real one. Nothing without a recipe registry.
pub fn set_pace(data: &mut DataStore, pace: Pace) {
    let Some(mut registry) = data.get::<RecipeRegistry>("recipe_registry").cloned() else { return };
    let items = data.get::<crate::inventory::ItemRegistry>("item_registry");
    registry.forget_worked_out();
    if let Some(book) = data.get::<RockBook>(BOOK_KEY) {
        book.put_in(&mut registry, pace, items);
    }
    let tables = (data.get::<printing::PrintBook>(printing::BOOK_KEY), data.get::<printing::MadeHow>(printing::MADE_KEY), items);
    let recycler = data.get::<recycling::Recycler>(recycling::BOOK_KEY);
    // Before the forms, which ask for a kit's printed parts.
    if let (Some(book), (_, Some(made), Some(items))) = (data.get::<kits::Kits>(kits::BOOK_KEY), tables) {
        let together = book.recipes(made, items, &registry);
        registry.work_out(together);
    }
    if let (Some(forms), Some(items)) = (data.get::<feedstock::Forms>(feedstock::BOOK_KEY), items) {
        if pace == Pace::Realistic {
            registry.ask_for(|r| forms.asked(r, items));
        }
        registry.work_out(forms.recipes(items, pace, recycler));
    }
    if let (Some(book), Some(made), Some(items)) = tables {
        registry.work_out(book.recipes(made, items, pace, recycler));
        book.take_on(&mut registry, items, pace);
    }
    if let (Some(book), (_, Some(made), Some(items))) = (recycler, tables) {
        let taken_apart = book.recipes(made, items, &registry, pace.faster());
        registry.work_out(taken_apart);
    }
    data.insert("recipe_registry", registry);
    data.insert(PACE_KEY, pace);
}

/// A finished recipe as what it really hands over: its whole goods, and a whole one more of anything
/// whose kept parts have come to one. The parts still short of one stay in the home's [`Kept`] store.
/// The recipe itself, untouched, for one that makes only whole things.
///
/// ROCK gives two things more. The oxygen it was bound to goes to the ship's air. And where the home has
/// all the slag it keeps (`at_home` says how many of an item are in its storage), this batch's leaves by
/// the freight door for the district's plant, and the light metals still in it come back (`SlagKept`).
pub fn goods_of<'a>(data: &DataStore, recipe: &'a Recipe, at_home: impl Fn(&str) -> u32) -> Cow<'a, Recipe> {
    let mut full = Cow::Borrowed(recipe);
    let light_too = !at_the_real_speed(data);
    if let Some((book, batch)) = data.get::<RockBook>(BOOK_KEY).and_then(|b| Some((b, b.batch(recipe, light_too)?))) {
        let slag = &book.refinery.slag;
        let pooled = matches!(data.get::<SlagKept>(SLAG_KEY), Some(SlagKept::Pooled { keep_g }) if at_home(slag) >= *keep_g);
        crate::ship_air::free_oxygen(data, if pooled { batch.oxygen_g.1 } else { batch.oxygen_g.0 });
        if pooled {
            let r = full.to_mut();
            r.outputs.retain(|(id, _)| id != slag);
            r.parts.retain(|(id, _)| id != slag);
            let items = data.get::<crate::inventory::ItemRegistry>("item_registry");
            r.parts.extend(batch.sent_back.into_iter().map(|(id, g)| { let n = g / grams_of(items, &id).max(1e-9); (id, n) }));
        }
    }
    if full.parts.is_empty() {
        return full;
    }
    let Some(Ok(mut kept)) = data.get::<Mutex<Kept>>(KEPT_KEY).map(|m| m.lock()) else { return full };
    let parts = full.parts.clone();
    let full = full.to_mut();
    for (item, part) in &parts {
        let whole = kept.add(item, *part);
        if whole > 0 {
            match full.outputs.iter_mut().find(|(id, _)| id == item) {
                Some((_, n)) => *n += whole,
                None => full.outputs.push((item.clone(), whole)),
            }
        }
    }
    Cow::Owned(std::mem::take(full))
}

/// What the district's plant takes out of `tonnes` of `kind`, light metals and all: everything but the slag, which
/// stays there. How many of each item, the parts of one as well.
fn plant_takes(data: &DataStore, kind: &RockKind, tonnes: f64) -> Vec<(String, f64)> {
    let Some(book) = data.get::<RockBook>(BOOK_KEY) else { return Vec::new() };
    let items = data.get::<crate::inventory::ItemRegistry>("item_registry");
    book.apart(kind, true).taken.into_iter().map(|(id, g)| { let n = g * tonnes / grams_of(items, &id).max(1e-9); (id, n) }).collect()
}

/// The same in whole items, worked out only.
pub fn plant_would_make(data: &DataStore, kind: &RockKind, tonnes: f64) -> Vec<(String, u32)> {
    plant_takes(data, kind, tonnes).into_iter().map(|(id, n)| (id, n as u32)).filter(|(_, n)| *n > 0).collect()
}

/// The district's plant takes `tonnes` of `kind` apart for a home (`crate::hauler`): what the home gets, in whole
/// items, the parts short of one kept with its own refinery's. The oxygen goes to the ship's air.
pub fn plant_makes(data: &DataStore, kind: &RockKind, tonnes: f64) -> Vec<(String, u32)> {
    if let Some(book) = data.get::<RockBook>(BOOK_KEY) {
        crate::ship_air::free_oxygen(data, book.oxygen_g(kind, &book.apart(kind, true)) * tonnes);
    }
    let Some(Ok(mut kept)) = data.get::<Mutex<Kept>>(KEPT_KEY).map(|m| m.lock()) else { return plant_would_make(data, kind, tonnes) };
    plant_takes(data, kind, tonnes).into_iter().map(|(id, n)| { let whole = kept.add(&id, n); (id, whole) }).filter(|(_, n)| *n > 0).collect()
}

/// The parts of whole items kept, for the save.
pub fn kept(data: &DataStore) -> Kept {
    data.get::<Mutex<Kept>>(KEPT_KEY).and_then(|m| m.lock().ok().map(|k| k.clone())).unwrap_or_default()
}

/// Put back the parts a save carried.
pub fn set_kept(data: &DataStore, saved: Kept) {
    if let Some(Ok(mut k)) = data.get::<Mutex<Kept>>(KEPT_KEY).map(|m| m.lock()) {
        *k = saved;
    }
}

#[cfg(test)]
#[path = "refining_tests.rs"]
mod tests;
