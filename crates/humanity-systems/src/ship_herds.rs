//! The ring's herds, as counts (2026-12-22; docs/design/ship-animals.md sections 3 and 8, rung 2): the ground
//! each section has, what grows on it and what they eat of it, where each flock stands on a day, what they
//! give and what they breathe.
//!
//! IT IS A SUM, NOT A SIMULATION. A herd is a number of heads (data/ship/animal_sections.ron), and the block a
//! flock is on is the day divided by its stay, so nothing runs each tick and nothing is sent. The ring's air
//! counts their breath and their grass (`ship_air`), and the ship generator gives them their rows
//! (`ship_gen::GrassSection`). Nobody can see them yet, and what they give waits for a counter at General
//! Services: `gives` says how much that is.

use std::path::Path;

use humanity_ship::ship_gen::{GenRules, GrassSection, RingGrid};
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
    pub from_radius_m: f64,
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

    /// The day of each lap on which a flock of it comes to `block`.
    fn comes(&self, blocks: u64, block: u64) -> f64 {
        let first = (self.starts * blocks as f64).floor() as u64;
        ((block + blocks - first) % blocks / self.flocks) as f64 * self.stay_days
    }

    /// The block each of its flocks stands on, `days` after the world began.
    pub fn stands(&self, blocks: u64, days: f64) -> Vec<u64> {
        let first = (self.starts * blocks as f64).floor() as u64 + (days.max(0.0) / self.stay_days).floor() as u64 % blocks * self.flocks;
        (0..self.flocks).map(|f| (first + f) % blocks).collect()
    }

    fn kinds(&self) -> impl Iterator<Item = &String> {
        self.animals.iter().filter(|a| a.heads > 0.0).map(|a| &a.creature)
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
        let sharing = humanity_core::embedded_data::load_text_or_embedded(data_dir, SHARING_FILE, Sharing::parse)?;
        let creatures = humanity_core::embedded_data::load_data_or_embedded(data_dir, "creatures.csv", CreatureRegistry::from_csv)?;
        let care = CareData::load(data_dir);
        let (plan, gen, _) = humanity_ship::ring_plots::world_plan(data_dir)?;
        let ring = plan.rings.first().ok_or("the ship has no ring")?;
        humanity_core::embedded_data::load_text_or_embedded(data_dir, SECTIONS_FILE, |text| {
            let data: Sections = ron::from_str(text).map_err(|e| e.to_string())?;
            let herds = Self::on_ring(data, &ring.grid, &gen.rules)?;
            if let Some(a) = herds.animals().find(|a| !care.species.contains_key(&a.creature) || creatures.get(&a.creature).is_none()) {
                return Err(format!("'{}' has no row in data/livestock/care.ron or none in data/creatures.csv", a.creature));
            }
            herds.check(&sharing)?;
            Ok(herds)
        })
    }

    /// `data`'s sections that this ring is big enough for, and the ground they have. The rows are the generator's
    /// (`RingGrid::section_rows`), asked with `data`'s own sections, so a refused file and the copy used in its place
    /// each have their own ground.
    fn on_ring(mut data: Sections, grid: &RingGrid, rules: &GenRules) -> Result<Self, String> {
        data.sections.retain(|s| grid.radius_m >= s.from_radius_m);
        let cell_ha = rules.grid.cell_along_m * rules.grid.cell_around_m / 1.0e4;
        let mut rules = rules.clone();
        rules.sections = data.sections.iter().map(|s| GrassSection { id: s.id.clone(), from_radius_m: s.from_radius_m, row_pairs: s.row_pairs, keeps: s.keeps.clone() }).collect();
        GrassSection::check(&rules.sections, &rules.shared_cells)?;
        let mut ground = Vec::new();
        for (i, s) in data.sections.iter().enumerate() {
            let g = grid.gives_way(&rules, i);
            if g.homes + g.shared == 0 {
                return Err(format!("section '{}' has no grass: it needs a row_pairs of 1 or more, and a ring with that many rows left", s.id));
            }
            ground.push(Ground { blocks: grid.blocks, grass_ha: (g.homes + g.shared) as f64 * cell_ha, homes: g.homes });
        }
        Ok(Self { data, ground })
    }

    /// The rules the sections must keep. Every herd of one makes a whole number of stops round the ring in the
    /// same time, so none ever catches another up. No two kinds stand on one block that may not, nor follow each
    /// other there. And every block rests from the worms: the kinds that share them, whichever herds they are in,
    /// are gone from it within the worms' stay and none is back before their rest is over.
    fn check(&self, sharing: &Sharing) -> Result<(), String> {
        const NEAR: f64 = 1.0e-6;
        for (s, g) in self.data.sections.iter().zip(&self.ground) {
            let bad = |h: &Herd, why: String| Err(format!("section '{}', herd '{}': {why}", s.id, h.id));
            for h in &s.herds {
                if h.flocks == 0 || h.stay_days <= 0.0 || g.blocks % h.flocks != 0 || !(0.0..1.0).contains(&h.starts) {
                    return bad(h, format!("its flocks must share the ring's {} blocks out evenly, stay_days be above 0, and starts be from 0 to under 1", g.blocks));
                }
                let (lap, first) = (h.lap_days(g.blocks), s.herds[0].lap_days(g.blocks));
                if (lap - first).abs() > NEAR {
                    return bad(h, format!("it is round the ring in {lap} days and '{}' in {first}, so one would catch the other up", s.herds[0].id));
                }
                for (a, b) in h.kinds().flat_map(|a| h.kinds().map(move |b| (a, b))) {
                    if a != b && sharing.pair(a, b).is_none_or(|p| p.together == May::No) {
                        return bad(h, format!("{a} and {b} may not be on the same grass"));
                    }
                }
            }
            for (i, h) in s.herds.iter().enumerate() {
                for o in &s.herds[..i] {
                    let lap = h.lap_days(g.blocks);
                    // Days from one's coming to the other's, on any block: less than its stay and they meet.
                    let meet = (0..g.blocks).any(|b| {
                        let after = (h.comes(g.blocks, b) - o.comes(g.blocks, b)).rem_euclid(lap);
                        after < o.stay_days - NEAR || lap - after < h.stay_days - NEAR
                    });
                    for (a, b) in h.kinds().flat_map(|a| o.kinds().map(move |b| (a, b))).filter(|(a, b)| a != b) {
                        let pair = sharing.pair(a, b);
                        if pair.is_none_or(|p| p.in_turn == May::No) {
                            return bad(h, format!("{a} may not follow {b} on the same ground"));
                        }
                        if meet && pair.is_none_or(|p| p.together == May::No) {
                            return bad(h, format!("{a} would stand on the block the {b} of '{}' are on", o.id));
                        }
                    }
                }
            }
            for w in &sharing.worms {
                let theirs: Vec<&Herd> = s.herds.iter().filter(|h| h.kinds().any(|k| w.kinds.contains(k))).collect();
                let Some(h) = theirs.first() else { continue };
                let lap = h.lap_days(g.blocks);
                for block in 0..g.blocks {
                    // Two laps of comings and goings, so the last of one is held against the first of the next.
                    let mut stays: Vec<(f64, f64)> = theirs.iter().map(|h| (h.comes(g.blocks, block), h.stay_days)).flat_map(|(at, d)| [(at, at + d), (at + lap, at + lap + d)]).collect();
                    stays.sort_by(|a, b| a.0.total_cmp(&b.0));
                    let (mut came, mut left) = stays[0];
                    for (comes, leaves) in stays {
                        if comes <= left + NEAR {
                            left = left.max(leaves);
                        } else if comes - left < w.rest_days - NEAR {
                            return bad(h, format!("{:?} share worms, and are back on a block after {} days; it needs {}", w.kinds, comes - left, w.rest_days));
                        } else {
                            (came, left) = (comes, leaves);
                        }
                        if left - came > w.stay_days + NEAR {
                            return bad(h, format!("{:?} share worms, and are on a block for {} days; it allows {}", w.kinds, left - came, w.stay_days));
                        }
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

    /// THE BELT IS THE PLAN'S (section 3): 478 homes give way to 92.8 ha of grass; what the herds eat stays under
    /// what may be eaten; the three flocks leave each block within the worms' five days and are 90 days away,
    /// and on every hour of three laps no block holds two flocks, nor cows within 40 days of sheep.
    #[test]
    fn the_herds_live_on_the_belts_grass() {
        let h = shipped();
        let (g, s) = (h.ground[0], &h.data.sections[0]);
        assert_eq!(g.blocks, 63);
        assert!(g.homes == 478 && (g.grass_ha - 92.752).abs() < 1e-6, "{g:?}");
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
    /// the sheep's grass, turkeys behind hens, an animal nobody has written about. And between herds of their
    /// own: pigs walking on the sheep's block, goats half a ring behind the sheep (whose worms wait 40 days there
    /// and not 90), a herd that would catch another up. Seen red 2026-12-22 with the worms' rule left out, and
    /// again with each herd held to it alone: "called `Result::unwrap_err()` on an `Ok` value".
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
        let one = |f: &dyn Fn(&mut Herd)| {
            with(&|v| {
                v.truncate(1);
                f(&mut v[0]);
            })
        };
        let said = one(&|h| h.stay_days = 6.0);
        assert!(said.contains("on a block for 6 days; it allows 5"), "{said}");
        let said = one(&|h| h.flocks = 7);
        assert!(said.contains("back on a block after 36 days; it needs 90"), "seven flocks: {said}");
        assert!(with(&|v| v[0].flocks = 4).contains("evenly"));
        assert!(with(&|v| v[1].stay_days = 1.4).contains("catch the other up"));
        let own = |v: &mut Vec<Herd>, creature: &str, starts: f64| v.push(Herd { id: "own".into(), starts, animals: vec![head(creature)], ..v[0].clone() });
        let said = with(&|v| own(v, "pig", 0.0));
        assert!(said.contains("pig would stand on the block the sheep of 'flock' are on"), "{said}");
        let said = with(&|v| {
            v[0].animals.pop();
            own(v, "goat", 0.5);
        });
        assert!(said.contains("share worms, and are back on a block after"), "{said}");
        let mut pigs_behind = h.clone();
        own(&mut pigs_behind.data.sections[0].herds, "pig", 0.25);
        assert_eq!(pigs_behind.check(&sharing()), Ok(()), "a quarter of the ring behind, on ground of their own");
        assert!(with(&|v| v[0].animals.push(head("pig"))).contains("may not be on the same grass"));
        assert!(with(&|v| v[0].animals.push(head("their_beast"))).contains("may not be on the same grass"));
        assert!(with(&|v| {
            v[0].animals.push(head("chicken"));
            v[1].animals.push(head("turkey"));
        })
        .contains("may not follow"));
    }

    /// A herd is never counted without its grass: a ring too small for a section has neither, and a section with no
    /// rows of its own is refused.
    #[test]
    fn no_herd_stands_where_there_is_no_grass() {
        let gen = humanity_ship::ship_gen::GenData::load(&data_dir()).unwrap();
        let on = |radius_m: f64, row_pairs: u64| {
            let mut data = shipped().data;
            data.sections[0].row_pairs = row_pairs;
            ShipHerds::on_ring(data, &RingGrid::new(&gen.rules, radius_m, humanity_ship::ship_gen::sizing::ring_length(&gen.rules, radius_m, None)), &gen.rules)
        };
        assert_eq!(on(2286.0, 1).unwrap().animals().count(), 3);
        assert_eq!(on(1000.0, 1).unwrap().animals().count(), 0);
        assert!(on(2286.0, 0).unwrap_err().contains("has no grass"));
    }

    /// A FILE THAT READS WELL AND BREAKS A RULE IS REFUSED TOO: the person is told which and why, as for one that
    /// does not read, and the ring keeps the herds built into the game. Seen red 2026-12-22 with the rules looked
    /// at after the file was taken: "left: Err("section 'belt', herd 'cows': it is round the ring in 94.5 days and
    /// 'flock' in 84, so one would catch the other up")".
    #[test]
    fn a_herds_file_that_breaks_a_rule_is_said_and_not_used() {
        for (was, now, why) in [("stay_days: 4.5", "stay_days: 4.0", "so one would catch the other up"), ("creature: \"cow\"", "creature: \"cwo\"", "'cwo' has no row in data/livestock/care.ron")] {
            let edited = crate::crossing_tests::EditedShip::new(SECTIONS_FILE, was, now);
            let (herds, report) = humanity_core::embedded_data::reporting(|| ShipHerds::load(&edited.0));
            assert_eq!(herds.map(|h| h.data), Ok(shipped().data), "the herds built in");
            let said = report.refused.iter().find(|(file, _)| file == SECTIONS_FILE).map(|(_, why)| why.as_str());
            assert!(said.is_some_and(|s| s.contains(why)), "{now}: {said:?}");
        }
    }
}
