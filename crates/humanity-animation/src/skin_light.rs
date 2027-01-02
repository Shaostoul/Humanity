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

/// As far as this a face shades itself; past it the shadow pictures do. LOCKSTEP with SKIN_SELF in pbr/88-surface-finishes.wgsl.
pub const SELF_M: f32 = 0.36;
/// Where the told shade ends, low on the neck, this much further. LOCKSTEP with SKIN_LOWER there.
pub const LOWER_M: f32 = 0.14;
/// From this share on a point goes by its cone alone. LOCKSTEP with SKIN_ALL there.
const ALL_TOLD: f32 = 0.85;

/// How far a point with this share of its cone counts by it, and from how far on the shadow pictures answer for it: past the whole
/// head, which stands the further over a point the lower that is. (30 cm for every point, until 2027-01-01, came out within the crown for the pit of
/// the neck: no light from ahead and behind arrived there either, and a green patch with a hard edge lay under the throat, BUG-933.)
/// LOCKSTEP with `skin_reach` there.
pub fn reach(share: f32) -> f32 {
    SELF_M + (1.0 - (share / ALL_TOLD).clamp(0.0, 1.0)) * LOWER_M
}

/// How soft the cone's edge is, in the cosine. LOCKSTEP with SKIN_EDGE in pbr/88-surface-finishes.wgsl.
pub const EDGE: f32 = 0.25;
/// Round the middle of the head this far every point has its cone, and by `NONE_M` none has any more: it ends on the neck, under the chin, where
/// it is dark either way. (Until 2027-01-01 it went on over the chest, from where one cone cannot tell of a head that stands free before the sky:
/// pale patches, BUG-933.)
const ALL_M: f32 = 0.17;
const NONE_M: f32 = 0.24;
/// Points this much further are asked too, only for how wide: between a corner that knows and one that does not the numbers mean nothing.
const ASKED_M: f32 = 0.05;
/// The middle of a head over its joint, metres.
const MIDDLE_M: f32 = 0.07;
/// Rays start this far off the skin.
const OFF_M: f32 = 0.0006;
const WAYS: usize = 128;
const QUICK_WAYS: usize = 32;
/// Cloth closer than this to a point is left out: its corners stand a centimetre or two apart, and the narrow shade beside a hem came
/// out as dark teeth as wide as a triangle (BUG-933). What lies so close is the screen's own shade to draw.
const CLOTH_M: f32 = 0.015;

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

/// What a point sees on each way that is not behind it: the way, how much of it is seen, and how much it counts. In columns, so that
/// the computer works out eight of them at a time (2027-01-01: who changed a shirt waited for this more than for all else).
struct Seen<const N: usize> {
    way: [[f32; N]; 3],
    left: [f32; N],
    counts: [f32; N],
    n: usize,
}

impl<const N: usize> Seen<N> {
    fn new() -> Self {
        Self { way: [[0.0; N]; 3], left: [0.0; N], counts: [0.0; N], n: 0 }
    }

    fn put(&mut self, way: Vec3, left: f32, counts: f32) {
        (self.way[0][self.n], self.way[1][self.n], self.way[2][self.n]) = way.into();
        (self.left[self.n], self.counts[self.n]) = (left, counts);
        self.n += 1;
    }

    /// How far such a cone is from it, squared, over all the ways. (`sees`, eight at a time; what is past the last counts nothing.)
    fn wrong(&self, way: Vec3, cosine: f32) -> f32 {
        let mut sum = [0.0f32; 8];
        let ([x, y, z], until) = (&self.way, self.n.next_multiple_of(8).min(N));
        let columns = x[..until].chunks_exact(8).zip(y[..until].chunks_exact(8)).zip(z[..until].chunks_exact(8));
        for (((x, y), z), (left, counts)) in columns.zip(self.left[..until].chunks_exact(8).zip(self.counts[..until].chunks_exact(8))) {
            for k in 0..8 {
                let t = ((way.x * x[k] + way.y * y[k] + way.z * z[k] - cosine + EDGE) / (2.0 * EDGE)).clamp(0.0, 1.0);
                let off = t * t * (3.0 - 2.0 * t) - left[k];
                sum[k] += off * off * counts[k];
            }
        }
        sum.iter().sum()
    }

    /// The cone nearest to it.
    fn cone(&self) -> (Vec3, f32) {
        let ways = || (0..self.n).map(|k| Vec3::new(self.way[0][k], self.way[1][k], self.way[2][k]));
        let open: f32 = self.left[..self.n].iter().sum();
        let middle = ways().zip(&self.left).map(|(d, s)| d * *s).sum::<Vec3>();
        if open < 1.0e-3 || middle.length() < 1.0e-3 {
            return (ways().next().unwrap_or(Vec3::Y), 1.0 + EDGE);
        }
        let (mut way, mut cosine) = (middle.normalize(), 1.0 - open / self.n as f32);
        let mut best = self.wrong(way, cosine);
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
                    let now = self.wrong(to, wide);
                    if now < best {
                        (best, way, cosine) = (now, to, wide);
                    }
                }
            }
        }
        (way, cosine)
    }
}

/// The cones of these points (each with the way it faces), among what is solid, what is cloth and what is hair, as `far` from each as that says.
/// `quick`: from fewer ways, for a mesh that is shown until the whole one is there.
pub fn cones(points: &[(Vec3, Vec3)], far: &(dyn Fn(Vec3) -> f32 + Sync), solid: Vec<Triangle>, cloth: Vec<Triangle>, hair: &[(Triangle, f32)], quick: bool) -> Vec<(Vec3, f32)> {
    cones_in(points, far, solid, cloth, crate::hair_light::Grid::new(hair, &[]).as_ref(), quick)
}

/// The same with the hair laid out before.
fn cones_in(points: &[(Vec3, Vec3)], far: &(dyn Fn(Vec3) -> f32 + Sync), solid: Vec<Triangle>, cloth: Vec<Triangle>, hair: Option<&crate::hair_light::Grid>, quick: bool) -> Vec<(Vec3, f32)> {
    if quick { cones_by::<QUICK_WAYS>(points, far, solid, cloth, hair) } else { cones_by::<WAYS>(points, far, solid, cloth, hair) }
}

fn cones_by<const N: usize>(points: &[(Vec3, Vec3)], far: &(dyn Fn(Vec3) -> f32 + Sync), solid: Vec<Triangle>, cloth: Vec<Triangle>, hair: Option<&crate::hair_light::Grid>) -> Vec<(Vec3, f32)> {
    let (cloth, boxes) = crate::cores::both(|| Boxes::new(cloth), || Boxes::new(solid));
    let ways: [Vec3; N] = crate::hair_light::ways();
    crate::steps::done("head sorted");
    crate::cores::each(points, |&(p, n)| {
        let mut seen = Seen::<N>::new();
        let (from, far) = (p + n * OFF_M, far(p));
        for way in ways {
            let faces = n.dot(way);
            if faces > 0.0 {
                let hidden = boxes.anything(from, way, far) || cloth.anything(p + way * CLOTH_M, way, far - CLOTH_M);
                let mut left = if hidden { 0.0 } else { 1.0 };
                if left > 0.0 {
                    left = hair.map_or(1.0, |h| h.left(p, way, false));
                }
                // Light comes from above more than from below.
                seen.put(way, left, faces * (0.25 + 0.75 * way.y.max(0.0)));
            }
        }
        seen.cone()
    })
}

/// What every point of somebody's skin is told, by primitive of their mesh. (Every point of such a primitive, the hands' too: between a
/// corner that is told and one that is not the numbers would mean nothing.) The points of the finer skin (`finer`), which lie a
/// millimetre or two from the body's own, take the mean of their neighbours', or with `every` are asked for themselves.
pub(crate) fn of(mesh: &crate::look::PersonMesh, look: &crate::look::LookLibrary, body: &crate::library::LoadedBody, head: Vec3, hair: Option<&crate::hair_light::Grid>, quick: bool, every: bool) -> Vec<(usize, Vec<Told>)> {
    use crate::look::{GarmentKind as K, Part};
    let middle = head + Vec3::Y * MIDDLE_M;
    let of = |part: &Part, finish: &str| matches!(*part, Part::Region(r) if body.def.regions.get(r).is_some_and(|r| r.finish == finish));
    // Every part of the body, for any may be skin on somebody: the scalp under grown hair, the chest in an open collar (left out, the neck
    // ended there in a hard zigzag, seen 2026-12-28), and the eyes, which their lids and the brow shade. What is no skin does not ask.
    let skin = |part: &Part| matches!(*part, Part::Region(_));
    let kind = |part: &Part| match *part {
        Part::Garment(g) => look.garments.get(g).map(|g| g.def.kind),
        _ => None,
    };
    let near = |k: usize| {
        let q = &mesh.model.primitives[k];
        q.indices
            .chunks_exact(3)
            .map(move |t| [t[0], t[1], t[2]].map(|i| Vec3::from(q.vertices[i as usize].position)))
            .filter(move |t: &Triangle| t.iter().any(|p| p.distance(middle) < NONE_M + reach(0.0)))
    };
    let (mut solid, mut cloth) = (Vec::new(), Vec::new());
    for (k, part) in mesh.parts.iter().enumerate().take(mesh.model.primitives.len()) {
        match kind(part) {
            Some(K::Hair | K::Brows | K::Lashes) => {}
            _ if of(part, "eye") => {}
            Some(_) => cloth.extend(near(k)),
            None => solid.extend(near(k)),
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
    // How many points of such a primitive are the body's own: they come first (`look::build_person`).
    let own = |k: usize| match mesh.parts.get(k) {
        Some(Part::Region(r)) if !every => body.primitive_regions.iter().position(|q| q == r).map_or(0, |p| body.model.primitives[p].vertices.len()),
        _ => usize::MAX,
    };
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
                .enumerate()
                .map(|(i, v)| {
                    let at = stands(k, v);
                    let ask = i < own(k) && asked(at.0);
                    if ask {
                        points.push(at);
                    }
                    if ask { points.len() - 1 } else { usize::MAX }
                })
                .collect(),
        );
        told.push((k, Vec::with_capacity(vertices.len())));
    }
    let cones = cones_in(&points, &|p| reach(share(p)), solid, cloth, hair, quick);
    for ((k, told), at) in told.iter_mut().zip(&which) {
        for (v, &i) in mesh.model.primitives[*k].vertices.iter().zip(at) {
            let part = share(stands(*k, v).0);
            let (way, cosine) = cones.get(i).copied().unwrap_or((Vec3::Y, 0.0));
            told.push(Told { way: way * part, cosine });
        }
    }
    for (k, told) in told.iter_mut().filter(|(k, _)| own(*k) < mesh.model.primitives[*k].vertices.len()) {
        let own = own(*k);
        let known = told.iter().enumerate().map(|(i, t)| Some(*t).filter(|_| i < own)).collect();
        *told = between(&mesh.model.primitives[*k].indices, known);
    }
    told
}

/// What is told to each point where some are not known: the mean of the neighbours that are, and then of those, until nobody has one.
pub(crate) fn between(indices: &[u32], mut known: Vec<Option<Told>>) -> Vec<Told> {
    let mut left = known.iter().filter(|t| t.is_none()).count();
    while left > 0 {
        let mut sums = vec![(Vec3::ZERO, 0.0, 0.0, 0.0_f32); known.len()];
        for t in indices.chunks_exact(3) {
            for &new in t.iter().filter(|&&i| known[i as usize].is_none()) {
                let sum = &mut sums[new as usize];
                for o in t.iter().filter_map(|&i| known[i as usize]) {
                    *sum = (sum.0 + o.way, sum.1 + o.way.length(), sum.2 + o.cosine, sum.3 + 1.0);
                }
            }
        }
        let mut found = 0;
        for (told, (way, long, cosine, n)) in known.iter_mut().zip(sums).filter(|(t, s)| t.is_none() && s.3 > 0.0) {
            *told = Some(Told { way: way.normalize_or_zero() * (long / n), cosine: cosine / n });
            found += 1;
        }
        if found == 0 {
            break;
        }
        left -= found;
    }
    known.into_iter().map(|t| t.unwrap_or(Told { way: Vec3::ZERO, cosine: 0.0 })).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A point between two takes their mean, one beyond it the next round's, and one that nothing touches is told of no light.
    #[test]
    fn a_point_between_two_is_told_their_mean() {
        let told = |way: Vec3, cosine| Some(Told { way, cosine });
        let (a, b) = (Vec3::new(0.6, 0.8, 0.0), Vec3::new(-0.6, 0.8, 0.0));
        let all = between(&[0, 2, 1, 2, 3, 3], vec![told(a, 0.2), told(b, 0.4), None, None, None]);
        assert!(all[2].way.distance(Vec3::Y) < 1e-5 && (all[2].cosine - 0.3).abs() < 1e-6, "{:?}", all[2]);
        assert_eq!((all[3], all[0]), (all[2], Told { way: a, cosine: 0.2 }));
        assert_eq!(all[4].way, Vec3::ZERO);
    }

    /// Eight ways at a time come to what one after the other does, however many there are; and the quick cone, from a quarter of the
    /// ways, is near the whole one.
    #[test]
    fn a_cone_is_as_far_off_eight_ways_at_a_time_as_one_by_one() {
        let ways: [Vec3; WAYS] = crate::hair_light::ways();
        for n in [1usize, 7, 8, 9, 61, 128] {
            let mut seen = Seen::<WAYS>::new();
            for (k, way) in ways.iter().enumerate().take(n) {
                seen.put(*way, (k % 3) as f32 * 0.5, 0.25 + (k % 5) as f32 * 0.1);
            }
            let (way, cosine) = (Vec3::new(0.3, 0.9, 0.1).normalize(), 0.2);
            let one_by_one: f32 = (0..n).map(|k| (sees(way, cosine, ways[k]) - seen.left[k]).powi(2) * seen.counts[k]).sum();
            assert!((seen.wrong(way, cosine) - one_by_one).abs() < 1.0e-3 * one_by_one.max(1.0), "{n} ways: {} and {one_by_one}", seen.wrong(way, cosine));
        }
        let points: Vec<(Vec3, Vec3)> = (0..12).map(|k| (Vec3::new(0.021 + 0.006 * k as f32, 0.0, 0.0), Vec3::Y)).collect();
        let by = |quick| cones(&points, &|_| SELF_M, nose(), Vec::new(), &[], quick);
        for (k, (quick, whole)) in by(true).into_iter().zip(by(false)).enumerate() {
            let apart = |l: Vec3| (sees(quick.0, quick.1, l) - sees(whole.0, whole.1, l)).abs();
            let mean = ways.iter().filter(|l| l.y > 0.0).map(|l| apart(*l) * l.y).sum::<f32>() / ways.iter().filter(|l| l.y > 0.0).map(|l| l.y).sum::<f32>();
            assert!(mean < 0.15, "point {k}: the quick light is {mean} off");
        }
    }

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

    /// UNDER A JAW IT IS AS DARK AS WHAT THE SKIN THERE SEES, and not black (BUG-939): skin that faces down, behind it a neck that leans over it or
    /// away. Seen red with the formula until 2027-01-01, `(1 - cosine^2) * n.way`: 0 for 0.07, and 0.07 for 0.18.
    #[test]
    fn under_a_jaw_skin_is_as_open_as_what_it_sees() {
        let n = Vec3::NEG_Y;
        for lean in [-60.0f32, -40.0, -20.0, 0.0, 20.0, 40.0, 60.0] {
            let (s, c) = lean.to_radians().sin_cos();
            let (behind, up) = (Vec3::new(0.0, s, -c), Vec3::new(0.0, c, s));
            let at = |x: f32, y: f32| behind * 0.002 + Vec3::X * x + up * y;
            let neck = vec![[at(-3.0, -3.0), at(3.0, -3.0), at(3.0, 3.0)], [at(-3.0, -3.0), at(3.0, 3.0), at(-3.0, 3.0)]];
            let (way, cosine) = cones(&[(Vec3::ZERO, n)], &|_| SELF_M, neck, Vec::new(), &[], false)[0];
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
        let cones = cones(&points, &|_| SELF_M, nose(), Vec::new(), &[], false);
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

    /// SKIN BESIDE A HEM IS AS LIT AS THE SKIN ROUND IT (BUG-933): a row of corners a centimetre apart that goes on under a hem four
    /// millimetres high, and light low over the hem. Seen red with cloth counted from the skin on: the corner under the hem saw nothing of it.
    #[test]
    fn skin_is_lit_up_to_the_cloth_over_it() {
        let points: Vec<(Vec3, Vec3)> = (0..8).map(|i| (Vec3::new(i as f32 * 0.01, 0.0, 0.0), Vec3::Y)).collect();
        let sheet = |high: f32| {
            let [a, b, c, d] = [(-0.5, -0.5), (0.035, -0.5), (0.035, 0.5), (-0.5, 0.5)].map(|(x, z)| Vec3::new(x, high, z));
            vec![[a, b, c], [a, c, d]]
        };
        let light = Vec3::new(-1.0, 1.0, 0.0).normalize();
        for (i, (way, cosine)) in cones(&points, &|_| SELF_M, Vec::new(), sheet(0.004), &[], false).into_iter().enumerate() {
            assert!(sees(way, cosine, light) > 0.95, "corner {i}: {} of the light", sees(way, cosine, light));
        }
        // A brim that stands off keeps its shade.
        let (way, cosine) = cones(&points, &|_| SELF_M, Vec::new(), sheet(0.05), &[], false)[0];
        assert!(sees(way, cosine, Vec3::Y) < 0.1, "under a brim {} of the light", sees(way, cosine, Vec3::Y));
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
            let (way, cosine) = cones(&point, &|_| SELF_M, Vec::new(), Vec::new(), &hair, false)[0];
            sees(way, cosine, Vec3::Y)
        };
        let (one, six) = (left(1), left(6));
        assert!(one > six + 0.1 && six < 0.75 && one > 0.5, "one layer leaves {one} of the light over it, six {six}");
    }
}
