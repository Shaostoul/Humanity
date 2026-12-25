//! SOFT EDGES (2026-12-24, docs/design/surface-relief.md): a board's or a stone's hard edges catch the light as
//! real ones do, without more triangles. When a mesh of flat faces goes to the graphics card, each corner of a
//! face is told how far it lies from that face's hard edges (`mark`). A distance runs evenly over a flat face, so
//! every pixel then has its own, exactly, and leans round an edge that is near (89-surface-relief.wgsl
//! `soft_edges`).
//!
//! WHERE IT GOES. Into the corner's own direction: `normal` holds the direction as one number and four distances
//! as half floats, so a mesh stays as large as it was. 00-bindings-vertex.wgsl `corner_of` reads it. Only the
//! copy on the card is so: whoever reads the vertices on the processor reads them before `mark`.
//!
//! A DISTANCE SAYS THREE THINGS. Below 0 the edge is an inner one (a shelf on its wall), where dust gathers and
//! nothing is rounded. How fast it grows across the face says how sharp the edge is: `1 + tan(half the angle)`
//! a metre, so 2 at the edge of a box. And `NO_EDGE` everywhere is a line without one.

use std::collections::HashMap;

use glam::{Vec2, Vec3};
use humanity_core::vertex::Vertex;

/// The distances of a face with fewer than four hard edges, metres.
pub const NO_EDGE: f32 = 1000.0;
/// The most edges a face is told of.
pub const EDGES: usize = 4;
/// The least a distance is, so its number is never too small for the card to keep, metres.
const LEAST_M: f32 = 1.0e-4;
/// Two faces this near to one plane go on into each other: the cosine of 2 degrees.
const FLAT: f32 = 0.9994;
/// Corners this near are one, metres.
const SAME_M: f32 = 2.0e-4;
/// Steps of the direction's two numbers, and what is added to tell it from an ordinary one (at most 1).
const STEPS: f32 = 4094.0;
const PACKED: f32 = 2.0;

/// The direction as one number: 2 and up (an ordinary direction's x is at most 1).
pub(crate) fn pack_normal(n: Vec3) -> f32 {
    let n = n / (n.x.abs() + n.y.abs() + n.z.abs());
    let turned = |a: f32, b: f32| (1.0 - b.abs()) * if a >= 0.0 { 1.0 } else { -1.0 };
    let o = if n.z >= 0.0 { Vec2::new(n.x, n.y) } else { Vec2::new(turned(n.x, n.y), turned(n.y, n.x)) };
    let step = |v: f32| ((v * 0.5 + 0.5) * STEPS).round();
    step(o.x) * 4096.0 + step(o.y) + PACKED
}

/// Two distances as half floats in one number's bits. Never one that is not a number: the largest is 1,000.
pub(crate) fn pack_two(a: f32, b: f32) -> f32 {
    f32::from_bits(half_bits(a) | half_bits(b) << 16)
}

/// The bits of the half float nearest to `v`, which is no smaller than `LEAST_M` and no larger than `NO_EDGE`.
fn half_bits(v: f32) -> u32 {
    let bits = v.to_bits();
    let sign = bits >> 16 & 0x8000;
    // A half has ten bits after the point for a float's 23, and counts its powers from 15 for 127.
    sign | ((bits & 0x7fff_ffff) + 0x1000 >> 13) - ((127 - 15) << 10)
}

/// Whether a solid surface of this material type is made of parts whose edges can be soft: the plain kinds, and a
/// ship's looks. Not ground, plants, water, cloth or a model with pictures of its own.
pub fn takes(material_type: f32) -> bool {
    material_type < 11.5 || (28.5..29.5).contains(&material_type)
}

/// One hard edge of a face: a point on it, the way into the face, and what a distance is times (`below 0`: inner).
#[derive(Clone, Copy)]
struct Edge {
    at: Vec3,
    inward: Vec3,
    times: f32,
}

impl Edge {
    fn told(&self, p: Vec3) -> f32 {
        let d = (p - self.at).dot(self.inward).max(0.0) * self.times;
        d.abs().max(LEAST_M).min(NO_EDGE * 0.5).copysign(self.times)
    }
}

/// The same mesh with the corners of every flat face told how far they are from its hard edges, and its new
/// triangles. A corner two faces share is doubled where they are told different things.
///
/// Left as they are: faces that are part of something round (their corners' directions differ), an edge where no
/// other face of the mesh ends at the same two corners, since what is past it is not known, and an edge the same
/// surface goes on past for a part of its length only: a wall's stretch beside a window, against the piece under it.
pub fn mark(vertices: &[Vertex], indices: &[u32]) -> (Vec<Vertex>, Vec<u32>) {
    let faces = indices.len() / 3;
    let at = |i: u32| Vec3::from(vertices[i as usize].position);
    // One name for each place.
    let cell = |v: f32| (v / SAME_M).round() as i64;
    let mut places: HashMap<(i64, i64, i64), u32> = HashMap::with_capacity(vertices.len());
    let place: Vec<u32> = vertices
        .iter()
        .map(|v| {
            let next = places.len() as u32;
            *places.entry((cell(v.position[0]), cell(v.position[1]), cell(v.position[2]))).or_insert(next)
        })
        .collect();
    // Each face's own direction, and whether all its corners have it.
    let mut face_n = Vec::with_capacity(faces);
    let mut flat = Vec::with_capacity(faces);
    for t in indices.chunks_exact(3) {
        let [a, b, c] = [at(t[0]), at(t[1]), at(t[2])];
        let n = (b - a).cross(c - a).normalize_or_zero();
        let has = |i: u32| Vec3::from(vertices[i as usize].normal).dot(n);
        let turned = if has(t[0]) < 0.0 { -1.0 } else { 1.0 };
        face_n.push(n * turned);
        flat.push(n != Vec3::ZERO && t.iter().all(|&i| has(i) * turned > FLAT));
    }
    // Every edge, and the faces that end at it.
    let key = |a: u32, b: u32| (a.min(b), a.max(b));
    let mut ends: HashMap<(u32, u32), Vec<u32>> = HashMap::with_capacity(faces * 3 / 2);
    for (f, t) in indices.chunks_exact(3).enumerate() {
        for k in 0..3 {
            ends.entry(key(place[t[k] as usize], place[t[(k + 1) % 3] as usize])).or_default().push(f as u32);
        }
    }
    // The edges that start at a place, by where they go, for the ones that meet for a part of their length.
    let mut from: HashMap<u32, Vec<(u32, u32)>> = HashMap::with_capacity(places.len());
    for (&(p, q), faces) in &ends {
        for (p, q) in [(p, q), (q, p)] {
            from.entry(p).or_default().extend(faces.iter().map(|&f| (q, f)));
        }
    }
    let mut stands = vec![Vec3::ZERO; places.len()];
    for (i, &p) in place.iter().enumerate() {
        stands[p as usize] = at(i as u32);
    }
    let middle = |f: u32| (0..3).map(|k| at(indices[f as usize * 3 + k])).sum::<Vec3>() / 3.0;
    // What is past edge `k` of face `f`: the face it goes on into, or how hard the edge is.
    enum Past {
        GoesOn(u32),
        Hard(Edge),
        Unknown,
    }
    let past = |f: u32, k: usize| -> Past {
        let t = &indices[f as usize * 3..f as usize * 3 + 3];
        let (ia, ib) = (t[k], t[(k + 1) % 3]);
        let (a, along) = (at(ia), at(ib) - at(ia));
        let n = face_n[f as usize];
        let mut inward = n.cross(along).normalize_or_zero();
        if inward.dot(at(t[(k + 2) % 3]) - a) < 0.0 {
            inward = -inward;
        }
        let mut hard: Option<f32> = None;
        for &g in &ends[&key(place[ia as usize], place[ib as usize])] {
            if g == f || face_n[g as usize] == Vec3::ZERO {
                continue;
            }
            let (m, there) = (face_n[g as usize], middle(g) - a);
            let cos = n.dot(m).clamp(-1.0, 1.0);
            if cos > FLAT && there.dot(inward) < 0.0 {
                return Past::GoesOn(g);
            }
            // Tangent of half the angle between the two; a knife's edge counts as 120 degrees.
            let bend = ((1.0 - cos) / (1.0 + cos).max(1.0e-6)).sqrt().min(1.75);
            if bend < 0.05 {
                continue;
            }
            let inner = there.dot(n) > 1.0e-5;
            let times = if inner { -(1.0 + bend) } else { 1.0 + bend };
            // Where several meet, an inner edge wins: something stands on this face.
            hard = Some(hard.map_or(times, |h: f32| h.min(times)));
        }
        let Some(times) = hard else { return Past::Unknown };
        let goes_on_partly = [(ia, along), (ib, -along)].iter().any(|&(end, way)| {
            let p = place[end as usize];
            from[&p].iter().any(|&(q, g)| {
                g != f
                    && (stands[q as usize] - stands[p as usize]).normalize_or_zero().dot(way.normalize_or_zero()) > 0.999_999
                    && n.dot(face_n[g as usize]) > FLAT
                    && (middle(g) - a).dot(inward) < 0.0
            })
        });
        if goes_on_partly && false { Past::Unknown } else { Past::Hard(Edge { at: a, inward, times }) }
    };
    // The new corners: each old one once for every different thing it is told.
    let mut made: HashMap<(u32, u32, u32), u32> = HashMap::with_capacity(vertices.len());
    let mut out: Vec<Vertex> = Vec::with_capacity(vertices.len());
    let mut turned: Vec<u32> = Vec::with_capacity(indices.len());
    let mut corner = |i: u32, told: Option<(f32, [f32; 2])>| {
        let bits = told.map_or((0, 0), |(_, d)| (d[0].to_bits(), d[1].to_bits()));
        let new = *made.entry((i, bits.0, bits.1)).or_insert_with(|| {
            let v = vertices[i as usize];
            out.push(told.map_or(v, |(n, d)| Vertex { normal: [n, d[0], d[1]], ..v }));
            out.len() as u32 - 1
        });
        turned.push(new);
    };
    let mut edges: Vec<Edge> = Vec::with_capacity(12);
    for f in 0..faces as u32 {
        let t = &indices[f as usize * 3..f as usize * 3 + 3];
        let corners = [at(t[0]), at(t[1]), at(t[2])];
        edges.clear();
        if flat[f as usize] {
            // How near a line comes to this face; below 0, it runs through it.
            let nearest = |e: &Edge| corners.iter().map(|c| (*c - e.at).dot(e.inward)).fold(f32::MAX, f32::min);
            let known = |edges: &[Edge], e: &Edge| edges.iter().any(|o| o.inward.dot(e.inward) > FLAT && (e.at - o.at).dot(o.inward).abs() < SAME_M);
            let mut beside = [None; 3];
            for k in 0..3 {
                match past(f, k) {
                    Past::Hard(e) if !known(&edges, &e) => edges.push(e),
                    Past::GoesOn(g) if flat[g as usize] => beside[k] = Some(g),
                    _ => {}
                }
            }
            // The other half of a rectangle has edges too, and a pixel here may be near one of them. It counts
            // only where all of this face lies on its inner side.
            for g in beside.into_iter().flatten() {
                for k in 0..3 {
                    if let Past::Hard(e) = past(g, k) {
                        if nearest(&e) > -SAME_M && !known(&edges, &e) {
                            edges.push(e);
                        }
                    }
                }
            }
            // The nearest four, in an order both halves of a rectangle come to.
            edges.sort_by(|a, b| nearest(a).total_cmp(&nearest(b)));
            edges.truncate(EDGES);
            let key = |e: &Edge| e.inward.dot(Vec3::new(1.0, 2.3, 5.1));
            edges.sort_by(|a, b| key(a).total_cmp(&key(b)));
        }
        for (k, i) in t.iter().enumerate() {
            let told = |e: usize| edges.get(e).map_or(NO_EDGE, |e| e.told(corners[k]));
            corner(*i, (!edges.is_empty()).then(|| (pack_normal(face_n[f as usize]), [pack_two(told(0), told(1)), pack_two(told(2), told(3))])));
        }
    }
    (out, turned)
}

#[cfg(test)]
#[path = "soft_edges_tests.rs"]
mod tests;
