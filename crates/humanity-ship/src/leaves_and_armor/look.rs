//! `data/ship/outside_look.ron`: the colors of the leaves and the armor by day, and what they glow in on the dark side.

use std::f64::consts::TAU;

use serde::{Deserialize, Serialize};

use super::Checked;
use crate::det_math;

/// Red, green, blue, 0 to 1.
pub type Color = (f32, f32, f32);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutsideLook {
    /// One row for each crown.
    pub leaves: Vec<LeafLook>,
    pub film_lets_through: f32,
    pub cells_let_through: f32,
    pub straight_on: f32,
    pub keeps_white: f32,
    pub feather: Feather,
    pub armor: ArmorLook,
    pub hull: HullLook,
    pub glow: Glow,
    pub waves: Waves,
    pub stripes: Stripes,
    pub numbers: Numbers,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeafLook {
    /// The crown's id in flower.ron.
    pub id: String,
    pub glows: Color,
    /// Its barbs, from the shaft over the middle to the edge.
    pub barbs: (Color, Color, Color),
    /// How much of its barbs is gold, 0 to 1: at 1 only their ends have a color.
    pub gilded: f32,
    /// Cut stones in its eyes instead of beads of gold, and at the ends of its wires these.
    pub stones: bool,
    pub drops: Stone,
}

/// A stone is film folded into facets. LOCKSTEP with `stone_kind` in assets/shaders/leaf_feather.wgsl.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stone {
    Sapphire,
    Emerald,
    Ruby,
    Diamond,
    Amethyst,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArmorLook {
    pub foot: Color,
    pub point: Color,
    pub rim: Color,
    pub glows: Color,
    pub veins: u32,
}

/// What a drum's hull wears.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HullLook {
    pub paint: Color,
    pub paint_too: Color,
    pub frame: Color,
    pub band: Color,
    pub gold: Color,
    pub glows: Color,
    pub block_numbers: BlockNumbers,
    pub panels: Panels,
    pub names: Names,
    pub seams: Seams,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlockNumbers {
    pub wide_m: f32,
    pub tall_m: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Panels {
    pub along: u32,
    /// From one strip with the name to the next.
    pub around: u32,
    pub gap_m: f32,
    pub number_m: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Names {
    pub times: u32,
    pub tall_m: f64,
    pub strip_m: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Seams {
    pub apart_m: f32,
    pub wide_m: f32,
    pub share: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Glow {
    pub night_cd_m2: f32,
    pub day_cd_m2: f32,
    pub half_m: f32,
    pub clear_m: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Waves {
    pub every_s: f64,
    pub long_m: f64,
    pub least: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stripes {
    pub moves: MovingStripes,
    pub still: StillStripes,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MovingStripes {
    pub colors: (Color, Color),
    pub wide_m: f32,
    pub pair_m: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StillStripes {
    pub colors: (Color, Color),
    pub pairs: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Numbers {
    pub color: Color,
    /// Which way round the ship a leaf's number has its upper end.
    pub up_deg: f64,
    pub on_leaf: LeafNumber,
    pub on_petal: Number,
}

/// What makes every leaf a peacock's feather (assets/shaders/leaf_feather.wgsl).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Feather {
    pub gold: Color,
    /// How far its colors move on as the light and the eye lean, 0 to 3: 1 is once through the rainbow from straight on to flat.
    pub shifts: f32,
    /// The first is the large one that holds the number. The others stand on both sides of the shaft.
    pub eyes: Vec<Eye>,
}

/// One eye of a feather.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Eye {
    /// Where its middle is: out from the shaft, as a share of the way to the edge there, and along the blade, 0 to 1.
    pub out: f32,
    pub along: f32,
    /// Its radius as a share of the leaf's width.
    pub round: f32,
    pub stone: Stone,
}

/// A leaf's number, and the black round it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeafNumber {
    pub color: Color,
    /// How tall, as a share of the leaf's width.
    pub tall: f32,
    /// How far the black reaches round it, in its heights: solid at the number and thinning out.
    pub black: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Number {
    pub tall_m: f32,
    /// How far along the leaf its middle stands, 0 to 1.
    pub at: f32,
}

impl OutsideLook {
    /// A crown's leaves as the eye mixes them from far away: about a quarter of a feather is gold, or two
    /// thirds where its barbs are gold too.
    pub fn from_afar(&self, crown: usize) -> [f32; 3] {
        let (l, g) = (&self.leaves[crown], self.feather.gold);
        let (a, b, c) = l.barbs;
        let gold = 0.24 + 0.43 * l.gilded;
        [(a.0, b.0, c.0, g.0), (a.1, b.1, c.1, g.1), (a.2, b.2, c.2, g.2)].map(|(a, b, c, g)| (0.3 * a + 0.4 * b + 0.3 * c) * (1.0 - gold) + g * gold)
    }

    /// How bright the glow is `along` metres from a foot at second `t`, from `waves.least` to 1. `own`: any number, so that no two
    /// leaves beat together.
    pub fn wave(&self, along: f64, own: f64, t: f64) -> f64 {
        let w = &self.waves;
        let beat = 0.5 + 0.5 * det_math::sin(TAU * (along / w.long_m - t / w.every_s) + own * 2.4);
        w.least + (1.0 - w.least) * det_math::powf(beat.max(0.0), 1.6)
    }

    /// How bright the glow is, candela a square metre, where `lit` (0 to 1) of the star's light falls.
    pub fn glow_cd_m2(&self, lit: f32) -> f32 {
        self.glow.night_cd_m2 + (self.glow.day_cd_m2 - self.glow.night_cd_m2) * lit.clamp(0.0, 1.0)
    }
}

/// LOCKSTEP with assets/shaders/big_leaves.wgsl: how many eyes a feather has room for.
pub const EYES: usize = 6;

/// Waves faster than this would come near what can make people ill (three flashes a second), seconds.
const NEVER_FASTER_S: f64 = 1.0;

impl Checked for OutsideLook {
    fn check(&self) -> Result<(), String> {
        if self.leaves.is_empty() || self.feather.eyes.is_empty() || self.feather.eyes.len() > EYES {
            return Err(format!("leaves must not be empty, and a feather has 1 to {EYES} eyes"));
        }
        let (a, s, h, f, n) = (&self.armor, &self.stripes, &self.hull, &self.feather, &self.numbers.on_leaf);
        let few = [h.paint, h.paint_too, h.frame, h.band, h.gold, h.glows, f.gold, n.color, a.foot, a.point, a.rim, a.glows, s.moves.colors.0, s.moves.colors.1, s.still.colors.0, s.still.colors.1, self.numbers.color];
        if self.leaves.iter().flat_map(|l| [&l.barbs.0, &l.barbs.1, &l.barbs.2, &l.glows]).chain(&few).any(|c| [c.0, c.1, c.2].iter().any(|v| !(0.0..=1.0).contains(v))) {
            return Err("every color must be 0 to 1".into());
        }
        if ![self.film_lets_through, self.cells_let_through, self.straight_on, self.keeps_white].iter().all(|v| (0.0..=1.0).contains(v)) || !(0.0..=1.0).contains(&self.waves.least) {
            return Err("what the film and the cells let through and the waves' least must be 0 to 1".into());
        }
        if !(self.waves.every_s >= NEVER_FASTER_S) || !(self.waves.long_m > 0.0) {
            return Err(format!("the waves must be {NEVER_FASTER_S} second apart or more: faster light can make people ill"));
        }
        if !(self.glow.night_cd_m2 >= 0.0 && self.glow.day_cd_m2 >= 0.0) || !(s.moves.pair_m > 0.0) || s.still.pairs == 0 {
            return Err("the glow must be 0 or more, and the stripes longer than nothing".into());
        }
        if self.leaves.iter().any(|l| !(0.0..=1.0).contains(&l.gilded)) || !(0.0..=3.0).contains(&f.shifts) {
            return Err("a leaf must be gilded 0 to 1, and the feather's colors shift 0 to 3".into());
        }
        if f.eyes.iter().any(|e| !(0.0..=1.0).contains(&e.out) || !(0.0..=1.0).contains(&e.along) || !(e.round > 0.0 && e.round <= 0.5)) {
            return Err("a feather's eyes must stand 0 to 1 out and along it, each up to half its width large".into());
        }
        if !(n.tall > 0.0 && n.tall <= 0.8 && n.black > 0.12 && n.black <= 1.0) {
            return Err("a leaf's number must be up to 0.8 of its width tall, and its black reach 0.12 to 1 of its height".into());
        }
        if !(1..=16).contains(&h.names.times) || !(1..=20).contains(&h.panels.along) || !(1..=20).contains(&h.panels.around) {
            return Err("the hull needs 1 to 16 names round it, and 1 to 20 panels along and around".into());
        }
        if !(h.block_numbers.wide_m > 0.0 && h.block_numbers.tall_m > 0.0 && h.panels.number_m > 0.0 && h.names.tall_m > 0.0 && h.names.strip_m > 0.0 && h.seams.apart_m >= 50.0) {
            return Err("the hull's bands, numbers, names and strips must be larger than nothing, and its seams 50 m apart or more".into());
        }
        Ok(())
    }
}
