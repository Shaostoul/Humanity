//! WHAT FILLS A HALL (2027-01-01, docs/design/ship-network.md section 4): data/ways/sets.ron. A set is everything that stands in one cell of a
//! hall, 55 by 55 m, as rows told from its corner; and a list says which set stands where.
//!
//! TWO KINDS OF ROWS. A `Machine` is a row of data/machines/catalog.ron, drawn with its own model, solid, and sat on if it has a seat: the
//! game puts it among what stands near you, as it does with the benches along the streets. A `Thing` is a few blocks of data/ways/things.ron,
//! and all of a set's things are one shape for each material: two hundred pallets cost a handful of draws.

use std::path::Path;

use glam::Vec3;
use serde::Deserialize;

use super::halls::{Halls, Shapes};
use super::lowest::Lowest;
use super::things::{Thing, Things};

pub const SETS_FILE: &str = "ways/sets.ron";

/// What is lower than this nobody stumbles over, and what is higher nobody walks into, metres.
const IN_THE_WAY_M: (f32, f32) = (0.3, 1.9);

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub enum Is {
    Machine(String),
    Thing(String),
    /// Any of these, drawn by lot, in this share of the places: 1 is all of them.
    Lot(Vec<String>, f32),
}

/// One thing, or the same again and again.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Row {
    pub is: Is,
    pub at: Vec<(f32, f32, f32)>,
    #[serde(default)]
    pub faces: f32,
    #[serde(default)]
    pub again: Vec<(u32, f32, f32, f32)>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Set {
    pub id: String,
    pub rows: Vec<Row>,
}

/// Where a set stands: in which hall, by the number on its walls, and on which plate of the floor.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stands {
    pub set: String,
    pub hall: usize,
    pub plate: i64,
}

/// data/ways/sets.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sets {
    pub sets: Vec<Set>,
    pub stand: Vec<Stands>,
}

impl Row {
    /// Each place of it, told from the set's corner.
    fn places(&self) -> Vec<Vec3> {
        let mut out: Vec<Vec3> = self.at.iter().copied().map(Vec3::from).collect();
        for &(times, x, y, z) in &self.again {
            out = (0..times).flat_map(|k| out.iter().map(move |p| *p + Vec3::new(x, y, z) * k as f32).collect::<Vec<_>>()).collect();
        }
        out
    }
}

impl Set {
    /// Its machines: which, where its foot is, and which way it faces, degrees.
    pub fn machines(&self) -> impl Iterator<Item = (&str, Vec3, f32)> {
        self.rows.iter().filter_map(|r| if let Is::Machine(id) = &r.is { Some((id.as_str(), r)) } else { None }).flat_map(|(id, r)| r.places().into_iter().map(move |p| (id, p, r.faces)))
    }

    /// Its things: which, where its foot is, and how many quarters it is turned.
    pub fn things(&self) -> Vec<(&str, Vec3, u32)> {
        let mut out = Vec::new();
        for (n, r) in self.rows.iter().enumerate() {
            let turned = (r.faces / 90.0).round().rem_euclid(4.0) as u32;
            match &r.is {
                Is::Machine(_) => {}
                Is::Thing(id) => out.extend(r.places().into_iter().map(|p| (id.as_str(), p, turned))),
                Is::Lot(ids, share) => out.extend(r.places().into_iter().enumerate().filter_map(|(k, p)| {
                    let lot = (crate::town_life::mix(0x5E75, &[n as u64, k as u64]) % 10_000) as f64 / 10_000.0;
                    (lot < f64::from(*share)).then(|| (ids[(lot / f64::from(*share) * ids.len() as f64) as usize % ids.len()].as_str(), p, turned))
                })),
            }
        }
        out
    }

    /// The shapes of its things, by what they are made of, told from its corner.
    pub fn shapes(&self, halls: &Halls, things: &Things) -> Shapes {
        let mut out = Shapes::new();
        for (id, at, turned) in self.things() {
            if let Some(thing) = things.of(id) {
                thing.stand(halls, at, turned, &mut out);
            }
        }
        out
    }

    /// The box of each of its things that stands in somebody's way, told from its corner: of a crane on a post the post alone.
    pub fn solids(&self, things: &Things) -> Vec<(Vec3, Vec3)> {
        self.things().into_iter().filter_map(|(id, at, turned)| solid(things.of(id)?, at, turned)).collect()
    }
}

fn solid(thing: &Thing, at: Vec3, turned: u32) -> Option<(Vec3, Vec3)> {
    let blocks = thing.bounds().into_iter().map(|(lo, hi)| super::things::turn(lo, hi, turned)).map(|(lo, hi)| (lo + at, hi + at));
    blocks.filter(|(lo, hi)| lo.y < IN_THE_WAY_M.1 && hi.y > IN_THE_WAY_M.0).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
}

impl Sets {
    /// The file, and that it names only what there is.
    pub fn load(data_dir: &Path, things: &Things) -> Result<Sets, String> {
        let text = std::fs::read_to_string(data_dir.join(SETS_FILE)).map_err(|e| format!("data/{SETS_FILE}: {e}"))?;
        Sets::from_ron(&text, things)
    }

    pub fn from_ron(text: &str, things: &Things) -> Result<Sets, String> {
        let s: Sets = ron::from_str(text).map_err(|e| format!("data/{SETS_FILE}: {e}"))?;
        for set in &s.sets {
            let wrong = |what: String| Err(format!("data/{SETS_FILE}: the set '{}': {what}", set.id));
            for r in &set.rows {
                let named: &[String] = match &r.is {
                    Is::Machine(_) => &[],
                    Is::Thing(id) => std::slice::from_ref(id),
                    Is::Lot(ids, share) if ids.is_empty() || !(0.0..=1.0).contains(share) => return wrong("a Lot needs a name and a share from 0 to 1".into()),
                    Is::Lot(ids, _) => ids,
                };
                if let Some(id) = named.iter().find(|id| things.of(id).is_none()) {
                    return wrong(format!("'{id}' is no thing of data/{}", super::things::THINGS_FILE));
                }
                if !named.is_empty() && r.faces.rem_euclid(90.0) != 0.0 {
                    return wrong(format!("{:?} faces {}: a Thing turns by quarters, 0, 90, 180 or 270", r.is, r.faces));
                }
                if r.again.iter().map(|a| a.0 as usize).product::<usize>() * r.at.len() > 2_000 {
                    return wrong(format!("{:?} stands there more than 2,000 times", r.is));
                }
            }
        }
        for p in &s.stand {
            if s.of(&p.set).is_none() || p.hall == 0 {
                return Err(format!("data/{SETS_FILE}: in `stand`, there is no set '{}' or no hall {}", p.set, p.hall));
            }
        }
        Ok(s)
    }

    pub fn of(&self, id: &str) -> Option<&Set> {
        self.sets.iter().find(|s| s.id == id)
    }

    /// The sets whose cell is within `reach` metres of `p`, along the floor, each with its corner; `p` counted the way round that is
    /// nearest to the first home.
    pub fn near<'a>(&'a self, low: &'a Lowest, p: Vec3, reach: f32) -> impl Iterator<Item = (&'a Set, Vec3)> + 'a {
        self.stand.iter().filter_map(move |s| {
            let (hall, z) = (low.halls.get(s.hall - 1)?, low.floor.plate(s.plate).z);
            let nearest = Vec3::new(p.x.clamp(hall[0] as f32, hall[1] as f32), p.y, p.z.clamp(z[0] as f32, z[1] as f32));
            (nearest.distance(p) <= reach).then_some((self.of(&s.set)?, Vec3::new(hall[0] as f32, low.y as f32, z[0] as f32)))
        })
    }
}

#[cfg(test)]
#[path = "sets_tests.rs"]
mod tests;
