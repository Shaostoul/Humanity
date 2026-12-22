//! The ring's herds, as counts (2026-12-22; docs/design/ship-animals.md sections 3 and 8, rung 2): the ground
//! each section has, what grows on it and what they eat of it, where each flock stands on a day, what they
//! give and what they breathe.
//!
//! IT IS A SUM, NOT A SIMULATION. A herd is a number of heads (data/ship/animal_sections.ron), and the block a
//! flock is on is the day divided by its stay, so nothing runs each tick and nothing is sent. The ring's air
//! counts their breath (`ship_air::herds`). Nobody can see them yet, and what they give waits for a counter at
//! General Services: `gives` says how much that is.

use std::path::Path;

use serde::Deserialize;

use crate::animal_care::CareData;
use crate::animal_sharing::{May, Sharing, SHARING_FILE};
use crate::livestock::CreatureRegistry;

pub const SECTIONS_FILE: &str = "ship/animal_sections.ron";

const DAY_S: f64 = 86_400.0;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Heads {
    pub creature: String,
    pub heads: f64,
    pub young: f64,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Herd {
    pub id: String,
    pub flocks: u64,
    pub stay_days: f64,
    pub starts: f64,
    pub animals: Vec<Heads>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Section {
    pub id: String,
    pub row_pairs: u64,
    pub keeps: Vec<String>,
    pub herds: Vec<Herd>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sections {
    pub grass_t_ha_year: f64,
    pub may_eat: f64,
    pub sections: Vec<Section>,
}

/// The ground of a section, from the ship generator.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ground {
    pub blocks: u64,
    pub grass_ha: f64,
    /// Homes whose plots it takes.
    pub homes: u64,
}

impl Herd {
    /// Days from leaving a block to coming back to it, on a ring of `blocks`.
    pub fn rest_days(&self, blocks: u64) -> f64 {
        self.lap_days(blocks) - self.stay_days
    }

    pub fn lap_days(&self, blocks: u64) -> f64 {
        blocks as f64 / self.flocks as f64 * self.stay_days
    }

    /// The block each of its flocks stands on, `days` after the world began.
    pub fn stands(&self, blocks: u64, days: f64) -> Vec<u64> {
        let first = (self.starts * blocks as f64).floor() as u64 + (days.max(0.0) / self.stay_days).floor() as u64 % blocks * self.flocks;
        (0..self.flocks).map(|f| (first + f) % blocks).collect()
    }

    fn holds(&self, creature: &str) -> bool {
        self.animals.iter().any(|a| a.creature == creature && a.heads > 0.0)
    }
}

/// Every ring's herds, alike: the file and the ground its sections have.
#[derive(Debug, Clone, PartialEq)]
pub struct ShipHerds {
    pub data: Sections,
    pub ground: Vec<Ground>,
}

impl ShipHerds {
    pub fn load(data_dir: &Path) -> Result<Self, String> {
        let data: Sections = humanity_core::embedded_data::load_text_or_embedded(data_dir, SECTIONS_FILE, |t| ron::from_str(t).map_err(|e| e.to_string()))?;
        let sharing = humanity_core::embedded_data::load_text_or_embedded(data_dir, SHARING_FILE, Sharing::parse)?;
        let (plan, gen, _) = humanity_ship::ring_plots::world_plan(data_dir)?;
        let ring = plan.rings.first().ok_or("the ship has no ring")?;
        let (grid, rules) = (&ring.grid, &gen.rules);
        let cell_ha = rules.grid.cell_along_m * rules.grid.cell_around_m / 1.0e4;
        let mut ground = Vec::new();
        for s in &data.sections {
            if let Some(k) = s.keeps.iter().find(|k| !rules.shared_cells.iter().any(|c| c.id == **k)) {
                return Err(format!("section '{}' keeps '{k}', which the ring has no cells of", s.id));
            }
            let rows = (s.row_pairs * 2).min(grid.rows);
            let mut g = Ground { blocks: grid.blocks, grass_ha: 0.0, homes: 0 };
            for (row, col) in (grid.rows - rows..grid.rows).flat_map(|r| (0..grid.cells_around).map(move |c| (r, c))) {
                let kind = grid.cell_kind(rules, row, col);
                g.homes += u64::from(kind.is_none());
                if !kind.is_some_and(|k| s.keeps.contains(&rules.shared_cells[k].id)) {
                    g.grass_ha += cell_ha;
                }
            }
            ground.push(g);
        }
        let herds = Self { data, ground };
        herds.check(&sharing)?;
        Ok(herds)
    }

    /// The rules the sections must keep: a whole number of stops round the ring, no longer on a block than the
    /// worms allow and no sooner back, and no two kinds on one block that may not be there together or follow
    /// each other.
    fn check(&self, sharing: &Sharing) -> Result<(), String> {
        for (s, g) in self.data.sections.iter().zip(&self.ground) {
            for h in &s.herds {
                let bad = |why: String| Err(format!("section '{}', herd '{}': {why}", s.id, h.id));
                if h.flocks == 0 || h.stay_days <= 0.0 || g.blocks % h.flocks != 0 || !(0.0..1.0).contains(&h.starts) {
                    return bad(format!("its flocks must share the ring's {} blocks out evenly, stay_days be above 0, and starts be from 0 to under 1", g.blocks));
                }
                for w in sharing.worms.iter().filter(|w| w.kinds.iter().any(|k| h.holds(k))) {
                    if h.stay_days > w.stay_days || h.rest_days(g.blocks) < w.rest_days {
                        return bad(format!(
                            "it stays {} days and is back after {}; the worms of {:?} allow {} and need {}",
                            h.stay_days,
                            h.rest_days(g.blocks),
                            w.kinds,
                            w.stay_days,
                            w.rest_days
                        ));
                    }
                }
                let kinds = |h: &Herd| h.animals.iter().map(|a| a.creature.clone()).collect::<Vec<_>>();
                let mine = kinds(h);
                for (a, b) in mine.iter().enumerate().flat_map(|(i, a)| mine[i + 1..].iter().map(move |b| (a, b))) {
                    if a != b && sharing.pair(a, b).is_none_or(|p| p.together == May::No) {
                        return bad(format!("{a} and {b} may not be on the same grass"));
                    }
                }
                for (a, b) in s.herds.iter().filter(|o| o.id != h.id).flat_map(|o| kinds(o)).flat_map(|b| mine.iter().map(move |a| (a.clone(), b.clone()))) {
                    if a != b && sharing.pair(&a, &b).is_none_or(|p| p.in_turn == May::No) {
                        return bad(format!("{a} may not follow {b} on the same ground"));
                    }
                }
            }
        }
        Ok(())
    }

    /// Every row of animals on a ring.
    pub fn animals(&self) -> impl Iterator<Item = &Heads> {
        self.data.sections.iter().flat_map(|s| &s.herds).flat_map(|h| &h.animals)
    }

    /// Of a section, each day: kilograms of dry grass its animals may eat, and that they do.
    pub fn grass_kg_day(&self, section: usize, care: &CareData) -> (f64, f64) {
        let grown = self.ground[section].grass_ha * self.data.grass_t_ha_year * 1000.0 / 365.0;
        let eaten = self.data.sections[section]
            .herds
            .iter()
            .flat_map(|h| &h.animals)
            .filter_map(|a| Some(a.heads * (1.0 + a.young) * care.species.get(&a.creature)?.dry_matter_kg_day))
            .sum();
        (grown * self.data.may_eat, eaten)
    }

    /// What a ring's herds give in a day, by item (milk in litres, wool in the item's own weight).
    pub fn gives(&self, creatures: &CreatureRegistry) -> std::collections::BTreeMap<String, f64> {
        let mut out = std::collections::BTreeMap::new();
        for a in self.animals() {
            if let Some(p) = creatures.get(&a.creature).and_then(|c| c.renewable()) {
                *out.entry(p.item).or_insert(0.0) += a.heads * f64::from(p.amount) * DAY_S / f64::from(p.regrow_s);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data_dir() -> std::path::PathBuf {
        Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    fn shipped() -> ShipHerds {
        ShipHerds::load(&data_dir()).expect(SECTIONS_FILE)
    }

    fn sharing() -> Sharing {
        Sharing::parse(&std::fs::read_to_string(data_dir().join("livestock/sharing.ron")).unwrap()).unwrap()
    }

    /// THE BELT IS THE PLAN'S (section 3): 474 homes give way to 92 ha of grass; what the herds eat stays under
    /// what may be eaten; the three flocks leave each block within the worms' five days and are 90 days away,
    /// and on every hour of three laps no block holds two flocks, nor cows within 40 days of sheep.
    #[test]
    fn the_herds_live_on_the_belts_grass() {
        let h = shipped();
        let (g, s) = (h.ground[0], &h.data.sections[0]);
        assert_eq!(g.blocks, 63);
        assert!(g.homes.abs_diff(474) <= 6 && (g.grass_ha - 92.0).abs() < 2.0, "{g:?}");
        let (may, eat) = h.grass_kg_day(0, &CareData::load(&data_dir()));
        println!("{} homes give way to {:.1} ha: {eat:.0} kg of {may:.0} eaten a day", g.homes, g.grass_ha);
        assert!(eat < may && eat > 0.85 * may, "{eat} kg eaten of {may}");
        let (flock, cows) = (&s.herds[0], &s.herds[1]);
        assert_eq!((flock.lap_days(63), flock.rest_days(63), cows.lap_days(63)), (94.5, 90.0, 94.5));
        let mut left = vec![f64::NEG_INFINITY; 63];
        for hour in 0..(3.0 * 94.5 * 24.0) as u32 {
            let day = f64::from(hour) / 24.0;
            let (sheep, cow) = (flock.stands(63, day), cows.stands(63, day)[0]);
            assert!(sheep.len() == 3 && sheep[0] != sheep[1] && sheep[1] != sheep[2], "{sheep:?}");
            assert!(day - left[cow as usize] > 40.0 && !sheep.contains(&cow), "cows on block {cow} on day {day}");
            for b in sheep {
                left[b as usize] = day;
            }
        }
    }

    /// What a ring gets in a day: about 900 litres of milk, and 3.5 t of wool in a year (section 3).
    #[test]
    fn the_herds_give_what_the_plan_says() {
        let creatures = CreatureRegistry::from_csv(&std::fs::read(data_dir().join("creatures.csv")).unwrap()).unwrap();
        let gives = shipped().gives(&creatures);
        assert!((gives["milk_0"] - 900.0).abs() < 1.0, "{gives:?}");
        assert!((gives["wool_0"] * 365.0 - 3520.0).abs() < 10.0, "{gives:?}");
    }

    /// A SECTION THAT BREAKS THE RULES IS REFUSED: a stay longer than the worms allow, too short a rest, pigs on
    /// the sheep's grass, turkeys behind hens, an animal nobody has written about. Seen red 2026-12-22 with
    /// the worms' rule left out: "called `Result::unwrap_err()` on an `Ok` value".
    #[test]
    fn a_section_that_breaks_the_rules_is_refused() {
        let h = shipped();
        assert_eq!(h.check(&sharing()), Ok(()));
        let with = |f: &dyn Fn(&mut Vec<Herd>)| {
            let mut h = h.clone();
            f(&mut h.data.sections[0].herds);
            h.check(&sharing()).unwrap_err()
        };
        let head = |creature: &str| Heads { creature: creature.into(), heads: 5.0, young: 0.0 };
        assert!(with(&|v| v[0].stay_days = 6.0).contains("stays 6 days"));
        assert!(with(&|v| v[0].flocks = 7).contains("worms"), "seven flocks are round in 40 days");
        assert!(with(&|v| v[0].flocks = 4).contains("evenly"));
        assert!(with(&|v| v[0].animals.push(head("pig"))).contains("may not be on the same grass"));
        assert!(with(&|v| v[0].animals.push(head("their_beast"))).contains("may not be on the same grass"));
        assert!(with(&|v| {
            v[0].animals.push(head("chicken"));
            v[1].animals.push(head("turkey"));
        })
        .contains("may not follow"));
    }
}
