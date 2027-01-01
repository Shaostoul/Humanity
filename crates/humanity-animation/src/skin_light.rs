//! HOW OPEN EACH PLACE OF A FACE IS (docs/design/bodies-from-bones.md, "Light on a face").
//!
//! A shadow picture is taken from the lamp and has steps, and a face is drawn with faces of some 6 mm: together they laid hard,
//! angular patches beside the nose and on the cheeks (seen 2026-12-26). And aboard the light is no point but a strip half
//! the sky long, for which one picture is wrong however fine it is. So each point of the head is told once, when somebody is dressed,
//! which part of the world it sees past their own nose, brows, ears, collar, hat and hair, as a cone: the way it is most open and
//! how wide. Every lamp and every part of the strip is then asked of the cone, in the shader (`skin_sees` in
//! pbr/88-surface-finishes.wgsl), and what is further off than the head keeps coming from the shadow pictures.
//!
//! The cone for what a point sees is Oat and Sander's "Ambient Aperture Lighting" (2007) and the bent cones of Klehm, Ritschel,
//! Eisemann and Seidel (2011). In a made-up face under the strip it was three times nearer to the exact light than the shadow
//! picture (0.011 against 0.033 of the floor's light, 2026-12-28).

use glam::Vec3;

use crate::hair_light::Triangle;

/// As far as this a face shades itself; past it the shadow pictures do. LOCKSTEP with `g_through_out` in `skin_told`.
pub const SELF_M: f32 = 0.3;
/// How soft the cone's edge is, in the cosine. LOCKSTEP with SKIN_EDGE in pbr/88-surface-finishes.wgsl.
pub const EDGE: f32 = 0.25;
/// Round the middle of the head this far every point has its cone, and by `NONE_M` none has any more: from the pit of the neck to
/// under the collar. (It ended on the neck once, 21 to 29 cm, where neither the cone nor the shadow picture counted the whole chin.)
const ALL_M: f32 = 0.29;
const NONE_M: f32 = 0.38;
/// Points this much further are asked too, only for how wide: between a corner that knows and one that does not the numbers mean nothing.
const ASKED_M: f32 = 0.05;
/// The middle of a head over its joint, metres.
const MIDDLE_M: f32 = 0.07;
/// Rays start this far off the skin.
const OFF_M: f32 = 0.0006;
const WAYS: usize = 128;
/// Skin with cloth this close over it is seen by nobody: only its triangle comes out from under the cloth.
const UNDER_M: f32 = 0.01;

/// A CORNER RIGHT UNDER CLOTH sees nothing, and told so it darkened the whole of its triangle, the part beside the cloth too: dark
/// teeth one triangle high stood on a collar (BUG-NEW-4). Nobody sees that corner, so it is told what the corners beside it in the open
/// see, as the covered points of a light map are. `under`: which of the points those are; `triangles`: three points each.
fn beside_the_cloth(points: &[(Vec3, Vec3)], triangles: impl Iterator<Item = [usize; 3]>, under: &[bool], cones: &mut [(Vec3, f32)]) {
    // The copies of a point along a seam of the skin's picture stay one: by its place, to a hundredth of a millimetre.
    let place = |i: usize| (points[i].0 * 1.0e5).round().as_ivec3();
    let mut beside: std::collections::HashMap<glam::IVec3, (Vec3, f32, f32)> = Default::default();
    for t in triangles {
        for i in t.into_iter().filter(|&i| under[i]) {
            for j in t.into_iter().filter(|&j| !under[j]) {
                let all = beside.entry(place(i)).or_default();
                *all = (all.0 + cones[j].0, all.1 + cones[j].1, all.2 + 1.0);
            }
        }
    }
    for i in (0..points.len()).filter(|&i| under[i]) {
        if let Some(&(way, cosine, many)) = beside.get(&place(i)) {
            cones[i] = (way.try_normalize().unwrap_or(cones[i].0), cosine / many);
        }
    }
}

/// What a point is told: the way it is most open, times how much of the light goes by its cone (0 where the head ends), and the cosine
/// of how wide.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Told {
    pub way: Vec3,
    pub cosine: f32,
}

/// How much of a light in the way `l` a point sees. LOCKSTEP with `skin_sees`.
pub fn sees(way: Vec3, cosine: f32, l: Vec3) -> f32 {
    let x = ((way.dot(l) - cosine + EDGE) / (2.0 * EDGE)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Triangles in boxes within boxes, for asking whether anything stands in a ray's way.
struct Boxes {
    triangles: Vec<Triangle>,
    /// Low and high corner; the first child (the second follows it) or the first triangle; how many triangles (0: children).
    nodes: Vec<(Vec3, Vec3, u32, u32)>,
}

impl Boxes {
    fn new(mut triangles: Vec<Triangle>) -> Self {
        let mut nodes = vec![(Vec3::ZERO, Vec3::ZERO, 0, triangles.len() as u32)];
        let mut open = vec![0];
        while let Some(at) = open.pop() {
            let (_, _, first, count) = nodes[at];
            let mine = &mut triangles[first as usize..(first + count) as usize];
            let around = |all: &mut dyn Iterator<Item = Vec3>| all.fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(l, h), p| (l.min(p), h.max(p)));
            let (low, high) = around(&mut mine.iter().flatten().copied());
            nodes[at] = (low, high, first, count);
            if count <= 4 {
                continue;
            }
            // Half to each side, along where their middles lie furthest apart.
            let middle = |t: &Triangle| t[0] + t[1] + t[2];
            let (l, h) = around(&mut mine.iter().map(middle));
            let axis = (h - l).max_position();
            let half = mine.len() / 2;
            mine.select_nth_unstable_by(half, |a, b| middle(a)[axis].total_cmp(&middle(b)[axis]));
            let child = nodes.len();
            nodes.push((Vec3::ZERO, Vec3::ZERO, first, half as u32));
            nodes.push((Vec3::ZERO, Vec3::ZERO, first + half as u32, count - half as u32));
            nodes[at] = (low, high, child as u32, 0);
            open.extend([child, child + 1]);
        }
        Self { triangles, nodes }
    }

    fn anything(&self, from: Vec3, way: Vec3, far: f32) -> bool {
        let per = way.recip();
        let mut open = [0u32; 64];
        let mut n = 1;
        while n > 0 {
            n -= 1;
            let (low, high, first, count) = self.nodes[open[n] as usize];
            let (a, b) = ((low - from) * per, (high - from) * per);
            if a.min(b).max_element().max(0.0) > a.max(b).min_element().min(far) {
                continue;
            }
            if count > 0 {
                let mine = &self.triangles[first as usize..(first + count) as usize];
                if mine.iter().any(|t| crate::look::ray_hit(from, way, t[0], t[1], t[2]).is_some_and(|d| d > 0.0 && d < far)) {
                    return true;
                }
            } else if !self.triangles.is_empty() && n + 2 <= open.len() {
                (open[n], open[n + 1]) = (first, first + 1);
                n += 2;
            }
        }
        false
    }
}

/// The cone nearest to what a point sees: `(a way, how much of it is seen, how much it counts)`.
fn cone(seen: &[(Vec3, f32, f32)]) -> (Vec3, f32) {
    let open: f32 = seen.iter().map(|(_, s, _)| s).sum();
    let middle = seen.iter().map(|(d, s, _)| *d * *s).sum::<Vec3>();
    if open < 1.0e-3 || middle.length() < 1.0e-3 {
        return (seen.first().map_or(Vec3::Y, |s| s.0), 1.0 + EDGE);
    }
    let wrong = |way: Vec3, cosine: f32| seen.iter().map(|(d, s, w)| (sees(way, cosine, *d) - s).powi(2) * w).sum::<f32>();
    let (mut way, mut cosine) = (middle.normalize(), 1.0 - open / seen.len() as f32);
    let mut best = wrong(way, cosine);
    for step in [0.4, 0.2, 0.1, 0.05] {
        for _ in 0..2 {
            for k in 0..8 {
                let by = if k % 2 == 0 { step } else { -step };
                let mut to = way;
                let mut wide = cosine;
                if k < 6 {
                    to[k / 2] += by;
                } else {
                    wide = (cosine + by).clamp(-1.0 - EDGE, 1.0 + EDGE);
                }
                let Some(to) = to.try_normalize() else { continue };
                let now = wrong(to, wide);
                if now < best {
                    (best, way, cosine) = (now, to, wide);
                }
            }
        }
    }
    (way, cosine)
}

/// The cones of these points (each with the way it faces), among what is solid and what is hair.
pub fn cones(points: &[(Vec3, Vec3)], solid: Vec<Triangle>, hair: &[(Triangle, f32)]) -> Vec<(Vec3, f32)> {
    let boxes = Boxes::new(solid);
    let hair = crate::hair_light::Grid::new(hair, &[]);
    let ways: [Vec3; WAYS] = crate::hair_light::ways();
    let mut seen = Vec::with_capacity(WAYS);
    points
        .iter()
        .map(|&(p, n)| {
            seen.clear();
            let from = p + n * OFF_M;
            for way in ways {
                let faces = n.dot(way);
                if faces > 0.0 {
                    let mut left = if boxes.anything(from, way, SELF_M) { 0.0 } else { 1.0 };
                    if left > 0.0 {
                        left = hair.as_ref().map_or(1.0, |h| h.left(p, way));
                    }
                    // Light comes from above more than from below.
                    seen.push((way, left, faces * (0.25 + 0.75 * way.y.max(0.0))));
                }
            }
            cone(&seen)
        })
        .collect()
}

/// What every point of somebody's skin is told, by primitive of their mesh. (Every point of such a primitive, the hands' too: between a
/// corner that is told and one that is not the numbers would mean nothing.)
pub fn of(mesh: &crate::look::PersonMesh, look: &crate::look::LookLibrary, body: &crate::library::LoadedBody, head: Vec3) -> Vec<(usize, Vec<Told>)> {
    use crate::look::{GarmentKind as K, Part};
    let middle = head + Vec3::Y * MIDDLE_M;
    let of = |part: &Part, finish: &str| matches!(*part, Part::Region(r) if body.def.regions.get(r).is_some_and(|r| r.finish == finish));
    // Every part of the body, for any may be skin on somebody: the scalp under grown hair, the chest in an open collar (left out, the neck
    // ended there in a hard zigzag, seen 2026-12-28), and the eyes, which their lids and the brow shade. What is no skin does not ask.
    let skin = |part: &Part| matches!(*part, Part::Region(_));
    let kind = |part: &Part| match *part {
        Part::Garment(g) => look.garments.get(g).map(|g| (g.def.kind, g.def.two_sided || g.grown.is_some())),
        _ => None,
    };
    let near = |k: usize| {
        let q = &mesh.model.primitives[k];
        q.indices
            .chunks_exact(3)
            .map(move |t| [t[0], t[1], t[2]].map(|i| Vec3::from(q.vertices[i as usize].position)))
            .filter(move |t: &Triangle| t.iter().any(|p| p.distance(middle) < NONE_M + SELF_M))
    };
    let (mut hair, mut solid, mut cloth) = (Vec::new(), Vec::new(), Vec::new());
    for (k, part) in mesh.parts.iter().enumerate().take(mesh.model.primitives.len()) {
        match kind(part) {
            Some((K::Hair, both_sides)) => hair.extend(near(k).map(|t| (t, if both_sides { 0.5 } else { 1.0 }))),
            Some((K::Brows | K::Lashes, _)) => {}
            _ if of(part, "eye") => {}
            worn => {
                let from = solid.len();
                solid.extend(near(k));
                if worn.is_some() {
                    cloth.extend_from_slice(&solid[from..]);
                }
            }
        }
    }
    let share = |p: Vec3| {
        let x = ((NONE_M - p.distance(middle)) / (NONE_M - ALL_M)).clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    // An eyeball turns, and what its lids and brow stop does not turn with it: all of a ball is told what its front sees. (Each point told
    // its own, whoever looked aside had black corners in the white, seen 2026-12-28. The shade under the lids is the shader's: `eyes`.)
    let ball = |k: usize| matches!(mesh.parts.get(k), Some(part) if of(part, "eye"));
    let mut fronts = [None::<Vec3>; 2];
    for v in mesh.parts.iter().enumerate().take(mesh.model.primitives.len()).filter(|(k, _)| ball(*k)).flat_map(|(k, _)| &mesh.model.primitives[k].vertices) {
        let p = Vec3::from(v.position);
        let front = &mut fronts[usize::from(p.x < head.x)];
        *front = Some(front.map_or(p, |f| if p.z > f.z { p } else { f }));
    }
    let stands = |k: usize, v: &humanity_core::vertex::SkinnedVertex| {
        let p = Vec3::from(v.position);
        match fronts[usize::from(p.x < head.x)].filter(|_| ball(k)) {
            Some(front) => (front, Vec3::Z),
            None => (p, Vec3::from(v.normal).normalize_or(Vec3::Y)),
        }
    };
    let asked = |p: Vec3| p.distance(middle) < NONE_M + ASKED_M;
    let mut points = Vec::new();
    // Where among `points` each vertex of such a primitive is; MAX: not asked.
    let mut which: Vec<Vec<usize>> = Vec::new();
    let mut told: Vec<(usize, Vec<Told>)> = Vec::new();
    for (k, _) in mesh.parts.iter().enumerate().take(mesh.model.primitives.len()).filter(|(_, part)| skin(part)) {
        let vertices = &mesh.model.primitives[k].vertices;
        if !vertices.iter().any(|v| share(Vec3::from(v.position)) > 0.0) {
            continue;
        }
        which.push(
            vertices
                .iter()
                .map(|v| {
                    let at = stands(k, v);
                    let ask = asked(at.0);
                    if ask {
                        points.push(at);
                    }
                    if ask { points.len() - 1 } else { usize::MAX }
                })
                .collect(),
        );
        told.push((k, Vec::with_capacity(vertices.len())));
    }
    let mut cones = cones(&points, solid, &hair);
    let cloth = Boxes::new(cloth);
    let under: Vec<bool> = points.iter().map(|&(p, n)| cloth.anything(p + n * OFF_M, n, UNDER_M)).collect();
    let triangles = told.iter().zip(&which).flat_map(|((k, _), at)| mesh.model.primitives[*k].indices.chunks_exact(3).map(move |t| [t[0], t[1], t[2]].map(|i| at[i as usize])));
    beside_the_cloth(&points, triangles.filter(|t| t.iter().all(|&i| i != usize::MAX)), &under, &mut cones);
    for ((k, told), at) in told.iter_mut().zip(&which) {
        for (v, &i) in mesh.model.primitives[*k].vertices.iter().zip(at) {
            let part = share(stands(*k, v).0);
            let (way, cosine) = cones.get(i).copied().unwrap_or((Vec3::Y, 0.0));
            told.push(Told { way: way * part, cosine });
        }
    }
    told
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How much of all round comes in by a cone. LOCKSTEP with `cap_open` and `skin_open` in pbr/88-surface-finishes.wgsl.
    fn cap_open(c: f32, d: f32) -> f32 {
        let (e, f) = (c.abs().min(0.9999), if c < 0.0 { -d } else { d });
        let s2 = 1.0 - e * e;
        let (s, t, x) = (s2.sqrt(), (1.0 - f * f).max(1.0e-6).sqrt(), e / s2.sqrt());
        let y = (-x * f / t).clamp(-1.0, 1.0);
        let q = t * (1.0 - y * y).sqrt();
        let part = if f >= s {
            s2 * f
        } else if f <= -s {
            0.0
        } else {
            ((f * y.acos() - x * q) * s2 + q.atan2(x)) / std::f32::consts::PI
        };
        if c < 0.0 { 1.0 - part } else { part }
    }

    fn open(way: Vec3, cosine: f32, n: Vec3) -> f32 {
        const SPREAD: f32 = 0.112;
        0.5 * (cap_open(cosine - SPREAD, way.dot(n)) + cap_open(cosine + SPREAD, way.dot(n)))
    }

    /// UNDER A JAW IT IS AS DARK AS WHAT THE SKIN THERE SEES, and not black (BUG-NEW-10): skin that faces down, behind it a neck that leans over it or
    /// away. Seen red with the formula until 2027-01-01, `(1 - cosine^2) * n.way`: 0 for 0.07, and 0.07 for 0.18.
    #[test]
    fn under_a_jaw_skin_is_as_open_as_what_it_sees() {
        let n = Vec3::NEG_Y;
        for lean in [-60.0f32, -40.0, -20.0, 0.0, 20.0, 40.0, 60.0] {
            let (s, c) = lean.to_radians().sin_cos();
            let (behind, up) = (Vec3::new(0.0, s, -c), Vec3::new(0.0, c, s));
            let at = |x: f32, y: f32| behind * 0.002 + Vec3::X * x + up * y;
            let neck = vec![[at(-3.0, -3.0), at(3.0, -3.0), at(3.0, 3.0)], [at(-3.0, -3.0), at(3.0, 3.0), at(-3.0, 3.0)]];
            let (way, cosine) = cones(&[(Vec3::ZERO, n)], neck, &[])[0];
            let (mut sees, mut all) = (0.0, 0.0);
            for i in 0..4000 {
                let y = 1.0 - 2.0 * (i as f32 + 0.5) / 4000.0;
                let (s, c) = (i as f32 * 2.399_963).sin_cos();
                let w = Vec3::new((1.0 - y * y).sqrt() * c, y, (1.0 - y * y).sqrt() * s);
                all += w.dot(n).max(0.0);
                sees += if w.dot(behind) > 0.01 { 0.0 } else { w.dot(n).max(0.0) };
            }
            let (told, true_) = (open(way, cosine, n), sees / all);
            assert!((told - true_).abs() < 0.06, "a neck leaning {lean}: told {told:.2}, sees {true_:.2}");
        }
    }

    /// A floor 40 cm wide, and on it half a ball of 2 cm: a nose on a cheek.
    fn nose() -> Vec<Triangle> {
        let at = |i: usize, j: usize| {
            let (a, b) = (std::f32::consts::FRAC_PI_2 * i as f32 / 12.0, std::f32::consts::TAU * j as f32 / 24.0);
            Vec3::new(a.sin() * b.cos(), a.cos(), a.sin() * b.sin()) * 0.02
        };
        let ball = (0..12).flat_map(|i| (0..24).flat_map(move |j| [[at(i, j), at(i + 1, j), at(i, j + 1)], [at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)]]));
        let [a, b, c, d] = [(-0.2, -0.2), (0.2, -0.2), (0.2, 0.2), (-0.2, 0.2)].map(|(x, z)| Vec3::new(x, 0.0, z));
        ball.chain([[a, b, c], [a, c, d]]).collect()
    }

    /// What a point beside a nose sees: all of the side away from it, nothing low over the nose, and in the open everything. Under a strip of
    /// light across it, the light on the cheek by the cones is the light by rays. Seen red: see each line.
    #[test]
    fn a_cheek_sees_past_the_nose() {
        let up = Vec3::Y;
        let points: Vec<(Vec3, Vec3)> = (0..12).map(|k| (Vec3::new(0.021 + 0.006 * k as f32, 0.0, 0.0), up)).chain([(Vec3::new(0.19, 0.0, 0.0), up)]).collect();
        let cones = cones(&points, nose(), &[]);
        let low = |x: f32| Vec3::new(x, 0.5, 0.0).normalize();
        let (way, cosine) = cones[0];
        assert!(way.x > 0.1, "beside the nose it is open toward {way}");
        assert!(sees(way, cosine, low(1.0)) > 0.9, "away from the nose it sees {}", sees(way, cosine, low(1.0)));
        assert!(sees(way, cosine, low(-1.0)) < 0.1, "over the nose it sees {}", sees(way, cosine, low(-1.0)));
        let (way, cosine) = cones[12];
        for l in [up, low(1.0), low(-1.0)] {
            assert!(sees(way, cosine, l) > 0.95, "in the open it sees {} of {l}", sees(way, cosine, l));
        }
        // The strip: from one horizon to the other, over the nose.
        let boxes = Boxes::new(nose());
        let strip: Vec<Vec3> = (0..40).map(|k| (k as f32 + 0.5) / 20.0 - 1.0).map(|s| Vec3::new(s, (1.0 - s * s).sqrt(), 0.0)).collect();
        let all: f32 = strip.iter().map(|d| d.y).sum();
        let mut worst = 0.0f32;
        for (&(p, n), &(way, cosine)) in points.iter().zip(&cones) {
            let by = |f: &dyn Fn(Vec3) -> f32| strip.iter().map(|&d| d.y * f(d)).sum::<f32>() / all;
            let exact = by(&|d| if boxes.anything(p + n * OFF_M, d, SELF_M) { 0.0 } else { 1.0 });
            worst = worst.max((by(&|d| sees(way, cosine, d)) - exact).abs());
        }
        assert!(worst < 0.08, "the light on the cheek is {worst} off");
    }

    /// SKIN BESIDE A COLLAR IS LIT UP TO IT (BUG-NEW-4). A strip of skin in steps of a centimetre goes on under a collar that lies two
    /// millimetres off it and ends at 3.5 cm, between two rows of corners. Where light that comes
    /// low over the collar just clears it, two millimetres out, it arrives. Without `beside_the_cloth` a third of it does.
    #[test]
    fn skin_is_lit_up_to_the_cloth_over_it() {
        let at = |i: usize, j: usize| Vec3::new(i as f32 * 0.01, 0.0, j as f32 * 0.01 - 0.01);
        let points: Vec<(Vec3, Vec3)> = (0..8).flat_map(|i| (0..3).map(move |j| (at(i, j), Vec3::Y))).collect();
        let row = |i: usize, j: usize| i * 3 + j;
        let triangles: Vec<[usize; 3]> =
            (0..7).flat_map(|i| (0..2).flat_map(move |j| [[row(i, j), row(i, j + 1), row(i + 1, j)], [row(i + 1, j), row(i, j + 1), row(i + 1, j + 1)]])).collect();
        let [a, b, c, d] = [(-0.5, -0.5), (0.035, -0.5), (0.035, 0.5), (-0.5, 0.5)].map(|(x, z)| Vec3::new(x, 0.002, z));
        let collar = vec![[a, b, c], [a, c, d]];
        let boxes = Boxes::new(collar.clone());
        let under: Vec<bool> = points.iter().map(|&(p, n)| boxes.anything(p + n * OFF_M, n, UNDER_M)).collect();
        assert!((0..8).all(|i| under[row(i, 1)] == (i < 4)), "the four rows under the collar are known: {under:?}");
        let before = cones(&points, collar, &[]);
        let mut after = before.clone();
        beside_the_cloth(&points, triangles.into_iter(), &under, &mut after);
        let light = Vec3::new(-1.0, 1.0, 0.0).normalize();
        // As the card does between two corners: from the last one under the cloth 0.7 of the way to the first in the open.
        let between = |cones: &[(Vec3, f32)]| {
            let ((w0, c0), (w1, c1)) = (cones[row(3, 1)], cones[row(4, 1)]);
            sees(w0.lerp(w1, 0.7).normalize(), c0 + (c1 - c0) * 0.7, light)
        };
        assert!(between(&before) < 0.5, "told only what it sees, the corner under the cloth darkens the skin beside it: {}", between(&before));
        assert!(between(&after) > 0.9, "beside the collar {} of the light arrives", between(&after));
        assert_eq!(&before[row(4, 0)..], &after[row(4, 0)..], "what is in the open is told what it sees");
        assert_eq!(before[row(0, 1)], after[row(0, 1)], "far under the cloth nothing changes");
    }

    /// Hair over a place takes a part of the light there and not all, more where it is thicker.
    #[test]
    fn a_fringe_shades_the_forehead_softly() {
        let sheet = |y: f32| {
            let [a, b, c, d] = [(-0.06, -0.06), (0.06, -0.06), (0.06, 0.06), (-0.06, 0.06)].map(|(x, z)| Vec3::new(x, y, z));
            [([a, b, c], 1.0), ([a, c, d], 1.0)]
        };
        let point = [(Vec3::ZERO, Vec3::Y)];
        let left = |layers: usize| {
            let hair: Vec<(Triangle, f32)> = (0..layers).flat_map(|k| sheet(0.02 + 0.004 * k as f32)).collect();
            let (way, cosine) = cones(&point, Vec::new(), &hair)[0];
            sees(way, cosine, Vec3::Y)
        };
        let (one, six) = (left(1), left(6));
        assert!(one > six + 0.1 && six < 0.75 && one > 0.5, "one layer leaves {one} of the light over it, six {six}");
    }
}
