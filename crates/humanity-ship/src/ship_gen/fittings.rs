//! WHAT STANDS ON THE DISC'S BACK (2026-12-24; the fleet study
//! docs/reference/research/2026-12-23-mothership-family, "What stands on our disc and spine"): the piers
//! where ships berth, the tanks, the engines, the cooling blades, the rails, the hatches and the painted
//! figures. A LIST IN DATA (gen_rules.ron's `discs.back`): a form, its sizes, how many, how far out and
//! which way round. A new thing on the disc is a new row there, and a row in drums.ron for its look.
//!
//! WHERE A ROW'S THINGS STAND. `count` of them evenly round the axis. The first is the middle of the
//! first town centre's stretch, straight down in the ring's frame, or `turned` of the way to the next.
//! `out` is from the axis to a thing's middle, or from the disc's rim outward (so a bigger disc keeps its
//! thrusters at its rim). `beside_m` moves it round the disc in a straight line, `foot_m` off the plate.
//!
//! They are drawn as they are, flat or smooth faces with no levels between (shell.rs's `Walls`), seen only
//! from behind the ship. THE BUDGET, stated before it was built: under 20,000 faces, 0.1 ms a frame when the
//! whole disc is in view, nothing from aboard (each row is left out of a view it is not in); nothing sent.
//!
//! Not yet: ships at the berths, lights, the cranes at work, and the disc standing still while the
//! rings turn (mast.rs says the same of its mirror).

use std::f64::consts::{PI, SQRT_2, TAU};

use glam::DVec3;
use serde::{Deserialize, Serialize};

use super::Shape;
use crate::det_math;

/// One row of the list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fitting {
    /// What it is: its look by drums.ron's `materials`, its name by en.json's `ship_gen.parts`.
    pub role: String,
    pub form: Form,
    pub count: u64,
    /// Where its middle stands on the line out from the axis.
    pub out: Place,
    /// How much of the way from one to the next the first stands past the first town centre's middle.
    #[serde(default)]
    pub turned: f64,
    /// How far to the side of that line, metres, the way the ring's columns are counted.
    #[serde(default)]
    pub beside_m: f64,
    /// How far off the plate its foot stands, metres; under 0, down the rim.
    #[serde(default)]
    pub foot_m: f64,
    /// What each weighs besides the disc's own frame, tonnes (a tank full).
    #[serde(default)]
    pub each_t: f64,
}

/// Metres out from the axis, or out from the rim (under 0, in from it).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Place {
    Axis(f64),
    Rim(f64),
}

/// A thing's form, its foot on the plate. `out` runs away from the axis, `round` across that, `high` off the plate.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Form {
    Box { out_m: f64, round_m: f64, high_m: f64 },
    /// Round, standing on its flat end.
    Drum { radius_m: f64, high_m: f64 },
    Ball { radius_m: f64 },
    /// The outer half of a ball.
    Dome { radius_m: f64 },
    /// A bowl open away from the plate, its rim `deep_m` off its middle.
    Dish { radius_m: f64, deep_m: f64 },
    /// A track round the whole disc, `wide_m` across.
    Hoop { wide_m: f64, high_m: f64 },
    /// A painted figure: 1 on the first, 2 on the next.
    Figure { tall_m: f64, stroke_m: f64, head: Head },
}

/// Which way a painted figure's head points. A runway's numbers stand upright to whoever comes in over them, so on the disc, where craft
/// come in from the rim, it is toward the axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Head {
    Axis,
    Rim,
}

/// A flat or bent face of four corners, seen from the side its normals point to: corner 0-1 across corner 0-3.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quad {
    pub at: [DVec3; 4],
    pub normals: [DVec3; 4],
}

impl Quad {
    /// A flat one, facing as its corners go.
    pub fn flat(at: [DVec3; 4]) -> Quad {
        // Two corners may meet, for a face of three.
        let n = (at[1] - at[0]).cross(at[3] - at[0]) + (at[2] - at[1]).cross(at[3] - at[1]);
        Quad { at, normals: [n.normalize_or_zero(); 4] }
    }
}

/// A painted figure stands this far off what it is painted on, metres, so the two never show through one another.
const PAINT_M: f64 = 0.05;
/// How many flat sides a round thing has round it.
const SIDES: usize = 32;
/// A track round the whole disc.
const HOOP_SIDES: usize = 256;

impl Form {
    /// How far it reaches from its middle: away from the axis, round, and off its foot.
    fn reach(&self) -> (f64, f64, f64) {
        match *self {
            Form::Box { out_m, round_m, high_m } => (out_m / 2.0, round_m / 2.0, high_m),
            Form::Drum { radius_m, high_m } => (radius_m, radius_m, high_m),
            Form::Ball { radius_m } => (radius_m, radius_m, 2.0 * radius_m),
            Form::Dome { radius_m } => (radius_m, radius_m, radius_m),
            Form::Dish { radius_m, deep_m } => (radius_m, radius_m, deep_m),
            Form::Hoop { wide_m, high_m } => (wide_m / 2.0, 0.0, high_m),
            // A slanted stroke's square end reaches past its corner by the square's diagonal.
            Form::Figure { tall_m, stroke_m, .. } => ((tall_m + stroke_m * SQRT_2) / 2.0, (tall_m * FIGURE_WIDE + stroke_m * SQRT_2) / 2.0, PAINT_M),
        }
    }

    fn sizes(&self) -> [f64; 3] {
        match *self {
            Form::Box { out_m, round_m, high_m } => [out_m, round_m, high_m],
            Form::Drum { radius_m, high_m } => [radius_m, high_m, 1.0],
            Form::Ball { radius_m } | Form::Dome { radius_m } => [radius_m, 1.0, 1.0],
            Form::Dish { radius_m, deep_m } => [radius_m, deep_m, 1.0],
            Form::Hoop { wide_m, high_m } => [wide_m, high_m, 1.0],
            Form::Figure { tall_m, stroke_m, .. } => [tall_m, stroke_m, 1.0],
        }
    }
}

impl Fitting {
    /// Err when a row makes nothing that can stand.
    pub fn check(&self) -> Result<(), String> {
        let why = if self.form.sizes().iter().any(|s| !(*s > 0.0)) {
            "a size is not over 0"
        } else if self.count == 0 || self.count > 1024 {
            "its count is not 1 to 1,024"
        } else if self.each_t < 0.0 {
            "its weight is under 0"
        } else if self.role.is_empty() {
            "it has no role"
        } else {
            return Ok(());
        };
        Err(format!("discs.back, \"{}\": {why}", self.role))
    }

    /// Its shape on a disc `disc_r` in radius whose back is at `x`; None where a disc so small has no room for it: one
    /// placed from the axis would reach past the rim, or one placed from the rim past the axis.
    pub(super) fn shape(&self, x: f64, disc_r: f64) -> Option<Shape> {
        let (reach, _, _) = self.form.reach();
        let (out_m, room) = match self.out {
            Place::Axis(m) => (m, m + reach <= disc_r),
            Place::Rim(m) => (disc_r + m, disc_r + m >= reach),
        };
        room.then_some(Shape::Fittings { x: x + self.foot_m, form: self.form, count: self.count, out_m, turned: self.turned, beside_m: self.beside_m })
    }
}

/// How far a shape of `Shape::Fittings` reaches: along the axis from, to, and out from it.
pub(super) fn extent(x: f64, form: &Form, out_m: f64, beside_m: f64) -> (f64, f64, f64) {
    let (out, round, high) = form.reach();
    (x, x + high, crate::det_math::hypot(out_m + out, beside_m.abs() + round))
}

/// Every face of a row's things whose middles stand from `t0` to `t1` round the axis.
pub(super) fn quads(shape: &Shape, (t0, t1): (f64, f64)) -> Vec<Quad> {
    let Shape::Fittings { x, form, count, out_m, turned, beside_m } = *shape else { return Vec::new() };
    let mut list = Vec::new();
    for k in 0..count {
        let th = ((k as f64 + turned) / count as f64 * TAU).rem_euclid(TAU);
        if !matches!(form, Form::Hoop { .. }) && (th < t0 || th > t1) {
            continue;
        }
        let (s, c) = det_math::sin_cos(th);
        // Its own three ways: out from the axis, round it, and off the plate.
        let (out, round) = (DVec3::new(0.0, -c, s), DVec3::new(0.0, s, c));
        let at = Stand { o: DVec3::X * x + out * out_m + round * beside_m, out, round };
        match form {
            Form::Box { out_m, round_m, high_m } => cuboid(&mut list, &at, out_m, round_m, high_m),
            Form::Drum { radius_m: r, high_m } => {
                let side = |a: f64| (at.point(r, a, high_m), at.way(a));
                let foot = |a: f64| (at.point(r, a, 0.0), at.way(a));
                for i in 0..SIDES {
                    let (a, b) = (turn(i, SIDES), turn(i + 1, SIDES));
                    let ((p, n), (q, m)) = (foot(a), foot(b));
                    list.push(facing(Quad { at: [p, q, side(b).0, side(a).0], normals: [n, m, m, n] }));
                    list.push(facing(Quad { at: [at.up(high_m), side(a).0, side(b).0, side(b).0], normals: [DVec3::X; 4] }));
                }
            }
            Form::Ball { radius_m } => ball(&mut list, &at, radius_m, radius_m, PI),
            Form::Dome { radius_m } => ball(&mut list, &at, radius_m, 0.0, PI / 2.0),
            Form::Dish { radius_m, deep_m } => {
                const RINGS: usize = 8;
                // A paraboloid: it leans more the further out.
                let place = |i: usize, k: usize| {
                    let (u, a) = (k as f64 / RINGS as f64, turn(i, SIDES));
                    let lean = 2.0 * deep_m * u / radius_m;
                    (at.point(radius_m * u, a, deep_m * u * u), (DVec3::X - at.way(a) * lean).normalize())
                };
                for i in 0..SIDES {
                    for k in 0..RINGS {
                        let four = [place(i, k), place(i, k + 1), place(i + 1, k + 1), place(i + 1, k)];
                        // Its back, and its bowl a hand off that.
                        list.push(facing(Quad { at: four.map(|p| p.0), normals: four.map(|p| -p.1) }));
                        list.push(facing(Quad { at: four.map(|p| p.0 + p.1 * 0.1), normals: four.map(|p| p.1) }));
                    }
                }
            }
            Form::Hoop { wide_m, high_m } => {
                let on = |r: f64, i: usize, up: f64| {
                    let (s, c) = det_math::sin_cos(turn(i, HOOP_SIDES));
                    (DVec3::new(x + up, -r * c, r * s), DVec3::new(0.0, -c, s))
                };
                let (a, b) = (out_m - wide_m / 2.0, out_m + wide_m / 2.0);
                for i in 0..HOOP_SIDES {
                    let mid = turn(i, HOOP_SIDES) + PI / HOOP_SIDES as f64;
                    if mid < t0 || mid > t1 {
                        continue;
                    }
                    let four = |r0: f64, r1: f64, u0: f64, u1: f64| [on(r0, i, u0), on(r1, i, u1), on(r1, i + 1, u1), on(r0, i + 1, u0)];
                    list.push(facing(Quad { at: four(a, b, high_m, high_m).map(|p| p.0), normals: [DVec3::X; 4] }));
                    for (r, way) in [(a, -1.0), (b, 1.0)] {
                        let side = four(r, r, 0.0, high_m);
                        list.push(facing(Quad { at: side.map(|p| p.0), normals: side.map(|p| p.1 * way) }));
                    }
                }
            }
            Form::Figure { tall_m, stroke_m, head } => figure(&mut list, &at, k + 1, (tall_m, stroke_m), head),
        }
    }
    list
}

/// Where one thing stands, and its ways.
struct Stand {
    o: DVec3,
    out: DVec3,
    round: DVec3,
}

impl Stand {
    /// `r` from its own middle line, `a` round that, `up` off its foot.
    fn point(&self, r: f64, a: f64, up: f64) -> DVec3 {
        self.up(up) + self.way(a) * r
    }

    fn way(&self, a: f64) -> DVec3 {
        let (s, c) = det_math::sin_cos(a);
        self.out * c + self.round * s
    }

    fn up(&self, up: f64) -> DVec3 {
        self.o + DVec3::X * up
    }
}

/// The `i`th of `n` steps round a circle; the last lands on the first exactly.
fn turn(i: usize, n: usize) -> f64 {
    (i % n) as f64 / n as f64 * TAU
}

/// `q` with its corners going the way its normals point.
fn facing(q: Quad) -> Quad {
    if Quad::flat(q.at).normals[0].dot(q.normals.iter().sum()) >= 0.0 {
        return q;
    }
    let ([a, b, c, d], [i, j, k, l]) = (q.at, q.normals);
    Quad { at: [a, d, c, b], normals: [i, l, k, j] }
}

/// A box on its foot, which nobody sees: five faces, and a sixth for one that stands off the plate.
fn cuboid(list: &mut Vec<Quad>, at: &Stand, out_m: f64, round_m: f64, high_m: f64) {
    let (o, r, u) = (at.out * (out_m / 2.0), at.round * (round_m / 2.0), DVec3::X * (high_m / 2.0));
    let mid = at.o + u;
    for (n, a, b) in [(o, r, u), (-o, r, u), (r, o, u), (-r, o, u), (u, o, r), (-u, o, r)] {
        list.push(facing(Quad { at: [mid + n - a - b, mid + n + a - b, mid + n + a + b, mid + n - a + b], normals: [n.normalize(); 4] }));
    }
}

/// A ball whose middle stands `mid_m` off the foot, from its top as far as `to` radians down.
fn ball(list: &mut Vec<Quad>, at: &Stand, radius_m: f64, mid_m: f64, to: f64) {
    let down = (SIDES as f64 / 2.0 * to / PI).round() as usize;
    let place = |i: usize, k: usize| {
        let (s, c) = det_math::sin_cos(to * k as f64 / down as f64);
        let n = DVec3::X * c + at.way(turn(i, SIDES)) * s;
        (at.up(mid_m) + n * radius_m, n)
    };
    for i in 0..SIDES {
        for k in 0..down {
            let four = [place(i, k), place(i, k + 1), place(i + 1, k + 1), place(i + 1, k)];
            list.push(facing(Quad { at: four.map(|p| p.0), normals: four.map(|p| p.1) }));
        }
    }
}

/// How wide a figure is for its height.
const FIGURE_WIDE: f64 = 0.55;

/// The strokes a figure is painted in, corner to corner: across 0 to 1, up 0 to 1.
fn strokes(digit: u64) -> &'static [&'static [(f64, f64)]] {
    match digit {
        0 => &[&[(0.3, 0.0), (0.7, 0.0), (1.0, 0.2), (1.0, 0.8), (0.7, 1.0), (0.3, 1.0), (0.0, 0.8), (0.0, 0.2), (0.3, 0.0)]],
        1 => &[&[(0.15, 0.78), (0.5, 1.0), (0.5, 0.0)], &[(0.15, 0.0), (0.85, 0.0)]],
        2 => &[&[(0.0, 0.8), (0.3, 1.0), (0.7, 1.0), (1.0, 0.8), (1.0, 0.6), (0.0, 0.0), (1.0, 0.0)]],
        3 => &[&[(0.0, 1.0), (1.0, 1.0), (0.45, 0.6), (0.7, 0.6), (1.0, 0.42), (1.0, 0.18), (0.7, 0.0), (0.3, 0.0), (0.0, 0.16)]],
        4 => &[&[(0.75, 0.0), (0.75, 1.0), (0.0, 0.3), (1.0, 0.3)]],
        5 => &[&[(1.0, 1.0), (0.1, 1.0), (0.0, 0.55), (0.7, 0.6), (1.0, 0.42), (1.0, 0.18), (0.7, 0.0), (0.3, 0.0), (0.0, 0.16)]],
        6 => &[&[(0.9, 1.0), (0.4, 0.9), (0.0, 0.5), (0.0, 0.2), (0.3, 0.0), (0.7, 0.0), (1.0, 0.2), (1.0, 0.4), (0.7, 0.58), (0.3, 0.58), (0.0, 0.42)]],
        7 => &[&[(0.0, 1.0), (1.0, 1.0), (0.35, 0.0)]],
        8 => &[
            &[(0.3, 0.54), (0.0, 0.7), (0.0, 0.85), (0.3, 1.0), (0.7, 1.0), (1.0, 0.85), (1.0, 0.7), (0.7, 0.54), (0.3, 0.54), (0.0, 0.38), (0.0, 0.16), (0.3, 0.0), (0.7, 0.0), (1.0, 0.16), (1.0, 0.38), (0.7, 0.54)],
        ],
        _ => &[&[(0.1, 0.0), (0.6, 0.1), (1.0, 0.5), (1.0, 0.8), (0.7, 1.0), (0.3, 1.0), (0.0, 0.8), (0.0, 0.6), (0.3, 0.42), (0.7, 0.42), (1.0, 0.58)]],
    }
}

/// `number` painted at `at`, read from behind the ship, its head the way `head` says.
fn figure(list: &mut Vec<Quad>, at: &Stand, number: u64, (tall_m, stroke_m): (f64, f64), head: Head) {
    let digits: Vec<u64> = number.to_string().bytes().map(|b| u64::from(b - b'0')).collect();
    let (wide, step) = (tall_m * FIGURE_WIDE, tall_m * FIGURE_WIDE + 2.0 * stroke_m);
    // Reading runs to the right with the head up. Seen from behind (looking along -x) that is this way round.
    let up = if head == Head::Axis { -at.out } else { at.out };
    let right = up.cross(DVec3::X);
    let half = stroke_m / 2.0;
    for (n, digit) in digits.iter().enumerate() {
        let from = (n as f64 - (digits.len() - 1) as f64 / 2.0) * step - wide / 2.0;
        let place = |(u, v): (f64, f64)| at.up(PAINT_M) + right * (from + u * wide) + up * ((v - 0.5) * tall_m);
        for line in strokes(*digit) {
            for w in line.windows(2) {
                let (a, b) = (place(w[0]), place(w[1]));
                let along = (b - a).normalize_or_zero() * half;
                let across = along.cross(DVec3::X);
                // Each stroke runs half its width past its ends, so two meet with no notch.
                let (a, b) = (a - along, b + along);
                list.push(facing(Quad { at: [a - across, b - across, b + across, a + across], normals: [DVec3::X; 4] }));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::shell::{Cutaway, Shell};
    use super::super::{generate, GenData, ShipPlan};
    use super::*;

    fn steel_ship() -> (GenData, ShipPlan) {
        let d = GenData::load(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the ship generator's data loads");
        let order = d.orders.iter().find(|(i, _)| i == "steel_ship").expect("the steel ship's order").1.clone();
        let p = generate("steel_ship", &order, &d.rules, &d.bow);
        (d, p)
    }

    /// The disc's back (where its plate ends along the axis) and its radius.
    fn plate(p: &ShipPlan) -> (f64, f64) {
        match p.parts.iter().find(|q| q.role == "disc_frame").expect("the disc").shape {
            Shape::Ring { x1, r_out, .. } => (x1, r_out),
            ref s => panic!("the disc is {s:?}"),
        }
    }

    const WHOLE: (f64, f64) = (0.0, TAU);

    /// EVERY ROW STANDS, on or behind the plate and none of it in front of the disc, and the whole list keeps to its
    /// budget of faces.
    #[test]
    fn fittings_every_row_stands_on_the_disc() {
        let (d, p) = steel_ship();
        let (x, r) = plate(&p);
        let rows: Vec<_> = p.parts.iter().filter(|q| matches!(q.shape, Shape::Fittings { .. })).collect();
        assert_eq!(rows.len(), d.rules.discs.back.len(), "a row too far out for the disc is left out");
        let mut faces = 0;
        for (part, f) in rows.iter().zip(&d.rules.discs.back) {
            assert_eq!(part.role, f.role);
            let all = quads(&part.shape, WHOLE);
            assert!(!all.is_empty(), "{} has no faces", part.id);
            faces += all.len();
            let (x0, x1, out) = super::super::parts::shape_extent(&part.shape, &p.rings);
            for q in &all {
                for c in q.at {
                    let far = (c.y * c.y + c.z * c.z).sqrt();
                    assert!(c.x >= x0 - 1e-6 && c.x <= x1 + 0.2 && far <= out + 1e-6, "{}: {c:?} is outside {x0} to {x1}, {out} out", part.id);
                    assert!(c.x > x - d.rules.discs.deep_m && (c.x > x - 0.2 || far > r - 1e-6), "{}: {c:?} stands inside the disc", part.id);
                }
            }
        }
        eprintln!("{faces} faces on the disc's back");
        assert!(faces < 21_000, "{faces} faces");
    }

    /// EVERY FACE LOOKS OUT of what it is part of: its corners go round the way its normals point, and a closed form's
    /// faces close round the room inside it (the volume they enclose comes out over 0, and right for a box).
    #[test]
    fn fittings_faces_look_outward() {
        let (_, p) = steel_ship();
        for part in &p.parts {
            let Shape::Fittings { form, count, .. } = part.shape else { continue };
            let all = quads(&part.shape, WHOLE);
            for q in &all {
                let n = Quad::flat(q.at).normals[0];
                assert!(q.normals.iter().all(|m| (m.length() - 1.0).abs() < 1e-6 && m.dot(n) > 0.5), "{}: {q:?}", part.id);
            }
            if let Form::Box { out_m, round_m, high_m } = form {
                // From a point near them, or metres measured from the axis would drown the sum.
                let o = all[0].at[0];
                let sixth = |a: DVec3, b: DVec3, c: DVec3| (a - o).dot((b - o).cross(c - o)) / 6.0;
                let first = &all[..all.len() / count as usize];
                let m3: f64 = first.iter().map(|q| sixth(q.at[0], q.at[1], q.at[2]) + sixth(q.at[0], q.at[2], q.at[3])).sum();
                let want = out_m * round_m * high_m;
                assert!((m3 / want - 1.0).abs() < 1e-6, "{}: {m3} m3, not {want}", part.id);
            }
        }
    }

    /// Whether `out` metres from the axis at `th` round is on a thing standing on the plate, or within `clear_m` of one.
    fn taken(p: &ShipPlan, out: f64, th: f64, clear_m: f64) -> Option<String> {
        p.parts.iter().find_map(|part| {
            let Shape::Fittings { form, count, out_m, turned, beside_m, .. } = part.shape else { return None };
            // The hatches themselves, the rails (a hatch may open beside one) and paint take up nothing.
            if ["disc_hatch", "disc_rail", "disc_figure", "disc_crane", "disc_glow", "disc_edge"].contains(&part.role) {
                return None;
            }
            let (ho, hr, _) = form.reach();
            (0..count).any(|k| {
                let a = th - (k as f64 + turned) / count as f64 * TAU;
                (out * a.cos() - out_m).abs() < ho + clear_m && (out * a.sin() - beside_m).abs() < hr + clear_m
            })
            .then(|| part.id.clone())
        })
    }

    /// NOBODY OUTSIDE IS FARTHER THAN 243 m FROM A WAY IN: 27 minutes hand over hand at 0.15 m a second, where a
    /// suit's spare oxygen lasts 30 (the fleet study). The hub's own doors count. And no hatch opens under something.
    #[test]
    fn fittings_a_hatch_is_never_far() {
        let (d, p) = steel_ship();
        let (_, r) = plate(&p);
        let mut hatches = Vec::new();
        for f in d.rules.discs.back.iter().filter(|f| f.role == "disc_hatch") {
            let Place::Axis(out) = f.out else { panic!("a hatch is placed from the axis") };
            for k in 0..f.count {
                let th = (k as f64 + f.turned) / f.count as f64 * TAU;
                assert_eq!(taken(&p, out, th, 6.0), None, "a hatch {out} m out, {:.1} degrees round", th.to_degrees());
                hatches.push((out * th.cos(), out * th.sin()));
            }
        }
        let mut far = (0.0f64, 0.0, 0.0);
        let mut out = 150.0;
        while out <= r {
            let n = (TAU * out / 25.0).ceil() as usize;
            for k in 0..n {
                let th = k as f64 / n as f64 * TAU;
                let (u, v) = (out * th.cos(), out * th.sin());
                let near = hatches.iter().map(|(a, b)| (a - u).hypot(b - v)).fold(out - 150.0, f64::min);
                if near > far.0 {
                    far = (near, out, th.to_degrees());
                }
            }
            out += 25.0;
        }
        eprintln!("{} hatches; the farthest anyone is from one: {:.0} m, {:.0} m out, {:.1} degrees round", hatches.len(), far.0, far.1, far.2);
        assert!(far.0 <= 243.0, "{far:?}");
    }

    /// THE SHELL DRAWS THEM: a surface a row, its triangles all of the row's faces; and a cut that takes half the
    /// ship away takes about half of them.
    #[test]
    fn fittings_are_drawn_with_the_ship() {
        let (_, p) = steel_ship();
        let faces = |cut: Cutaway| {
            let shell = Shell::of(&p, cut, 16);
            let on_back = |s: &super::super::shell::ShellSurface| matches!(p.parts[s.part].shape, Shape::Fittings { .. });
            let mut triangles = 0;
            for (i, s) in shell.surfaces.iter().enumerate().filter(|(_, s)| on_back(s)) {
                let root = shell.roots.iter().position(|r| r.0 == i as u32).unwrap_or_else(|| panic!("{} has no root", p.parts[s.part].id));
                let mesh = shell.patch_mesh(&humanity_core::surface_patches::PatchKey::root(root as u32)).expect("a mesh");
                triangles += mesh.indices.len() / 3;
            }
            triangles
        };
        let all: usize = p.parts.iter().map(|q| quads(&q.shape, WHOLE).len()).sum();
        let (whole, half) = (faces(Cutaway::Whole), faces(Cutaway::Half));
        assert_eq!(whole, all * 2);
        assert!((0.3..0.7).contains(&(half as f64 / whole as f64)), "{half} of {whole}");
    }

    /// A NUMBER READS UPRIGHT TO WHOEVER FLIES IN FROM THE RIM, as a runway's does, and is never mirrored (the Orchestrator, 2026-12-28: "so
    /// that somebody who flies in from the rim reads them upright"). Held on the 1: its foot lies nearer the rim than its head, and its
    /// flag is on the left of its stem for somebody behind the ship who flies toward the axis.
    #[test]
    fn fittings_figures_read_upright_from_the_rim() {
        let (_, p) = steel_ship();
        let rows: Vec<_> = p.parts.iter().filter(|q| q.role == "disc_figure").collect();
        assert!(rows.len() >= 2, "{} rows of numbers", rows.len());
        for row in rows {
            let all = quads(&row.shape, WHOLE);
            // Its strokes in the order `strokes` has them: the flag, the stem, the foot.
            let [flag, stem, foot] = [0, 1, 2].map(|i: usize| all[i].at.iter().sum::<DVec3>() / 4.0);
            let out = DVec3::new(0.0, stem.y, stem.z).normalize();
            assert!((foot - stem).dot(out) > 1.0, "{}: its foot is toward the axis", row.id);
            let right = DVec3::NEG_X.cross(-out);
            assert!((flag - stem).dot(right) < -1.0, "{}: it is mirrored", row.id);
        }
    }

    /// The figures run 1 to 8 and each is its own.
    #[test]
    fn fittings_figures_differ() {
        let all: Vec<String> = (0..10).map(|d| format!("{:?}", strokes(d))).collect();
        for (i, a) in all.iter().enumerate() {
            assert!(!all[..i].contains(a), "{i} is painted like another");
        }
        assert!((0..10).flat_map(strokes).flat_map(|l| l.iter()).all(|(u, v)| (0.0..=1.0).contains(u) && (0.0..=1.0).contains(v)));
    }

    /// A row that makes nothing is refused by name.
    #[test]
    fn fittings_refuse_what_cannot_stand() {
        let good = Fitting { role: "disc_pier".into(), form: Form::Ball { radius_m: 5.0 }, count: 1, out: Place::Axis(100.0), turned: 0.0, beside_m: 0.0, foot_m: 0.0, each_t: 0.0 };
        assert_eq!(good.check(), Ok(()));
        for bad in [Fitting { count: 0, ..good.clone() }, Fitting { form: Form::Ball { radius_m: 0.0 }, ..good.clone() }, Fitting { each_t: -1.0, ..good.clone() }] {
            assert!(bad.check().is_err_and(|e| e.contains("disc_pier")), "{bad:?}");
        }
        assert!(Fitting { out: Place::Axis(3000.0), ..good.clone() }.shape(0.0, 2377.0).is_none(), "past the rim");
        assert!(good.shape(0.0, 50.0).is_none(), "a disc too small for it");
    }
}
