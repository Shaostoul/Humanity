//! WHAT ALREADY GROWS IN A NEW HOME (2026-12-22). A new homestead's twenty-five beds and sixteen towers
//! were all empty: a door opened on boxes of nothing, with the first leaf days away. Part of the garden
//! is sown now, some of it ripe on the first day and most of it part-way, and the rest is left for the
//! person to plant (their opening asks them to).
//!
//! The start says what (data/homes/starts.ron `growing`, `humanity_ship::starts::Growing`): the
//! machines, what grows in them and how far along each plant is. `sown` works out the crops from it,
//! one a place (a bed's plot, a tower's cup), as a player's own sowing would have left them; the game
//! puts them in a new world (`save_load::fresh_garden`) and in a fresh save, never in a home already
//! lived in.

use std::path::Path;

use humanity_core::ecs::components::CropInstance;
use humanity_ship::starts::Start;

use crate::grow_machines::GrowFoodModel;

/// On each crop of the first planting while its world is new. Not saved: the showcase, which fills a
/// Creative garden, plants over crops nobody has kept (`engine::ipc::auto_seed_showcase`).
#[derive(Debug, Clone, Copy)]
pub struct FirstPlanting;

/// The crops already growing in a new home of `start` for `household`, as they stand when its clock
/// starts (game second 0): each a real plant in a real place of a machine that household has. A row
/// naming something that is not there sows nothing and is logged (`the_shipped_start_s_garden_is_sown`
/// holds the shipped file to naming none).
pub fn sown(data_dir: &Path, start: &Start, household: &str) -> Vec<CropInstance> {
    if start.growing.is_empty() {
        return Vec::new();
    }
    let house = start.households.iter().find(|h| h.id == household).or(start.households.first());
    let home = house.and_then(|h| humanity_ship::machines::MachineHome::load(&data_dir.join("machines").join(&h.machines)));
    let (Some(home), Some(food)) = (home, GrowFoodModel::load(data_dir)) else {
        log::warn!("the {} start's garden is not sown: its machines or the crops do not load", start.id);
        return Vec::new();
    };
    let placed = home.all_instances();
    let mut crops = Vec::new();
    for row in &start.growing {
        // One count over the row's machines, so its ages and crops run on from one to the next.
        let mut k = 0;
        for id in &row.machines {
            let own = placed.iter().find(|m| m.id == *id).map(|m| food.places(&m.machine)).unwrap_or_default();
            if own.is_empty() {
                log::warn!("the {} start's garden: no place to grow in at {id}", start.id);
            }
            for (slot, its_own) in own.iter().enumerate() {
                let plant = row.crops.get(k % row.crops.len().max(1)).or(its_own.as_ref());
                let grown = row.grown[k % row.grown.len()];
                k += 1;
                let Some(def) = plant.and_then(|p| food.plants().get(p)) else {
                    log::warn!("the {} start's garden: {plant:?} at {id} is no plant", start.id);
                    continue;
                };
                crops.push(CropInstance {
                    crop_def_id: def.id.clone(),
                    growth_stage: super::stage_from_progress(grown, &def.stages()).to_string(),
                    planted_at: -(f64::from(def.growth_days) * crate::time::EARTH_DAY_S * f64::from(grown)),
                    water_level: 1.0,
                    health: 100.0,
                    tower_id: Some(id.clone()),
                    tower_slot: Some(slot as u32),
                    health_seconds: 0.0,
                    growing_seconds: 0.0,
                });
            }
        }
    }
    crops
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeMap, BTreeSet};

    /// A NEW HOME'S GARDEN IS PART SOWN: every row of the shipped start sows every place it names (a
    /// bed's two plots, a tower's fifty cups), no place twice; something is ripe on the first day and
    /// most is not; every greenhouse has something growing and an empty bed or tower left to plant, the
    /// first tower among them (the opening's Plant step fills it: data/quests/getting_started.ron); and
    /// everything stands in warmth it can live in.
    #[test]
    fn the_shipped_start_s_garden_is_sown() {
        let data = Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let starts = humanity_ship::starts::Starts::load(&data);
        let start = starts.default_start();
        let crops = sown(&data, start, "solo");
        let home = humanity_ship::machines::MachineHome::load(&data.join("machines").join(&start.households[0].machines)).unwrap();
        let food = GrowFoodModel::load(&data).unwrap();
        let placed: BTreeMap<String, (String, String)> = home.all_instances().into_iter().map(|m| (m.id, (m.machine, m.room))).collect();

        let named: Vec<&String> = start.growing.iter().flat_map(|g| &g.machines).collect();
        let places: usize = named.iter().map(|id| food.places(&placed[*id].0).len()).sum();
        assert!(places > 0 && crops.len() == places, "{} crops in the {places} places of {named:?}", crops.len());
        let taken: BTreeSet<_> = crops.iter().map(|c| (c.tower_id.clone(), c.tower_slot)).collect();
        assert_eq!(taken.len(), crops.len(), "a place holds one crop");

        let ripe = |c: &&CropInstance| food.plants().get(&c.crop_def_id).unwrap().stages().last() == Some(&c.growth_stage.as_str());
        let ready = crops.iter().filter(ripe).count();
        assert!(ready > 0 && ready * 4 < crops.len(), "{ready} of {} crops are ripe on the first day", crops.len());

        let grows = |ty: &str| !food.places(ty).is_empty();
        for room in ["room-cool", "room-warm", "room-temperate", "room-tropical"] {
            let here: Vec<&String> = placed.iter().filter(|(_, (ty, r))| r == room && grows(ty)).map(|(id, _)| id).collect();
            let sown = here.iter().filter(|id| named.contains(*id)).count();
            assert!(sown > 0 && sown < here.len(), "{room}: {sown} of its {} beds and towers are sown", here.len());
        }
        let first_tower = placed.iter().find(|(_, (ty, _))| ty.starts_with("aeroponic_tower")).unwrap().0;
        assert!(!named.contains(&first_tower), "{first_tower} is the opening's to plant");
    }
}
