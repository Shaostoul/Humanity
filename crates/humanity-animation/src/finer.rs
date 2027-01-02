//! A FINER BODY (operator, 2026-12-30: "I think we need to increase the polygon count, especially around the breasts as it looks
//! super block[y]", "Would we just do a subsurface modifier like Blender?"): Loop's subdivision surface over a person's own
//! mesh, run LAST, after every slider, as Blender's modifier stands at the end of the stack.
//!
//! MakeHuman's body has about 28,000 triangles, 8,232 of them in the head and 4,616 in the whole upper body, whose points lie
//! some 18 mm apart before a slider stretches them. Each pass puts a point in the middle of every side and moves the old
//! points and the new ones to the smooth surface through them (Charles Loop, "Smooth Subdivision Surfaces Based on
//! Triangles", 1987, with Warren's weights). The numbers and the regions are data: `data/characters/finer.ron`.
//!
//! WHERE IT ENDS nothing opens. The surface's edge (the neck, the wrists, a sleeve's hem) keeps its old points where they were,
//! and a coarse triangle beside it is cut at the same new point, with the same bones: two sides of one line that were
//! skinned differently would part as soon as the person moves. Copies of one point (a seam of the picture, two parts of the
//! body) share one `weld` number, and so one place and one set of bones.

#[cfg(test)]
use std::collections::HashMap;

use glam::{Vec3, Vec4};
use humanity_core::vertex::SkinnedVertex;
use serde::Deserialize;

/// Each time makes four triangles of one.
const MOST_PASSES: u32 = 4;

/// `data/characters/finer.ron`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct FinerDef {
    /// How many times; 0 leaves the body as made.
    pub passes: u32,
    /// After the first time only sides longer than this are split, millimetres.
    pub longest_mm: f32,
    /// The regions of the body (`BaseShared::region_names`) it is for.
    pub regions: Vec<String>,
    /// The most points it adds to one person in all: past that the longest sides go first and the rest stay.
    pub most_points: usize,
    /// And the cloth over it (`even`, `finer_cloth`).
    #[serde(default)]
    pub cloth: ClothDef,
}

/// How cloth is made finer: a file without it has these numbers.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default)]
pub struct ClothDef {
    /// How often cloth that a large body stretches is evened out; 0 leaves it as sewn.
    pub evened: u32,
    /// Sides longer than this are split, millimetres: a button's are shorter and stay, a shirt's over a large chest are not.
    pub longest_mm: f32,
    /// The most points it adds to one person's clothes in all.
    pub most_points: usize,
}

impl Default for ClothDef {
    fn default() -> Self {
        Self { evened: 12, longest_mm: 12.0, most_points: 9000 }
    }
}

/// What one person gets of it: how smooth Settings wants bare skin, and the room their mesh has left.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Asked {
    /// Times the file's points: 0 is the body as made, 1 what the file says.
    pub times: f32,
    /// The most points there is room for beside what they wear: a mesh past its room is not drawn at all, and the shared
    /// body stands in for it.
    pub room: usize,
    /// Only to be shown until the whole one is there (`quick`).
    pub quick: bool,
}

impl Asked {
    /// For one that is shown until the whole one is there: no room for any more points, and the light from fewer ways. (Cloth is evened all the same, or a shirt
    /// on a large chest would change its shape when the whole one comes.)
    pub fn quick(self) -> Self {
        Self { room: 0, quick: true, ..self }
    }
}

impl Default for Asked {
    fn default() -> Self {
        Self { times: 1.0, room: usize::MAX, quick: false }
    }
}

impl FinerDef {
    /// The file's numbers for somebody: `times` the points, on sides as much shorter, going over the body as often as that takes.
    pub fn of(&self, asked: Asked) -> Self {
        let times = if asked.times.is_finite() { asked.times.max(0.0) } else { 1.0 };
        let more = if times > 1.0 { times.log2().ceil() as u32 } else { 0 };
        Self {
            passes: if times == 0.0 || self.passes == 0 { 0 } else { (self.passes + more).min(MOST_PASSES) },
            longest_mm: if times == 0.0 { self.longest_mm } else { (self.longest_mm / times).clamp(1.0, 1000.0) },
            regions: self.regions.clone(),
            most_points: ((self.most_points as f32 * times) as usize).min(asked.room),
            cloth: ClothDef {
                evened: if times == 0.0 { 0 } else { self.cloth.evened },
                longest_mm: if times == 0.0 { self.cloth.longest_mm } else { (self.cloth.longest_mm / times).clamp(1.0, 1000.0) },
                most_points: ((self.cloth.most_points as f32 * times) as usize).min(asked.room),
            },
        }
    }

    /// Read, and refuse what would hang the game or do nothing by mistake.
    pub fn read(text: &str, known: &[String]) -> Result<Self, String> {
        let def: Self = crate::parse_ron(text, "data/characters/finer.ron")?;
        if def.passes > MOST_PASSES {
            return Err(format!("data/characters/finer.ron: passes is {}, at most {MOST_PASSES} (each makes four triangles of one)", def.passes));
        }
        if !(1.0..=1000.0).contains(&def.longest_mm) {
            return Err(format!("data/characters/finer.ron: longest_mm is {}, from 1 to 1000", def.longest_mm));
        }
        if def.cloth.evened > 100 {
            return Err(format!("data/characters/finer.ron: the cloth's evened is {}, at most 100", def.cloth.evened));
        }
        if !(1.0..=1000.0).contains(&def.cloth.longest_mm) {
            return Err(format!("data/characters/finer.ron: the cloth's longest_mm is {}, from 1 to 1000", def.cloth.longest_mm));
        }
        if let Some(r) = def.regions.iter().find(|r| !known.contains(r)) {
            return Err(format!("data/characters/finer.ron: there is no region {r:?}; there are {}", known.join(", ")));
        }
        Ok(def)
    }
}

/// One triangle of a part.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tri {
    pub at: [u32; 3],
    /// It is to be finer.
    pub fine: bool,
    /// It is drawn (the skin under clothes is not, and still tells its neighbours which way the surface goes).
    pub drawn: bool,
}

/// One part of the body (a primitive): its points, which are the same place (`weld`, one number for every copy), its triangles.
#[derive(Debug, Clone)]
pub struct Piece {
    pub verts: Vec<SkinnedVertex>,
    pub weld: Vec<u32>,
    pub tris: Vec<Tri>,
}

/// A side of the surface: the corners across it, and what is on it.
#[derive(Default, Clone, Copy)]
struct Side {
    across: [u32; 2],
    triangles: u32,
    fine: u32,
    /// A drawn triangle to be finer has it.
    wanted: bool,
    /// The number of its new point.
    split: Option<u32>,
}

fn key(a: u32, b: u32) -> (u32, u32) {
    (a.min(b), a.max(b))
}

/// The bones of the point in the middle of two: both points' shares, the four largest kept.
fn both_bones(a: &SkinnedVertex, b: &SkinnedVertex) -> ([u16; 4], [u16; 4]) {
    bones_between(a, b, 0.5)
}

/// The bones of the point `f` of the way from one to the other: both points' shares in that proportion, the four largest kept.
pub(crate) fn bones_between(a: &SkinnedVertex, b: &SkinnedVertex, f: f32) -> ([u16; 4], [u16; 4]) {
    bones_of(&[(a.joints, a.weights, 1.0 - f.clamp(0.0, 1.0)), (b.joints, b.weights, f)])
}

/// The bones of a point that goes with several, each by its share (which add up to 1).
pub(crate) fn bones_of(parts: &[([u16; 4], [u16; 4], f32)]) -> ([u16; 4], [u16; 4]) {
    let mut shares: Vec<(u16, u32)> = Vec::with_capacity(parts.len() * 4);
    for (joints, weights, share) in parts {
        let part = (share.clamp(0.0, 1.0) * 1024.0).round() as u32;
        for (j, w) in joints.iter().zip(weights).filter(|(_, w)| **w > 0 && part > 0) {
            match shares.iter_mut().find(|s| s.0 == *j) {
                Some(s) => s.1 += u32::from(*w) * part,
                None => shares.push((*j, u32::from(*w) * part)),
            }
        }
    }
    shares.sort_by(|x, y| y.1.cmp(&x.1).then(x.0.cmp(&y.0)));
    shares.truncate(4);
    let sum = shares.iter().map(|s| s.1).sum::<u32>().max(1);
    let (mut joints, mut weights) = ([0u16; 4], [0u16; 4]);
    for (k, (j, w)) in shares.iter().enumerate() {
        joints[k] = *j;
        weights[k] = (u64::from(*w) * 65535 / u64::from(sum)) as u16;
    }
    // (What rounding left goes to the first, so that they are a whole.)
    weights[0] += 65535 - weights.iter().map(|w| u32::from(*w)).sum::<u32>().min(65535) as u16;
    (joints, weights)
}

/// Split and smooth these parts together. `welds`: how many different places their points have (every `weld` is below it).
/// Old points keep their places in each part's list, new ones follow them; a new point's normal is a mean, to be worked out again.
/// How many places there are afterwards. `told`: something known of every place (where it was on the mesh as made, and a number), or nothing: a new
/// point takes the middle of its two.
pub fn finer(pieces: &mut [Piece], welds: usize, def: &FinerDef, told: &mut [Vec<Vec4>], near: Near) -> usize {
    finer_from(pieces, welds, 0.0, def, told, near)
}

/// Whether a place, by what is told of each, lies where the skin has to be finer still: there the longest side is half as long.
pub type Near<'a> = &'a dyn Fn(&[Vec<Vec4>], usize) -> bool;

/// The same, where the first time too leaves the sides no longer than `first` (metres).
fn finer_from(pieces: &mut [Piece], welds: usize, first: f32, def: &FinerDef, told: &mut [Vec<Vec4>], near: Near) -> usize {
    let mut places: Vec<Vec3> = vec![Vec3::ZERO; welds];
    for p in pieces.iter() {
        for (v, &w) in p.verts.iter().zip(&p.weld) {
            places[w as usize] = Vec3::from(v.position);
        }
    }
    let before: usize = pieces.iter().map(|p| p.verts.len()).sum();
    for pass in 0..def.passes {
        let longest = if pass == 0 { first } else { def.longest_mm * 0.001 };
        // Every side once, in the order they come, so one look is built the same every time; and the three of each triangle.
        let all = pieces.iter().map(|p| p.tris.len()).sum::<usize>();
        let mut number: crate::cells::Map<(u32, u32), u32> = crate::cells::Map::with_capacity_and_hasher(all * 2, Default::default());
        let mut sides: Vec<((u32, u32), Side)> = Vec::with_capacity(all * 2);
        let mut three: Vec<[u32; 3]> = Vec::with_capacity(all);
        for (t, w) in pieces.iter().flat_map(|p| p.tris.iter().map(move |t| (t, t.at.map(|k| p.weld[k as usize])))) {
            three.push([0, 1, 2].map(|k| {
                let at = key(w[k], w[(k + 1) % 3]);
                let i = *number.entry(at).or_insert_with(|| {
                    sides.push((at, Side::default()));
                    sides.len() as u32 - 1
                });
                let s = &mut sides[i as usize].1;
                if s.triangles < 2 {
                    s.across[s.triangles as usize] = w[(k + 2) % 3];
                }
                s.triangles += 1;
                s.fine += u32::from(t.fine);
                s.wanted |= t.fine && t.drawn;
                i
            }));
        }
        let long = |k: &(u32, u32)| places[k.0 as usize].distance(places[k.1 as usize]) * if near(told, k.0 as usize) || near(told, k.1 as usize) { 2.0 } else { 1.0 };
        let mut wanted: Vec<u32> = (0..sides.len() as u32).filter(|&i| { let (k, s) = &sides[i as usize]; s.wanted && k.0 != k.1 && long(k) > longest }).collect();
        // (A side on a seam of the picture makes a point in each of its copies: counted from the points there are.)
        let room = (before + def.most_points).saturating_sub(pieces.iter().map(|p| p.verts.len()).sum());
        if wanted.len() > room {
            wanted.sort_by_cached_key(|&i| std::cmp::Reverse(long(&sides[i as usize].0).to_bits()));
            wanted.truncate(room);
            wanted.sort_unstable();
        }
        if wanted.is_empty() {
            break;
        }
        // The new points' places, from the old ones.
        let inner = |s: &Side| s.triangles == 2 && s.fine == 2;
        let mut made: Vec<Vec3> = Vec::with_capacity(wanted.len());
        for &i in &wanted {
            let (k, s) = &mut sides[i as usize];
            let (a, b) = (places[k.0 as usize], places[k.1 as usize]);
            s.split = Some((places.len() + made.len()) as u32);
            made.push(if inner(s) { (a + b) * 0.375 + (places[s.across[0] as usize] + places[s.across[1] as usize]) * 0.125 } else { (a + b) * 0.5 });
        }
        for of in told.iter_mut().filter(|of| of.len() == places.len()) {
            of.extend(wanted.iter().map(|&i| sides[i as usize].0).map(|k| (of[k.0 as usize] + of[k.1 as usize]) * 0.5).collect::<Vec<_>>());
        }
        // The old points': only where every side at one is split and inside the surface, so its edge stays where it was.
        let mut round: Vec<(Vec3, u32, bool)> = vec![(Vec3::ZERO, 0, true); places.len()];
        for (k, s) in &sides {
            for (a, b) in [(k.0, k.1), (k.1, k.0)] {
                let r = &mut round[a as usize];
                r.0 += places[b as usize];
                r.1 += 1;
                r.2 &= s.split.is_some() && inner(s);
            }
        }
        let mut moved = places.clone();
        for (at, (sum, n, whole)) in moved.iter_mut().zip(&round) {
            if *whole && *n >= 3 {
                let share = if *n == 3 { 3.0 / 16.0 } else { 3.0 / (8.0 * *n as f32) };
                *at = *at * (1.0 - share * *n as f32) + *sum * share;
            }
        }
        let old = places.len() as u32;
        places = moved;
        places.extend(made);
        let mut bones: Vec<Option<([u16; 4], [u16; 4])>> = vec![None; wanted.len()];
        let mut three = three.into_iter();
        for p in pieces.iter_mut() {
            // A new point's first copy in this part, by its number, and the others: on a seam of the picture it has two.
            let mut copy: Vec<((u32, u32), u32)> = vec![((u32::MAX, 0), 0); wanted.len()];
            let mut others: crate::cells::Map<(u32, u32), u32> = Default::default();
            let mut tris = Vec::with_capacity(p.tris.len() * 4);
            for (t, sides_of) in std::mem::take(&mut p.tris).into_iter().zip(three.by_ref()) {
                let [a, b, c] = t.at;
                let mut middle = |a: u32, b: u32, side: u32| -> Option<u32> {
                    let weld = sides[side as usize].1.split?;
                    let (n, between) = ((weld - old) as usize, key(a, b));
                    let first = copy[n].0;
                    let is_there = if first == between { Some(copy[n].1) } else { others.get(&between).copied() };
                    if is_there.is_some() {
                        return is_there;
                    }
                    let (va, vb) = (p.verts[a as usize], p.verts[b as usize]);
                    let (joints, weights) = *bones[n].get_or_insert_with(|| both_bones(&va, &vb));
                    let normal = (Vec3::from(va.normal) + Vec3::from(vb.normal)).normalize_or_zero().to_array();
                    let uv = [(va.uv[0] + vb.uv[0]) * 0.5, (va.uv[1] + vb.uv[1]) * 0.5];
                    let is = p.verts.len() as u32;
                    p.verts.push(SkinnedVertex { position: places[weld as usize].to_array(), normal, uv, joints, weights });
                    p.weld.push(weld);
                    if first.0 == u32::MAX {
                        copy[n] = (between, is);
                    } else {
                        others.insert(between, is);
                    }
                    Some(is)
                };
                let mut put = |at: [u32; 3]| tris.push(Tri { at, ..t });
                divide([a, b, c], [middle(a, b, sides_of[0]), middle(b, c, sides_of[1]), middle(c, a, sides_of[2])], &mut put);
            }
            p.tris = tris;
            for (v, &w) in p.verts.iter_mut().zip(&p.weld) {
                v.position = places[w as usize].to_array();
            }
        }
    }
    places.len()
}

/// A triangle with new points in the middle of some of its sides (the first to the second corner, the second to the third, the
/// third to the first), cut into the triangles it makes, wound as it was.
fn divide([a, b, c]: [u32; 3], middles: [Option<u32>; 3], put: &mut impl FnMut([u32; 3])) {
    match middles {
        [None, None, None] => put([a, b, c]),
        [Some(ab), Some(bc), Some(ca)] => [[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]].into_iter().for_each(put),
        // One side: two triangles.
        [Some(m), None, None] => [[a, m, c], [m, b, c]].into_iter().for_each(put),
        [None, Some(m), None] => [[b, m, a], [m, c, a]].into_iter().for_each(put),
        [None, None, Some(m)] => [[c, m, b], [m, a, b]].into_iter().for_each(put),
        // Two sides: the corner between them, and the rest in two.
        [Some(ab), Some(bc), None] => [[ab, b, bc], [a, ab, bc], [a, bc, c]].into_iter().for_each(put),
        [None, Some(bc), Some(ca)] => [[bc, c, ca], [b, bc, ca], [b, ca, a]].into_iter().for_each(put),
        [Some(ab), None, Some(ca)] => [[ca, a, ab], [c, ca, ab], [c, ab, b]].into_iter().for_each(put),
    }
}

/// CLOTH EVENED OUT where a large body stretches it (2026-12-31; the operator, of a T-shirt over a large chest: "it seems like the
/// clothing is kind of blocky/low poly", "There's a weird deformation"). A garment's points are some 2 cm apart, each follows the
/// few points of the body it was sewn to, and a slider that moves those unevenly put flat facets, dents and a point into the
/// shirt. Real cloth spans them. Every point whose sides are longer than sewn goes towards the middle of its neighbours and out
/// again (Taubin's two steps, "A Signal Processing Approach to Fair Surface Design", 1995), so the small unevenness goes and the cloth
/// keeps its room. `sewn`: its points on the body as made. A hem, and cloth as long as sewn, stay as they are.
pub fn even(points: &mut [Vec3], sewn: &[Vec3], tris: &[[u32; 3]], steps: u32) {
    let n = points.len();
    let mut sides: crate::cells::Map<(u32, u32), u32> = Default::default();
    for t in tris {
        for k in 0..3 {
            *sides.entry(key(t[k], t[(k + 1) % 3])).or_default() += 1;
        }
    }
    let mut near: Vec<Vec<u32>> = vec![Vec::new(); n];
    let mut hem = vec![false; n];
    for (&(a, b), &faces) in &sides {
        near[a as usize].push(b);
        near[b as usize].push(a);
        hem[a as usize] |= faces == 1;
        hem[b as usize] |= faces == 1;
    }
    // (In one order whatever the map's, so one look is built the same every time.)
    near.iter_mut().for_each(|l| l.sort_unstable());
    let free = |v: usize| !hem[v] && !near[v].is_empty();
    let mut share: Vec<f32> = (0..n)
        .map(|v| {
            let long = |at: &[Vec3]| near[v].iter().map(|&j| at[v].distance(at[j as usize])).sum::<f32>();
            if free(v) { ((long(points) / long(sewn).max(1e-6) - 1.0 - STRETCHED) / STRETCHED_WHOLE).clamp(0.0, 1.0) } else { 0.0 }
        })
        .collect();
    if share.iter().all(|&s| s == 0.0) {
        return;
    }
    // Less and less of it a few points further round, so it does not end in a line.
    for _ in 0..3 {
        share = (0..n).map(|v| if free(v) { share[v].max(0.5 * share[v] + 0.5 * near[v].iter().map(|&j| share[j as usize]).sum::<f32>() / near[v].len() as f32) } else { 0.0 }).collect();
    }
    for step in 0..steps * 2 {
        let by = if step % 2 == 0 { 0.5 } else { -0.53 };
        let was = points.to_vec();
        for (v, p) in points.iter_mut().enumerate().filter(|(v, _)| share[*v] > 0.0) {
            let middle = near[v].iter().map(|&j| was[j as usize]).sum::<Vec3>() / near[v].len() as f32;
            *p += (middle - was[v]) * (by * share[v]);
        }
    }
}

/// Cloth this much longer than sewn begins to be evened (`even`), and is altogether at so much more.
const STRETCHED: f32 = 0.05;
const STRETCHED_WHOLE: f32 = 0.25;

/// A garment's cloth made finer as the skin is, where its sides are long. `pieces`: its parts, over the same points, whose
/// normals are worked out again where it was made finer. Gives how many points it added.
pub fn finer_cloth(pieces: &mut [Piece], points: usize, def: &ClothDef) -> usize {
    let count = |p: &[Piece]| p.iter().map(|p| p.verts.len()).sum::<usize>();
    let before = count(pieces);
    let long = def.longest_mm * 0.001;
    let places = finer_from(pieces, points, long, &FinerDef { passes: MOST_PASSES, longest_mm: def.longest_mm, regions: Vec::new(), most_points: def.most_points, cloth: def.clone() }, &mut [], &|_, _| false);
    // (A face that is not to be finer swings, and is kept as its swing stores it: no normal can be told from that.)
    let mut out = vec![Vec3::ZERO; places];
    let mut kept = vec![false; places];
    for p in pieces.iter() {
        for t in &p.tris {
            let w = t.at.map(|k| p.weld[k as usize] as usize);
            if t.fine {
                let [a, b, c] = t.at.map(|k| Vec3::from(p.verts[k as usize].position));
                w.iter().for_each(|&w| out[w] += (b - a).cross(c - a));
            } else {
                w.iter().for_each(|&w| kept[w] = true);
            }
        }
    }
    for p in pieces.iter_mut() {
        for (v, &w) in p.verts.iter_mut().zip(&p.weld) {
            if let Some(n) = out[w as usize].try_normalize().filter(|_| !kept[w as usize]) {
                v.normal = n.to_array();
            }
        }
    }
    count(pieces) - before
}

#[cfg(test)]
mod tests {
    use super::*;

    fn def(passes: u32) -> FinerDef {
        FinerDef { passes, longest_mm: 1.0, regions: Vec::new(), most_points: 1_000_000, cloth: ClothDef::default() }
    }

    fn point(p: Vec3, joint: u16) -> SkinnedVertex {
        SkinnedVertex { position: p.to_array(), normal: [0.0, 1.0, 0.0], uv: [p.x, p.z], joints: [joint, 0, 0, 0], weights: [65535, 0, 0, 0] }
    }

    /// An eight-sided block, 0.2 m, in one part.
    fn block() -> Piece {
        let c = [Vec3::X, -Vec3::X, Vec3::Y, -Vec3::Y, Vec3::Z, -Vec3::Z];
        let verts = c.iter().map(|&p| point(p * 0.1, 0)).collect();
        let tris = [[0, 2, 4], [2, 1, 4], [1, 3, 4], [3, 0, 4], [2, 0, 5], [1, 2, 5], [3, 1, 5], [0, 3, 5]];
        Piece { verts, weld: (0..6).collect(), tris: tris.map(|at| Tri { at, fine: true, drawn: true }).to_vec() }
    }

    /// The sharpest turn between two triangles that share a side, degrees, and how many sides have one triangle alone.
    fn sharpest(p: &Piece) -> (f32, usize) {
        let mut on: HashMap<(u32, u32), Vec<Vec3>> = HashMap::new();
        for t in &p.tris {
            let [a, b, c] = t.at.map(|k| Vec3::from(p.verts[k as usize].position));
            let n = (b - a).cross(c - a).normalize();
            for k in 0..3 {
                on.entry(key(p.weld[t.at[k] as usize], p.weld[t.at[(k + 1) % 3] as usize])).or_default().push(n);
            }
        }
        let worst = on.values().filter(|n| n.len() == 2).map(|n| n[0].dot(n[1]).clamp(-1.0, 1.0).acos().to_degrees()).fold(0.0, f32::max);
        (worst, on.values().filter(|n| n.len() == 1).count())
    }

    #[test]
    fn a_block_becomes_round_and_stays_closed() {
        let made = sharpest(&block());
        assert!(made.0 > 70.0 && made.1 == 0, "the block's own corners: {made:?}");
        let mut last = made.0;
        for passes in 1..=3 {
            let mut p = [block()];
            finer(&mut p, 6, &def(passes), &mut [], &|_, _| false);
            assert_eq!(p[0].tris.len(), 8 * 4usize.pow(passes), "each time four triangles of one");
            let (worst, open) = sharpest(&p[0]);
            assert!(worst < last * 0.9, "pass {passes}: the sharpest turn went from {last:.1} to {worst:.1} degrees");
            assert_eq!(open, 0, "pass {passes}: no hole");
            last = worst;
        }
    }

    #[test]
    fn beside_a_part_left_as_made_nothing_opens_and_the_line_between_them_stays() {
        // A strip of four squares, the left two finer, the right two in another part with copies of the points between them.
        let at = |x: usize, z: usize| Vec3::new(x as f32 * 0.1, if x == 1 { 0.03 } else { 0.0 }, z as f32 * 0.1);
        let part = |from: usize, fine: bool| {
            let grid: Vec<(usize, usize)> = (from..from + 3).flat_map(|x| (0..3).map(move |z| (x, z))).collect();
            let verts = grid.iter().map(|&(x, z)| point(at(x, z), x as u16)).collect();
            let weld = grid.iter().map(|&(x, z)| (x * 3 + z) as u32).collect();
            let tris = (0..2u32).flat_map(|x| (0..2u32).flat_map(move |z| { let k = x * 3 + z; [[k, k + 1, k + 3], [k + 1, k + 4, k + 3]] }));
            Piece { verts, weld, tris: tris.map(|at| Tri { at, fine, drawn: true }).collect() }
        };
        let mut p = [part(0, true), part(2, false)];
        let coarse = p[1].tris.len();
        finer(&mut p, 15, &def(1), &mut [], &|_, _| false);
        assert_eq!(p[0].tris.len(), 8 * 4);
        assert!(p[1].tris.len() > coarse && p[1].tris.len() < coarse * 4, "the triangles at the line are cut there: {}", p[1].tris.len());
        // Every point on the line is in both parts, at one place, on the same bones.
        let line = |p: &Piece| {
            let mut l: Vec<_> = p.verts.iter().zip(&p.weld).filter(|(v, _)| (v.position[0] - 0.2).abs() < 1e-6).map(|(v, w)| (*w, v.position.map(f32::to_bits), v.joints, v.weights)).collect();
            l.sort_unstable();
            l
        };
        assert_eq!(line(&p[0]).len(), 5, "three old points and two new ones between them");
        assert_eq!(line(&p[0]), line(&p[1]));
    }

    #[test]
    fn a_new_point_is_moved_by_both_its_neighbours_bones() {
        let (mut a, mut b) = (point(Vec3::ZERO, 3), point(Vec3::X, 7));
        a.joints = [3, 4, 0, 0];
        a.weights = [40000, 25535, 0, 0];
        b.joints = [7, 3, 0, 0];
        b.weights = [50000, 15535, 0, 0];
        let (j, w) = both_bones(&a, &b);
        assert_eq!(j[..3], [3, 7, 4], "the largest share first");
        assert_eq!(w.iter().map(|w| u32::from(*w)).sum::<u32>(), 65535, "a whole");
        assert!((i32::from(w[0]) - 27768).abs() < 3 && (i32::from(w[1]) - 25000).abs() < 3, "{w:?}");
    }

    #[test]
    fn it_makes_no_more_points_than_allowed_and_leaves_what_is_not_asked_for() {
        let mut p = [block()];
        // One side twice as long as the others: with room for one point it is that one.
        p[0].verts[0].position[0] = 0.3;
        let sides = 12;
        assert_eq!(finer(&mut p, 6, &FinerDef { most_points: 1, ..def(1) }, &mut [], &|_, _| false), 7);
        assert!(p[0].verts[6].position[0] > 0.1, "the long ones first: {:?}", p[0].verts[6].position);
        assert_eq!((p[0].tris.len(), sharpest(&p[0]).1), (10, 0), "two triangles cut in two, and no hole");
        let mut p = [block()];
        finer(&mut p, 6, &FinerDef { most_points: 40, ..def(3) }, &mut [], &|_, _| false);
        assert!(p[0].verts.len() == 46 && p[0].verts.len() > 6 + sides, "one time whole, the next as far as there is room: {}", p[0].verts.len());
        assert_eq!(sharpest(&p[0]).1, 0, "no hole");
        let mut p = [block()];
        p[0].tris.iter_mut().for_each(|t| t.fine = false);
        assert_eq!(finer(&mut p, 6, &def(2), &mut [], &|_, _| false), 6);
        assert_eq!(p[0].verts.len(), 6);
    }

    #[test]
    fn the_file_reads_and_a_wrong_one_says_what_is_wrong() {
        let known: Vec<String> = ["neck", "torso", "hips", "upper_arms", "forearms", "thighs", "shins"].map(String::from).to_vec();
        let text = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/characters/finer.ron")).expect("is there");
        assert!(FinerDef::read(&text, &known).expect("reads").passes > 0);
        let wrong = |from: &str, to: &str| FinerDef::read(&text.replace(from, to), &known).expect_err("refused");
        assert!(wrong("passes: 2", "passes: 9").contains("at most 4"));
        assert!(wrong("\"torso\"", "\"tail\"").contains("no region \"tail\""));
    }

    #[test]
    fn a_person_gets_what_settings_ask_for_and_no_more_than_their_room() {
        let file = FinerDef { passes: 2, longest_mm: 10.0, regions: Vec::new(), most_points: 18_000, cloth: ClothDef::default() };
        let of = |times: f32, room: usize| file.of(Asked { times, room, quick: false });
        assert_eq!(file.of(Asked::default()), file, "1 is what the file says");
        assert_eq!(of(0.0, 9_999_999).passes, 0, "0 is the body as made");
        let twice = of(2.0, 9_999_999);
        assert_eq!((twice.passes, twice.longest_mm, twice.most_points), (3, 5.0, 36_000));
        assert_eq!(of(3.0, 9_999_999).passes, 4);
        assert_eq!(of(50.0, 9_999_999).passes, MOST_PASSES, "never past what the file itself may ask");
        assert_eq!(of(3.0, 20_000).most_points, 20_000, "what they wear leaves this much");
        assert_eq!(of(f32::NAN, 9_999_999), file);
        let off = FinerDef { passes: 0, ..file.clone() };
        assert_eq!(off.of(Asked { times: 3.0, room: 9, quick: false }).passes, 0, "a file that turns it off stays off");
    }

    /// A ball of cloth, as coarse as a garment over a large chest: `n` points round and half as many from top to bottom.
    fn ball(n: u32, r: f32) -> (Vec<SkinnedVertex>, Vec<u32>, Vec<([u32; 3], bool)>) {
        let rows = n / 2;
        let (mut verts, mut weld, mut tris) = (Vec::new(), Vec::new(), Vec::new());
        for i in 0..=rows {
            for k in 0..=n {
                let (a, b) = (std::f32::consts::PI * i as f32 / rows as f32, std::f32::consts::TAU * (k % n) as f32 / n as f32);
                let out = Vec3::new(a.sin() * b.cos(), a.cos(), a.sin() * b.sin());
                verts.push(SkinnedVertex { normal: out.to_array(), ..point(out * r, 0) });
                weld.push(if i == 0 { 0 } else if i == rows { 1 } else { 2 + i * n + k % n });
            }
        }
        let at = |i: u32, k: u32| i * (n + 1) + k;
        for i in 0..rows {
            for k in 0..n {
                tris.push(([at(i, k), at(i, k + 1), at(i + 1, k)], false));
                tris.push(([at(i, k + 1), at(i + 1, k + 1), at(i + 1, k)], true));
            }
        }
        tris.retain(|(t, _)| (0..3).all(|k| weld[t[k] as usize] != weld[t[(k + 1) % 3] as usize]));
        (verts, weld, tris)
    }

    fn pieces(n: u32, r: f32, fine: bool) -> Vec<Piece> {
        let (verts, weld, tris) = ball(n, r);
        [false, true].map(|tag| Piece { verts: verts.clone(), weld: weld.clone(), tris: tris.iter().filter(|t| t.1 == tag).map(|t| Tri { at: t.0, fine, drawn: true }).collect() }).into()
    }

    /// The angles between neighbouring faces, in degrees, smallest first.
    fn angles(pieces: &[Piece]) -> Vec<f32> {
        let mut faces: HashMap<(u32, u32), Vec<Vec3>> = HashMap::new();
        for p in pieces {
            for t in &p.tris {
                let [a, b, c] = t.at.map(|k| Vec3::from(p.verts[k as usize].position));
                for k in 0..3 {
                    faces.entry(key(p.weld[t.at[k] as usize], p.weld[t.at[(k + 1) % 3] as usize])).or_default().push((b - a).cross(c - a).normalize_or_zero());
                }
            }
        }
        assert!(faces.values().all(|f| f.len() == 2), "a side without its two faces is a gap");
        let mut all: Vec<f32> = faces.values().map(|f| f[0].dot(f[1]).clamp(-1.0, 1.0).acos().to_degrees()).collect();
        all.sort_unstable_by(f32::total_cmp);
        all
    }

    #[test]
    fn cloth_over_something_round_loses_its_flat_faces() {
        let mut shirt = pieces(12, 0.08, true);
        let points = 200;
        let most = |p: &[Piece]| angles(p).last().copied().unwrap_or(0.0);
        let first = most(&shirt);
        let added = finer_cloth(&mut shirt, points, &ClothDef { longest_mm: 8.0, most_points: 100_000, ..ClothDef::default() });
        let then = most(&shirt);
        assert!(added > 500, "{added} points");
        assert!(first > 20.0 && then < first / 2.0, "{first} degrees between faces, then {then}");
        // Its normals are the new surface's: outwards, as everywhere on a ball.
        assert!(shirt.iter().flat_map(|p| &p.verts).all(|v| Vec3::from(v.normal).dot(Vec3::from(v.position).normalize()) > 0.97));
        assert!(shirt.iter().all(|p| !p.tris.is_empty()), "each part keeps its own faces");
    }

    #[test]
    fn cloth_that_swings_stays_as_it_is_stored_and_short_sides_stay_whole() {
        let (mut swings, mut short) = (pieces(12, 0.08, false), pieces(12, 0.014, true));
        let was = swings[0].verts.clone();
        assert_eq!(finer_cloth(&mut swings, 200, &ClothDef::default()), 0);
        assert!(swings[0].verts.iter().zip(&was).all(|(a, b)| a.position == b.position && a.normal == b.normal));
        assert_eq!(finer_cloth(&mut short, 200, &ClothDef::default()), 0, "a button is as it was made");
    }

    #[test]
    fn stretched_cloth_is_evened_and_cloth_as_sewn_is_not() {
        // A sheet of 21 by 21 points, 2 cm apart. Its middle is pulled to half as long again, every other point of it 6 mm out.
        const N: u32 = 21;
        let sheet = |far: f32, rough: f32| -> Vec<Vec3> {
            let on = |k: u32| (k as f32 - 10.0) * 0.02;
            (0..N * N).map(|i| { let (x, z) = (i % N, i / N); let inner = x.abs_diff(10) < 7 && z.abs_diff(10) < 7; Vec3::new(on(x) * far, if inner && (x + z) % 2 == 0 { rough } else { 0.0 }, on(z) * far) }).collect()
        };
        let tris: Vec<[u32; 3]> = (0..(N - 1) * (N - 1)).flat_map(|i| { let a = i / (N - 1) * N + i % (N - 1); [[a, a + N, a + 1], [a + 1, a + N, a + N + 1]] }).collect();
        let rough = |p: &[Vec3]| { let l: Vec<f32> = (0..N * N).filter(|i| (i % N).abs_diff(10) < 4 && (i / N).abs_diff(10) < 4).map(|i| p[i as usize].y).collect(); l.iter().fold(0.0, |a: f32, b| a.max(*b)) - l.iter().fold(1.0, |a: f32, b| a.min(*b)) };
        let sewn = sheet(1.0, 0.0);
        let (mut pulled, mut calm) = (sheet(1.5, 0.006), sheet(1.0, 0.0005));
        let (edge, was) = (pulled[0], calm.clone());
        even(&mut pulled, &sewn, &tris, 12);
        assert!(rough(&pulled) < 0.001, "{} m rough, of 6 mm", rough(&pulled));
        assert_eq!(pulled[0], edge, "a hem stays");
        even(&mut calm, &sewn, &tris, 12);
        assert_eq!(calm, was, "nothing is stretched there");
    }
}
