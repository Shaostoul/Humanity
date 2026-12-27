//! HOW STRONG THE AURORA IS (2026-12-26). The curtains themselves are drawn by assets/shaders/pbr/31-aurora.wgsl in the emission pass
//! (`renderer::emission_pass`); this says how strong they are now, how folded and how rayed, from `aurora` in
//! `data/environment/region_kinds.ron`. An aurora is calm most of the time and swells into a storm every so often, over minutes. All of it
//! goes by the clock on the wall, so everybody sees the same one and nothing is sent.

use humanity_core::uses::Uses;
use serde::Deserialize;

const DAY_S: f64 = 86_400.0;
/// The Earth's radius, km: the curtains of every planet are worked out as large as Earth's.
pub const BODY_KM: f32 = 6371.0;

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
    /// How far from the magnetic pole the ring is, degrees: when it is calm, and in its greatest storm.
    pub ring_deg: (f32, f32),
    /// How far apart its curtains hang, km.
    pub apart_km: f32,
    /// How many times as high as real they reach.
    pub grown: f32,
    /// How much pink and violet lies along their lower edge, and how much red on top, 1 as real.
    pub pink: f32,
    pub red: f32,
    /// How bright it is at least for an eye far out in space, 1 as bright as on a dark night, 0 no brighter than its own light is there.
    pub from_space: f32,
    /// How much of its color stays for an eye used to the night, 0 no more than of anything else's to 1.
    pub keeps_color: f32,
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

/// Which look is used now, as the shader is told: strength, folds, rays, light; how far the ring is from the pole, radians, how long it is on
/// a calm night and how far apart its curtains hang, km, and how high they are grown; pink, red and how much of its color stays; the seconds it moves by.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Now {
    pub how: [f32; 4],
    pub ring: [f32; 4],
    pub rich: [f32; 4],
    pub seconds: f32,
    /// `AuroraLook::from_space`.
    pub from_space: f32,
}

/// From how many km up on it counts as seen from space, and where in full.
const SPACE_KM: (f32, f32) = (1_000.0, 8_000.0);

impl Now {
    /// How bright to draw it for an eye `km_up` over the ground, when its own light is `by_light` at this exposure. Beside a sunlit planet that is
    /// next to nothing: from a ship, whose eye is used to the day side, no aurora would ever be seen.
    pub fn brightness(&self, by_light: f32, km_up: f32) -> f32 {
        by_light.max(0.0 * self.from_space * eased((km_up - SPACE_KM.0) / (SPACE_KM.1 - SPACE_KM.0)))
    }
}

impl Aurora {
    pub fn look(&self) -> &AuroraLook {
        match self.uses {
            Uses::Real => &self.real,
            Uses::Show => &self.show,
        }
    }

    /// The aurora so many seconds after a midnight, universal time.
    pub fn at(&self, seconds: f64) -> Now {
        let l = self.look();
        // The clock its curtains drift by runs one day forward and the next one back. So it stays small enough for the shader to be exact,
        // and nothing jumps when the day changes: the drift only turns round. (Until 2026-12-26 it began again, in the dark, at midnight.)
        let s = seconds.rem_euclid(2.0 * DAY_S);
        let strong = l.strength(seconds);
        Now {
            how: [strong, l.folds.clamp(0.0, 1.3), l.rays.clamp(0.0, 1.0), l.light.max(0.0)],
            ring: [l.ring_rad(strong), std::f32::consts::TAU * BODY_KM * l.ring_rad(l.calm).sin(), l.apart_km.max(5.0), l.grown.max(0.1)],
            rich: [l.pink.max(0.0), l.red.max(0.0), l.keeps_color.clamp(0.0, 1.0), 0.0],
            seconds: s.min(2.0 * DAY_S - s) as f32,
            from_space: l.from_space.clamp(0.0, 2.0),
        }
    }

    /// The aurora now.
    pub fn now(&self) -> Now {
        self.at(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0))
    }
}

impl AuroraLook {
    /// How far the middle of its ring is from the magnetic pole when it is so strong, radians: a storm drives it away from the pole.
    pub fn ring_rad(&self, strength: f32) -> f32 {
        let part = ((strength - self.calm) / (self.storm - self.calm).max(1.0e-3)).clamp(0.0, 1.0);
        (self.ring_deg.0 + (self.ring_deg.1 - self.ring_deg.0) * part).to_radians()
    }

    /// How strong it is so many seconds after a midnight. A storm rises over a fifth of the time to the next one, and sinks over half of it; no
    /// two are as great.
    pub fn strength(&self, seconds: f64) -> f32 {
        let turn = seconds / (f64::from(self.minutes).max(1.0) * 60.0);
        let (which, part) = (turn.floor(), turn.fract() as f32);
        let swell = eased(part / 0.2) * (1.0 - eased((part - 0.3) / 0.5));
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
