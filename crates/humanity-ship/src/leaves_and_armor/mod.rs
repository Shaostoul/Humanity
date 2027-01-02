//! THE LEAVES AND THE ARMOR: what stands on a ship's three still rings, and what it wears (master plan 1.31, chosen
//! 2026-12-26; docs/design/outside-spec-sheet.md). 39 big leaves of colored film on hinges before the disc, a lotus of
//! steel petals round the open bow, the one still ring that every joint is made of, colors by day and by night, and lamps.
//!
//! ALL OF IT IS DATA, six files in data/ship/ that Notepad opens. The code here gives the place of every point of a leaf
//! or a petal in any position, for whoever draws one: the ship you are aboard, the ships near by, the films.
//!
//! WHERE THE NUMBERS COME FROM. docs/reference/research/2026-12-23-mothership-family/cup.js works them out and looks
//! whether any leaf or petal touches another. The points here are the same formulas; tests.rs holds them to its results.
//!
//! THE AXES: x runs aft along the ship from the middle of the still ring that a part stands on; y and z across it. An angle
//! turns from y toward z. Metres, for a ship of `blocks` blocks round.

use std::path::Path;

use glam::DVec3;
use humanity_core::embedded_data;
use serde::de::DeserializeOwned;

use crate::det_math;

mod armor;
mod flower;
mod lamps;
mod letters;
mod look;
mod outside;
mod paint;
mod still_ring;
#[cfg(test)]
mod tests;

pub use armor::{ArmorLotus, PetalLine, PetalRow};
pub use flower::{Crown, Flower, Position, Row, Stands};
pub use lamps::{Beat, DiscRows, Edge, Flood, FloodRing, FloodsOn, Hangs, Lamp, LampKind, OutsideLamps, ShipEdges, Side};
pub use letters::Letters;
pub use look::{Color, HullLook, HullWear, OutsideLook, PetalsWear};
pub use outside::{Bar, Hoop, Kind, SKIN_OFF_M};
pub use paint::{light_of, Layer, LayerKind, Over, ShipPaint, Way, MOST_LAYERS, PAINTS};
pub use still_ring::{Carries, Piece, ShipList, Size, StillRing, Turns};

/// The files under the data folder.
const FLOWER: &str = "ship/flower.ron";
const ARMOR: &str = "ship/armor_lotus.ron";
const RING: &str = "ship/still_ring.ron";
const LOOK: &str = "ship/outside_look.ron";
const LAMPS: &str = "ship/outside_lamps.ron";
const LETTERS: &str = "ship/letters.ron";
/// All of them, for whoever watches for changes.
pub const FILES: [&str; 6] = [FLOWER, ARMOR, RING, LOOK, LAMPS, LETTERS];

/// What one of the files must hold.
trait Checked: DeserializeOwned {
    /// What is wrong with it, in words for whoever edits it.
    fn check(&self) -> Result<(), String>;

    fn from_ron(file: &str, text: &str) -> Result<Self, String> {
        let it: Self = ron::from_str(text).map_err(|e| format!("{file}: {e}"))?;
        it.check().map_err(|e| format!("{file}: {e}"))?;
        Ok(it)
    }

    /// The file on disk. One that is not there or does not read is the shipped one, and `wrong` says why.
    fn load(data_dir: &Path, file: &str, wrong: &mut Vec<String>) -> Self {
        std::fs::read_to_string(data_dir.join(file)).map_err(|e| format!("{file}: {e}")).and_then(|t| Self::from_ron(file, &t)).unwrap_or_else(|e| {
            embedded_data::note_builtin_copy(file, &e);
            wrong.push(e);
            Self::from_ron(file, embedded_data::get_embedded(file).expect("built into the exe")).expect("the shipped file reads (leaves_and_armor/tests.rs)")
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LeavesAndArmor {
    pub flower: Flower,
    pub armor: ArmorLotus,
    pub ring: StillRing,
    pub look: OutsideLook,
    pub lamps: OutsideLamps,
    pub letters: Letters,
}

impl LeavesAndArmor {
    /// The six files, and what is wrong with any of them: a file that does not read never takes the others with it, nor
    /// the leaves from the ship.
    pub fn load(data_dir: &Path) -> (Self, Vec<String>) {
        let mut wrong = Vec::new();
        let it = Self {
            flower: Flower::load(data_dir, FLOWER, &mut wrong),
            armor: ArmorLotus::load(data_dir, ARMOR, &mut wrong),
            ring: StillRing::load(data_dir, RING, &mut wrong),
            look: OutsideLook::load(data_dir, LOOK, &mut wrong),
            lamps: OutsideLamps::load(data_dir, LAMPS, &mut wrong),
            letters: Letters::load(data_dir, LETTERS, &mut wrong),
        };
        let (rows, crowns) = (it.look.leaves.len(), it.flower.crowns.len());
        if rows != crowns {
            wrong.push(format!("{} has colors for {rows} crowns of leaves, and {} has {crowns}", LOOK, FLOWER));
        }
        (it, wrong)
    }
}

/// From 0 at `from` to 1 at `to`, slow at both ends.
fn ease(from: f64, to: f64, x: f64) -> f64 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The place `side` metres to the side of the angle `theta`, `r` from the middle line.
fn round(x: f64, r: f64, side: f64, theta: f64) -> DVec3 {
    let (s, c) = det_math::sin_cos(theta);
    DVec3::new(x, r * c - side * s, r * s + side * c)
}

/// A leaf or a petal as rows of corners from its foot to its end, `across` + 1 in a row, each with the way out of the skin.
#[derive(Debug, Clone, PartialEq)]
pub struct Skin {
    pub across: usize,
    pub at: Vec<DVec3>,
    pub out: Vec<DVec3>,
}

impl Skin {
    /// `point`: the place `along` (0 to 1) and `across` (-1 to 1).
    fn of(along: usize, across: usize, point: impl Fn(f64, f64) -> DVec3) -> Self {
        let (along, across) = (along.max(1), across.max(1));
        let at: Vec<DVec3> =
            (0..=along).flat_map(|i| (0..=across).map(move |j| (i, j))).map(|(i, j)| point(i as f64 / along as f64, 2.0 * j as f64 / across as f64 - 1.0)).collect();
        let on = |i: usize, j: usize| at[i * (across + 1) + j];
        let out = (0..=along)
            .flat_map(|i| (0..=across).map(move |j| (i, j)))
            .map(|(i, j)| {
                let up = on((i + 1).min(along), j) - on(i.saturating_sub(1), j);
                let side = on(i, (j + 1).min(across)) - on(i, j.saturating_sub(1));
                up.cross(side).normalize_or_zero()
            })
            .collect();
        Self { across, at, out }
    }

    /// Its triangles, all turned the same way round.
    pub fn indices(&self) -> Vec<u32> {
        let row = self.across + 1;
        let rows = self.at.len() / row;
        let mut out = Vec::with_capacity((rows - 1) * self.across * 6);
        for i in 0..rows - 1 {
            for j in 0..self.across {
                let a = (i * row + j) as u32;
                let b = a + row as u32;
                out.extend([a, b, b + 1, a, b + 1, a + 1]);
            }
        }
        out
    }
}
