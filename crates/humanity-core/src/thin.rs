//! SIMPLER FIGURES FAR OFF (2027-01-01, docs/design/character-system.md): fewer triangles over the same points.
//!
//! Past `tiers.simpler` in data/characters/characters.ron a person is a few dozen pixels tall, and whole bodies there cost the card more than
//! the square they stand on. `thinned` pulls a point of the surface onto a neighbor, the one that moves the surface least first (Garland
//! and Heckbert's quadrics, 1997), until the next one would move it further than is allowed. Every point that stays is one that was there,
//! so the bones, the shape sliders and the clothes that go by a point's number stay true, and only the list of triangles is new.
//!
//! A point on an open edge (a sleeve's end, a neckline) stays, and so does one on a seam of the picture, where two points share one place;
//! no triangle may turn over. scripts/lib/thin-mesh.js does the same for the clothes' files.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

use glam::{DVec3, Vec3};

/// How far a triangle may turn when a point of it moves: the cosine of 60 degrees.
const TURNS_COS: f64 = 0.5;

/// The sum of the squares of the distances to the planes of the triangles round a point, each counted by its area.
#[derive(Clone, Copy, Default)]
struct Quadric {
    /// The upper half of the 4 by 4 table, row by row.
    q: [f64; 10],
    area: f64,
}

impl Quadric {
    fn of_plane(n: DVec3, d: f64, area: f64) -> Self {
        let [a, b, c] = n.to_array();
        Self { q: [a * a, a * b, a * c, a * d, b * b, b * c, b * d, c * c, c * d, d * d].map(|x| x * area), area }
    }

    fn and(mut self, o: &Self) -> Self {
        self.q.iter_mut().zip(&o.q).for_each(|(a, b)| *a += b);
        self.area += o.area;
        self
    }

    /// How far `p` lies off those planes, as the root of the mean square.
    fn off(&self, p: DVec3) -> f64 {
        let ([x, y, z], q) = (p.to_array(), &self.q);
        let sum = q[0] * x * x + q[4] * y * y + q[7] * z * z + q[9] + 2.0 * (q[1] * x * y + q[2] * x * z + q[3] * x + q[5] * y * z + q[6] * y + q[8] * z);
        (sum.max(0.0) / self.area.max(1.0e-12)).sqrt()
    }
}

fn normal([a, b, c]: [DVec3; 3]) -> DVec3 {
    (b - a).cross(c - a)
}

/// The triangles `of` (three point numbers each) with as few as keep the surface within `off_m` of where it was. `dear(point)` is how much
/// dearer it is to lose a point than another (1: no more): one that bends with two bones shapes the elbow.
pub fn thinned(points: &[Vec3], of: &[u32], off_m: f32, dear: &dyn Fn(u32) -> f32) -> Vec<u32> {
    // Two points of one place (a seam of the picture) are one place of the surface.
    let mut place_of: HashMap<[u32; 3], u32> = HashMap::new();
    let mut at: Vec<DVec3> = Vec::new();
    let mut point_of: Vec<u32> = Vec::new();
    let mut held: Vec<bool> = Vec::new();
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(of.len() / 3);
    for t in of.chunks_exact(3) {
        let t = [t[0], t[1], t[2]].map(|p| {
            let v = points[p as usize];
            let k = *place_of.entry(v.to_array().map(f32::to_bits)).or_insert_with(|| {
                at.push(v.as_dvec3());
                point_of.push(p);
                held.push(false);
                at.len() as u32 - 1
            });
            held[k as usize] |= point_of[k as usize] != p;
            k
        });
        tris.push(t);
    }
    let corners: Vec<[u32; 3]> = of.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect();
    let mut round: Vec<Vec<u32>> = vec![Vec::new(); at.len()];
    let mut quads = vec![Quadric::default(); at.len()];
    let mut edges: HashMap<(u32, u32), u32> = HashMap::new();
    for (i, t) in tris.iter().enumerate() {
        let n = normal(t.map(|k| at[k as usize]));
        let long = n.length();
        let unit = if long > 0.0 { n / long } else { DVec3::ZERO };
        let q = Quadric::of_plane(unit, -unit.dot(at[t[0] as usize]), long * 0.5);
        for (j, &k) in t.iter().enumerate() {
            round[k as usize].push(i as u32);
            quads[k as usize] = quads[k as usize].and(&q);
            let l = t[(j + 1) % 3];
            *edges.entry((k.min(l), k.max(l))).or_insert(0) += 1;
        }
    }
    for (&(a, b), &n) in &edges {
        if n != 2 {
            (held[a as usize], held[b as usize]) = (true, true);
        }
    }
    let (mut gone, mut out) = (vec![false; tris.len()], corners);
    let mut version = vec![0u32; at.len()];
    // The cheapest neighbor to pull `a` onto: how far that moves the surface, and which.
    let best = |a: u32, tris: &[[u32; 3]], round: &[Vec<u32>], quads: &[Quadric]| -> Option<(f64, u32)> {
        if held[a as usize] {
            return None;
        }
        let mine = &round[a as usize];
        let mut near: Vec<u32> = mine.iter().flat_map(|&i| tris[i as usize]).filter(|&k| k != a).collect();
        near.sort_unstable();
        near.dedup();
        let mut found: Option<(f64, u32)> = None;
        for &b in &near {
            let to = at[b as usize];
            let off = quads[a as usize].and(&quads[b as usize]).off(to).max(quads[a as usize].off(to));
            let off = off * f64::from(dear(point_of[a as usize]));
            if off > f64::from(off_m) || found.is_some_and(|(f, _)| off >= f) {
                continue;
            }
            // Two places that are joined by more than their two triangles would fold onto one another.
            let others = round[b as usize].iter().flat_map(|&i| tris[i as usize]).filter(|k| *k != a && *k != b && near.binary_search(k).is_ok());
            let mut shared: Vec<u32> = others.collect();
            shared.sort_unstable();
            shared.dedup();
            if shared.len() != 2 {
                continue;
            }
            let stands = mine.iter().map(|&i| tris[i as usize]).filter(|t| !t.contains(&b)).all(|t| {
                let (was, is) = (normal(t.map(|k| at[k as usize])), normal(t.map(|k| if k == a { to } else { at[k as usize] })));
                was.dot(is) > TURNS_COS * was.length() * is.length() && is.length() > 1.0e-12
            });
            if stands {
                found = Some((off, b));
            }
        }
        found
    };
    // (In tenths of a micrometre, so that the order is one of whole numbers and the same on every computer.)
    let step = |off: f64| (off * 1.0e7) as u64;
    let mut queue: BinaryHeap<Reverse<(u64, u32, u32, u32)>> = BinaryHeap::new();
    for a in 0..at.len() as u32 {
        if let Some((off, b)) = best(a, &tris, &round, &quads) {
            queue.push(Reverse((step(off), a, b, 0)));
        }
    }
    while let Some(Reverse((_, a, b, asked))) = queue.pop() {
        if asked != version[a as usize] || round[a as usize].is_empty() {
            continue;
        }
        let mine = std::mem::take(&mut round[a as usize]);
        // (None of the two is on a seam with the other's: a held place keeps its points, and `b`'s own point in a triangle beside `a` is taken.)
        let b_in = |t: &[u32; 3], c: &[u32; 3]| t.iter().position(|&k| k == b).map(|j| c[j]);
        let b_point = mine.iter().find_map(|&i| b_in(&tris[i as usize], &out[i as usize])).unwrap_or(point_of[b as usize]);
        let mut touched: Vec<u32> = Vec::new();
        for i in mine {
            let (t, c) = (&mut tris[i as usize], &mut out[i as usize]);
            touched.extend(t.iter().copied().filter(|&k| k != a));
            if t.contains(&b) {
                gone[i as usize] = true;
                for k in t.iter().copied().filter(|&k| k != a) {
                    round[k as usize].retain(|&x| x != i);
                }
            } else {
                let j = t.iter().position(|&k| k == a).expect("a triangle round a point has it");
                (t[j], c[j]) = (b, b_point);
                round[b as usize].push(i);
            }
        }
        quads[b as usize] = quads[b as usize].and(&quads[a as usize]);
        touched.extend(round[b as usize].iter().flat_map(|&i| tris[i as usize]));
        touched.sort_unstable();
        touched.dedup();
        for k in touched {
            version[k as usize] += 1;
            if let Some((off, to)) = best(k, &tris, &round, &quads) {
                queue.push(Reverse((step(off), k, to, version[k as usize])));
            }
        }
    }
    out.iter().zip(&gone).filter(|(_, gone)| !**gone).flat_map(|(t, _)| *t).collect()
}

#[cfg(test)]
#[path = "thin_tests.rs"]
mod tests;
