//! Grow machines (2026-09-26): which machines grow food, what each one grows,
//! and how much food that is a day, computed from its crops instead of typed
//! into `data/machines/home.ron`.
//!
//! Until this rung every grow machine carried a hand-typed food stat such as
//! `(kind: "food", value: "+120 kcal/d")`, and once the farming model began
//! weighing real harvests the two disagreed: the potato bed's "+120" is about
//! twice its cited yield, the 5.76 m2 grain field's "+3100" about sixty times.
//! The typed figures are gone; the card, the construction editor, the garden
//! overview and the Home page all show the figure computed here.
//!
//! **A grow machine** is one a grow medium in `data/garden/grow_media.ron`
//! matches: the same test the engine uses when it publishes the plots the
//! farming system grows in (`engine::home_meshes::publish_grow_plots`).
//!
//! **What it grows** is what the shipped home actually plants in it, the
//! perpetual showcase (`data/world/showcase.ron`, sown by
//! `engine::ipc::auto_seed_showcase`), so the card agrees with the harvest the
//! player gets:
//! - a tower (`aeroponic_tower_<config>`) fills every cup of its config in
//!   `data/towers/aeroponic_configs.ron`, cycling the config's plantings
//!   (`tower_cup_crops`, the one rule both use);
//! - a bed, tray, rack or field sows the showcase's crop for its type in every
//!   plot, or, for a type the showcase does not name, the medium's
//!   `default_crop` (what its Plant button sows). The showcase comes first
//!   because it names a crop per machine TYPE, where the medium's default is
//!   one crop for a whole medium (every `_field` would be wheat, the legume
//!   field included).
//!
//! The showcase's per-INSTANCE tower override (`ntower_0`, the strawberry hero
//! tower for the landing-page screenshot) is not a design choice, so the
//! figures here are per machine type, and every screen that shows one agrees.
//!
//! A machine with no crop the model can count (the aquaponic tank: fish are
//! not in plants.csv) has no computed figure; its typed figure stays, marked
//! as an estimate, and a test holds every other grow machine to having none.
//!
//! **The figure** is `self_sufficiency::food_supply_kcal_per_day` over the
//! machine's plots: each plot's plants at the crop's plants.csv spacing x the
//! cited per-plant yield x the harvest item's items.csv mass, once every
//! `growth_days`, cropped back to back. One plot's floor is the footprint over
//! the medium's `plots` (the whole footprint per shelf when `stacked`), the
//! same split the engine publishes.
//!
//! Feature-neutral (serde, ron and the farming, inventory and self-sufficiency
//! data), so `load_home` fills it in under every feature set.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use serde::Deserialize;

use humanity_ship::machines::{GrownFood, MachineHome};
use crate::farming::PlantRegistry;
use crate::inventory::ItemRegistry;
use crate::self_sufficiency::{crop_is_tabulated, food_supply_kcal_per_day, CropNutrition};

// ─────────────────────────────────────────────────────────────────────────────
// Grow media (moved here from gui/loaders.rs so this model can use them under
// every feature set; `crate::gui` re-exports them unchanged).
// ─────────────────────────────────────────────────────────────────────────────

/// One control in a grow medium's edit form (rendered top-to-bottom in the modal).
#[derive(Debug, Clone, Deserialize)]
pub enum GrowControl {
    /// A 0..1 slider stored under `key` (water / nutrient / humidity / ...).
    Slider { key: String, label: String },
    /// A free-text field for the primary crop / species / fish.
    Crop { label: String, hint: String },
    /// A checkbox stored under `key`.
    Toggle { key: String, label: String },
}

/// A grow MEDIUM: a way crops are grown (aeroponic, soil bed, field, ...), matched to a
/// garden machine by id, with the controls its edit modal shows. Data-driven from
/// `data/garden/grow_media.ron` so plot-types are added without code (infinite-of-X).
#[derive(Debug, Clone, Deserialize)]
pub struct GrowMedium {
    pub id: String,
    #[serde(default)]
    pub match_prefix: Option<String>,
    #[serde(default)]
    pub match_suffix: Option<String>,
    #[serde(default)]
    pub match_exact: Option<String>,
    pub label: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub show_slots: bool,
    /// Plant id (data/plants.csv) the bed/tray/field Plant button sows when the
    /// user hasn't typed a crop into the edit modal (v0.738 grain loop).
    #[serde(default)]
    pub default_crop: Option<String>,
    /// How many plots a machine of this medium is divided into, one crop in
    /// each (2026-09-26; 0 or absent is 1). A plot's floor is the machine's
    /// footprint over this; towers ignore it (a cup is one plant).
    #[serde(default)]
    pub plots: u32,
    /// The plots are shelves one above another (a mushroom rack), each with
    /// the whole footprint.
    #[serde(default)]
    pub stacked: bool,
    /// Its machines are boards round soil, a bed, a tray or a field (2026-12-22): drawn with the soil
    /// showing inside them, and what a garden plan may stand on a plot.
    #[serde(default)]
    pub soil: bool,
    /// How many of a machine's places Your home draws across in its tile strip (2026-12-18, the
    /// dashboard): a tower's cups ten to a ring, a rack's shelves one above another (1). 0 or
    /// absent: as many as fit.
    #[serde(default)]
    pub place_columns: u32,
    /// Every machine of this medium grows inside its own enclosure (a
    /// mushroom rack's fruiting tent, 2026-09-26): its own small air, which
    /// farming::humidity keeps as a room of its own inside the room the
    /// machine stands in. None = the machine grows in the room's air.
    #[serde(default)]
    pub enclosure: Option<Enclosure>,
    /// What a seed from the backpack may be sown into a machine of this
    /// medium (2026-10-12, first-hour audit F11, farming::sowing): green
    /// plants (the default), a mushroom's spawn, or nothing at all.
    #[serde(default)]
    pub takes: Takes,
    #[serde(default)]
    pub controls: Vec<GrowControl>,
}

/// What a grow medium takes from the backpack (`GrowMedium::takes`). A
/// seed's own kind comes from plants.csv: a species that `needs_light` is a
/// green plant, one that does not is a fungus (farming::sowing::seed_takes).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
pub enum Takes {
    /// Seeds, seed potatoes, sets: every green plant in plants.csv.
    #[default]
    Plants,
    /// A mushroom's spawn, and nothing green: a rack's shelves stand in the
    /// dark of its fruiting tent.
    Fungi,
    /// No seed at all: an aquaponic tank grows fish.
    NoSeeds,
}

/// A grow machine's enclosure (`GrowMedium::enclosure`): a fruiting tent
/// wrapped around a mushroom rack. Its box, centred on the machine, the
/// substrate inside it, whose breath sets how much fresh air it must be given
/// (data/garden/humidity.ron, THE FRUITING TENT), and how its cover is made.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Enclosure {
    /// Width (x), height (y) and depth (z), metres.
    pub size: (f32, f32, f32),
    /// Kilograms of fruiting substrate inside it.
    pub substrate_kg: f32,
    /// The cover drawn round the machine (`engine::fruiting_tent`, 2026-11-13).
    pub cover: Cover,
}

/// How an enclosure's cover is made, for drawing it (the fitted cover, 2026-11-13,
/// `engine::fruiting_tent`): the sheet, its welded seams, how it drapes on the frame it is
/// pulled over, its zippered door and the ports cut in it. Lengths in metres. The references
/// are beside the shipped cover in data/garden/grow_media.ron.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Cover {
    /// The sheet.
    pub film: Film,
    /// Width of a welded seam's doubled band (half of it either side of a corner; a hem is
    /// half as wide again), and its opacity seen face-on.
    pub seam_m: f32,
    pub seam_alpha: f32,
    /// How far a side panel bows in between the frame's supports (its corner seams, its
    /// shelves, its hem and top seam), and how far the top sags in the middle.
    pub sag_m: f32,
    pub top_sag_m: f32,
    /// The fold lines the cover keeps from the packet it was shipped in: their depth, their
    /// spacing and their width.
    pub crease_m: f32,
    pub crease_pitch_m: f32,
    pub crease_width_m: f32,
    /// How much of the sheet a fold line's middle hides that the sheet beside it does not
    /// (0 to 1): PVC whitens where it was creased.
    pub crease_white: f32,
    /// The zippered door.
    pub door: CoverDoor,
    /// The holes in it: a vent sleeve, a grommet for tubing.
    pub ports: Vec<CoverPort>,
    /// Colour (linear) of the zipper tapes, the ties and the grommet.
    pub fittings_color: [f32; 3],
}

/// A cover's sheet: its colour (linear), its opacity seen face-on (more at a slant), its
/// roughness, and the share of the light falling on its far side it passes on, scattered.
/// Since 2026-11-13 also the share of a lamp's light that gets through it at all, face-on (the
/// shadow it casts: the scattered share plus what goes straight through), and how wide the
/// scattered light spreads, as the tangent of the half-angle of its cone (what makes what is
/// behind the sheet blur more the further behind it is). transmission / light_transmittance is
/// the sheet's HAZE, the scattered share of what gets through, which is how much of the view
/// through it is blurred (renderer/shadow_transmit.rs, renderer/film_blur.rs). `blur_reach_m` is
/// the farthest behind the sheet its blur looks: the cover's own depth, past which a sheet sees its
/// cover's far side (another milky sheet), not the room.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Film {
    pub color: [f32; 3],
    pub alpha: f32,
    pub roughness: f32,
    pub transmission: f32,
    pub light_transmittance: f32,
    pub scatter_spread: f32,
    pub blur_reach_m: f32,
}

/// A cover's door: the panel between two zips up a side face, hanging from the top seam, that
/// rolls up to the top and is tied there while someone tends what is inside.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct CoverDoor {
    /// Which side face it is in (the machine's front is +z).
    pub face: CoverFace,
    /// How far each zip runs in from its corner seam, and the zip tape's width.
    pub zip_inset_m: f32,
    pub zip_width_m: f32,
    /// The rolled door: the radius of the roll's loose core and how much each turn adds.
    pub roll_core_m: f32,
    pub roll_layer_m: f32,
    /// Seconds to roll it all the way up (or down).
    pub roll_s: f32,
    /// How near the machine, metres, someone with its card open must stand for it to roll up.
    pub tend_reach_m: f32,
    /// The ties that hold it rolled: how many, their width, and the length one hangs while
    /// the door is down.
    pub ties: u32,
    pub tie_width_m: f32,
    pub tie_m: f32,
}

/// A face of a cover's box, seen from outside; the machine's front is +z.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
pub enum CoverFace {
    #[default]
    Front,
    Back,
    Left,
    Right,
    Top,
}

/// A hole in a cover and what is fitted to it.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct CoverPort {
    pub kind: PortKind,
    pub face: CoverFace,
    /// Where on the face: across (0 at its left seen from outside, 1 at its right) and up
    /// (0 at the floor, 1 at the top; on the top face, 0 at its front edge, 1 at its back).
    pub at: (f32, f32),
    /// The hole's radius, and how long the sleeve or the tubing out of it is.
    pub radius_m: f32,
    pub length_m: f32,
}

/// What is fitted to a cover's hole.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
pub enum PortKind {
    /// A tube of the film welded round the hole on a patch, gathered and tied at its end
    /// until a duct is pushed into it.
    #[default]
    Sleeve,
    /// An opaque ring round a small hole, tubing coming out of it.
    Grommet,
}

impl GrowMedium {
    /// Does this medium apply to the given machine id? (exact, then prefix, then suffix.)
    pub fn matches(&self, machine_id: &str) -> bool {
        self.match_exact.as_deref() == Some(machine_id)
            || self.match_prefix.as_deref().is_some_and(|p| machine_id.starts_with(p))
            || self.match_suffix.as_deref().is_some_and(|s| machine_id.ends_with(s))
    }
}

/// Load the grow-media registry (data/garden/grow_media.ron), the built-in copy
/// when the data folder's is missing or this version cannot read it (BUG-163).
/// Empty only when neither loads.
pub fn load_grow_media(data_dir: &Path) -> Vec<GrowMedium> {
    #[derive(Deserialize)]
    struct File {
        media: Vec<GrowMedium>,
    }
    match humanity_core::embedded_data::load_data_or_embedded(data_dir, "garden/grow_media.ron", humanity_core::data_parse::parse_ron::<File>) {
        Ok(f) => f.media,
        Err(e) => {
            log::warn!("{e}; no grow media");
            Vec::new()
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// What the shipped home plants (the perpetual showcase).
// ─────────────────────────────────────────────────────────────────────────────

/// data/world/showcase.ron (v0.863 perpetual showcase; moved here from
/// engine::ipc so the food model reads the same crops the showcase sows).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ShowcaseCfg {
    pub enabled: bool,
    /// Machine TYPE id -> the plants.csv crop sown in every plot of it.
    #[serde(default)]
    pub bed_crops: HashMap<String, String>,
    /// Tower INSTANCE id -> one crop for all its cups (the screenshot hero).
    #[serde(default)]
    pub tower_overrides: HashMap<String, String>,
}

/// Read data/world/showcase.ron, or the copy built into the exe when it is absent or does not read.
pub fn load_showcase(data_dir: &Path) -> Option<ShowcaseCfg> {
    humanity_core::embedded_data::load_data_or_embedded(data_dir, "world/showcase.ron", humanity_core::data_parse::parse_ron).ok()
}

/// The crop in each of a tower's `cups` cups: `plants` cycled until every cup
/// is full, the way the showcase fills a tower. Empty when `plants` is.
pub fn tower_cup_crops(plants: &[String], cups: u32) -> Vec<String> {
    if plants.is_empty() {
        return Vec::new();
    }
    (0..cups as usize).map(|i| plants[i % plants.len()].clone()).collect()
}

/// The part of one tower config (data/towers/aeroponic_configs.ron) this model
/// needs: its id, its cups and the crops it plants. The GUI's `TowerConfig`
/// reads the same entries whole; serde skips the fields not named here.
#[derive(Debug, Clone, Deserialize)]
struct TowerCups {
    #[serde(default)]
    id: String,
    #[serde(default)]
    slots: u32,
    #[serde(default)]
    plantings: Vec<TowerCupPlanting>,
}

#[derive(Debug, Clone, Deserialize)]
struct TowerCupPlanting {
    #[serde(default)]
    plant: String,
}

fn load_tower_cups(data_dir: &Path) -> Vec<TowerCups> {
    #[derive(Deserialize)]
    struct File {
        #[serde(default)]
        towers: Vec<TowerCups>,
    }
    humanity_core::embedded_data::load_data_or_embedded(data_dir, "towers/aeroponic_configs.ron", humanity_core::data_parse::parse_ron::<File>)
        .map(|f| f.towers)
        .unwrap_or_default()
}

// ─────────────────────────────────────────────────────────────────────────────
// The computed figure.
// ─────────────────────────────────────────────────────────────────────────────

/// What one grow machine type grows: `food_supply_kcal_per_day` plots
/// (crop, one plot's floor in m2 or `None` for a single plant, how many), and
/// what it grows in the person's words for the card ("Potato", "50 cups").
#[derive(Debug, Clone, PartialEq)]
pub struct GrowPlan {
    pub plots: Vec<(String, Option<f32>, f32)>,
    pub grows: String,
}

// A grow machine type's computed food (`GrownFood`) and its card text (`food_value`) are
// `machines`', beside the `MachineHome::grown` that holds them, since the crate split's rung 0.


/// Everything the figure is computed from, loaded once per home load.
pub struct GrowFoodModel {
    pub media: Vec<GrowMedium>,
    pub showcase: ShowcaseCfg,
    towers: Vec<TowerCups>,
    nutrition: CropNutrition,
    plants: PlantRegistry,
    items: ItemRegistry,
}

impl GrowFoodModel {
    /// Load from a data directory (the disk copy first, the embedded one for
    /// the files that have it). `None` when the crop nutrition table or either
    /// registry is missing: then no figure can be computed at all.
    pub fn load(data_dir: &Path) -> Option<Self> {
        let nutrition = CropNutrition::load(&data_dir.join("food").join("crop_nutrition.ron")).ok()?;
        // The same rule the game's registries load by (BUG-163).
        let plants = humanity_core::embedded_data::load_data_or_embedded(data_dir, "plants.csv", PlantRegistry::from_csv).ok()?;
        let items = humanity_core::embedded_data::load_data_or_embedded(data_dir, "items.csv", ItemRegistry::from_csv).ok()?;
        Some(Self {
            media: load_grow_media(data_dir),
            showcase: load_showcase(data_dir).unwrap_or_default(),
            towers: load_tower_cups(data_dir),
            nutrition,
            plants,
            items,
        })
    }

    /// Every plant there is.
    pub fn plants(&self) -> &PlantRegistry {
        &self.plants
    }

    /// The places a machine of type `machine` grows a crop in, in order, each with the crop its own
    /// design puts there, if it has one: a tower's cups, a bed's plots, a rack's shelves. None for a
    /// machine nothing grows in.
    pub fn places(&self, machine: &str) -> Vec<Option<String>> {
        let Some(medium) = self.media.iter().find(|m| m.matches(machine)) else { return Vec::new() };
        match machine.strip_prefix("aeroponic_tower_").and_then(|k| self.towers.iter().find(|t| t.id == k)) {
            Some(t) => {
                let plants: Vec<String> = t.plantings.iter().map(|p| p.plant.clone()).collect();
                tower_cup_crops(&plants, t.slots.max(1)).into_iter().map(Some).collect()
            }
            None => vec![None; medium.plots.max(1) as usize],
        }
    }

    /// What a machine of type `machine` with footprint `size` (the catalog's
    /// w, h, d in m) grows. `None` for a machine no grow medium matches, or a
    /// grow machine with no tower config and no crop named for it.
    pub fn plan(&self, machine: &str, size: (f32, f32, f32)) -> Option<GrowPlan> {
        let medium = self.media.iter().find(|m| m.matches(machine))?;
        let tower = machine.strip_prefix("aeroponic_tower_").and_then(|k| self.towers.iter().find(|t| t.id == k));
        if let Some(t) = tower {
            let plants: Vec<String> = t.plantings.iter().map(|p| p.plant.clone()).collect();
            let cups = tower_cup_crops(&plants, t.slots.max(1));
            if cups.is_empty() {
                return None;
            }
            let mut per_crop: BTreeMap<String, f32> = BTreeMap::new();
            for c in &cups {
                *per_crop.entry(c.clone()).or_insert(0.0) += 1.0;
            }
            let grows = crate::words::tn("your_home.unit_cups", cups.len() as i64, &[]);
            return Some(GrowPlan { plots: per_crop.into_iter().map(|(c, n)| (c, None, n)).collect(), grows });
        }
        let crop = self.showcase.bed_crops.get(machine).cloned().or_else(|| medium.default_crop.clone())?;
        let n = medium.plots.max(1);
        let footprint = (size.0 * size.2).max(0.0);
        let per_plot = if medium.stacked { footprint } else { footprint / n as f32 };
        let grows = self.plants.get(&crop).map_or_else(|| crop.replace('_', " "), |p| p.name.clone());
        Some(GrowPlan { plots: vec![(crop.clone(), Some(per_plot), n as f32)], grows })
    }

    /// The machine type's computed food, or `None` when it is not a grow
    /// machine, grows nothing named, or grows only crops the model cannot
    /// count (no crop_nutrition entry, no plants.csv row or no growth days).
    pub fn grown(&self, machine: &str, size: (f32, f32, f32)) -> Option<GrownFood> {
        let plan = self.plan(machine, size)?;
        if !plan.plots.iter().any(|(c, _, _)| crop_is_tabulated(c, &self.nutrition, &self.plants)) {
            return None;
        }
        let kcal_per_day = food_supply_kcal_per_day(&plan.plots, &self.nutrition, &self.plants, &self.items);
        Some(GrownFood { kcal_per_day, grows: plan.grows })
    }
}

/// THE way to load a home above the ship (the engine, the GUI, the simulation and their tests):
/// `MachineHome::load` (the file and its ship machines merged), then each grow machine type's
/// food a day computed from its crops into `grown` (`grown_food`). `MachineHome::load` filled it
/// itself until the crate split's rung 0, which made the ship reach up into the simulation; the
/// test `nothing_above_the_ship_loads_a_home_without_its_food` holds every caller to this one.
pub fn load_home(path: &Path) -> Option<MachineHome> {
    let mut h = MachineHome::load(path)?;
    // The home file sits in <data>/machines/, so its data dir is two up.
    if let Some(data_dir) = path.parent().and_then(|p| p.parent()) {
        h.grown = grown_food(&h, data_dir);
    }
    Some(h)
}

/// Every grow machine type in `home`'s catalog with a computed figure, keyed
/// by type id. Empty when the model's data cannot be loaded from `data_dir`.
pub fn grown_food(home: &MachineHome, data_dir: &Path) -> BTreeMap<String, GrownFood> {
    let Some(model) = GrowFoodModel::load(data_dir) else {
        return BTreeMap::new();
    };
    home.catalog
        .iter()
        .filter_map(|(id, def)| model.grown(id, def.size).map(|g| (id.clone(), g)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_ship::machines::food_value;

    fn data_dir() -> std::path::PathBuf {
        Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    fn home(file: &str) -> MachineHome {
        load_home(&data_dir().join("machines").join(file)).unwrap_or_else(|| panic!("{file} loads"))
    }

    /// Prints each grow machine type's computed food for every household (the acre's two and the
    /// one-person homestead's), and its total,
    /// for keeping the numbers quoted in data comments and docs current:
    /// `cargo test --features native --lib -- --ignored --nocapture print_grown_food`.
    #[test]
    #[ignore = "a table for doc upkeep, not a check"]
    fn print_grown_food_per_machine() {
        for file in ["home.ron", "home_solo.ron", "home_cell.ron"] {
            let h = home(file);
            println!("{file}: {:.1} kcal/d grown", h.grown_kcal_per_day());
            for (id, g) in grown_food(&h, &data_dir()) {
                println!("  {id:<34} {:>8.1} kcal/d  ({})", g.kcal_per_day, g.grows);
            }
        }
    }

    /// A HOSPITAL BED GROWS NO FOOD (BUG-573, 2026-12-20). The soil bed's medium in
    /// data/garden/grow_media.ron matched every machine whose id ends in "_bed", so the catalog's
    /// hospital bed grew a potato bed's food, and a household that placed one would have counted
    /// it as food; the field's medium matched every id ending in "_field" the same way. No
    /// household counts a hospital bed (its food in each shipped household is none), and every
    /// catalog type the food model counts is one the catalog files under "Food".
    ///
    /// Seen red 2026-12-20 with the "_bed" suffix: "assertion `left == right` failed: a hospital bed grows food, left: Some((61.48707, "potato")), right: None".
    #[test]
    fn a_hospital_bed_grows_no_food() {
        let model = GrowFoodModel::load(&data_dir()).expect("the food model's data loads");
        let defs = humanity_ship::machines::catalog::MachineCatalog::load(Some(&data_dir().join("machines"))).defs();
        let bed = defs.get("hospital_bed").expect("the catalog's hospital bed");
        let grown = model.grown("hospital_bed", bed.size).map(|g| (g.kcal_per_day, g.grows));
        assert_eq!(grown, None, "a hospital bed grows food");
        for file in ["home.ron", "home_solo.ron", "home_cell.ron"] {
            let h = home(file);
            assert!(!h.grown.contains_key("hospital_bed"), "{file} counts a hospital bed's food: {:?}", h.grown.get("hospital_bed"));
        }
        for (id, def) in &defs {
            if let Some(g) = model.grown(id, def.size) {
                assert_eq!(def.category, "Food", "{id}, filed under {}, grows {:.1} kcal/d", def.category, g.kcal_per_day);
            }
        }
    }

    /// No grow machine in either shipped home carries a typed food figure the
    /// model can compute: the figure on its card is the computed one, so a
    /// typed one would only be a second, disagreeing number in the data.
    ///
    /// Seen red by putting `(kind: "food", value: "+120 kcal/d", status:
    /// "ok")` back on home_solo.ron's grow_bed: "home_solo.ron:
    /// grow_bed carries a typed food figure (+120 kcal/d)".
    #[test]
    fn no_grow_machine_carries_a_typed_food_figure_the_model_computes() {
        let model = GrowFoodModel::load(&data_dir()).expect("the food model loads");
        let mut bad = Vec::new();
        let mut computed = 0;
        for file in ["home.ron", "home_solo.ron"] {
            let h = home(file);
            for (id, def) in &h.catalog {
                if model.grown(id, def.size).is_none() {
                    continue;
                }
                computed += 1;
                for s in def.stats.iter().filter(|s| s.kind == "food") {
                    bad.push(format!("{file}: {id} carries a typed food figure ({})", s.value));
                }
            }
        }
        // 10 computable grow types in home.ron, 8 in home_solo.ron (the fish tank is not).
        assert!(computed >= 18, "the model computes the shipped grow machines: {computed}");
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// A grow machine the model cannot compute keeps a typed figure, and says
    /// it is an estimate, so no card passes off a guess as a computed number.
    ///
    /// Seen red by typing the solo fish tank back as plain "+75 kcal/d":
    /// "home_solo.ron: aquaponic_tank's typed food '+75 kcal/d' is not marked
    /// an estimate".
    #[test]
    fn an_uncomputable_grow_machine_marks_its_figure_an_estimate() {
        let model = GrowFoodModel::load(&data_dir()).expect("the food model loads");
        for file in ["home.ron", "home_solo.ron"] {
            let h = home(file);
            for (id, def) in &h.catalog {
                if !model.media.iter().any(|m| m.matches(id)) || model.grown(id, def.size).is_some() {
                    continue;
                }
                for s in def.stats.iter().filter(|s| s.kind == "food") {
                    assert!(s.value.contains("estimate"), "{file}: {id}'s typed food '{}' is not marked an estimate", s.value);
                }
            }
        }
    }

    /// The potato bed's card shows the self-sufficiency model's own figure for
    /// it: two 1 m2 plots of potato (grow_media.ron's soil bed has two plots,
    /// the bed is 2 x 1 m), 8 plants, about 62 kcal a day, not the 120 that was
    /// typed.
    ///
    /// Seen red by giving each plot the whole footprint in `GrowFoodModel::plan`
    /// (dropping the `/ n`): the card then counted 16 plants, "home.ron: card
    /// 122.97414 vs model 61.48707".
    #[test]
    fn the_potato_bed_card_is_the_self_sufficiency_figure() {
        let nutrition = CropNutrition::load(&data_dir().join("food").join("crop_nutrition.ron")).unwrap();
        let plants = PlantRegistry::from_csv(&std::fs::read(data_dir().join("plants.csv")).unwrap()).unwrap();
        let items = ItemRegistry::from_csv(&std::fs::read(data_dir().join("items.csv")).unwrap()).unwrap();
        let model_kcal = food_supply_kcal_per_day(&[("potato".to_string(), Some(1.0), 2.0)], &nutrition, &plants, &items);
        assert!((55.0..=70.0).contains(&model_kcal), "the model's potato bed: {model_kcal}");
        for file in ["home.ron", "home_solo.ron"] {
            let h = home(file);
            let grown = h.grown.get("grow_bed").unwrap_or_else(|| panic!("{file}: the potato bed has a figure"));
            assert!((grown.kcal_per_day - model_kcal).abs() < 1e-3, "{file}: card {} vs model {model_kcal}", grown.kcal_per_day);
            let food: Vec<_> = h.stats_for("grow_bed").into_iter().filter(|s| s.kind == "food").collect();
            assert_eq!(food.len(), 1, "{file}: one food line on the card");
            assert_eq!(food[0].value, food_value(model_kcal, &plants.get("potato").unwrap().name), "{file}");
        }
    }

    /// The solo home's total food (the Home page's grown line and the garden
    /// overview's total) is its placed grow machines at their card figures,
    /// counted from the solo design's bill of machines (its Food loop names
    /// them): 9 variety towers, 1 apothecary, 8 potato beds, 3 oilseed beds,
    /// 2 grain trays, 2 mushroom racks, a grain field and a legume field. The
    /// fish tank's estimate is not in it.
    ///
    /// Seen red by summing `catalog` types once each in `grown_kcal_per_day`
    /// instead of every placed instance: "solo total 822.70154 vs the bill
    /// 2728.4565".
    #[test]
    fn the_solo_home_food_total_is_its_placed_machines_summed() {
        let h = home("home_solo.ron");
        let bill = [
            ("aeroponic_tower_nutrition", 9.0),
            ("aeroponic_tower_apothecary", 1.0),
            ("grow_bed", 8.0),
            ("oilseed_bed", 3.0),
            ("staple_grain_tray", 2.0),
            ("mushroom_rack", 2.0),
            ("grain_field", 1.0),
            ("legume_field", 1.0),
        ];
        let want: f32 = bill.iter().map(|(id, n)| n * h.grown[*id].kcal_per_day).sum();
        assert!((h.grown_kcal_per_day() - want).abs() < 1e-2, "solo total {} vs the bill {want}", h.grown_kcal_per_day());
    }

    /// The food loop's authored `closes` agrees with what the computed food
    /// says, so the RON never claims a loop closes that the Home page shows
    /// short (or the reverse).
    ///
    /// Seen red by the same break as the solo total test (each type counted
    /// once): "home.ron: authored closes vs 1074 kcal/day grown". The one-person homestead's
    /// household (home_cell.ron) joined it 2026-12-20 (BUG-568), seen red with no loops at all:
    /// "home_cell.ron marks exactly one food loop".
    #[test]
    fn the_food_loops_authored_closure_matches_the_computed_food() {
        for file in ["home.ron", "home_solo.ron", "home_cell.ron"] {
            let h = home(file);
            let food: Vec<_> = h.loops.iter().filter(|l| l.food_demand_kcal.is_some()).collect();
            assert_eq!(food.len(), 1, "{file} marks exactly one food loop");
            let grown = h.grown_kcal_per_day();
            assert_eq!(food[0].closes, food[0].closes_given(grown), "{file}: authored closes vs {grown:.0} kcal/day grown");
        }
    }

    /// A tower fills every cup by cycling its plantings (the showcase rule).
    #[test]
    fn a_tower_cycles_its_plantings_through_every_cup() {
        let plants = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        assert_eq!(tower_cup_crops(&plants, 5), vec!["a", "b", "c", "a", "b"]);
        assert!(tower_cup_crops(&[], 5).is_empty());
    }

    /// Every home a caller above the ship loads carries its food figures: nothing outside the
    /// ship's own code calls `MachineHome::load` (the bare file, `grown` empty) instead of
    /// `load_home`. Until the crate split's rung 0 `MachineHome::load` filled `grown` itself;
    /// a card loaded the bare way would show the data's typed food line, not the computed one.
    /// Seen red with lib.rs's startup load put back on `MachineHome::load`.
    #[test]
    fn nothing_above_the_ship_loads_a_home_without_its_food() {
        fn walk(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
            for e in std::fs::read_dir(dir).expect("src reads").flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(&p, out);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    out.push(p);
                }
            }
        }
        // Every caller above the ship: the engine's src/ and each crate under crates/ but the ship's own
        // (the crate split; the crates under the ship cannot name it).
        let repo = Path::new(env!("HUMANITY_REPO_ROOT"));
        let mut files = Vec::new();
        walk(&repo.join("src"), &mut files);
        for c in std::fs::read_dir(repo.join("crates")).expect("crates reads").flatten() {
            if c.file_name() != "humanity-ship" && c.path().join("src").is_dir() {
                walk(&c.path().join("src"), &mut files);
            }
        }
        let mut bare = Vec::new();
        for f in &files {
            let rel = f.strip_prefix(repo).unwrap().to_string_lossy().replace('\\', "/");
            if rel == "crates/humanity-systems/src/grow_machines.rs" {
                continue;
            }
            let text = std::fs::read_to_string(f).unwrap_or_default();
            if text.contains(concat!("MachineHome::", "load(")) {
                bare.push(rel);
            }
        }
        assert!(files.len() > 500, "the scan found only {} files under src/ and crates/", files.len());
        assert!(bare.is_empty(), "these load a home without its food figures (use humanity_systems::grow_machines::load_home): {bare:?}");
    }

    /// A HOUSEHOLD'S FOOD LOOP EXCLUDES THE COMMONS GARDEN, AND THE ONE-PERSON HOMESTEAD'S FIGURES
    /// DO NOT MOVE WHEN IT DRAWS THE SHIP'S MACHINES (2026-11-21, the operator's "Yes" to "Should
    /// a household's figures count only its own machines?"). Every household file merges the
    /// ship's rows (data/machines/ship.ron), and the Commons garden among them is the SHIP'S
    /// (`humanity_ship::machines::owner`): the family home's food figure is its own grow machines
    /// summed, none of the Commons' towers or its rack in it, and the garden is counted as the
    /// ship's. The one-person homestead merges the ship's rows too since then, so its world draws
    /// the ship's pods, and its food, power and water figures are exactly what its own file alone
    /// gives (the Food loop still short, as its words say, the others as before).
    ///
    /// Seen red 2026-11-21 with `MachineHome::owner_of` calling every row the household's (the
    /// figures as they added up before): "home.ron: the household's food counts no Commons
    /// machine: 6000.1 kcal/day, its own machines grow 4888.4" (the solo home's would have read
    /// 2,872 with the Commons garden's 1,112 against its own file's 1,760).
    #[test]
    fn a_households_food_loop_excludes_the_commons_garden() {
        use humanity_ship::machines::{MeterBasis, Owner};
        let family = home("home.ron");
        let own: f32 = family.all_instances().iter().filter(|i| i.zone == "home").filter_map(|i| family.grown.get(&i.machine)).map(|g| g.kcal_per_day).sum();
        let grown = family.grown_kcal_per_day();
        assert!((grown - own).abs() < 0.05, "home.ron: the household's food counts no Commons machine: {grown:.1} kcal/day, its own machines grow {own:.1}");
        let commons: Vec<_> = family.instances_of(Owner::Ship).into_iter().filter(|i| family.grown.contains_key(&i.machine)).collect();
        assert!(commons.iter().any(|i| i.id == "mush_c1") && commons.iter().any(|i| i.id.starts_with("ctower_")), "home.ron: the Commons garden is the ship's: {commons:?}");
        let ship_kcal = family.grown_kcal_per_day_of(Owner::Ship);
        assert!(ship_kcal > 1000.0, "home.ron: the Commons garden grows for the ship: {ship_kcal:.1} kcal/day");
        let food = family.loops.iter().find(|l| l.food_demand_kcal.is_some()).expect("a food loop");
        assert!(!food.closes && !food.closes_given(grown), "home.ron: its food loop, judged on its own {grown:.0} kcal/day, is short and says so");

        // The one-person homestead with the ship's rows merged, against its own file alone.
        let solo = home("home_solo.ron");
        assert_eq!(solo.ship_machines.as_deref(), Some("ship.ron"), "the solo home merges the ship's rows");
        assert!(solo.all_instances().iter().any(|i| i.id == "respawn_pod_gs"), "the solo home's world holds General Services' pod");
        let path = data_dir().join("machines").join("home_solo.ron");
        let mut alone = MachineHome::load_file(&path).expect("home_solo.ron parses");
        alone.ship_machines = None;
        alone.grown = grown_food(&alone, &data_dir());
        assert!((solo.grown_kcal_per_day() - alone.grown_kcal_per_day()).abs() < 0.05, "home_solo.ron: food {:.1} with the ship's rows, {:.1} its own file alone", solo.grown_kcal_per_day(), alone.grown_kcal_per_day());
        for basis in [MeterBasis::default(), MeterBasis { life_support_on_grid: true, recorded: None }] {
            let (a, b) = (solo.utility_meters(4.5, basis), alone.utility_meters(4.5, basis));
            assert_eq!(a.len(), b.len(), "home_solo.ron: the same meters");
            for (m, n) in a.iter().zip(&b) {
                assert!(m.utility == n.utility && (m.generation - n.generation).abs() < 1e-3 && (m.demand - n.demand).abs() < 1e-3, "home_solo.ron: the {} meter {}/{} with the ship's rows, {}/{} alone", m.utility, m.generation, m.demand, n.generation, n.demand);
            }
            let (ra, rb) = (solo.buildability_report(4.5, basis), alone.buildability_report(4.5, basis));
            let verdicts = |r: &humanity_ship::machines::BuildabilityReport| r.checks.iter().map(|c| (c.name.clone(), c.status)).collect::<Vec<_>>();
            assert_eq!(verdicts(&ra), verdicts(&rb), "home_solo.ron: the same buildability verdicts, its power circuit asking no Commons load for power");
        }
    }
}
