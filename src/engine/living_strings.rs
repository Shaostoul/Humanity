//! COLORED GLASS OVER THE TOWNS' AVENUES (2026-12-26, docs/design/surface-marks.md, "Colored glass over the avenues"): a wire from every
//! lamp to the next one across the avenue, and on it flowers, bells and round panes of glass that sway a little. By day the light comes
//! through them and lies on the paving in their colors; after dark each is a small lantern.
//!
//! What hangs there is `strings` in data/marks/living.ron, its pieces are cut from the same parts as the little trains, and
//! engine/living_lines.rs draws them the same way. The light on the ground is a mark for each piece (data/marks/kinds.ron, shape Light),
//! laid by engine/marks.rs. Where the lamps stand and the ship's clock say everything, so nothing is kept, saved or sent, and everybody
//! aboard sees the same glass.
//!
//! IT NEVER FLASHES: a piece takes two seconds or more to sway there and back, and the file cannot say less.
//!
//! BUDGET (stated before it was built), looking down an avenue: 500 copies in 20 draws, 0.1 ms of processor time and 0.2 ms of graphics
//! time; 80 marks; under 1 MB of meshes.

use std::f64::consts::TAU;

use glam::{DVec3, Quat, Vec3};
use humanity_ship::street_lamps::Across;
use serde::Deserialize;

use super::miniatures::Shape;
use super::street_grass::dice;

/// How long the wire's own mesh is, metres; every wire is this one, stretched. (A copy stretches at most 2.55 times.)
pub(super) const WIRE_M: f64 = 5.0;
/// Nothing hangs nearer a lamp than this, metres.
const CLEAR_M: f64 = 0.7;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Strings {
    pub seen_m: f64,
    /// How high the wire is held at the lamps, and how far it sags in its middle, metres.
    pub high_m: f64,
    pub sags_m: f64,
    /// The wire's finish and how thick it is, cm.
    pub wire: (String, f32),
    pub pieces: Vec<Hangs>,
    /// The finishes that take a piece's two colors.
    pub dyed: (String, String),
    pub dyes: Vec<([f32; 3], [f32; 3])>,
    pub real: Hung,
    pub show: Hung,
}

/// One of the pieces that can hang there.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hangs {
    /// Its name among the `things`.
    pub is: String,
    pub wide_cm: f32,
    /// Its light on the ground is a flower's, not a round spot.
    #[serde(default)]
    pub petals: bool,
}

/// How they hang: one set of numbers for what would be real, one for the show.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hung {
    pub apart_m: f64,
    pub size: f32,
    /// How far they sway, degrees, and how long there and back takes, seconds.
    pub sways: f32,
    pub every_s: f64,
    pub light: Falls,
}

/// The light that falls through one.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Falls {
    /// Its row in data/marks/kinds.ron.
    pub kind: String,
    /// How wide it is for the piece's own width, how much of it there is by day, 0 to 1, and what it sends after dark, nits of a white spot.
    pub wide: f32,
    pub by_day: f32,
    pub after_dark: f32,
    /// How far it wanders to each side as the piece sways, metres.
    pub wanders_m: f64,
    pub seen_m: f64,
}

/// One piece as it hangs this moment, in the plan's metres.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Glass {
    /// Where it is hooked to the wire.
    pub at: DVec3,
    /// How it is turned from the wire's own frame, whose up is y and whose way is z.
    pub turned: Quat,
    /// Which of the pieces, and which of the dyes.
    pub piece: usize,
    pub dye: usize,
    /// The middle of its light on the ground.
    pub light: DVec3,
}

/// The light of one piece on the ground, for engine/marks.rs: in the plan's metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Cast {
    pub at: DVec3,
    pub up: DVec3,
    pub ahead: DVec3,
    pub half_m: f32,
    pub dye: [f32; 3],
    pub petals: bool,
    pub by_day: f32,
    pub after_dark: f32,
}

/// Up over the middle of a way across, and along it.
pub(super) fn frame(way: &Across) -> (DVec3, DVec3, DVec3) {
    let middle = 0.5 * (way.feet[0] + way.feet[1]);
    let up = DVec3::new(0.0, -middle.y, -middle.z).normalize_or(DVec3::Y);
    let chord = way.feet[1] - way.feet[0];
    (middle, up, (chord - up * chord.dot(up)).normalize_or(DVec3::X))
}

impl Strings {
    pub(super) fn check(&self, there: impl Fn(&str) -> bool, painted: impl Fn(&str) -> bool) -> Result<(), String> {
        let ok = |what: &str, is: bool| if is { Ok(()) } else { Err(format!("strings: {what}")) };
        ok("seen_m goes from 0 to 120", (0.0..=120.0).contains(&self.seen_m))?;
        ok("the glass hangs over everybody's head: high_m less sags_m is 2.8 or more, and high_m at most 12", self.high_m - self.sags_m >= 2.8 && self.high_m <= 12.0)?;
        ok("sags_m goes from 0.05 to 2.5", (0.05..=2.5).contains(&self.sags_m))?;
        ok("the wire is 0.1 to 5 cm thick", (0.1..=5.0).contains(&self.wire.1))?;
        for f in [&self.wire.0, &self.dyed.0, &self.dyed.1] {
            ok(&format!("no finish is called {f}"), painted(f))?;
        }
        ok("there is a piece and a pair of dyes at least", !self.pieces.is_empty() && !self.dyes.is_empty())?;
        for p in &self.pieces {
            ok(&format!("no thing is called {}", p.is), there(&p.is))?;
            ok(&format!("{}: wide_cm goes from 1 to 200", p.is), (1.0..=200.0).contains(&p.wide_cm))?;
        }
        ok("a dye's numbers go from 0 to 1", self.dyes.iter().flat_map(|(a, b)| a.iter().chain(b)).all(|v| (0.0..=1.0).contains(v)))?;
        for (which, h) in [("real", &self.real), ("show", &self.show)] {
            let ok = |what: &str, is: bool| ok(&format!("{which}: {what}"), is);
            ok("apart_m goes from 0.2 to 20", (0.2..=20.0).contains(&h.apart_m))?;
            ok("size goes from 0.1 to 2.5", (0.1..=2.5).contains(&h.size))?;
            ok("sways goes from 0 to 45 degrees", (0.0..=45.0).contains(&h.sways))?;
            ok("every_s goes from 2 to 60: anything faster would flicker", (2.0..=60.0).contains(&h.every_s))?;
            let l = &h.light;
            ok("light: wide goes from 0.1 to 6 and by_day from 0 to 1", (0.1..=6.0).contains(&l.wide) && (0.0..=1.0).contains(&l.by_day))?;
            ok("light: after_dark goes from 0 to 200, wanders_m from 0 to 1 and seen_m from 0 to 60", {
                (0.0..=200.0).contains(&l.after_dark) && (0.0..=1.0).contains(&l.wanders_m) && (0.0..=60.0).contains(&l.seen_m)
            })?;
        }
        Ok(())
    }

    /// How far under its ends the wire is, `t` of the way along it.
    pub(super) fn sagged(&self, t: f64) -> f64 {
        4.0 * self.sags_m * t * (1.0 - t)
    }

    /// What hangs on the wire over this way across. `now_s`: the ship's clock; None: whoever looks asked for less motion.
    pub(super) fn on(&self, how: &Hung, way: &Across, now_s: Option<f64>) -> Vec<Glass> {
        let (_, up, ahead) = frame(way);
        let long = way.feet[0].distance(way.feet[1]);
        let many = ((long - 2.0 * CLEAR_M) / how.apart_m).floor().max(0.0) as i64;
        let aside = up.cross(ahead);
        (0..many)
            .map(|n| {
                let d = |k: u32| f64::from(dice([way.number[0], way.number[1], n, 71], k));
                let on = CLEAR_M + (long - 2.0 * CLEAR_M) * (n as f64 + 0.25 + 0.5 * d(0)) / many as f64;
                let t = on / long;
                let foot = way.feet[0].lerp(way.feet[1], t);
                // Each in its own time, from 0.85 to 1.25 of `every_s`.
                let sway = now_s.map_or(0.0, |s| (TAU * (s / (how.every_s.max(2.0) * (1.0 + 0.25 * d(1))) + d(2)).fract()).sin());
                Glass {
                    at: foot + up * (self.high_m - self.sagged(t)),
                    turned: Quat::from_rotation_z((sway * f64::from(how.sways)).to_radians() as f32) * Quat::from_rotation_y((TAU * d(3)) as f32),
                    piece: (d(4) * self.pieces.len() as f64) as usize % self.pieces.len(),
                    dye: (d(5) * self.dyes.len() as f64) as usize % self.dyes.len(),
                    light: foot + aside * (sway * how.light.wanders_m),
                }
            })
            .collect()
    }

    /// The wire's own mesh: `WIRE_M` long, its middle a metre under its ends.
    pub(super) fn wire(&self, coarse: bool) -> Shape {
        let steps = if coarse { 10 } else { 20 };
        let along: Vec<Vec3> = (0..=steps)
            .map(|n| {
                let t = n as f32 / steps as f32;
                Vec3::new(0.0, -4.0 * t * (1.0 - t), (t - 0.5) * WIRE_M as f32)
            })
            .collect();
        let mut out = Shape::default();
        // From farther off it is drawn thicker, so that it stays a line.
        out.tube(&along, &vec![0.005 * self.wire.1 * if coarse { 2.0 } else { 1.0 }; steps + 1], if coarse { 3 } else { 5 });
        out
    }

    /// The light one piece throws on the ground.
    pub(super) fn cast(&self, how: &Hung, (up, ahead): (DVec3, DVec3), g: &Glass, there: f32) -> Cast {
        let (p, l) = (&self.pieces[g.piece], &how.light);
        Cast {
            at: g.light,
            up,
            ahead,
            half_m: 0.005 * p.wide_cm * how.size * l.wide,
            dye: self.dyes[g.dye].0,
            petals: p.petals,
            by_day: l.by_day * there,
            after_dark: l.after_dark * there,
        }
    }
}

/// A color as a mark carries it: five bits each of red, green and blue, finer in the dark. LOCKSTEP with 87-marks.wgsl `mark_dye`.
pub(crate) fn dye_bits(c: [f32; 3]) -> u16 {
    let five = |v: f32| (v.clamp(0.0, 1.0).sqrt() * 31.0).round() as u16;
    five(c[0]) | five(c[1]) << 5 | five(c[2]) << 10
}

#[cfg(test)]
#[path = "living_strings_tests.rs"]
mod tests;
