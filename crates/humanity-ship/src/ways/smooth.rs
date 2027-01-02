//! SMOOTH BODIES (2027-01-01, docs/design/ship-network.md section 4): what no box is, a boat, a small craft, a cloth over a car, told by a few
//! cuts across it in data/ways/things.ron and made into a mesh here. Between two cuts it goes over smoothly and never bulges past either,
//! so a body is as its file says at every cut.

use glam::Vec3;
use humanity_core::vertex::Vertex;
use serde::{Deserialize, Serialize};

use super::things::quarter;
use crate::det_math;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Smooth {
    pub of: String,
    /// From back to front: where along z, half how wide, its foot and its top, metres.
    pub cuts: Vec<(f32, f32, f32, f32)>,
    /// How its cuts are rounded: 2 is an oval, 4 and more a box with round corners.
    #[serde(default = "oval")]
    pub square: f32,
    /// It hangs straight down to its foot and is open there, as a cloth over something.
    #[serde(default)]
    pub hangs: bool,
    /// A cloth's folds: how deep they are at its foot, and how far from one to the next, metres.
    #[serde(default)]
    pub folds: Option<(f32, f32)>,
    /// Its cuts go up and not along: each is how high, half how wide, and from where to where along z.
    #[serde(default)]
    pub stands: bool,
    /// Its middle, across; and the same once more on the other side.
    #[serde(default)]
    pub x: f32,
    #[serde(default)]
    pub mirror: bool,
}

fn oval() -> f32 {
    2.0
}

/// The longest from one ring of faces to the next, metres.
const STEP_M: f32 = 0.4;
/// How many faces round a body that is so wide or so high from its middle out, metres: as many as look round, and no more. By fours, so
/// that one point is its top and one its foot.
const SIDES: [(f32, usize); 4] = [(0.12, 8), (0.3, 12), (0.6, 16), (f32::MAX, 20)];
/// A face smaller than this is none, square metres: where a body ends in a point.
const LEAST_M2: f32 = 5e-7;
/// An end wider than this is closed with a flat face, metres.
const OPEN_M: f32 = 0.02;

type Cut = (f32, f32, f32, f32);

impl Smooth {
    /// That it is a body at all.
    pub fn check(&self) -> Result<(), String> {
        if self.cuts.len() < 2 || self.cuts.windows(2).any(|w| w[1].0 <= w[0].0) {
            return Err("its cuts do not go on along z, two or more of them".into());
        }
        if self.cuts.iter().any(|c| c.1 < 0.0 || c.3 < c.2) || self.square < 1.0 || self.folds.is_some_and(|f| f.0 < 0.0 || f.1 < 0.05) {
            return Err("a cut, its `square` or its folds have no size".into());
        }
        Ok(())
    }

    /// The boxes round it.
    pub fn boxes(&self) -> Vec<(Vec3, Vec3)> {
        let most = |of: fn(&Cut) -> f32| self.cuts.iter().map(of).fold(f32::MIN, f32::max);
        let deep = self.folds.map_or(0.0, |f| f.0);
        let (wide, foot, top) = (most(|c| c.1) + deep, -most(|c| -c.2), most(|c| c.3));
        let (from, to) = (self.cuts.first().map_or(0.0, |c| c.0), self.cuts.last().map_or(0.0, |c| c.0));
        self.middles()
            .map(|x| {
                let (a, b) = (self.set_up(Vec3::new(-wide, foot, from)), self.set_up(Vec3::new(wide, top, to)));
                (a.min(b) + Vec3::X * x, a.max(b) + Vec3::X * x)
            })
            .collect()
    }

    /// A place of a body that lies, where it is once the body is set up.
    fn set_up(&self, p: Vec3) -> Vec3 {
        if self.stands { Vec3::new(-p.x, p.z, p.y) } else { p }
    }

    fn middles(&self) -> impl Iterator<Item = f32> {
        std::iter::once(self.x).chain(self.mirror.then_some(-self.x))
    }

    /// Its cuts, and as many between them as it takes to look smooth.
    fn rings(&self) -> Vec<Cut> {
        let step = self.folds.map_or(STEP_M, |f| f.1 / 5.0);
        let of = [|c: &Cut| c.1, |c: &Cut| c.2, |c: &Cut| c.3];
        // How steep each of the three is at every cut: nothing at a high or a low place, and never so steep that it goes past its neighbours
        // (Fritsch and Carlson, "Monotone piecewise cubic interpolation", 1980).
        let slopes = of.map(|f| {
            let on: Vec<f32> = self.cuts.windows(2).map(|w| (f(&w[1]) - f(&w[0])) / (w[1].0 - w[0].0)).collect();
            (0..self.cuts.len())
                .map(|n| match (n.checked_sub(1).map(|k| on[k]), on.get(n).copied()) {
                    (Some(a), Some(b)) if a * b > 0.0 => 2.0 * a * b / (a + b),
                    (Some(_), Some(_)) => 0.0,
                    (a, b) => a.or(b).unwrap_or(0.0),
                })
                .collect::<Vec<f32>>()
        });
        let mut out = Vec::new();
        for (n, w) in self.cuts.windows(2).enumerate() {
            let long = w[1].0 - w[0].0;
            let times = (long / step).ceil().clamp(1.0, 64.0) as usize;
            for k in 0..times {
                let t = k as f32 / times as f32;
                let (t2, t3) = (t * t, t * t * t);
                let at = |i: usize| {
                    let (a, b, sa, sb) = (of[i](&w[0]), of[i](&w[1]), slopes[i][n] * long, slopes[i][n + 1] * long);
                    a * (2.0 * t3 - 3.0 * t2 + 1.0) + sa * (t3 - 2.0 * t2 + t) + b * (3.0 * t2 - 2.0 * t3) + sb * (t3 - t2)
                };
                out.push((w[0].0 + long * t, at(0).max(0.0), at(1), at(2)));
            }
        }
        out.extend(self.cuts.last());
        out
    }

    fn sides(&self) -> usize {
        let out = self.cuts.iter().map(|c| c.1.max((c.3 - c.2) * 0.5)).fold(0.0, f32::max);
        SIDES.iter().find(|s| out < s.0).map_or(8, |s| s.1)
    }

    /// The place `k` of `sides` round the ring `c`, from its side at +x over its top.
    fn place(&self, c: Cut, k: usize, sides: usize) -> Vec3 {
        let (z, half, foot, top) = c;
        let round = if self.hangs { std::f32::consts::PI } else { std::f32::consts::TAU };
        let (s, cos) = det_math::sin_cos(k as f32 / sides as f32 * round);
        // (The sine of a half turn is not quite nothing: a cloth ends at its foot.)
        let out = |v: f32| if v.abs() < 1e-5 { 0.0 } else { det_math::powf(v.abs(), 2.0 / self.square) * v.signum() };
        let (middle, tall) = if self.hangs { (foot, top - foot) } else { ((foot + top) * 0.5, (top - foot) * 0.5) };
        let (mut x, y) = (out(cos) * half, middle + out(s) * tall);
        if let Some((deep, every)) = self.folds.filter(|_| top > foot) {
            let low = 1.0 - ((y - foot) / (top - foot)).clamp(0.0, 1.0);
            x += out(cos) * deep * low * low * det_math::sin(z / every * std::f32::consts::TAU + if cos > 0.0 { 0.0 } else { 1.7 });
        }
        Vec3::new(x, y, z)
    }

    /// It standing at `at`, turned so many quarters round, put among the shapes of its paint.
    pub fn stand(&self, v: &mut Vec<Vertex>, ix: &mut Vec<u32>, colour: Option<[f32; 2]>, at: Vec3, turned: u32) {
        let (rings, sides) = (self.rings(), self.sides());
        let spots: Vec<Vec<Vec3>> = rings.iter().map(|c| (0..=sides).map(|k| self.place(*c, k, sides)).collect()).collect();
        let is_one = |[a, b, c]: [Vec3; 3]| (b - a).cross(c - a).length() * 0.5 > LEAST_M2;
        let uv = |p: Vec3| colour.unwrap_or([p.z, p.x + p.y]);
        for x in self.middles() {
            let mut put = |p: Vec3, normal: Vec3| {
                v.push(Vertex { position: (quarter(self.set_up(p) + Vec3::X * x, turned) + at).to_array(), normal: quarter(self.set_up(normal), turned).to_array(), uv: uv(p) });
                v.len() as u32 - 1
            };
            let mut slots = Vec::new();
            for n in 0..rings.len() {
                let (back, on) = (&spots[n.saturating_sub(1)], &spots[(n + 1).min(rings.len() - 1)]);
                for k in 0..=sides {
                    let (a, b) = if self.hangs { (k.saturating_sub(1), (k + 1).min(sides)) } else { ((k + sides - 1) % sides, (k + 1) % sides) };
                    let normal = (spots[n][b] - spots[n][a]).cross(on[k] - back[k]).normalize_or(Vec3::Z * if n == 0 { -1.0 } else { 1.0 });
                    slots.push(put(spots[n][k], normal));
                }
            }
            for (n, near) in [(0, true), (rings.len() - 1, false)].into_iter().filter(|(n, _)| rings[*n].1 > OPEN_M) {
                let ring: Vec<u32> = spots[n].iter().map(|p| put(*p, if near { Vec3::NEG_Z } else { Vec3::Z })).collect();
                for k in (1..sides).filter(|k| is_one([0, *k, *k + 1].map(|i| spots[n][i]))) {
                    ix.extend(if near { [ring[0], ring[k + 1], ring[k]] } else { [ring[0], ring[k], ring[k + 1]] });
                }
            }
            for n in 0..rings.len() - 1 {
                for k in 0..sides {
                    let [a, b, c, d] = [(n, k), (n, k + 1), (n + 1, k), (n + 1, k + 1)];
                    for corners in [[a, b, c], [b, d, c]] {
                        if is_one(corners.map(|(n, k)| spots[n][k])) {
                            ix.extend(corners.map(|(n, k)| slots[n * (sides + 1) + k]));
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn boat() -> Smooth {
        Smooth { of: "white".into(), cuts: vec![(-2.0, 0.0, 0.5, 0.9), (-1.0, 0.8, 0.1, 1.0), (1.0, 0.8, 0.1, 1.0), (1.5, 0.6, 0.2, 0.9)], square: 3.0, hangs: false, folds: None, stands: false, x: 0.0, mirror: false }
    }

    /// IT IS AS ITS FILE SAYS: it goes through every cut, bulges past none, and every face of it looks outward, closed or hanging.
    #[test]
    fn a_smooth_body_goes_through_its_cuts_and_looks_outward() {
        let cloth = Smooth { hangs: true, folds: Some((0.04, 0.5)), cuts: vec![(-2.0, 0.9, 0.0, 0.8), (0.0, 0.9, 0.0, 1.5), (2.0, 0.9, 0.0, 0.9)], ..boat() };
        for body in [boat(), cloth] {
            body.check().expect("a body");
            let (mut v, mut ix) = (Vec::new(), Vec::new());
            body.stand(&mut v, &mut ix, None, Vec3::ZERO, 0);
            let (lo, hi) = body.boxes()[0];
            for p in v.iter().map(|v| Vec3::from(v.position)) {
                assert!(p.cmpge(lo - 1e-4).all() && p.cmple(hi + 1e-4).all(), "{p} is past {lo} to {hi}");
            }
            for c in &body.cuts {
                let top = v.iter().filter(|v| (v.position[2] - c.0).abs() < 1e-5).map(|v| v.position[1]).fold(f32::MIN, f32::max);
                assert!((top - c.3).abs() < 1e-3, "at z {} it is {top} high and not {}", c.0, c.3);
            }
            let inside = |p: Vec3| Vec3::new(0.0, 0.5, p.z.clamp(-1.0, 1.0));
            // (A bow that ends in a point has no face without a size there.)
            for t in ix.chunks_exact(3) {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(v[i as usize].position));
                let face = (b - a).cross(c - a);
                assert!(face.length() > LEAST_M2, "a face at {a} has no size");
                if face.length() > 1e-5 {
                    assert!(face.dot((a + b + c) / 3.0 - inside((a + b + c) / 3.0)) > -1e-5, "the face at {a} looks inward");
                    assert!(face.dot(Vec3::from(v[t[0] as usize].normal)) > -1e-5, "and is lit from inside");
                }
            }
        }
    }
}
