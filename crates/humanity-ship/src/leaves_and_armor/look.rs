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
    pub wing: Wing,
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

/// What a leaf shows on top of its colored fields, in layers for near and far (assets/shaders/leaf_wing.wgsl).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wing {
    /// How wide its scales are, three sizes.
    pub scales_m: (f32, f32, f32),
    /// How far a scale leans at most.
    pub leans_deg: f32,
    /// How thin the skin is, from and to, nanometres: that decides which color it throws back at which angle.
    pub skin_nm: (f32, f32),
    /// How much of the light the skin throws back, 0 to 1.
    pub skin: f32,
    pub gold: Color,
    /// From one vein to the next in a field.
    pub veins_m: f32,
    /// The light that runs along the gold to the ship: one pulse every so many seconds.
    pub pulse_s: f64,
    pub panels: SteeringPanels,
}

/// The panels along a leaf's edge that turn milky and clear, with which the ship steers.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SteeringPanels {
    pub wide_m: f32,
    pub long_m: f32,
    /// The waves in which they switch: from one to the next along the leaf, and in seconds.
    pub wave_m: f32,
    pub wave_s: f64,
}

/// A leaf's number, and the black scales round it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeafNumber {
    /// How tall, as a share of the leaf's width.
    pub tall: f32,
    /// How far along the leaf its middle stands, 0 to 1.
    pub at: f32,
    /// How far the black scales reach round it, in its heights.
    pub cloud: f32,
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
        let (a, s, h, w) = (&self.armor, &self.stripes, &self.hull, &self.wing);
        let few = [h.paint, h.paint_too, h.frame, h.band, h.gold, h.glows, w.gold, a.foot, a.point, a.rim, a.glows, s.moves.colors.0, s.moves.colors.1, s.still.colors.0, s.still.colors.1, self.numbers.color];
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
        if [w.scales_m.0, w.scales_m.1, w.scales_m.2, w.veins_m, w.panels.wide_m, w.panels.long_m, w.panels.wave_m].iter().any(|v| !(*v >= 1.0)) {
            return Err("the wing's scales, veins, panels and waves must be a metre or more".into());
        }
        if !(0.0..=1.0).contains(&w.skin) || !(0.0..=20.0).contains(&w.leans_deg) || !(w.skin_nm.0 >= 50.0 && w.skin_nm.1 >= w.skin_nm.0 && w.skin_nm.1 <= 2000.0) {
            return Err("the wing's skin must be 0 to 1 and 50 to 2000 nanometres thin, and its scales lean 0 to 20 degrees".into());
        }
        // A trace's light comes three times as often as a vein's.
        if !(w.pulse_s >= 3.0 * NEVER_FASTER_S && w.panels.wave_s >= NEVER_FASTER_S) {
            return Err("the wing's pulses must be 3 seconds apart or more, and its panels' waves one: faster light can make people ill".into());
        }
        let n = &self.numbers.on_leaf;
        if !(n.tall > 0.0 && n.tall <= 0.8 && (0.0..=1.0).contains(&n.at) && n.cloud > 0.12 && n.cloud <= 2.0) {
            return Err("a leaf's number must be up to 0.8 of its width tall, stand 0 to 1 along it, and its black scales reach 0.12 to 2 of its height".into());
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
