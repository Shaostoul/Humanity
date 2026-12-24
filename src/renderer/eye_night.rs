//! COLOURS FADE IN THE DARK (2026-12-23, docs/design/lighting.md section 2.10).
//!
//! An eye has cones, which see colour and need light, and rods, which see by starlight and know no colour. Below the light of a
//! lamp-lit street the cones give way, and under the stars only the rods are left: reds are nearly black, blues are
//! the bright ones, and everything leans a little to blue. A picture that keeps its colours there looks like a day with
//! the brightness turned down.
//!
//! How much the cones still count is the international standard for lighting that dim (CIE 191:2010, its `m`): all of it at 5 nits and
//! more, none at 0.005 and less, evenly between by the logarithm. It goes by how bright a thing is and by what the
//! eye is used to, half each, so a dark coat in a lit room keeps its colour; and where a thing is brighter than what the eye is used to
//! it goes by the thing alone, so a lit window in a dark street does too. A share is always left ([`Numbers::colour_left`]):
//! a person at a screen reads a picture with no colour at all as an old film and not as a night.
//! What rods make of red, green and blue is the row Filament (Apache-2.0) works out from their measured curve.
//!
//! `present.wgsl` `by_night` does it, on what [`Night::told`] sends.

use glam::Vec3;
use serde::Deserialize;

use super::curve::{Look, LUX_PER_UNIT};

/// How a thing looks to rods alone (`night` in data/lighting/exposure.ron).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Numbers {
    /// The colour starlit white has: red, green, blue. Only the colour counts, not how bright it is.
    pub tint: (f32, f32, f32),
    /// The share of its colour a thing keeps in the deepest dark, 0 to 1.
    pub colour_left: f32,
}

impl Numbers {
    /// What is wrong with them.
    pub fn check(&self) -> Result<(), String> {
        let (r, g, b) = self.tint;
        if [r, g, b].iter().all(|v| v.is_finite() && *v > 0.0) && (0.0..=1.0).contains(&self.colour_left) { Ok(()) } else { Err("night: the tint's three numbers are above 0, and colour_left is 0 to 1".into()) }
    }
    /// The tint, as bright as white.
    fn even(&self) -> Vec3 {
        let t = Vec3::from(self.tint);
        t / t.dot(Vec3::new(0.2126, 0.7152, 0.0722))
    }
}

/// What the eye is used to, in nits.
/// reuse: not a reuse: getting used to the dark takes time, as it does for an eye; with the reuse switch off
/// `exposure.rs` takes every step whole.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Night {
    used_to: f32,
}

impl Default for Night {
    fn default() -> Self {
        Self { used_to: 1000.0 }
    }
}

impl Night {
    /// `dt` seconds of looking at something this bright.
    pub fn step(&mut self, nits: f32, dt: f32, look: &Look, whole: bool) {
        let nits = nits.max(1.0e-6);
        self.used_to = if whole { nits } else { 1.0 / look.step(1.0 / self.used_to, 1.0 / nits, dt) };
    }

    /// For the present pass, on light multiplied by `exposure`: the tint, and what a pixel's light is multiplied by to be its
    /// nits times what the eye is used to (0 leaves every colour).
    pub fn told(&self, exposure: f32, look: &Look) -> [f32; 4] {
        look.night.even().extend(LUX_PER_UNIT / exposure.max(1.0e-9) * self.used_to).to_array()
    }

    /// The share of a colour that is always left, and what a pixel's light is multiplied by to be its nits.
    pub fn told_colours(&self, exposure: f32, look: &Look) -> [f32; 2] {
        [look.night.colour_left, LUX_PER_UNIT / exposure.max(1.0e-9)]
    }

    /// The nits the eye is used to.
    pub fn used_to(&self) -> f32 {
        self.used_to
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Looking into the dark takes as long as the brightness does, and a jump none.
    #[test]
    fn it_gets_used_to_the_dark_as_the_brightness_does() {
        let look = Look::parse(humanity_core::embedded_data::LIGHTING_EXPOSURE_RON).expect("it reads");
        let mut n = Night::default();
        n.step(0.001, 0.5, &look, false);
        assert!(n.used_to < 1000.0 && n.used_to > 1.0, "half a second: {}", n.used_to);
        n.step(0.001, 0.0, &look, true);
        assert_eq!(n.used_to, 0.001);
        // A white thing in the same dark: its nits times the eye's.
        let light = 0.001 / LUX_PER_UNIT * 700.0;
        assert!((light * n.told(700.0, &look)[3] / 1.0e-6 - 1.0).abs() < 1.0e-4);
        assert!(Numbers { tint: (0.0, 1.0, 1.0), colour_left: 0.3 }.check().is_err());
    }
}
