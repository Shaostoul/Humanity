//! SHRUBS, FERNS, TUFTS OF GRASS AND STONES (2026-12-27, docs/design/whole-earth-maps.md, "Rung 8 in detail"): what stands in the
//! beds of the map's houses and on a town hall's green. Each is a handful of flat faces in one colour, lit as the round thing it
//! stands for (`Face::about`): enough for one you walk past, no garden plant you look into (those are `plant_mesh`).

use glam::{Vec2, Vec3};
use humanity_core::det_math::{cos, sin};
use serde::Deserialize;

use crate::houses::{Build, Dice, Face, Wears};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub enum Habit {
    /// Round and leafy: salal, a young rhododendron.
    Shrub,
    /// Fronds that arch out of one middle: sword fern.
    Fern,
    /// A tuft of blades: dune grass, sedge.
    Grass,
    Stone,
}

/// How many corners a ring of a round thing has.
const SIDES: usize = 7;

impl Build {
    /// One that stands at `mid`, `wide` metres across and `high` metres up.
    pub(crate) fn grown(&self, habit: Habit, wears: Wears, mid: Vec2, (wide, high): (f32, f32), dice: &mut Dice) -> Vec<Face> {
        let r = wide * 0.5;
        let (mut out, about) = match habit {
            // Its leaves stand out of a body that keeps the light from coming through.
            Habit::Shrub => {
                let mut f = self.body(wears, mid, [(0.62, 0.0), (0.84, 0.5), (0.5, 0.86)].map(|(k, z)| (r * k, high * z)), high * 0.92, 1.0, dice);
                f.extend(self.leaves(wears, mid, r, high, dice));
                (f, 0.35)
            }
            Habit::Stone => (self.body(wears, mid, [(0.95, -0.2), (1.0, 0.45), (0.6, 0.85)].map(|(k, z)| (r * k, high * z)), high, 0.72, dice), 0.2),
            Habit::Fern => (self.blades(wears, mid, (11, 3), (r, high), 0.15, dice), -0.6),
            Habit::Grass => (self.blades(wears, mid, (18, 2), (r, high), 0.035, dice), -0.8),
        };
        let middle = self.turned(mid.extend(high * about));
        out.iter_mut().for_each(|f| f.about = Some(middle));
        out
    }

    /// A closed round body of three rings (how wide, how high) and a tip at `top`; no corner lies nearer than `least` of its ring.
    fn body(&self, wears: Wears, mid: Vec2, rings: [(f32, f32); 3], top: f32, least: f32, dice: &mut Dice) -> Vec<Face> {
        let turn = dice.between((0.0, 1.0));
        let grown: [f32; SIDES] = std::array::from_fn(|_| dice.between((least, 1.0)));
        let at = |k: usize, (r, z): (f32, f32)| {
            let a = (k as f32 + turn) / SIDES as f32 * std::f32::consts::TAU;
            (mid + Vec2::new(cos(a), sin(a)) * r * grown[k % SIDES]).extend(z)
        };
        let uv = |p: Vec3| Vec2::new(p.x + p.z * 0.6, p.y + p.z * 0.8);
        let mut out = Vec::with_capacity(3 * SIDES);
        for k in 0..SIDES {
            for w in rings.windows(2) {
                let c = [at(k, w[0]), at(k + 1, w[0]), at(k + 1, w[1]), at(k, w[1])];
                out.push(self.face(wears, c, c.map(uv)));
            }
            let c = [at(k, rings[2]), at(k + 1, rings[2]), mid.extend(top), mid.extend(top)];
            out.push(self.face(wears, c, c.map(uv)));
        }
        out
    }

    /// Leaves all over a shrub, each a pointed face that stands out from it, more of them the larger it is.
    fn leaves(&self, wears: Wears, mid: Vec2, r: f32, high: f32, dice: &mut Dice) -> Vec<Face> {
        let n = (90.0 * r * high.max(0.4)).clamp(18.0, 64.0) as usize;
        (0..n)
            .map(|k| {
                // Spread evenly round and up by the golden angle.
                let (up, a) = ((k as f32 + 0.5) / n as f32, k as f32 * 2.399_963);
                let round = Vec2::new(cos(a), sin(a));
                // How wide the body is at that height.
                let wide = (1.0 - (up - 0.42) * (up - 0.42) * 1.7).max(0.3).sqrt();
                let from = (mid + round * (r * 0.8 * wide)).extend(high * (0.08 + 0.78 * up));
                let (long, half) = (dice.between((0.09, 0.15)), dice.between((0.025, 0.045)));
                let out = round.extend(dice.between((0.1, 0.9)) + up).normalize_or(Vec3::Z);
                let (side, tip) = (round.perp().extend(dice.between((-0.4, 0.4))) * half, from + out * long);
                let uv = |p: Vec3| Vec2::new(p.x + p.z * 0.6, p.y + p.z * 0.8);
                let c = [from - side, from + side, tip, tip];
                self.face(wears, c, c.map(uv))
            })
            .collect()
    }

    /// `n` blades out of one spot, each of `pieces` pieces, arching out to `r` and up to `high`, `wide` metres wide where they are
    /// widest. Seen from both sides.
    fn blades(&self, wears: Wears, mid: Vec2, (n, pieces): (usize, usize), (r, high): (f32, f32), wide: f32, dice: &mut Dice) -> Vec<Face> {
        let mut out = Vec::with_capacity(2 * n * pieces);
        for k in 0..n {
            let a = (k as f32 + dice.between((-0.3, 0.3))) / n as f32 * std::f32::consts::TAU;
            let (round, far, up) = (Vec2::new(cos(a), sin(a)), r * dice.between((0.65, 1.0)), high * dice.between((0.7, 1.0)));
            let side = round.perp().extend(0.0) * (wide * 0.5);
            // Up first, then out and over.
            let at = |t: f32| (mid + round * (far * t * (0.35 + 0.65 * t))).extend(up * (2.2 * t - 1.35 * t * t) / 0.9);
            let half = |t: f32| if t >= 1.0 { 0.0 } else { (0.45 + 1.1 * t) * (1.0 - t * 0.5) };
            for i in 0..pieces {
                let (s, t) = (i as f32 / pieces as f32, (i + 1) as f32 / pieces as f32);
                let (p, q, u, v) = (at(s), at(t), side * half(s), side * half(t));
                let long = (q - p).length();
                let uv = [Vec2::ZERO, Vec2::new(wide, 0.0), Vec2::new(wide, long), Vec2::new(0.0, long)];
                out.push(self.face(wears, [p + u, p - u, q - v, q + v], uv));
                out.push(self.face(wears, [p - u, p + u, q + v, q - v], uv));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::houses::Part;

    /// Each keeps within its size and has no face that is none, and a body's faces look out of it.
    #[test]
    fn they_keep_to_their_size() {
        let (b, wears) = (Build::new(), Wears::Part(Part::Shrub, 0));
        for (habit, most) in [(Habit::Shrub, 100), (Habit::Fern, 70), (Habit::Grass, 75), (Habit::Stone, 25)] {
            for seed in 0..20 {
                let mid = Vec2::new(3.0, -2.0);
                let f = b.grown(habit, wears, mid, (0.9, 0.7), &mut Dice::of_spot((f64::from(seed), 1.0)));
                assert!(f.len() <= most, "{habit:?}: {} faces", f.len());
                for face in &f {
                    assert!(face.normal().length() > 0.99, "{habit:?}: {face:?}");
                    for c in face.corners {
                        assert!((c.truncate() - mid).length() < 0.65 && c.z > -0.2 && c.z < 0.95, "{habit:?}: {c}");
                    }
                }
                if habit == Habit::Stone {
                    let out = |f: &Face| f.normal().dot((f.corners[0] + f.corners[2]) * 0.5 - mid.extend(0.3));
                    assert!(f.iter().all(|f| out(f) > 0.0), "a stone is inside out");
                }
            }
        }
    }
}
