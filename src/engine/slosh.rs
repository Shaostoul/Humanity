//! WATER THAT SLOSHES (docs/design/clear-pipes-and-tanks.md, rung 1). The surface of the water in an upright
//! round tank swings to and fro as one flat plane, the first and by far the largest of its swings. Each tank
//! keeps how much its surface leans two ways across and how fast that changes: four numbers, no fluid.
//!
//! Only for the eye: nothing reads it back, and nothing is sent to other players.

/// The first zero of the slope of the Bessel function J1: the first swing in a round tank (Ibrahim, "Liquid
/// Sloshing Dynamics", 2005, chapter 1).
const FIRST_SWING: f32 = 1.841_18;

/// How the water in one tank lies now.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Slosh {
    /// Metres up for each metre across, along x and z.
    pub lean: [f32; 2],
    pub rate: [f32; 2],
}

/// Swings a second times 2 pi, for water `deep` metres deep in a tank of inner `radius`, under gravity `g`.
pub(crate) fn swing(radius: f32, deep: f32, g: f32) -> f32 {
    let k = FIRST_SWING / radius.max(0.01);
    (g.max(0.0) * k * (k * deep.max(0.0)).tanh()).sqrt()
}

impl Slosh {
    /// The tank was jolted sideways by `jolt` metres a second: its water stays behind and climbs the wall.
    pub(crate) fn knock(&mut self, jolt: [f32; 2], w: f32, g: f32) {
        for (rate, j) in self.rate.iter_mut().zip(jolt) {
            *rate -= w * w * j / g.max(0.01);
        }
    }

    /// `dt` seconds on. `fades`: the share of a swing's height gone after one radian of it (the damping ratio).
    /// The exact swing of a damped spring, so it is the same at any frame rate and never runs away.
    pub(crate) fn step(&mut self, dt: f32, w: f32, fades: f32, steepest: f32) {
        if w <= 0.0 {
            // No depth or no weight: there is no surface to swing.
            *self = Self::default();
            return;
        }
        let z = fades.clamp(0.0, 0.9);
        let (own, gone) = (w * (1.0 - z * z).sqrt(), (-z * w * dt).exp());
        let (s, c) = (own * dt).sin_cos();
        for (x, v) in self.lean.iter_mut().zip(&mut self.rate) {
            let (x0, v0) = (*x, *v);
            let b = (v0 + z * w * x0) / own;
            *x = gone * (x0 * c + b * s);
            *v = gone * (v0 * c - (own * x0 + z * w * b) * s);
        }
        // The wall and the lid stop it.
        let lean = self.lean[0].hypot(self.lean[1]);
        if lean > steepest {
            let keep = steepest.max(0.0) / lean;
            self.lean = self.lean.map(|v| v * keep);
            self.rate = self.rate.map(|v| v * 0.5);
        }
        if self.lean.iter().chain(&self.rate).all(|v| v.abs() < 1.0e-4) {
            *self = Self::default();
        }
    }

    pub(crate) fn still(&self) -> bool {
        *self == Self::default()
    }
}

/// The steepest the surface may lean and still meet the wall all round: neither under the floor nor over the top.
pub(crate) fn steepest(radius: f32, deep: f32, tall: f32) -> f32 {
    (deep.min(tall - deep).max(0.0) / radius.max(0.01)).min(0.5)
}

#[cfg(test)]
mod tests {
    use super::*;

    const G: f32 = 9.89;

    /// The home's tank, 0.85 m inside: 0.9 m of water swings once in 1.39 s.
    #[test]
    fn water_swings_at_its_own_pace_whatever_the_frame_rate() {
        let w = swing(0.85, 0.9, G);
        assert!((std::f32::consts::TAU / w - 1.39).abs() < 0.01, "{}", std::f32::consts::TAU / w);
        let mut ends = Vec::new();
        for frames in [20, 60, 240] {
            let mut s = Slosh::default();
            s.knock([0.2, 0.0], w, G);
            for _ in 0..frames {
                s.step(1.0 / frames as f32, w, 0.02, 1.0);
            }
            ends.push(s.lean[0]);
        }
        assert!(ends.iter().all(|e| (e - ends[0]).abs() < 1.0e-3), "{ends:?}");
    }

    /// A knock dies out, never grows, and leaves the water flat.
    #[test]
    fn a_knock_dies_out() {
        let w = swing(0.85, 0.9, G);
        let mut s = Slosh::default();
        s.knock([0.2, -0.1], w, G);
        let mut most = [0.0f32; 2];
        for i in 0..60 * 120 {
            s.step(1.0 / 60.0, w, 0.02, steepest(0.85, 0.9, 1.762));
            let lean = s.lean[0].hypot(s.lean[1]);
            let half = usize::from(i >= 60 * 10);
            most[half] = most[half].max(lean);
        }
        assert!(most[0] > 0.05 && most[1] < most[0] * 0.6, "{most:?}");
        assert!(s.still(), "{s:?}");
    }

    /// The surface never dips under the tank's floor nor climbs over its top, however hard the knock.
    #[test]
    fn the_wall_holds_the_water() {
        for deep in [0.0, 0.05, 0.9, 1.7, 1.762] {
            let (w, most) = (swing(0.85, deep, G), steepest(0.85, deep, 1.762));
            let mut s = Slosh::default();
            s.knock([9.0, 9.0], w.max(0.1), G);
            for _ in 0..200 {
                s.step(1.0 / 30.0, w, 0.02, most);
                let up = s.lean[0].hypot(s.lean[1]) * 0.85;
                assert!(up <= deep.min(1.762 - deep).max(0.0) + 1.0e-3, "{deep}: {up}");
            }
        }
    }
}
