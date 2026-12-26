//! The shapes of what a person wears in layers (docs/design/bodies-from-bones.md, "Layers";
//! `data/characters/layers.ron`, read by `humanity_core::worn_layers`). Two cuts so far:
//!
//! - CLOSE, the space suit's: its cloth, already bound to the body (`look::build_person`), stands across the
//!   body's hollows as far as its fit says (`Net::stand_across`): cloth under tension that may lift off what
//!   it lies on and never sink into it, solved by relaxation, first round the limbs (the chest, the seat, the
//!   armpits), then along them (the waist, the small of the back, behind the knees). In 2026-12-24's trial
//!   tension in every direction at once left the waist as it was: pulled both ways, a saddle stays a saddle.
//! - RIGID, a plate's: one gentle bend fitted to what lies under it by least squares, lifted until nothing
//!   stands through, then each material of its stack as a slab with a rounded rim (`plate`). So a plate fits
//!   every body, slider and shirt by itself, and moves with one bone.

use glam::{Vec2, Vec3};
use humanity_core::body_recipe::Place;
use humanity_core::worn_layers::{Cut, Mount, WornLayer};

/// How far the suit's drawn cloth stands off the skin as its file has it (THICK in scripts/lib/suit-shape.js).
pub const SUIT_DRAWN_M: f32 = 0.0018;

/// Relaxation sweeps in each direction, and how far past its target each step goes. 60 and 200 sweeps came
/// out alike to a millimetre (2026-12-24).
const SWEEPS: usize = 60;
const OVER: f32 = 1.7;
/// How often the cloth's outward directions are evened over their neighbours before it is lifted along them:
/// in a crease they point across it at first, and there it could not rise.
const EVEN_OUT: usize = 25;
/// The cloth slides along itself only once it has lifted this far (metres), and then half as far as the tension
/// asks: its picture stays where it was made.
const LOOSE_AT_M: f32 = 0.006;
const SLIDE: f32 = 0.5;
/// Rings of points at a hem that stay on the body, and rings over which the loose fit's ease comes in.
const HEM_RINGS: u32 = 2;
const EASE_RINGS: u32 = 8;

/// The suit's cloth as a net: its triangles, and each point's neighbours.
#[derive(Debug, Clone, Default)]
pub struct Net {
    around: Vec<Vec<u32>>,
    tris: Vec<[u32; 3]>,
}

impl Net {
    pub fn new(points: usize, tris: Vec<[u32; 3]>) -> Self {
        let mut around = vec![Vec::new(); points];
        for t in &tris {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                if a != b {
                    around[a as usize].push(b);
                    around[b as usize].push(a);
                }
            }
        }
        for l in &mut around {
            l.sort_unstable();
            l.dedup();
        }
        Net { around, tris }
    }

    /// How many rings each point is from the held ones (the hems, and what other clothes press on the body).
    fn rings(&self, held: &[bool]) -> Vec<u32> {
        let mut rings: Vec<u32> = held.iter().map(|&h| if h { 0 } else { u32::MAX }).collect();
        let mut edge: Vec<u32> = (0..held.len() as u32).filter(|&k| held[k as usize]).collect();
        for ring in 1.. {
            let mut next = Vec::new();
            for &v in &edge {
                for &o in &self.around[v as usize] {
                    if rings[o as usize] == u32::MAX {
                        rings[o as usize] = ring;
                        next.push(o);
                    }
                }
            }
            if next.is_empty() {
                return rings;
            }
            edge = next;
        }
        rings
    }

    /// The cloth's outward directions, evened over their neighbours.
    fn out(&self, points: &[Vec3], even: usize) -> Vec<Vec3> {
        let mut n = vec![Vec3::ZERO; points.len()];
        for t in &self.tris {
            let [a, b, c] = t.map(|k| points[k as usize]);
            let f = (b - a).cross(c - a);
            for &k in t {
                n[k as usize] += f;
            }
        }
        for v in &mut n {
            *v = v.normalize_or_zero();
        }
        for _ in 0..even {
            let was = n.clone();
            for (v, l) in n.iter_mut().zip(&self.around) {
                if !l.is_empty() {
                    let mean = l.iter().fold(Vec3::ZERO, |s, &o| s + was[o as usize]) / l.len() as f32;
                    *v = (*v + mean).normalize_or_zero();
                }
            }
        }
        n
    }

    /// Dress the suit: `points` as bound to the body, `limb` which way the limb runs at each, `held` those that
    /// stay on it. It stands across hollows up to about `reach` metres wide, `ease` further off, and `thicker`
    /// metres out all over.
    pub fn dress(&self, points: &mut [Vec3], limb: &[Vec3], held: &[bool], reach: f32, ease: f32, thicker: f32) {
        let rings = self.rings(held);
        if reach > 1.0e-3 {
            self.stand_across(points, limb, &rings, reach, false);
            self.stand_across(points, limb, &rings, reach, true);
        }
        if ease > 0.0 || thicker.abs() > 1.0e-5 {
            let out = self.out(points, EVEN_OUT);
            for (k, p) in points.iter_mut().enumerate() {
                let far = rings[k].saturating_sub(HEM_RINGS).min(EASE_RINGS) as f32 / EASE_RINGS as f32;
                *p += out[k] * (ease * far + thicker);
            }
        }
    }

    /// One direction of tension: `along` the limbs, or round them.
    fn stand_across(&self, points: &mut [Vec3], limb: &[Vec3], rings: &[u32], reach: f32, along: bool) {
        let on = points.to_vec();
        let out = self.out(&on, EVEN_OUT);
        // Each neighbour's pull, by how its thread lies to the limb; and how strongly the cloth keeps to its
        // place, which sets how wide a hollow it leaves for the straight way across.
        let mut pull: Vec<Vec<f32>> = Vec::with_capacity(on.len());
        let mut keep: Vec<f32> = Vec::with_capacity(on.len());
        for (k, l) in self.around.iter().enumerate() {
            let mut w: Vec<f32> = Vec::with_capacity(l.len());
            let mut len = 0.0;
            for &o in l {
                let d = on[o as usize] - on[k];
                len += d.length();
                let c = d.normalize_or_zero().dot(limb[k]).powi(2);
                // (To the fourth power: a slanting thread that pulls both ways holds the cloth down in the hollow.)
                let along_it = if along { c } else { 1.0 - c };
                w.push(along_it.powi(4));
            }
            let sum: f32 = w.iter().sum();
            w.iter_mut().for_each(|x| *x /= sum.max(1.0e-9));
            keep.push((len / l.len().max(1) as f32 / (reach / std::f32::consts::PI)).powi(2));
            pull.push(if sum > 1.0e-6 { w } else { Vec::new() });
        }
        let n = on.len();
        for sweep in 0..SWEEPS {
            for q in 0..n {
                let k = if sweep % 2 == 0 { q } else { n - 1 - q };
                if rings[k] <= HEM_RINGS || pull[k].is_empty() {
                    continue;
                }
                let mean = self.around[k].iter().zip(&pull[k]).fold(Vec3::ZERO, |s, (&o, &w)| s + points[o as usize] * w);
                let want = (mean + on[k] * keep[k]) / (1.0 + keep[k]);
                let d = points[k] + (want - points[k]) * OVER - on[k];
                let lift = d.dot(out[k]);
                points[k] = if lift <= 0.0 {
                    on[k]
                } else {
                    let x = (lift / LOOSE_AT_M).min(1.0);
                    on[k] + out[k] * lift + (d - out[k] * lift) * (x * x * (3.0 - 2.0 * x) * SLIDE)
                };
            }
        }
    }
}

// ── Plates ────────────────────────────────────────────────────────────────

/// A piece of a plate, one material: places, outward directions and texture coordinates (metres on the plate).
#[derive(Debug, Clone, Default)]
pub struct Slab {
    pub vertices: Vec<(Vec3, Vec3, [f32; 2])>,
    pub indices: Vec<u32>,
}

/// Steps round a corner, and the longest straight piece of an outline (metres at the size of the file).
const CORNER_STEPS: usize = 5;
const EDGE_M: f32 = 0.04;
/// Places the plate asks what lies under it, each way.
const ASK: i32 = 6;
/// How far out the asking starts, and how far in it goes on (metres).
const FROM_M: f32 = 0.5;
const TO_M: f32 = 0.15;
/// The least and the most bend of a plate on the trunk, across and upright (1 / metres, halved): it never bends
/// inward, and it stays a plate.
const BEND: [(f64, f64); 2] = [(0.4, 5.0), (0.15, 1.2)];
/// The room a plate leaves over what it lies on.
const GAP_M: f32 = 0.002;
/// The most its rims are rounded over.
const RIM_M: f32 = 0.0025;
/// Rings of a plate's face from its middle to its rim.
const FACE_RINGS: [f32; 4] = [0.0, 0.4, 0.75, 1.0];

/// A plate's outline with its corners rounded: how many points depends on the file alone, never on the wearer.
fn outline(corners: &[(f32, f32)], half: Vec2, corner_m: f32) -> Vec<Vec2> {
    let at = |i: usize| Vec2::new(corners[i % corners.len()].0, corners[i % corners.len()].1) * half;
    let n = corners.len();
    let cut = |i: usize| corner_m.min((at(i) - at(i + n - 1)).length() * 0.45).min((at(i + 1) - at(i)).length() * 0.45);
    let mut out = Vec::new();
    for i in n..2 * n {
        let c = at(i);
        let (a, b) = (c + (at(i - 1) - c).normalize_or_zero() * cut(i), c + (at(i + 1) - c).normalize_or_zero() * cut(i));
        for s in 0..=CORNER_STEPS {
            let t = s as f32 / CORNER_STEPS as f32;
            out.push(a * (1.0 - t) * (1.0 - t) + c * (2.0 * t * (1.0 - t)) + b * t * t);
        }
        let end = at(i + 1) + (c - at(i + 1)).normalize_or_zero() * cut(i + 1);
        let pieces = ((end - b).length() / EDGE_M).ceil().max(1.0) as usize;
        out.extend((1..pieces).map(|s| b.lerp(end, s as f32 / pieces as f32)));
    }
    out
}

/// The vertices and indices a layer's plate has, on whoever wears it: for planning the mesh pool.
pub fn plate_size(layer: &WornLayer) -> (usize, usize) {
    let Cut::Rigid { w_m, h_m, outline: corners, corner_m, .. } = &layer.cut else { return (0, 0) };
    let n = outline(corners, Vec2::new(*w_m, *h_m) / 2.0, *corner_m).len();
    let (mut rows, mut strips) = (2, 1); // the back
    for k in 0..layer.stack.len() {
        let face = if k + 1 == layer.stack.len() { FACE_RINGS.len() } else { 2 };
        rows += face + 2;
        strips += face + 1;
    }
    (rows * n, strips * n * 6)
}

/// The shape of what lies under a plate: how far out from its frame at a place on it.
enum Bend {
    /// On the trunk: c0 + c1 x + c2 y + c3 x² + c4 y².
    Flat([f64; 5]),
    /// Round a limb of this radius: c0 + c1 y + c2 cos + c3 sin of the way round.
    Round([f64; 4], f32),
}

/// Least squares: the coefficients that bring `row · c` nearest to each value.
fn fit<const N: usize>(rows: &[([f64; N], f64)]) -> [f64; N] {
    let mut a = [[0.0; N]; N];
    let mut b = [0.0; N];
    for (r, y) in rows {
        for i in 0..N {
            for j in 0..N {
                a[i][j] += r[i] * r[j];
            }
            b[i] += r[i] * y;
        }
    }
    for i in 0..N {
        a[i][i] += 1.0e-9;
    }
    for i in 0..N {
        let p = (i..N).max_by(|&x, &y| a[x][i].abs().total_cmp(&a[y][i].abs())).unwrap_or(i);
        a.swap(i, p);
        b.swap(i, p);
        for r in 0..N {
            if r != i {
                let k = a[r][i] / a[i][i];
                for c in i..N {
                    a[r][c] -= k * a[i][c];
                }
                b[r] -= k * b[i];
            }
        }
    }
    std::array::from_fn(|i| b[i] / a[i][i])
}

/// A plate where it lies: its frame and its bend.
struct Lies {
    c: Vec3,
    right: Vec3,
    up: Vec3,
    out: Vec3,
    bend: Bend,
}

impl Lies {
    /// `h` metres over a place on the plate.
    fn at(&self, p: Vec2, h: f32) -> Vec3 {
        let (x, y) = (p.x as f64, p.y as f64);
        match &self.bend {
            Bend::Flat(k) => {
                let up = (k[0] + k[1] * x + k[2] * y + k[3] * x * x + k[4] * y * y) as f32;
                let n = (self.out - self.right * (k[1] + 2.0 * k[3] * x) as f32 - self.up * (k[2] + 2.0 * k[4] * y) as f32).normalize();
                self.c + self.right * p.x + self.up * p.y + self.out * up + n * h
            }
            Bend::Round(k, r) => {
                let t = x / *r as f64;
                let far = (k[0] + k[1] * y + k[2] * t.cos() + k[3] * t.sin()) as f32;
                self.c + self.up * p.y + self.way(t as f32) * (far + h)
            }
        }
    }

    /// Outward from the line of a limb, this far round it.
    fn way(&self, turn: f32) -> Vec3 {
        self.out * turn.cos() + self.right * turn.sin()
    }

    /// Straight out of the plate at a place on it.
    fn facing(&self, p: Vec2) -> Vec3 {
        let e = 0.002;
        let d = |v: Vec2| self.at(p + v, 0.0) - self.at(p - v, 0.0);
        d(Vec2::X * e).cross(d(Vec2::Y * e)).normalize_or_zero()
    }
}

/// Where a mount is on this person: `joint` gives a bone's place by role, `side` 1 for the left and -1 for the
/// right, `scale` the wearer's size beside the file's.
fn place(p: &Place, side: f32, scale: f32, joint: &dyn Fn(&str) -> Option<Vec3>) -> Option<Vec3> {
    let (a, b) = (joint(&sided(&p.bone, side))?, joint(&sided(&p.toward, side))?);
    Some(a + (b - a) * p.at + Vec3::new(p.off.0 * side, p.off.1, p.off.2) * scale)
}

/// A bone's name on a side: the file writes the left one.
pub(crate) fn sided(bone: &str, side: f32) -> String {
    if side < 0.0 {
        bone.replacen("left", "right", 1)
    } else {
        bone.to_string()
    }
}

/// A plate on one side of a person, a slab for each material, over the triangles that lie `under` it. None when
/// this body has no such bone or nothing lies there.
pub fn plate(mount: &Mount, layer: &WornLayer, side: f32, scale: f32, under: &[[Vec3; 3]], joint: &dyn Fn(&str) -> Option<Vec3>) -> Option<Vec<Slab>> {
    let Cut::Rigid { w_m, h_m, outline: corners, corner_m, .. } = &layer.cut else { return None };
    let half = Vec2::new(*w_m, *h_m) / 2.0;
    let faces = Vec3::new(mount.faces.0 * side, mount.faces.1, mount.faces.2);
    let c = place(&mount.at, side, scale, joint)?;
    let up = match &mount.round {
        Some((a, b)) => (joint(&sided(b, side))? - joint(&sided(a, side))?).normalize_or_zero(),
        None => Vec3::Y,
    };
    // Round a limb the plate runs along it; on the trunk it leans the way it faces.
    let out = if mount.round.is_some() { (faces - up * faces.dot(up)).normalize_or_zero() } else { faces.normalize() };
    let right = up.cross(out).normalize_or_zero();
    let up = out.cross(right);
    if right == Vec3::ZERO {
        return None;
    }
    // What lies under it, asked from outside.
    let size = half * scale;
    let near: Vec<[Vec3; 3]> = under
        .iter()
        .filter(|t| {
            let y = t.map(|p| (p - c).dot(up));
            let x = t.map(|p| (p - c).dot(right));
            let over = |v: [f32; 3], half: f32| v.iter().any(|&a| a > -half) && v.iter().any(|&a| a < half);
            over(y, size.y) && (mount.round.is_some() || over(x, size.x)) && t.iter().all(|p| (*p - c).length() < FROM_M + size.length())
        })
        .copied()
        .collect();
    // (Only what faces the plate: through a gap at a region's edge a line meets the far side of the body from inside.)
    let ask = |from: Vec3, d: Vec3| near.iter().filter(|t| (t[1] - t[0]).cross(t[2] - t[0]).dot(d) < 0.0).filter_map(|t| crate::look::ray_hit(from, d, t[0], t[1], t[2])).filter(|h| (0.0..FROM_M + TO_M).contains(h)).fold(None, |m: Option<f32>, h| Some(m.map_or(h, |m| m.min(h)))).map(|h| FROM_M - h);
    let grid = |half: f32, i: i32| half * i as f32 / ASK as f32;
    let mut lies = Lies { c, right, up, out, bend: Bend::Flat([0.0; 5]) };
    if mount.round.is_some() {
        // The limb's own thickness there first: it says how far round the plate's width goes.
        let ring: Vec<f32> = (-3..=3).filter_map(|i| ask(c + lies.way(i as f32 * 0.4) * FROM_M, -lies.way(i as f32 * 0.4))).collect();
        if ring.len() < 3 {
            return None;
        }
        let r = ring.iter().sum::<f32>() / ring.len() as f32 + GAP_M;
        if r < 0.01 {
            return None;
        }
        let row = |t: f32, y: f32| [1.0, y as f64, (t as f64).cos(), (t as f64).sin()];
        let mut seen = Vec::new();
        for i in -ASK..=ASK {
            for j in -ASK..=ASK {
                let (t, y) = (grid(size.x, i) / r, grid(size.y, j));
                let d = lies.way(t);
                if let Some(h) = ask(c + up * y + d * FROM_M, -d) {
                    seen.push((row(t, y), h as f64));
                }
            }
        }
        if seen.len() < 12 {
            return None;
        }
        let mut k = fit(&seen);
        let of = |k: &[f64; 4], r: &[f64; 4]| (0..4).map(|i| k[i] * r[i]).sum::<f64>();
        k[0] += seen.iter().map(|(r, h)| h - of(&k, r)).fold(f64::MIN, f64::max) + GAP_M as f64;
        lies.bend = Bend::Round(k, r);
    } else {
        let mut seen = Vec::new();
        for i in -ASK..=ASK {
            for j in -ASK..=ASK {
                let (x, y) = (grid(size.x, i), grid(size.y, j));
                if let Some(h) = ask(c + right * x + up * y + out * FROM_M, -out) {
                    seen.push((x as f64, y as f64, h as f64));
                }
            }
        }
        if seen.len() < 12 {
            return None;
        }
        let mut k = fit(&seen.iter().map(|&(x, y, h)| ([1.0, x, y, x * x, y * y], h)).collect::<Vec<_>>());
        let (a, b) = (k[3].clamp(-BEND[0].1, -BEND[0].0), k[4].clamp(-BEND[1].1, -BEND[1].0));
        if (a, b) != (k[3], k[4]) {
            let flat = fit(&seen.iter().map(|&(x, y, h)| ([1.0, x, y], h - a * x * x - b * y * y)).collect::<Vec<_>>());
            k = [flat[0], flat[1], flat[2], a, b];
        }
        let lift = seen.iter().map(|&(x, y, h)| h - (k[0] + k[1] * x + k[2] * y + k[3] * x * x + k[4] * y * y)).fold(f64::MIN, f64::max);
        k[0] += lift + GAP_M as f64;
        lies.bend = Bend::Flat(k);
    }

    // The outline as the file has it, then to the wearer's size; the right side's is the left's mirror image,
    // walked the other way so that it still faces out.
    let mut rim: Vec<Vec2> = outline(corners, half, *corner_m).into_iter().map(|p| p * scale).collect();
    if side < 0.0 {
        rim = rim.into_iter().rev().map(|p| Vec2::new(-p.x, p.y)).collect();
    }
    let n = rim.len() as u32;
    let back = |p: Vec2, m: f32| p * (1.0 - m * scale / p.length().max(1.0e-6)).max(0.0);
    let mut slabs = Vec::with_capacity(layer.stack.len());
    let mut low = 0.0f32;
    for (k, ply) in layer.stack.iter().enumerate() {
        let high = low + ply.mm / 1000.0;
        let round = RIM_M.min(ply.mm / 1000.0 * 0.45);
        let mut s = Slab::default();
        let row = |s: &mut Slab, points: &[Vec2], h: f32, facing: &dyn Fn(Vec2) -> Vec3| s.vertices.extend(points.iter().map(|&p| (lies.at(p, h), facing(p), [p.x, p.y])));
        let edge: Vec<Vec2> = rim.iter().map(|&p| back(p, ply.back_mm / 1000.0)).collect();
        let brow: Vec<Vec2> = edge.iter().map(|&p| back(p, round)).collect();
        let face = |p: Vec2| lies.facing(p);
        // Its face, whole on top and a band under the next material; the rounded rim; the side.
        match layer.stack.get(k + 1) {
            None => {
                for r in FACE_RINGS {
                    row(&mut s, &brow.iter().map(|p| *p * r).collect::<Vec<_>>(), high, &face);
                }
            }
            Some(next) => {
                row(&mut s, &rim.iter().map(|&p| back(p, next.back_mm / 1000.0 + RIM_M)).collect::<Vec<_>>(), high, &face);
                row(&mut s, &brow, high, &face);
            }
        }
        let side_way = |p: Vec2| (lies.at(p * 1.02, low) - lies.at(p, low)).normalize_or_zero();
        row(&mut s, &edge, high - round, &side_way);
        row(&mut s, &edge, low, &side_way);
        let rows = s.vertices.len() as u32 / n;
        let strip = |s: &mut Slab, a: u32, b: u32| {
            for i in 0..n {
                let j = (i + 1) % n;
                s.indices.extend_from_slice(&[a * n + i, b * n + i, b * n + j, a * n + i, b * n + j, a * n + j]);
            }
        };
        for r in 0..rows - 1 {
            strip(&mut s, r, r + 1);
        }
        if k == 0 {
            // The back of the whole plate, seen from below and beside.
            let inward = |p: Vec2| -lies.facing(p);
            row(&mut s, &edge, 0.0, &inward);
            row(&mut s, &edge.iter().map(|p| *p * 0.05).collect::<Vec<_>>(), 0.0, &inward);
            strip(&mut s, rows, rows + 1);
        }
        slabs.push(s);
        low = high;
    }
    Some(slabs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_core::worn_layers::WornLayers;

    fn layers() -> WornLayers {
        WornLayers::parse(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/characters/layers.ron"))).unwrap()
    }

    /// A tube along +Y of this radius, narrower by `waist` in the middle, as triangles facing out.
    fn tube(radius: f32, waist: f32) -> (Vec<Vec3>, Vec<[u32; 3]>, Vec<u32>) {
        let (rows, round) = (41u32, 32u32);
        let mut p = Vec::new();
        for r in 0..rows {
            let y = r as f32 / (rows - 1) as f32 - 0.5;
            let rad = radius - waist * (-(y / 0.12).powi(2)).exp();
            p.extend((0..round).map(|i| i as f32 / round as f32 * std::f32::consts::TAU).map(|a| Vec3::new(a.sin() * rad, y, a.cos() * rad)));
        }
        let mut t = Vec::new();
        for r in 0..rows - 1 {
            for i in 0..round {
                let (a, b) = (r * round + i, r * round + (i + 1) % round);
                t.extend([[a, b, b + round], [a, b + round, a + round]]);
            }
        }
        (p, t, (0..round).chain((rows - 1) * round..rows * round).collect())
    }

    /// THE SUIT STANDS ACROSS A WAIST AND NEVER SINKS INTO THE BODY: skin-tight it is the body's own surface;
    /// the looser, the further it stands off in the hollow, never through it, and its hems stay where they were. The
    /// loosest takes more than half of a 4 cm hollow away: 24 mm of it; 6 mm before the threads that run across pulled
    /// by the fourth power (2026-12-24), the slanting ones holding the cloth down.
    /// Seen red 2026-12-25 with the pulling left out: "reach 0.3: the hollow is 0.11 m from the middle, before 0.11".
    #[test]
    fn a_looser_suit_stands_across_a_hollow_and_never_sinks_into_the_body() {
        let (body, tris, hems) = tube(0.15, 0.04);
        let net = Net::new(body.len(), tris);
        let held: Vec<bool> = (0..body.len() as u32).map(|k| hems.contains(&k)).collect();
        let limb = vec![Vec3::Y; body.len()];
        let deep = |p: &[Vec3]| p.iter().map(|p| Vec3::new(p.x, 0.0, p.z).length()).fold(f32::MAX, f32::min);
        let mut last = deep(&body);
        for reach in [0.0, 0.3, 2.0] {
            let mut p = body.clone();
            net.dress(&mut p, &limb, &held, reach, 0.0, 0.0);
            for (k, (a, b)) in p.iter().zip(&body).enumerate() {
                let out = Vec3::new(b.x, 0.0, b.z).normalize();
                assert!((*a - *b).dot(out) > -1.0e-4, "reach {reach}: point {k} sank {} m", (*b - *a).dot(out));
            }
            for &h in &hems {
                assert_eq!(p[h as usize], body[h as usize], "reach {reach}: a hem moved");
            }
            assert!(reach == 0.0 || deep(&p) > last + 0.004, "reach {reach}: the hollow is {} m from the middle, before {last}", deep(&p));
            last = deep(&p);
        }
        assert!(last > 0.13, "the loosest stands only {last} m from the middle in a hollow of 0.11, beside 0.15 round it");
    }

    /// A HOLE IN WHAT IS UNDER A PLATE DOES NOT BEND IT: where a region ends, lines go in under the edge and meet the far
    /// side of the body from inside. Seen red 2026-12-24 in the trial: a side plate at the waist bent like a barrel.
    #[test]
    fn a_gap_at_a_regions_edge_does_not_bend_a_plate() {
        let w = layers();
        let (body, tris, _) = tube(0.14, 0.0);
        let m = &w.mounts[w.mount("side_plates").unwrap()];
        let l = &w.layers[w.plate("side_plates", "side_armor_plate_0").unwrap()];
        let joint = |b: &str| Some(if b == "neck" { Vec3::Y * 0.35 } else { Vec3::Y * 0.45 });
        let middle = 0.35 + m.at.off.1;
        let under: Vec<[Vec3; 3]> = tris.iter().map(|t| t.map(|k| body[k as usize])).filter(|t| t[0].x < 0.0 || t[0].y > middle - 0.05).collect();
        let slabs = plate(m, l, 1.0, 1.0, &under, &joint).expect("it lies there");
        for (p, _, _) in &slabs[0].vertices {
            let off = Vec3::new(p.x, 0.0, p.z).length() - 0.14;
            assert!((-0.002..0.03).contains(&off), "{p} is {off} m off the body");
        }
    }

    /// EVERY SHIPPED PLATE LIES OVER WHAT IS UNDER IT, faces outward, and has the size the mesh pool is planned
    /// for: on a round trunk with a bump, whose top must not come through, and on both sides alike.
    /// Seen red 2026-12-25 with the plate not lifted: "plate_ceramic_rf2_0 on front_plate: [...] is inside the body".
    #[test]
    fn a_plate_lies_over_everything_under_it_and_faces_out() {
        let w = layers();
        let (mut body, tris, _) = tube(0.14, 0.0);
        for p in &mut body {
            let near = (*p - Vec3::new(0.05, 0.0, 0.13)).length();
            *p += Vec3::Z * 0.03 * (-(near / 0.04).powi(2)).exp();
        }
        let under: Vec<[Vec3; 3]> = tris.iter().map(|t| t.map(|k| body[k as usize])).collect();
        // Every bone on the trunk's middle line, the neck where the shipped mounts hang their plates from.
        let joint = |b: &str| Some(match b {
            "neck" => Vec3::Y * 0.2,
            "head" | "leftUpperArm" | "rightUpperArm" => Vec3::Y * 0.3,
            _ => Vec3::Y * -0.3,
        });
        let mut made = 0;
        for l in &w.layers {
            let Cut::Rigid { mounts, .. } = &l.cut else { continue };
            for m in mounts {
                let m = &w.mounts[w.mount(m).unwrap()];
                for side in if m.paired { vec![1.0, -1.0] } else { vec![1.0] } {
                    let slabs = plate(m, l, side, 1.0, &under, &joint).unwrap_or_else(|| panic!("{} on {}: nothing under it", l.id, m.id));
                    made += 1;
                    let (v, i) = slabs.iter().fold((0, 0), |s, x| (s.0 + x.vertices.len(), s.1 + x.indices.len()));
                    assert_eq!((v, i), plate_size(l), "{} on {}: the planned size", l.id, m.id);
                    // Its underside clears the trunk: no point of it lies inside the bumped tube.
                    for (p, _, _) in &slabs[0].vertices {
                        let flat = Vec3::new(p.x, 0.0, p.z);
                        let bump = 0.03 * (-((*p - Vec3::new(0.05, 0.0, 0.13)).length() / 0.04).powi(2)).exp();
                        assert!(flat.length() > 0.139 + bump * 0.5, "{} on {}: {p} is inside the body", l.id, m.id);
                    }
                    // Every triangle is wound the way its own normals look.
                    for s in &slabs {
                        for t in s.indices.chunks_exact(3) {
                            let [a, b, c] = [t[0], t[1], t[2]].map(|k| s.vertices[k as usize]);
                            let n = (b.0 - a.0).cross(c.0 - a.0);
                            assert!(n.length() < 1.0e-9 || n.dot(a.1 + b.1 + c.1) > 0.0, "{} on {}: a triangle faces inward at {}", l.id, m.id, a.0);
                        }
                    }
                }
            }
        }
        assert!(made >= 10, "every plate on every mount it fits, both sides: {made}");
    }
}
