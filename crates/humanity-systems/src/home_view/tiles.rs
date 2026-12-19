//! THE GROW AREAS' TILES (Your home's dashboard, rung D1, 2026-12-18; docs/design/companion-play.md,
//! "The dashboard"): every planted place of every grow area of the home, one cell each, for the
//! page's tiles (a tower widget's strip of cups, a bed's plots, a rack's shelves).
//!
//! WHY. The operator, 2026-12-18: "each tower could be a widget with tower specs and 10 tiles
//! representing the 10 slots on that line ... Each tile could have data next to it about the thing
//! it represents." The view (`super::GrowArea`) says how an area stands as a whole; a tile needs each
//! place's own crop: what grows there, how far it has grown, its health and water, and whether it is
//! ripe, thirsty or dead.
//!
//! WHY APART FROM THE VIEW. The view is the summary a panel is sent whole on opening, at most 16 KB
//! (section 4.2 and 5). A tile is about 70 bytes and a home has hundreds of places (the ring home's
//! sixteen towers have 800 cups), so the tiles would be most of it. On this computer the engine
//! builds both together (engine/home_view.rs); in rung 6 a panel asks for one area's tiles when it
//! shows that area, so a phone that only glances at the home is never sent them.
//!
//! RULES IT KEEPS: the view's own. Ids and numbers, no English (a plant's display name is the view's
//! `plant_names`); whole percents; times as game-time instants; the ship's machines' crops left out
//! (`super::ship_machine_ids`), a crop counted under the area the view counts it under, the areas in
//! natural order (`super::natural_order`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use humanity_core::ecs::components::{CropInstance, STAGE_DEAD};
use humanity_core::hot_reload::data_store::DataStore;

use crate::farming::{self, PlantRegistry};

/// The cells of one grow area (a crop's `tower_id`; "" for crops planted by hand in none), by place.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AreaTiles {
    pub area: String,
    pub cells: Vec<Cell>,
}

/// One planted place: its place number in its machine (`CropInstance::tower_slot`, 0-based; a crop
/// planted by hand with none is numbered after the area's last), its plant (plants.csv id), how far
/// it has grown toward ripe at its present health (whole percent; 100 once ripe), its health and
/// water (whole percents), its state, and when it ripens (game seconds) while it is growing.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Cell {
    pub slot: u32,
    pub plant: String,
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub growth: u8,
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub health: u8,
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub water: u8,
    /// At its last stage: ripe, or bearing between picks.
    #[serde(default, skip_serializing_if = "is_false")]
    pub ripe: bool,
    /// Short of water with nothing watering it automatically (the view's `GrowArea::thirsty` rule).
    #[serde(default, skip_serializing_if = "is_false")]
    pub thirsty: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub dead: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ripe_at: Option<f64>,
}

/// Every grow area's cells, from the world and the DataStore at game time `now`. Reads only, as
/// `super::build` does (settle the farm first for growth exactly at now).
pub fn build(world: &hecs::World, data: &DataStore, now: f64) -> Vec<AreaTiles> {
    let plants = data.get::<PlantRegistry>("plant_registry");
    let supply = farming::outlook::WaterSupply::now(world, data);
    // The view's own rule for which area a crop counts under (a tower's design id is the tower
    // that owns it; a ship's machine's crop is the ship's), so a tile strip and its area agree.
    let grow = super::HomeGrow::read(world, data);
    // (area) -> (cells with a place, crops with none, in the order met)
    let mut areas: BTreeMap<String, (Vec<Cell>, Vec<Cell>)> = BTreeMap::new();
    for crop in world.query::<&CropInstance>().iter() {
        let Some(tag) = grow.area_of(crop.tower_id.as_deref()) else { continue };
        let cell = cell_of(crop, plants, &supply, now);
        let entry = areas.entry(tag).or_default();
        match crop.tower_slot {
            Some(slot) => entry.0.push(Cell { slot, ..cell }),
            None => entry.1.push(cell),
        }
    }
    let mut out: Vec<AreaTiles> = areas
        .into_iter()
        .map(|(area, (mut placed, loose))| {
            placed.sort_by_key(|c| c.slot);
            // Two crops on one place (a save from before places were kept): both shown, the second
            // after the last place rather than over the first.
            let mut next = placed.last().map_or(0, |c| c.slot + 1);
            let mut seen = std::collections::HashSet::new();
            let mut cells: Vec<Cell> = Vec::with_capacity(placed.len() + loose.len());
            let mut doubles = Vec::new();
            for c in placed {
                if seen.insert(c.slot) {
                    cells.push(c);
                } else {
                    doubles.push(c);
                }
            }
            for c in doubles.into_iter().chain(loose) {
                cells.push(Cell { slot: next, ..c });
                next += 1;
            }
            AreaTiles { area, cells }
        })
        .collect();
    out.sort_by(|a, b| super::natural_order(&a.area, &b.area));
    out
}

/// One crop as a cell (its place filled in by the caller).
fn cell_of(crop: &CropInstance, plants: Option<&PlantRegistry>, supply: &farming::outlook::WaterSupply, now: f64) -> Cell {
    let mut c = Cell { plant: crop.crop_def_id.clone(), ..Default::default() };
    if crop.growth_stage == STAGE_DEAD {
        c.dead = true;
        return c;
    }
    c.health = pct(f64::from(crop.health) / 100.0);
    c.water = pct(f64::from(crop.water_level));
    let held = supply.holds(crop.tower_id.as_deref()).is_some_and(|l| l >= farming::WATER_STRESS_THRESHOLD);
    c.thirsty = !held && crop.water_level < farming::WATER_STRESS_THRESHOLD;
    match plants.and_then(|p| p.get(&crop.crop_def_id)) {
        Some(d) if crop.growth_stage == d.last_stage() => {
            c.ripe = true;
            c.growth = 100;
        }
        Some(d) => {
            // As the tick ripens it (`outlook::ripe_in_game_s`): the age over the time it takes at
            // its present health, the part of the way it has come.
            let left = farming::outlook::ripe_in_game_s(crop, d, now);
            let age = (now - crop.planted_at).max(0.0);
            c.growth = if age + left > 0.0 { pct(age / (age + left)).min(99) } else { 0 };
            c.ripe_at = Some((now + left).ceil());
        }
        None => {}
    }
    c
}

/// A share (0 to 1) as a whole percent.
fn pct(share: f64) -> u8 {
    if share.is_finite() { (share * 100.0).round().clamp(0.0, 100.0) as u8 } else { 0 }
}

fn is_zero_u8(n: &u8) -> bool {
    *n == 0
}
fn is_false(b: &bool) -> bool {
    !*b
}
