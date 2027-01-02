//! WHAT FILLS A HALL (2027-01-01, docs/design/ship-network.md section 4): data/ways/sets.ron. A set is everything that stands in one cell of a
//! hall, 55 by 55 m, as rows told from its corner; and a list says which set stands where.
//!
//! TWO KINDS OF ROWS. A `Machine` is a row of data/machines/catalog.ron, drawn with its own model, solid, and sat on if it has a seat: the
//! game puts it among what stands near you, as it does with the benches along the streets. A `Thing` is a few blocks of data/ways/things.ron,
//! and all of a set's things are one shape for each material: two hundred pallets cost a handful of draws.

use std::path::Path;

use glam::Vec3;
use serde::Deserialize;

use super::halls::{self, Halls, Shapes};
use super::lowest::{Lowest, Under};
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

/// What stands on the homes' own berths: a set for each, dealt by lot among them, as their houses' plans are.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Berths {
    /// The berth's corner from the hall's, x and z: of the home on the hall's fore side, and of the one on its aft side, whose set is turned
    /// half round and told from the far corner. And how big one is.
    pub fore: (f32, f32),
    pub aft: (f32, f32),
    pub size_m: (f32, f32),
    /// Which set how often; none at all for "".
    pub deal: Vec<(String, u32)>,
}

/// data/ways/sets.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sets {
    pub sets: Vec<Set>,
    pub stand: Vec<Stands>,
    pub berths: Berths,
}

/// A set that stands near somebody.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Here<'a> {
    pub set: &'a Set,
    /// Its own corner, ship metres, and whether it is turned half round there.
    pub corner: Vec3,
    pub half: bool,
    /// The cell of the home whose berth it stands on: its row and its column.
    pub berth: Option<(usize, u64)>,
    /// From who asked to the nearest of its place.
    pub off: Vec3,
}

impl Here<'_> {
    /// Where a place told from the set's corner is.
    pub fn at(&self, p: Vec3) -> Vec3 {
        self.corner + if self.half { Vec3::new(-p.x, p.y, -p.z) } else { p }
    }

    /// A box told from there.
    pub fn of(&self, (lo, hi): (Vec3, Vec3)) -> (Vec3, Vec3) {
        let (a, b) = (self.at(lo), self.at(hi));
        (a.min(b), a.max(b))
    }

    /// How much further round its things look, degrees.
    pub fn turned(&self) -> f32 {
        if self.half { 180.0 } else { 0.0 }
    }
}

/// What the lot among the berths is drawn with.
const DEALT: u64 = 0xBE27;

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
        if let Some(d) = s.berths.deal.iter().find(|d| !d.0.is_empty() && s.of(&d.0).is_none()) {
            return Err(format!("data/{SETS_FILE}: in `berths`, there is no set '{}'", d.0));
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

    /// The sets that stand within `reach` metres of `p`, along the floor; `p` counted the way round that is nearest to the first home.
    pub fn near<'a>(&'a self, low: &'a Lowest, p: Vec3, reach: f32) -> impl Iterator<Item = Here<'a>> + 'a {
        let cells = self.stand.iter().filter_map(move |s| {
            let (hall, z) = (low.halls.get(s.hall - 1)?, low.floor.plate(s.plate).z);
            let nearest = Vec3::new(p.x.clamp(hall[0] as f32, hall[1] as f32), p.y, p.z.clamp(z[0] as f32, z[1] as f32));
            let corner = Vec3::new(hall[0] as f32, low.y as f32, z[0] as f32);
            (nearest.distance(p) <= reach).then_some(Here { set: self.of(&s.set)?, corner, half: false, berth: None, off: nearest - p })
        });
        cells.chain(self.berths_near(low, p, reach))
    }

    /// Which set stands on the berth of the home at `row` and `col`, if any.
    pub fn dealt(&self, row: usize, col: u64) -> Option<&Set> {
        let all: u64 = self.berths.deal.iter().map(|d| u64::from(d.1)).sum();
        let mut lot = crate::town_life::mix(DEALT, &[row as u64, col]) % all.max(1);
        let drawn = self.berths.deal.iter().find(|d| {
            let it = lot < u64::from(d.1);
            lot = lot.saturating_sub(u64::from(d.1));
            it
        })?;
        self.of(&drawn.0)
    }

    fn berths_near<'a>(&'a self, low: &'a Lowest, p: Vec3, reach: f32) -> impl Iterator<Item = Here<'a>> + 'a {
        let (x, z, far) = (f64::from(p.x), f64::from(p.z), f64::from(reach));
        let plates = low.floor.plate_at(z - far)..=low.floor.plate_at(z + far);
        let halls = low.halls.iter().enumerate().filter(move |(_, h)| h[0] - far <= x && h[1] + far >= x);
        halls.flat_map(move |(n, hall)| {
            let beside = halls::homes_beside(low, n);
            plates.clone().flat_map(move |plate| {
                let col = match low.under(plate) {
                    Under::Cell(col) => Some(col),
                    _ => None,
                };
                beside.into_iter().filter_map(move |b| {
                    let (row, col) = (b?, col?);
                    let set = low.is_home(row, col).then(|| self.dealt(row, col))??;
                    Some(self.on_berth(low, set, hall, plate, (row, col)))
                })
            })
        })
        .map(move |h| {
            let (a, b) = h.of((Vec3::ZERO, Vec3::new(self.berths.size_m.0, 0.0, self.berths.size_m.1)));
            Here { off: Vec3::new(p.x.clamp(a.x, b.x) - p.x, 0.0, p.z.clamp(a.z, b.z) - p.z), ..h }
        })
        .filter(move |h| h.off.length() <= reach)
    }

    /// `set` on the berth of the home at `cell`, in `hall` on `plate`.
    fn on_berth<'a>(&'a self, low: &Lowest, set: &'a Set, hall: &[f64; 2], plate: i64, cell: (usize, u64)) -> Here<'a> {
        let z = low.floor.plate(plate).z;
        // The last hall is the others turned half round, and so are the two berths in it.
        let round = std::ptr::eq(hall, &low.halls[low.halls.len() - 1]);
        let aft = (cell.0 % 2 == 0) != round;
        let (x, along) = if aft { self.berths.aft } else { self.berths.fore };
        let (x, along) = (f64::from(x), f64::from(along));
        let (x, along) = if round { (hall[1] - x, z[1] - along) } else { (hall[0] + x, z[0] + along) };
        Here { set, corner: Vec3::new(x as f32, low.y as f32, along as f32), half: aft != round, berth: Some(cell), off: Vec3::ZERO }
    }
}

#[cfg(test)]
#[path = "sets_tests.rs"]
mod tests;
