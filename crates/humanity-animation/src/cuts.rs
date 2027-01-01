//! Shirts down to the waistband (docs/design/bodies-from-bones.md; the numbers: data/characters/cuts.ron).
//!
//! MakeHuman's sports top ends at the ribs, and two of its shirts only just meet their trousers. A top is lengthened as
//! it is read: rows of new points hang from its hem, each outside the body and the trousers there, bound to the body
//! under it as the rest is, so that it goes along with every slider; and they go with the bones the trousers' waistband goes
//! with, so that raised arms do not pull it up. Its cloth goes on by mirroring its own picture.

use std::collections::{BTreeMap, HashMap};

use glam::{Vec2, Vec3};
use humanity_core::look_data::{BaseShared, Binding, GarmentData};
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Cuts {
    pub over_cm: f32,
    pub row_cm: f32,
    pub ease_mm: f32,
    pub closes: f32,
    pub stitched_cm: f32,
    /// How fast cloth may run back under a large chest (`falls`), metres a metre.
    pub falls: f32,
    #[serde(default)]
    pub as_made: Vec<AsMade>,
}

/// An outfit's second cut, which keeps the hem it was made with.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct AsMade {
    pub id: String,
    pub of: String,
}

impl Cuts {
    pub fn read(text: &str) -> Result<Self, String> {
        let c: Cuts = crate::parse_ron(text, "data/characters/cuts.ron")?;
        for (v, least, most, what) in [
            (c.over_cm, 0.0, 30.0, "over_cm"),
            (c.row_cm, 0.5, 10.0, "row_cm"),
            (c.ease_mm, 1.0, 60.0, "ease_mm"),
            (c.closes, 0.0, 3.0, "closes"),
            (c.stitched_cm, 0.0, 6.0, "stitched_cm"),
            (c.falls, 0.1, 10.0, "falls"),
        ] {
            if !(least..=most).contains(&v) {
                return Err(format!("data/characters/cuts.ron: {what} is {v}, which is not between {least} and {most}"));
            }
        }
        Ok(c)
    }
}

/// A closed free edge that goes round the body: its bound vertices in order, each with the drawn edge that leaves it (the drawn
/// vertices at its two ends, as their triangle has them).
struct Ring {
    piece: u32,
    at: Vec<(u32, [u32; 2])>,
}

/// The rings of free edges that go round the body, a simple loop each.
fn rings(data: &GarmentData, pieces: &[u32]) -> Vec<Ring> {
    let mut sides: HashMap<(u32, u32), u32> = HashMap::new();
    let bound = |d: u32| data.drawn[d as usize].0;
    let each = |t: &[u32]| [[t[0], t[1]], [t[1], t[2]], [t[2], t[0]]];
    for t in data.indices.chunks_exact(3) {
        for [a, b] in each(t).map(|e| e.map(bound)) {
            if a != b {
                *sides.entry((a.min(b), a.max(b))).or_default() += 1;
            }
        }
    }
    // Along each free edge as its triangle runs. A vertex two of them leave is no simple loop.
    let mut next: BTreeMap<u32, (u32, [u32; 2])> = BTreeMap::new();
    let mut forks: Vec<u32> = Vec::new();
    for t in data.indices.chunks_exact(3) {
        for e in each(t) {
            let [a, b] = e.map(bound);
            if a != b && sides[&(a.min(b), a.max(b))] == 1 && next.insert(a, (b, e)).is_some() {
                forks.push(a);
            }
        }
    }
    let mut out = Vec::new();
    while let Some((&first, _)) = next.iter().next() {
        let (mut at, mut here) = (Vec::new(), first);
        while let Some((to, e)) = next.remove(&here) {
            at.push((here, e));
            here = to;
        }
        let p = |i: u32| Vec3::from(data.reference[i as usize]);
        let (low, high) = at.iter().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(l, h), (i, _)| (l.min(p(*i)), h.max(p(*i))));
        // (A sleeve or a trouser leg stands to one side; a jacket's edge goes up its front.)
        if here == first && low.x < -0.08 && high.x > 0.08 && high.y - low.y < 0.1 && !at.iter().any(|(i, _)| forks.contains(i)) {
            out.push(Ring { piece: pieces[first as usize], at });
        }
    }
    out
}

/// The pieces of cloth of an outfit's trousers, shorts or skirt: those whose middle lies in the lower half of the whole.
pub(crate) fn leg_pieces(data: &GarmentData, pieces: &[u32]) -> Vec<u32> {
    let (mut low, mut high) = (f32::INFINITY, f32::NEG_INFINITY);
    let mut sums: BTreeMap<u32, (f32, f32)> = BTreeMap::new();
    for (at, piece) in data.reference.iter().zip(pieces) {
        (low, high) = (low.min(at[1]), high.max(at[1]));
        let sum = sums.entry(*piece).or_default();
        *sum = (sum.0 + at[1], sum.1 + 1.0);
    }
    let middle = (low + high) * 0.5;
    sums.into_iter().filter(|(_, (y, n))| y / n < middle).map(|(p, _)| p).collect()
}

/// The way from the middle of a ring to a point, seen from above, and how far.
fn way(middle: Vec2, p: Vec3) -> (Vec2, f32) {
    let to = Vec2::new(p.x, p.z) - middle;
    let far = to.length();
    (to / far.max(1.0e-6), far)
}

/// Two vertices' bones, `f` of the way from the first to the second: the four that count most.
fn blend(a: &([u8; 4], [u16; 4]), b: &([u8; 4], [u16; 4]), f: f32) -> ([u8; 4], [u16; 4]) {
    let mut all: BTreeMap<u8, f32> = BTreeMap::new();
    for ((joints, weights), share) in [(a, 1.0 - f), (b, f)] {
        for (&j, &w) in joints.iter().zip(weights) {
            *all.entry(j).or_default() += f32::from(w) * share;
        }
    }
    let mut all: Vec<(u8, f32)> = all.into_iter().filter(|(_, w)| *w > 0.0).collect();
    all.sort_by(|x, y| y.1.total_cmp(&x.1).then(x.0.cmp(&y.0)));
    all.truncate(4);
    let sum: f32 = all.iter().map(|x| x.1).sum::<f32>().max(1.0e-6);
    let (mut joints, mut weights) = ([0u8; 4], [0u16; 4]);
    for (k, (j, w)) in all.iter().enumerate() {
        (joints[k], weights[k]) = (*j, (w / sum * 65535.0) as u16);
    }
    weights[0] += 65535 - weights.iter().map(|&w| u32::from(w)).sum::<u32>() as u16;
    (joints, weights)
}

/// How the picture changes a metre up the cloth, at each drawn vertex.
fn picture_up(data: &GarmentData, placed: &[[f32; 3]]) -> HashMap<u32, Vec2> {
    let mut sums: HashMap<u32, (Vec2, f32)> = HashMap::new();
    for t in data.indices.chunks_exact(3) {
        let p: [Vec3; 3] = std::array::from_fn(|k| Vec3::from(placed[data.drawn[t[k] as usize].0 as usize]));
        let uv: [Vec2; 3] = std::array::from_fn(|k| Vec2::from(data.drawn[t[k] as usize].1));
        let n = (p[1] - p[0]).cross(p[2] - p[0]);
        let across = Vec3::Y.cross(n).normalize_or_zero();
        let up = n.normalize_or_zero().cross(across);
        let flat = |q: Vec3| Vec2::new(q.dot(across), q.dot(up));
        let (a, b) = (flat(p[1] - p[0]), flat(p[2] - p[0]));
        let area = a.perp_dot(b);
        if area.abs() < 1.0e-8 {
            continue;
        }
        // One unit up is so much of the one side and so much of the other.
        let (of_a, of_b) = (Vec2::Y.perp_dot(b) / area, a.perp_dot(Vec2::Y) / area);
        let change = (uv[1] - uv[0]) * of_a + (uv[2] - uv[0]) * of_b;
        for &d in t {
            let s = sums.entry(d).or_default();
            *s = (s.0 + change * area.abs(), s.1 + area.abs());
        }
    }
    sums.into_iter().map(|(d, (s, n))| (d, s / n)).collect()
}

/// Lengthen the tops of an outfit that do not reach `cuts.over_cm` below its waistband. `pieces` says which piece of cloth
/// each bound vertex belongs to. How many tops were lengthened.
pub(crate) fn down_to_the_waistband(data: &mut GarmentData, shared: &BaseShared, pieces: &[u32], cuts: &Cuts) -> usize {
    let legs = leg_pieces(data, pieces);
    let all = rings(data, pieces);
    let middle_y = |r: &Ring| r.at.iter().map(|(i, _)| data.reference[*i as usize][1]).sum::<f32>() / r.at.len() as f32;
    let Some(waistband) = all.iter().filter(|r| legs.contains(&r.piece)).max_by(|a, b| middle_y(a).total_cmp(&middle_y(b))) else { return 0 };
    // Where it all stands on the base body. (`reference` is another body, the one each garment was made on.)
    let placed = data.place(&shared.raw);
    let ref_at = |i: u32| Vec3::from(placed[i as usize]);
    let waist: Vec<u32> = waistband.at.iter().map(|x| x.0).collect();
    // The lowest ring of each top.
    let mut hems: BTreeMap<u32, &Ring> = BTreeMap::new();
    for r in all.iter().filter(|r| !legs.contains(&r.piece)) {
        let low = hems.entry(r.piece).or_insert(r);
        if middle_y(r) < middle_y(low) {
            *low = r;
        }
    }
    // What it hangs outside of: the body's trunk and the trousers.
    let trunk: Vec<u8> = ["torso", "hips", "thighs"].iter().filter_map(|n| shared.region(n)).collect();
    let body: Vec<u32> = (0..shared.raw.len() as u32).filter(|&v| trunk.contains(&shared.regions[v as usize])).collect();
    let leg_cloth: Vec<u32> = (0..data.bindings.len() as u32).filter(|&i| legs.contains(&pieces[i as usize])).collect();
    let under: Vec<Vec3> = body.iter().map(|&v| Vec3::from(shared.raw[v as usize])).chain(leg_cloth.iter().map(|&i| ref_at(i))).collect();
    let scale: [f32; 3] = std::array::from_fn(|k| {
        let (a, b, d) = data.scale[k];
        ((shared.raw[a as usize][k] - shared.raw[b as usize][k]).abs() / d).max(1.0e-3)
    });
    let (over, row, ease, stitched) = (cuts.over_cm * 0.01, cuts.row_cm * 0.01, cuts.ease_mm * 0.001, cuts.stitched_cm * 0.01);

    let ups = picture_up(data, &placed);
    let mut made: Vec<(Binding, Vec3, ([u8; 4], [u16; 4]))> = Vec::new();
    let mut drawn: Vec<(u32, [f32; 2])> = Vec::new();
    let mut triangles: Vec<u32> = Vec::new();
    let mut moved: Vec<(u32, [f32; 2])> = Vec::new();
    let mut lengthened = 0;
    for hem in hems.values() {
        let n = hem.at.len();
        let at: Vec<Vec3> = hem.at.iter().map(|x| ref_at(x.0)).collect();
        let middle = at.iter().map(|p| Vec2::new(p.x, p.z)).sum::<Vec2>() / n as f32;
        let ways: Vec<(Vec2, f32)> = at.iter().map(|p| way(middle, *p)).collect();
        // The waistband under each of its points: the ring's nearest vertex as seen from the middle.
        let below: Vec<u32> = ways.iter().map(|(w, _)| *waist.iter().max_by(|a, b| way(middle, ref_at(**a)).0.dot(*w).total_cmp(&way(middle, ref_at(**b)).0.dot(*w))).unwrap()).collect();
        let long: Vec<f32> = at.iter().zip(&below).map(|(p, w)| p.y - (ref_at(*w).y - over)).collect();
        let most = long.iter().copied().fold(0.0, f32::max);
        if most < 0.01 {
            continue;
        }
        lengthened += 1;
        // The picture goes up from the sewn edge and comes back, once or more, and ends with the sewn edge.
        let plain = (most - stitched).max(0.004);
        let times = (plain / 0.24).ceil().max(1.0) as usize;
        let half = (plain / (2 * times) as f32 / row).ceil().max(1.0) as usize;
        let span = plain / (2 * times) as f32;
        let rows = 2 * times * half + 1;
        // Each row: how far down its points are, as a share of the whole, and how far up the picture.
        let share = |k: usize| if k == rows { 1.0 } else { k as f32 / (rows - 1) as f32 * plain / (plain + stitched) };
        let up = |k: usize| {
            let turn = k % (2 * half);
            if k == rows { 0.0 } else { stitched + span * if turn <= half { turn as f32 } else { (2 * half - turn) as f32 } / half as f32 }
        };
        let least = |k: usize, i: usize| {
            let (w, y) = (ways[i].0, at[i].y - share(k) * long[i].max(0.004 * rows as f32));
            let far = under
                .iter()
                .filter(|p| (p.y - y).abs() < 0.025)
                .map(|p| (way(middle, *p), *p))
                .filter(|((to, _), _)| to.dot(w) > 0.98)
                .map(|((to, far), _)| far * to.dot(w))
                .fold(0.0, f32::max);
            (y, if far > 0.0 { far + ease } else { 0.0 })
        };
        let mut wide: Vec<f32> = ways.iter().map(|w| w.1).collect();
        let mut high: Vec<f32> = at.iter().map(|p| p.y).collect();
        let first = (data.bindings.len() + made.len()) as u32;
        for k in 1..=rows {
            let outside: Vec<(f32, f32)> = (0..n).map(|i| least(k, i)).collect();
            let hangs: Vec<f32> = (0..n).map(|i| outside[i].1.max(wide[i] - cuts.closes * (high[i] - outside[i].0).max(0.0))).collect();
            for i in 0..n {
                // (No corner of the body shows as one of the cloth.)
                let round = (hangs[(i + n - 1) % n] + hangs[i] * 2.0 + hangs[(i + 1) % n]) * 0.25;
                (wide[i], high[i]) = (round.max(outside[i].1), outside[i].0);
                let p = Vec3::new(middle.x + ways[i].0.x * wide[i], high[i], middle.y + ways[i].0.y * wide[i]);
                let was = Vec3::from(data.reference[hem.at[i].0 as usize]) + (p - at[i]) / Vec3::from(scale);
                made.push((bound_to(p, &body, shared, scale), was, bones(data, &placed, hem.at[i].0, below[i], &leg_cloth, p)));
            }
        }
        // Its triangles hang from the edges the hem has, seam by seam of its picture.
        let mut known: HashMap<(u32, usize), u32> = HashMap::new();
        let place: HashMap<u32, usize> = hem.at.iter().enumerate().map(|(i, x)| (x.0, i)).collect();
        for (_, e) in &hem.at {
            for k in 0..rows {
                let [a, b, c, d] = [(e[0], k), (e[1], k), (e[0], k + 1), (e[1], k + 1)].map(|(from, k)| {
                    if k == 0 {
                        return from;
                    }
                    *known.entry((from, k)).or_insert_with(|| {
                        let (bound, uv) = data.drawn[from as usize];
                        let uv = Vec2::from(uv) + ups.get(&from).copied().unwrap_or(Vec2::ZERO) * up(k);
                        drawn.push((first + ((k - 1) * n + place[&bound]) as u32, uv.to_array()));
                        (data.drawn.len() + drawn.len() - 1) as u32
                    })
                });
                triangles.extend([b, a, c, b, c, d]);
            }
            // The made hem is in the middle of the cloth now: its sewn edge is left out there.
            for from in e {
                let uv = Vec2::from(data.drawn[*from as usize].1) + ups.get(from).copied().unwrap_or(Vec2::ZERO) * stitched;
                moved.push((*from, uv.to_array()));
            }
        }
    }
    for (d, uv) in moved {
        data.drawn[d as usize].1 = uv;
    }
    data.drawn.extend(drawn);
    data.indices.extend(triangles);
    for (b, p, s) in made {
        data.bindings.push(b);
        data.reference.push(p.to_array());
        data.skin.push(s);
    }
    data.legs_from = data.indices.len();
    lengthened
}

/// A point of cloth held to the three points of the body nearest it, the nearer the more.
fn bound_to(p: Vec3, body: &[u32], shared: &BaseShared, scale: [f32; 3]) -> Binding {
    let mut near = [(f32::INFINITY, 0u32); 3];
    for &v in body {
        let far = Vec3::from(shared.raw[v as usize]).distance_squared(p);
        if far < near[2].0 {
            near[2] = (far, v);
            near.sort_by(|a, b| a.0.total_cmp(&b.0));
        }
    }
    let shares = near.map(|(far, _)| 1.0 / (far + 1.0e-6));
    let sum: f32 = shares.iter().sum();
    let weights = shares.map(|s| s / sum);
    let on: Vec3 = (0..3).map(|k| Vec3::from(shared.raw[near[k].1 as usize]) * weights[k]).sum();
    let off = p - on;
    Binding { verts: near.map(|x| x.1), weights, offset: std::array::from_fn(|k| off[k] / scale[k]) }
}

/// The bones a new point goes with: at the made hem that vertex's, at the waistband and below the trousers' beside it.
fn bones(data: &GarmentData, placed: &[[f32; 3]], hem: u32, waist: u32, legs: &[u32], p: Vec3) -> ([u8; 4], [u16; 4]) {
    let far = |i: &u32| Vec3::from(placed[*i as usize]).distance_squared(p);
    let beside = legs.iter().min_by(|a, b| far(a).total_cmp(&far(b))).copied().unwrap_or(waist);
    let (from, to) = (placed[hem as usize][1], placed[waist as usize][1]);
    let f = if from - to < 0.01 { 1.0 } else { ((from - p.y) / (from - to)).clamp(0.0, 1.0) };
    blend(&data.skin[hem as usize], &data.skin[beside as usize], f)
}
