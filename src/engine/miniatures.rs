//! SMALL THINGS MADE OF PARTS (2026-12-26, docs/design/surface-marks.md, "Living lines"): an engine, a coach or a piece of track, as
//! boxes and turned shapes in data/marks/living.ron, and the meshes they become. No picture and no model file: whoever wants
//! another train writes its parts, in the metres of the real one, and one number makes it small.
//!
//! x is to its left, y up from the ground it stands on, z the way it goes.

use std::collections::BTreeMap;
use std::f32::consts::TAU;

use glam::{Quat, Vec3};
use humanity_core::vertex::Vertex;
use serde::Deserialize;

use super::street_grass::dice;

type V3 = (f32, f32, f32);

fn v3((x, y, z): V3) -> Vec3 {
    Vec3::new(x, y, z)
}

fn one() -> u32 {
    1
}

fn whole() -> f32 {
    1.0
}

fn middle() -> f32 {
    0.45
}

fn twelve() -> u32 {
    12
}

/// Which way a turned shape's axis points.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Axis {
    X,
    Y,
    Z,
}

/// One part, or a row of the same.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Part {
    /// A box: the middle of it, and how long it is each way. `both`: another on the right.
    Block {
        of: String,
        at: V3,
        size: V3,
        #[serde(default)]
        both: bool,
        /// So many in a row, each so much further on.
        #[serde(default = "one")]
        times: u32,
        #[serde(default)]
        step: V3,
        /// How much narrower its top is than its foot, 0 to 1: across, and along.
        #[serde(default)]
        leans: (f32, f32),
    },
    /// A shape as a lathe makes it: from `at` on along `axis`, how far on and how thick it is there, by its radius.
    Turned {
        of: String,
        at: V3,
        axis: Axis,
        rings: Vec<(f32, f32)>,
        #[serde(default)]
        both: bool,
        #[serde(default = "one")]
        times: u32,
        #[serde(default)]
        step: V3,
        /// Sides round it.
        #[serde(default = "twelve")]
        sides: u32,
        /// How high it is for its width (or, standing up, how long): 1 is round.
        #[serde(default = "whole")]
        flat: f32,
    },
    /// Small stones, so many somewhere between two corners, the same ones each time.
    Strewn {
        of: String,
        from: V3,
        to: V3,
        size: f32,
        many: u32,
        #[serde(default)]
        both: bool,
    },
    /// Stems wound round each other: so many, ahead from `at`, as far from the middle as `round`, with so many turns on `long`.
    /// Pieces of a line go on into each other when `turns` is a whole number of steps from one stem to the next.
    Twisted {
        of: String,
        at: V3,
        long: f32,
        stems: u32,
        round: f32,
        thick: f32,
        turns: f32,
    },
    /// A leaf, a petal, a wing or a fin: from its stalk at `at` on, so long and so wide at its widest.
    Leaf {
        of: String,
        at: V3,
        long: f32,
        wide: f32,
        /// Turned to its left from straight ahead, and lifted off the ground, degrees.
        #[serde(default)]
        turned: f32,
        #[serde(default)]
        lifted: f32,
        /// How far its halves are folded up, and how far its tip hangs, as shares of its width and its length.
        #[serde(default)]
        folds: f32,
        #[serde(default)]
        hangs: f32,
        /// Where it is widest: 0.3 is near the stalk, 0.7 near the tip.
        #[serde(default = "middle")]
        widest: f32,
        /// Only its veins, a little over it: a second row beside the leaf's own.
        #[serde(default)]
        veins: bool,
        /// So many, evenly round `at`: a flower.
        #[serde(default = "one")]
        around: u32,
        #[serde(default)]
        both: bool,
    },
    /// A bolt of lightning from one place to another, with so many corners, each at most `wild` off the straight line.
    Jagged {
        of: String,
        from: V3,
        to: V3,
        thick: f32,
        kinks: u32,
        wild: f32,
        /// Another number, another bolt.
        #[serde(default)]
        like: u32,
    },
}

/// A mesh of one finish.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Shape {
    pub points: Vec<Vertex>,
    pub corners: Vec<u32>,
}

impl Shape {
    /// A flat face with four corners in turn, seen from the side `out` points to.
    fn face(&mut self, c: [Vec3; 4], out: Vec3) {
        self.bent(c, [out; 4]);
    }

    /// The same, with an own way out at each corner.
    fn bent(&mut self, c: [Vec3; 4], out: [Vec3; 4]) {
        let first = self.points.len() as u32;
        self.points.extend(c.iter().zip(out).map(|(p, n)| Vertex { position: p.to_array(), normal: n.normalize_or(Vec3::Y).to_array(), uv: [0.0; 2] }));
        // Three corners against the clock, seen from outside.
        let round = (c[1] - c[0]).cross(c[2] - c[0]) + (c[2] - c[0]).cross(c[3] - c[0]);
        let turned = round.dot(out.iter().sum()) < 0.0;
        for [a, b, d] in [[0, 1, 2], [0, 2, 3]] {
            if (c[b] - c[a]).cross(c[d] - c[a]).length_squared() > 1.0e-18 {
                let (b, d) = if turned { (d, b) } else { (b, d) };
                self.corners.extend([a, b, d].map(|i| first + i as u32));
            }
        }
    }

    pub(crate) fn block(&mut self, at: Vec3, size: Vec3, leans: (f32, f32)) {
        let h = size * 0.5;
        // Its corners by their signs, narrower at the top.
        let p = |x: f32, y: f32, z: f32| at + Vec3::new(x * h.x * if y > 0.0 { 1.0 - leans.0 } else { 1.0 }, y * h.y, z * h.z * if y > 0.0 { 1.0 - leans.1 } else { 1.0 });
        for s in [-1.0, 1.0] {
            for c in [
                [p(s, -1.0, -1.0), p(s, 1.0, -1.0), p(s, 1.0, 1.0), p(s, -1.0, 1.0)],
                [p(-1.0, s, -1.0), p(1.0, s, -1.0), p(1.0, s, 1.0), p(-1.0, s, 1.0)],
                [p(-1.0, -1.0, s), p(1.0, -1.0, s), p(1.0, 1.0, s), p(-1.0, 1.0, s)],
            ] {
                let across = (c[1] - c[0]).cross(c[3] - c[0]);
                let out = across * (across.dot((c[0] + c[1] + c[2] + c[3]) * 0.25 - at)).signum();
                self.face(c, out);
            }
        }
    }

    fn turned(&mut self, at: Vec3, axis: Axis, rings: &[(f32, f32)], sides: u32) {
        let (along, a, b) = match axis {
            Axis::X => (Vec3::X, Vec3::Y, Vec3::Z),
            Axis::Y => (Vec3::Y, Vec3::Z, Vec3::X),
            Axis::Z => (Vec3::Z, Vec3::X, Vec3::Y),
        };
        let side = |k: u32| {
            let (sin, cos) = (TAU * k as f32 / sides as f32).sin_cos();
            a * cos + b * sin
        };
        // Which way round its outline was written: on along its outside, or back.
        let round = rings.windows(2).map(|t| (t[1].0 - t[0].0) * (t[0].1 + t[1].1)).sum::<f32>().signum();
        for two in rings.windows(2) {
            let ((s0, r0), (s1, r1)) = (two[0], two[1]);
            let slope = |k: u32| (side(k) * (s1 - s0) - along * (r1 - r0)) * round;
            for k in 0..sides {
                let p = |k: u32, s: f32, r: f32| at + along * s + side(k) * r;
                let out = [slope(k), slope(k + 1), slope(k + 1), slope(k)];
                self.bent([p(k, s0, r0), p(k + 1, s0, r0), p(k + 1, s1, r1), p(k, s1, r1)], out);
            }
        }
        // Its two ends are closed, but not where they are one: that is a ring.
        for ((s, r), way) in [(rings[0], -round), (rings[rings.len() - 1], round)].into_iter().filter(|_| rings[0] != rings[rings.len() - 1]) {
            for k in (0..sides).filter(|_| r > 0.0) {
                let p = |k: u32| at + along * s + side(k) * r;
                let middle = at + along * s;
                self.face([middle, p(k), p(k + 1), middle], along * way);
            }
        }
    }

    /// A round stem through these places, as thick at each by its radius, closed at both ends.
    pub(super) fn tube(&mut self, along: &[Vec3], thick: &[f32], sides: u32) {
        let way = |n: usize| (along[(n + 1).min(along.len() - 1)] - along[n.saturating_sub(1)]).normalize_or(Vec3::Z);
        let (mut x, _) = way(0).any_orthonormal_pair();
        // The same way round all along, so that it does not twist.
        let frames: Vec<(Vec3, Vec3)> = (0..along.len())
            .map(|n| {
                x = (x - way(n) * x.dot(way(n))).normalize_or(x);
                (x, way(n).cross(x))
            })
            .collect();
        let out = |n: usize, k: u32| {
            let (sin, cos) = (TAU * k as f32 / sides as f32).sin_cos();
            frames[n].0 * cos + frames[n].1 * sin
        };
        for n in 0..along.len() - 1 {
            for k in 0..sides {
                let p = |n: usize, k: u32| along[n] + out(n, k) * thick[n];
                self.bent([p(n, k), p(n, k + 1), p(n + 1, k + 1), p(n + 1, k)], [out(n, k), out(n, k + 1), out(n + 1, k + 1), out(n + 1, k)]);
            }
        }
        for (n, back) in [(0, -1.0), (along.len() - 1, 1.0)] {
            for k in 0..sides {
                let p = |k: u32| along[n] + out(n, k) * thick[n];
                self.face([along[n], p(k), p(k + 1), along[n]], way(n) * back);
            }
        }
    }

    /// A leaf from the middle on along z, both its sides; or its veins.
    fn leaf(&mut self, (long, wide): (f32, f32), (folds, hangs, widest): (f32, f32, f32), veins: bool, steps: usize) {
        // Its half width so far on: nothing at the stalk and the tip, and most at `widest`.
        let half = |t: f32| 0.5 * wide * (std::f32::consts::PI * t.powf(0.5f32.ln() / widest.ln())).sin().max(0.0).powf(0.8);
        let at = |t: f32, x: f32| Vec3::new(x, x.abs() * folds * 2.0 - hangs * long * t * t, long * t);
        if veins {
            // A rib along the middle, and three pairs of veins from it toward the tip.
            let over = Vec3::Y * 0.012 * long;
            let mut line = |from: (f32, f32), to: (f32, f32), thick: f32| {
                let p: Vec<Vec3> = (0..=3).map(|k| k as f32 / 3.0).map(|k| at(from.0 + (to.0 - from.0) * k, from.1 + (to.1 - from.1) * k) + over).collect();
                // Flat ribbons, seen from above, narrower toward their ends.
                let across = (p[3] - p[0]).cross(Vec3::Y).normalize_or(Vec3::X) * thick;
                for k in 0..3 {
                    let (a, b) = (across * (1.0 - 0.25 * k as f32), across * (0.75 - 0.25 * k as f32));
                    self.face([p[k] - a, p[k] + a, p[k + 1] + b, p[k + 1] - b], Vec3::Y);
                }
            };
            line((0.0, 0.0), (0.96, 0.0), 0.022 * long);
            for t in [0.18, 0.38, 0.58] {
                for side in [1.0, -1.0] {
                    line((t, 0.0), (t + 0.2, side * 0.8 * half(t + 0.2)), 0.012 * long);
                }
            }
            return;
        }
        for side in [1.0f32, -1.0] {
            for n in 0..steps {
                let (a, b) = (n as f32 / steps as f32, (n + 1) as f32 / steps as f32);
                let c = [at(a, 0.0), at(a, side * half(a)), at(b, side * half(b)), at(b, 0.0)];
                let out = (c[2] - c[0]).cross(c[1] - c[3]).normalize_or(Vec3::Y);
                let out = out * out.y.signum();
                self.face(c, out);
                self.face(c.map(|p| p - out * 0.006 * long), -out);
            }
        }
    }

    /// Every point elsewhere, and every way out turned.
    pub fn placed(&mut self, at: impl Fn(Vec3) -> Vec3, turned: impl Fn(Vec3) -> Vec3) {
        for p in &mut self.points {
            (p.position, p.normal) = (at(p.position.into()).to_array(), turned(p.normal.into()).to_array());
        }
    }

    pub fn join(&mut self, other: Shape) {
        let first = self.points.len() as u32;
        self.points.extend(other.points);
        self.corners.extend(other.corners.iter().map(|i| first + i));
    }

    #[cfg(test)]
    pub fn triangles(&self) -> usize {
        self.corners.len() / 3
    }

    /// How far it reaches from its middle, each way.
    #[cfg(test)]
    pub fn reach(&self) -> (Vec3, Vec3) {
        let of = |f: fn(Vec3, Vec3) -> Vec3, from: f32| self.points.iter().fold(Vec3::splat(from), |m, p| f(m, Vec3::from(p.position)));
        (of(Vec3::min, f32::MAX), of(Vec3::max, f32::MIN))
    }
}

/// Meshes by their finish, in the order of the finishes' names.
pub type Shapes = BTreeMap<String, Shape>;

impl Part {
    pub fn finish(&self) -> &str {
        match self {
            Part::Block { of, .. } | Part::Turned { of, .. } | Part::Strewn { of, .. } | Part::Twisted { of, .. } | Part::Leaf { of, .. } | Part::Jagged { of, .. } => of,
        }
    }

    /// What is wrong with it.
    pub fn check(&self) -> Result<(), String> {
        let (times, rings) = match self {
            Part::Block { times, size, .. } => {
                if v3(*size).min_element() <= 0.0 {
                    return Err("a Block is larger than nothing each way".into());
                }
                (*times, None)
            }
            Part::Turned { times, rings, sides, flat, .. } => {
                if !(3..=48).contains(sides) || *flat <= 0.0 {
                    return Err("sides goes from 3 to 48, and flat is more than nothing".into());
                }
                (*times, Some(rings))
            }
            Part::Strewn { size, many, .. } => {
                if *size <= 0.0 || *many > 400 {
                    return Err("a stone is larger than nothing, and there are at most 400".into());
                }
                (1, None)
            }
            Part::Twisted { long, stems, thick, turns, .. } => {
                if *long <= 0.0 || *thick <= 0.0 || !(1..=8).contains(stems) || turns.abs() > 8.0 {
                    return Err("1 to 8 stems are Twisted, up to 8 turns, longer and thicker than nothing".into());
                }
                (1, None)
            }
            Part::Leaf { long, wide, widest, around, .. } => {
                if *long <= 0.0 || *wide <= 0.0 || !(0.1..=0.9).contains(widest) {
                    return Err("a Leaf is larger than nothing, and widest from 0.1 to 0.9 on".into());
                }
                (*around, None)
            }
            Part::Jagged { from, to, thick, kinks, .. } => {
                if from == to || *thick <= 0.0 || !(1..=40).contains(kinks) {
                    return Err("a Jagged bolt goes from one place to another, with 1 to 40 kinks".into());
                }
                (1, None)
            }
        };
        if !(1..=64).contains(&times) {
            return Err("times goes from 1 to 64".into());
        }
        if rings.is_some_and(|r| r.len() < 2 || r.iter().any(|(_, r)| *r < 0.0)) {
            return Err("a Turned shape has two rings or more, and none is thinner than nothing".into());
        }
        Ok(())
    }

    /// Adds it to the meshes, `scale` times as large. `coarse`: as it is a few steps off, where a leaf is some pixels wide: with fewer sides,
    /// a third of the stones, and no veins.
    pub fn add(&self, to: &mut Shapes, scale: f32, coarse: bool) {
        let shape = to.entry(self.finish().to_string()).or_default();
        let (at, both, times, step) = match self {
            Part::Block { at, both, times, step, .. } | Part::Turned { at, both, times, step, .. } => (v3(*at), *both, *times, v3(*step)),
            Part::Strewn { from, to: until, size, many, both, .. } => {
                let (many, size) = if coarse { ((many / 3).max(1), size * 1.6) } else { (*many, *size) };
                for n in 0..i64::from(many) * if *both { 2 } else { 1 } {
                    let d = |k: u32| dice([n, i64::from(many), 0, 0], k);
                    let mut at = v3(*from) + (v3(*until) - v3(*from)) * Vec3::new(d(0), d(1), d(2));
                    if n >= i64::from(many) {
                        at.x = -at.x;
                    }
                    let mut one = Shape::default();
                    let across = Vec3::new(0.6 + 0.8 * d(3), 0.4 + 0.5 * d(4), 0.6 + 0.8 * d(5)) * size;
                    let rings: &[(f32, f32)] = if coarse { &[(-0.2, 0.5), (0.5, 0.0)] } else { &[(-0.5, 0.0), (-0.1, 0.5), (0.25, 0.42), (0.5, 0.0)] };
                    one.turned(Vec3::ZERO, Axis::Y, rings, if coarse { 4 } else { 5 });
                    let turn = Quat::from_euler(glam::EulerRot::YXZ, TAU * d(6), 0.8 * d(7) - 0.4, 0.8 * d(8) - 0.4);
                    one.placed(|p| (turn * (p * across) + at) * scale, |n| (turn * (n / across)).normalize_or(Vec3::Y));
                    shape.join(one);
                }
                return;
            }
            Part::Twisted { at, long, stems, round, thick, turns, .. } => {
                let steps = ((turns.abs() * if coarse { 6.0 } else { 14.0 }).ceil() as usize).max(2);
                for k in 0..*stems {
                    let along: Vec<Vec3> = (0..=steps)
                        .map(|n| {
                            let t = n as f32 / steps as f32;
                            let (sin, cos) = (TAU * (turns * t + k as f32 / *stems as f32)).sin_cos();
                            (v3(*at) + Vec3::new(round * cos, round * sin, long * t)) * scale
                        })
                        .collect();
                    shape.tube(&along, &vec![0.5 * thick * scale; steps + 1], if coarse { 3 } else { 6 });
                }
                return;
            }
            Part::Jagged { from, to: until, thick, kinks, wild, like, .. } => {
                let (a, b) = (v3(*from), v3(*until));
                let (x, y) = (b - a).normalize().any_orthonormal_pair();
                let last = *kinks as usize + 1;
                let along: Vec<Vec3> = (0..=last)
                    .map(|n| {
                        let d = |k: u32| 2.0 * dice([n as i64, i64::from(*like), 5, 0], k) - 1.0;
                        // It goes out from both ends and is wildest in the middle.
                        let t = n as f32 / last as f32;
                        let off = wild * (4.0 * t * (1.0 - t)).sqrt();
                        (a.lerp(b, t) + x * d(0) * off + y * d(1) * off) * scale
                    })
                    .collect();
                shape.tube(&along, &vec![0.5 * thick * scale; last + 1], if coarse { 3 } else { 4 });
                return;
            }
            Part::Leaf { at, long, wide, turned, lifted, folds, hangs, widest, veins, around, both, .. } => {
                if *veins && coarse {
                    return;
                }
                for n in 0..*around {
                    for side in if *both { &[1.0f32, -1.0][..] } else { &[1.0] } {
                        let mut leaf = Shape::default();
                        leaf.leaf((long * scale, wide * scale), (*folds, *hangs, *widest), *veins, if coarse { 2 } else { 6 });
                        let turn = Quat::from_rotation_y(side * turned.to_radians() + TAU * n as f32 / *around as f32) * Quat::from_rotation_x(-lifted.to_radians());
                        let mut here = v3(*at) * scale;
                        here.x *= side;
                        leaf.placed(|p| here + turn * p, |n| turn * n);
                        shape.join(leaf);
                    }
                }
                return;
            }
        };
        for n in 0..times {
            for side in if both { &[1.0f32, -1.0][..] } else { &[1.0] } {
                let mut here = at + step * n as f32;
                here.x *= side;
                match self {
                    Part::Strewn { .. } | Part::Twisted { .. } | Part::Leaf { .. } | Part::Jagged { .. } => {}
                    Part::Block { size, leans, .. } => shape.block(here * scale, v3(*size) * scale, *leans),
                    Part::Turned { axis, rings, sides, flat, .. } => {
                        // The other side of a shape along x is its mirror image.
                        let turn = if *axis == Axis::X { *side } else { 1.0 };
                        let rings: Vec<(f32, f32)> = rings.iter().map(|(s, r)| (s * scale * turn, r * scale)).collect();
                        let mut one = Shape::default();
                        one.turned(Vec3::ZERO, *axis, &rings, if coarse { (sides / 2).max(4).min(*sides) } else { *sides });
                        let less = if *axis == Axis::Y { Vec3::new(1.0, 1.0, *flat) } else { Vec3::new(1.0, *flat, 1.0) };
                        one.placed(|p| here * scale + p * less, |n| (n / less).normalize_or(Vec3::Y));
                        shape.join(one);
                    }
                }
            }
        }
    }
}

/// All parts as meshes.
pub fn shapes(parts: &[Part], scale: f32, coarse: bool) -> Shapes {
    let mut out = Shapes::new();
    parts.iter().for_each(|p| p.add(&mut out, scale, coarse));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every corner's own triangle is seen from the side its normals point to, and the whole of a shape is closed: the faces' areas, each
    /// with the way it looks, add up to nothing.
    #[test]
    fn a_shape_is_closed_and_seen_from_outside() {
        let read = |t: &str| ron::from_str::<Part>(t).unwrap();
        for (what, volume) in [
            ("Block(of: \"a\", at: (1.0, 2.0, 3.0), size: (0.2, 0.4, 0.6))", 0.048),
            ("Block(of: \"a\", at: (1.0, 2.0, 3.0), size: (0.2, 0.4, 0.6), both: true, leans: (0.5, 0.0))", 0.072),
            ("Turned(of: \"a\", at: (0.0, 1.0, 0.0), axis: Y, rings: [(0.0, 0.5), (1.0, 0.5)], sides: 48)", 0.783),
            ("Turned(of: \"a\", at: (0.0, 1.0, 0.0), axis: Z, rings: [(1.0, 0.5), (0.0, 0.5)], sides: 48)", 0.783),
            ("Turned(of: \"a\", at: (1.0, 1.0, 0.0), axis: X, both: true, rings: [(0.0, 0.0), (1.0, 0.5)], sides: 48)", 0.522),
            ("Turned(of: \"a\", at: (1.0, 1.0, 0.0), axis: X, both: true, rings: [(0.0, 0.3), (0.0, 0.5), (1.0, 0.5), (1.0, 0.3), (0.0, 0.3)], sides: 48)", 1.0025),
            ("Turned(of: \"a\", at: (0.0, 1.0, 0.0), axis: Z, rings: [(0.0, 0.2), (0.5, 0.2), (0.5, 0.5), (1.0, 0.5)], sides: 48)", 0.4543),
        ] {
            let part = read(what);
            part.check().unwrap();
            let all = shapes(&[part], 1.0, false);
            let s = &all["a"];
            let at = |i: u32| Vec3::from(s.points[i as usize].position);
            let (mut open, mut holds) = (Vec3::ZERO, 0.0);
            for t in s.corners.chunks_exact(3) {
                let (a, b, c) = (at(t[0]), at(t[1]), at(t[2]));
                let area = (b - a).cross(c - a) * 0.5;
                for i in t {
                    assert!(area.dot(Vec3::from(s.points[*i as usize].normal)) > 0.0, "{what}: a face is seen from inside");
                }
                open += area;
                holds += a.dot(b.cross(c)) / 6.0;
            }
            assert!(open.length() < 1.0e-4, "{what} is open by {open}");
            assert!((holds - volume).abs() < 0.003, "{what} holds {holds}, not {volume}");
        }
    }

    #[test]
    fn a_broken_part_says_why() {
        for (text, why) in [
            ("Block(of: \"a\", at: (0.0, 0.0, 0.0), size: (0.0, 1.0, 1.0))", "larger than nothing"),
            ("Turned(of: \"a\", at: (0.0, 0.0, 0.0), axis: Y, rings: [(0.0, 1.0)])", "two rings"),
            ("Block(of: \"a\", at: (0.0, 0.0, 0.0), size: (1.0, 1.0, 1.0), times: 100)", "1 to 64"),
            ("Strewn(of: \"a\", from: (0.0, 0.0, 0.0), to: (1.0, 1.0, 1.0), size: 0.1, many: 1000)", "at most 400"),
        ] {
            assert!(ron::from_str::<Part>(text).unwrap().check().unwrap_err().contains(why));
        }
    }
}
