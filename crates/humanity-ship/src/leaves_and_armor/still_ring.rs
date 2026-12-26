//! `data/ship/still_ring.ron`: the one still ring that every joint of a ship is made of, its four sizes, and our ship as a
//! list of parts from bow to stern.

use serde::{Deserialize, Serialize};

use super::Checked;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StillRing {
    /// Between two neighbours; the ring stands in the middle of it.
    pub gap_m: f64,
    pub wide_m: f64,
    /// Its inner and outer edge from the drums' floor, minus inward.
    pub from_floor_m: (f64, f64),
    pub clear_m: f64,
    pub clamps: u32,
    pub slot: Slot,
    pub rim: Rim,
    pub posts: Posts,
    pub sizes: Vec<Size>,
    pub ours: ShipList,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Size {
    pub blocks: u32,
    /// Such a drum turns the first number of times while one of the largest turns the second.
    pub turns: (u32, u32),
}

/// Where a drum's plate runs between the magnets.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slot {
    pub from_floor_m: (f64, f64),
    pub deep_m: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rim {
    pub wide_m: f64,
    pub tall_m: f64,
}

/// What a leaf's or a petal's hinge stands on.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Posts {
    pub feet_m: f64,
    pub apart_m: (f64, f64),
    pub leg_half_m: (f64, f64),
    pub axle_half_m: f64,
}

/// A ship: the parts of its widest size from bow to stern, and the sizes of the pairs that stand within.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShipList {
    pub blocks: u32,
    pub bow_to_stern: Vec<Piece>,
    pub inside: Vec<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Piece {
    StillRing { carries: Carries },
    Drum { turns: Turns },
    Disc,
}

/// What stands on a still ring.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Carries {
    Nothing,
    ArmorLotus,
    /// The wheels that tie two drums together, so that they turn alike.
    GreatWheels,
    BigLeaves,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Turns {
    Left,
    Right,
}

impl StillRing {
    /// Its inner and outer edge on drums whose floor is this far from the middle line, metres.
    pub fn edges_m(&self, floor_r: f64) -> (f64, f64) {
        (floor_r + self.from_floor_m.0, floor_r + self.from_floor_m.1)
    }

    /// How fast a drum of `blocks` turns for one turn of the largest; None for a size there is none of.
    pub fn speed(&self, blocks: u32) -> Option<f64> {
        self.sizes.iter().find(|s| s.blocks == blocks).map(|s| f64::from(s.turns.0) / f64::from(s.turns.1))
    }

    /// What is wrong with a ship, in words. Nothing: it can be built.
    pub fn wrong_with(&self, ship: &ShipList) -> Vec<String> {
        use Piece::{Disc, Drum, StillRing as Ring};
        let (mut out, l) = (Vec::new(), &ship.bow_to_stern);
        for b in std::iter::once(&ship.blocks).chain(&ship.inside) {
            if self.speed(*b).is_none() {
                let sizes: Vec<String> = self.sizes.iter().map(|s| s.blocks.to_string()).collect();
                out.push(format!("{b} blocks is no size: there are {}", sizes.join(", ")));
            }
        }
        if std::iter::once(&ship.blocks).chain(&ship.inside).zip(&ship.inside).any(|(outer, inner)| inner >= outer) {
            out.push("each pair inside must be smaller than the one round it".into());
        }
        if !matches!(l.first(), Some(Ring { .. })) {
            out.push("a ship begins with a still ring".into());
        }
        if matches!(l.last(), Some(Drum { .. })) {
            out.push("a drum stands open at the stern: it needs a still ring behind it".into());
        }
        for (i, p) in l.iter().enumerate() {
            let (before, after) = (i.checked_sub(1).map(|j| l[j]), l.get(i + 1).copied());
            match (p, after) {
                (Disc, Some(_)) => out.push("nothing goes behind a disc".into()),
                (Ring { .. }, Some(Ring { .. })) => out.push("two still rings stand side by side: one is enough".into()),
                (Drum { .. }, Some(Drum { .. } | Disc)) => out.push("a still ring is missing behind a drum".into()),
                _ => {}
            }
            let drum = |p: Option<Piece>| matches!(p, Some(Drum { .. }));
            match p {
                Ring { carries: Carries::GreatWheels } if !(drum(before) && drum(after)) => out.push("great wheels need a drum on both sides".into()),
                Ring { carries: Carries::ArmorLotus } if before.is_some() => out.push("the lotus of armor stands at the bow, before everything else".into()),
                Ring { carries: Carries::BigLeaves } if drum(after) => out.push("the big leaves stand behind the last drum".into()),
                _ => {}
            }
        }
        let drums = |way: Turns| l.iter().filter(|p| **p == Drum { turns: way }).count();
        if drums(Turns::Left) != drums(Turns::Right) {
            out.push("as many drums must turn left as right, or the ship itself begins to turn".into());
        }
        out
    }
}

impl Checked for StillRing {
    fn check(&self) -> Result<(), String> {
        if !(self.wide_m > 0.0 && self.gap_m >= self.wide_m) || !(self.from_floor_m.0 < self.from_floor_m.1) || !(self.clear_m > 0.0) {
            return Err("the ring must be wider than nothing, fit into its gap, and be larger outside than inside".into());
        }
        let (s, p) = (&self.slot, &self.posts);
        if !(self.from_floor_m.0 < s.from_floor_m.0 && s.from_floor_m.0 + 2.0 * self.clear_m < s.from_floor_m.1 && s.from_floor_m.1 < self.from_floor_m.1) || !(s.deep_m > self.clear_m && 2.0 * s.deep_m < self.wide_m) {
            return Err("the slot must lie in the ring's sides, wider than the room the plate needs in it, and the two must not meet".into());
        }
        if !(self.rim.wide_m > 0.0 && 2.0 * self.rim.wide_m < self.wide_m && self.rim.tall_m >= 0.0) {
            return Err("the two rims must be wider than nothing and leave room between them".into());
        }
        if !(p.feet_m >= 0.0 && 2.0 * p.feet_m < self.wide_m) || ![p.leg_half_m.0, p.leg_half_m.1, p.axle_half_m].iter().all(|v| *v > 0.0) {
            return Err("the posts' feet must stand on the ring, and their legs and axle be thicker than nothing".into());
        }
        if self.sizes.is_empty() || self.sizes.iter().any(|s| s.blocks == 0 || s.turns.0 == 0 || s.turns.1 == 0) {
            return Err("sizes must not be empty, and no number in them 0".into());
        }
        let wrong = self.wrong_with(&self.ours);
        if wrong.is_empty() { Ok(()) } else { Err(format!("our ship cannot be built: {}", wrong.join("; "))) }
    }
}
