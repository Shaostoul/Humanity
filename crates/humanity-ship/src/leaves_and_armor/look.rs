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
    /// How often each place in a leaf's `glass` comes up.
    pub shares: Vec<f32>,
    /// One row for each crown.
    pub leaves: Vec<LeafLook>,
    pub film_lets_through: f32,
    pub cells_let_through: f32,
    pub straight_on: f32,
    pub keeps_white: f32,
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
    pub glass: Vec<Color>,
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
    pub stripes: HullStripes,
    pub block_numbers: BlockNumbers,
    pub panels: Panels,
    pub names: Names,
    pub seams: Seams,
}

/// Along a drum's two ends and a still ring's two edges, where one turns past the other.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HullStripes {
    pub wide_m: f32,
    pub pair_m: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlockNumbers {
    /// 0: there are none.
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
    /// How tall their numbers are; 0: they have none.
    pub number_m: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Names {
    /// 0: the hull does not wear it.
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
    pub on_leaf: Number,
    pub on_petal: Number,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Number {
    pub tall_m: f32,
    /// How far along the leaf its middle stands, 0 to 1.
    pub at: f32,
}

impl OutsideLook {
    /// All the glass of a crown's leaves together, as the eye mixes it from far away.
    pub fn from_afar(&self, crown: usize) -> [f32; 3] {
        let (mut sum, mut all) = ([0.0; 3], 0.0);
        for (c, s) in self.leaves[crown].glass.iter().zip(&self.shares) {
            for (a, b) in sum.iter_mut().zip([c.0, c.1, c.2]) {
                *a += b * s;
            }
            all += s;
        }
        sum.map(|v| v / all)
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

/// Waves faster than this would come near what can make people ill (three flashes a second), seconds.
const NEVER_FASTER_S: f64 = 1.0;

impl Checked for OutsideLook {
    fn check(&self) -> Result<(), String> {
        if self.leaves.is_empty() || !(self.shares.iter().sum::<f32>() > 0.0) || self.shares.iter().any(|s| !(*s >= 0.0)) {
            return Err("leaves must not be empty, and shares not all 0".into());
        }
        if let Some(l) = self.leaves.iter().find(|l| l.glass.len() != self.shares.len()) {
            return Err(format!("the {} leaves have {} colors of glass for {} shares", l.id, l.glass.len(), self.shares.len()));
        }
        let (a, s, h) = (&self.armor, &self.stripes, &self.hull);
        let few = [h.paint, h.paint_too, h.frame, h.band, h.gold, h.glows, a.foot, a.point, a.rim, a.glows, s.moves.colors.0, s.moves.colors.1, s.still.colors.0, s.still.colors.1, self.numbers.color];
        if self.leaves.iter().flat_map(|l| l.glass.iter().chain([&l.glows])).chain(&few).any(|c| [c.0, c.1, c.2].iter().any(|v| !(0.0..=1.0).contains(v))) {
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
        if h.names.times > 16 || !(1..=20).contains(&h.panels.along) || !(1..=20).contains(&h.panels.around) {
            return Err("the hull needs 16 names round it at most, and 1 to 20 panels along and around".into());
        }
        if !(h.stripes.wide_m > 0.0 && h.stripes.pair_m > 0.0 && h.block_numbers.wide_m >= 0.0 && h.block_numbers.tall_m > 0.0 && h.panels.number_m >= 0.0 && h.names.tall_m > 0.0 && h.names.strip_m > 0.0 && h.seams.apart_m >= 50.0) {
            return Err("the hull's stripes, names and strips must be larger than nothing, its bands and numbers not smaller, and its seams 50 m apart or more".into());
        }
        Ok(())
    }
}
