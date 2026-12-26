//! THE THREAD OF LIGHT between a ghost and the body it left (engine/astral.rs, docs/design/astral-projection.md): it hangs from the
//! ghost's chest to the body's, sways a little, and beads of light run along it to the body, so whoever looks back sees the way home.
//! Drawn as the ghost's sparks are (renderer/ghost_pass.rs): lights that add up, hidden by whatever stands before them.

use glam::Vec3;
use serde::Deserialize;

use crate::renderer::ghost_pass::Dot;

/// How much lower than the eyes it is tied, metres: at the chest.
pub(crate) const CHEST_M: f32 = 0.32;
/// Never thinner than this for the eye, radians: a light smaller than the picture's dots comes and goes as one moves.
const LEAST: f32 = 0.0035;
/// Nothing of it this near the eyes, and all of it from there on, metres: it is no line across the view.
const CLEAR_M: (f32, f32) = (0.3, 1.1);
/// More lights than this it never has.
const MOST: usize = 2000;

/// How it looks: `thread` in data/gui/astral_projection.ron, which says what each number is.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Thread {
    wide_m: f32,
    bright: f32,
    sags_m: f32,
    sways_m: f32,
    beads_m: f32,
    beads_mps: f32,
}

impl Thread {
    pub(crate) fn check(&self) -> Result<(), String> {
        let ok = (0.001..=0.1).contains(&self.wide_m)
            && (0.0..=1.0).contains(&self.bright)
            && (0.0..=2.0).contains(&self.sags_m)
            && (0.0..=1.0).contains(&self.sways_m)
            && (0.5..=100.0).contains(&self.beads_m)
            // One bead a second past any place at the most: it runs, and never flickers.
            && (0.0..=self.beads_m).contains(&self.beads_mps);
        ok.then_some(()).ok_or_else(|| {
            "thread: wide_m from 0.001 to 0.1, bright from 0 to 1, sags_m from 0 to 2, sways_m from 0 to 1, beads_m from 0.5 to 100, beads_mps from 0 to beads_m".into()
        })
    }

    /// Its lights, metres from the ghost's eyes, each as bright as its colour says (the ghost's own colour comes on top): `to` is
    /// the body's chest, `up` the ghost's up, `t` the seconds it has hung there (always the same second and it hangs still).
    pub(crate) fn lights(&self, to: Vec3, up: Vec3, t: f32) -> Vec<Dot> {
        let from = -up * CHEST_M;
        let long = from.distance(to);
        if self.bright <= 0.0 || long < 0.05 {
            return Vec::new();
        }
        let along = (to - from) / long;
        let side = up.cross(along).normalize_or(along.any_orthonormal_vector());
        // Short, it hangs and sways less.
        let (sags, sways) = (self.sags_m.min(0.12 * long), self.sways_m.min(0.04 * long));
        let at = |s: f32| {
            let u = s / long;
            let wave = (s * 1.9 - t * 0.7).sin() + 0.6 * (s * 0.83 + t * 0.43).sin();
            from + along * s - up * (sags * 4.0 * u * (1.0 - u)) + side * (sways * wave * (std::f32::consts::PI * u).sin())
        };
        let mut lights = Vec::new();
        let mut s = 0.0;
        while s < long && lights.len() < MOST {
            let p = at(s);
            let d = p.length();
            let wide = self.wide_m.max(LEAST * d);
            let near = ((d - CLEAR_M.0) / (CLEAR_M.1 - CLEAR_M.0)).clamp(0.0, 1.0);
            // Beads as soft as a breath; far off, where many share a dot of the picture, only their middle brightness is left.
            let bead = (0.5 + 0.5 * (std::f32::consts::TAU * (s - t * self.beads_mps) / self.beads_m).cos()).powi(6);
            let shows = 1.0 / (1.0 + d / 30.0);
            let lit = self.bright * near * near * (3.0 - 2.0 * near) * (0.4 + shows * (0.6 * bead - 0.14) + 0.14);
            lights.push(Dot { at: p.to_array(), wide, color: [lit; 3] });
            // The next one touches it as the eye sees them: far steps where the thread runs straight away from the eye.
            let ahead = at((s + 0.01).min(long)) - p;
            let across = ahead.normalize_or(along).cross(p / d.max(1.0e-3)).length().max(0.03);
            let mut step = (0.35 * wide / across).min(0.1 * d + 0.5 * wide);
            // It may have swayed aside in between.
            while step > 0.002 && p.angle_between(at((s + step).min(long))) * d > 0.5 * wide {
                step *= 0.6;
            }
            s += step;
        }
        lights
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHIPPED: Thread = Thread { wide_m: 0.007, bright: 0.5, sags_m: 0.5, sways_m: 0.12, beads_m: 4.0, beads_mps: 1.4 };

    /// THE THREAD LEADS HOME, HOWEVER FAR: its lights go from the ghost to its body without a gap the eye could see, and there are
    /// never too many of them.
    ///
    /// Seen red (2026-12-26) with steps nine times as long: "1.8 m: a gap of 0.022616459 m at [0, -0.32, 0]"
    #[test]
    fn the_thread_reaches_the_body_without_a_gap() {
        for (long, t) in [(1.8, 0.0), (12.0, 3.0), (300.0, 7.0), (10_000.0, 40.0)] {
            let to = Vec3::new(0.6, -0.2, 0.77).normalize() * long;
            let lights = SHIPPED.lights(to, Vec3::Y, t);
            assert!((20..MOST).contains(&lights.len()), "{} lights over {long} m", lights.len());
            let end = Vec3::from(lights[lights.len() - 1].at);
            assert!(end.angle_between(to) < 0.02 && end.distance(to) < 0.12 * long, "{long} m: it ends {} m from the body", end.distance(to));
            for two in lights.windows(2) {
                let (a, b) = (Vec3::from(two[0].at), Vec3::from(two[1].at));
                // Farther apart than they are wide there is a gap; what is too near the eyes is dark anyway.
                let apart = a.angle_between(b) * a.length().min(b.length());
                assert!(apart < 0.8 * two[0].wide || two[0].color[0] < 0.01, "{long} m: a gap of {apart} m at {a}");
            }
        }
    }

    /// IT IS NO LINE ACROSS THE VIEW AND IT NEVER FLICKERS: dark right at the eyes, and a place on it goes from its least to its
    /// most in a third of a second or longer.
    /// Seen red (2026-12-26) with the thread as bright at the eyes as anywhere: "0.20076153 at the eyes and 0.22334641 near them"
    #[test]
    fn the_thread_is_dark_at_the_eyes_and_never_flickers() {
        let to = Vec3::new(0.0, 0.0, 20.0);
        let lights = SHIPPED.lights(to, Vec3::Y, 1.0);
        assert!(lights.iter().all(|d| d.color[0] <= SHIPPED.bright));
        // It begins just under the eyes: nothing to see there, and little of it until it is clear of them.
        let near = lights.iter().filter(|d| Vec3::from(d.at).length() < 0.5 * (CLEAR_M.0 + CLEAR_M.1));
        let most = near.map(|d| d.color[0]).fold(0.0, f32::max);
        assert!(lights[0].color[0] < 0.02 && most < 0.55 * SHIPPED.bright, "{} at the eyes and {most} near them", lights[0].color[0]);
        assert!(SHIPPED.check().is_ok());
        assert!(Thread { beads_mps: 5.0, ..SHIPPED }.check().is_err(), "more than a bead a second");
        assert!(Thread { bright: 0.0, ..SHIPPED }.lights(to, Vec3::Y, 1.0).is_empty(), "off");
    }
}
