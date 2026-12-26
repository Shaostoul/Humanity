//! HOW STRONG THE AURORA IS (2026-12-26). The curtains themselves are drawn by assets/shaders/pbr/31-aurora.wgsl in the emission pass
//! (`renderer::emission_pass`); this says how strong they are now, how folded and how rayed, from `aurora` in
//! `data/environment/region_kinds.ron`. An aurora is calm most of the time and swells into a storm every so often, over minutes. All of it
//! goes by the clock on the wall, so everybody sees the same one and nothing is sent.

use humanity_core::uses::Uses;
use serde::Deserialize;

/// How long before and after the day changes the aurora is gone, seconds: the clock it moves by starts again then.
const DARK_S: f64 = 40.0;
const DAY_S: f64 = 86_400.0;

/// One set of numbers.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuroraLook {
    /// How strong it is between the storms and in the greatest one, 0 none to 1 a great storm.
    pub calm: f32,
    pub storm: f32,
    /// How many minutes from one storm to the next.
    pub minutes: f32,
    /// How folded its curtains are, 0 straight to 1.3, and how rayed, 0 smooth to 1.
    pub folds: f32,
    pub rays: f32,
    /// Its light, 1 as bright as `aurora` in data/lighting/exposure.ron says.
    pub light: f32,
}

/// `aurora` in the file.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Aurora {
    #[serde(default)]
    pub uses: Uses,
    pub show: AuroraLook,
    pub real: AuroraLook,
}

/// Which look is used, and its time of day, as the shader is told: strength, folds, rays, light; the seconds it moves by.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Now {
    pub how: [f32; 4],
    pub seconds: f32,
}

impl Aurora {
    pub fn look(&self) -> &AuroraLook {
        match self.uses {
            Uses::Real => &self.real,
            Uses::Show => &self.show,
        }
    }

    /// The aurora so many seconds after midnight, universal time.
    pub fn at(&self, seconds: f64) -> Now {
        let l = self.look();
        let s = seconds.rem_euclid(DAY_S);
        // Gone where the clock starts again, so that nobody sees it jump.
        let seen = eased((s.min(DAY_S - s) / DARK_S - 1.0) as f32);
        Now { how: [l.strength(s), l.folds.clamp(0.0, 1.3), l.rays.clamp(0.0, 1.0), l.light.max(0.0) * seen], seconds: s as f32 }
    }

    /// The aurora now.
    pub fn now(&self) -> Now {
        self.at(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0))
    }
}

impl AuroraLook {
    /// How strong it is so many seconds into the day. A storm rises over a fifth of the time to the next one, and sinks over half of it; no
    /// two are as great.
    pub fn strength(&self, seconds: f64) -> f32 {
        let turn = seconds / (f64::from(self.minutes).max(1.0) * 60.0);
        let (which, part) = (turn.floor(), turn.fract() as f32);
        let swell = eased(part / 0.02) * (1.0 - eased((part - 0.3) / 0.5));
        let great = 0.55 + 0.45 * ((which * 0.618_033_988_75).fract() as f32);
        (self.calm + (self.storm - self.calm) * swell * great).clamp(0.0, 1.0)
    }
}

/// 0 to 1 without a corner.
fn eased(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

#[cfg(test)]
#[path = "aurora_tests.rs"]
mod tests;
