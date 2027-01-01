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

use std::collections::HashMap;

use glam::Vec3;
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
}

/// What one person gets of it: how smooth Settings wants bare skin, and the room their mesh has left.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Asked {
    /// Times the file's points: 0 is the body as made, 1 what the file says.
    pub times: f32,
    /// The most points there is room for beside what they wear: a mesh past its room is not drawn at all, and the shared
    /// body stands in for it.
    pub room: usize,
}

impl Default for Asked {
    fn default() -> Self {
        Self { times: 1.0, room: usize::MAX }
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
    let mut shares: Vec<(u16, u32)> = Vec::with_capacity(8);
    for (j, w) in a.joints.iter().zip(&a.weights).chain(b.joints.iter().zip(&b.weights)) {
        if *w > 0 {
            match shares.iter_mut().find(|s| s.0 == *j) {
                Some(s) => s.1 += u32::from(*w),
                None => shares.push((*j, u32::from(*w))),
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
/// How many places there are afterwards.
pub fn finer(pieces: &mut [Piece], welds: usize, def: &FinerDef) -> usize {
    let mut places: Vec<Vec3> = vec![Vec3::ZERO; welds];
    for p in pieces.iter() {
        for (v, &w) in p.verts.iter().zip(&p.weld) {
            places[w as usize] = Vec3::from(v.position);
        }
    }
    let before: usize = pieces.iter().map(|p| p.verts.len()).sum();
    for pass in 0..def.passes {
        let longest = if pass == 0 { 0.0 } else { def.longest_mm * 0.001 };
        let mut sides: HashMap<(u32, u32), Side> = HashMap::new();
        for p in pieces.iter() {
            for t in &p.tris {
                let w = t.at.map(|k| p.weld[k as usize]);
                for k in 0..3 {
                    let s = sides.entry(key(w[k], w[(k + 1) % 3])).or_default();
                    if s.triangles < 2 {
                        s.across[s.triangles as usize] = w[(k + 2) % 3];
                    }
                    s.triangles += 1;
                    s.fine += u32::from(t.fine);
                    s.wanted |= t.fine && t.drawn;
                }
            }
        }
        // In one order whatever the map's, so one look is built the same every time.
        let mut wanted: Vec<(u32, u32)> = sides.iter().filter(|(k, s)| s.wanted && k.0 != k.1 && places[k.0 as usize].distance(places[k.1 as usize]) > longest).map(|(k, _)| *k).collect();
        wanted.sort_unstable();
        // (A side on a seam of the picture makes a point in each of its copies: counted from the points there are.)
        let room = (before + def.most_points).saturating_sub(pieces.iter().map(|p| p.verts.len()).sum());
        if wanted.len() > room {
            let long = |k: &(u32, u32)| places[k.0 as usize].distance_squared(places[k.1 as usize]);
            wanted.sort_by(|a, b| long(b).total_cmp(&long(a)));
            wanted.truncate(room);
            wanted.sort_unstable();
        }
        if wanted.is_empty() {
            break;
        }
        // The new points' places, from the old ones.
        let inner = |s: &Side| s.triangles == 2 && s.fine == 2;
        let mut made: Vec<Vec3> = Vec::with_capacity(wanted.len());
        for k in &wanted {
            let (a, b) = (places[k.0 as usize], places[k.1 as usize]);
            let s = sides.get_mut(k).expect("it was found there");
            s.split = Some((places.len() + made.len()) as u32);
            made.push(if inner(s) { (a + b) * 0.375 + (places[s.across[0] as usize] + places[s.across[1] as usize]) * 0.125 } else { (a + b) * 0.5 });
        }
        // The old points': only where every side at one is split and inside the surface, so its edge stays where it was.
        let mut round: Vec<(Vec3, u32, bool)> = vec![(Vec3::ZERO, 0, true); places.len()];
        let mut order: Vec<_> = sides.iter().collect();
        order.sort_unstable_by_key(|(k, _)| **k);
        for (k, s) in order {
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
        places = moved;
        places.extend(made);
        let mut bones: HashMap<u32, ([u16; 4], [u16; 4])> = HashMap::new();
        for p in pieces.iter_mut() {
            let mut middles: HashMap<(u32, u32), u32> = HashMap::new();
            let mut tris = Vec::with_capacity(p.tris.len() * 4);
            for t in std::mem::take(&mut p.tris) {
                let [a, b, c] = t.at;
                let mut middle = |a: u32, b: u32| -> Option<u32> {
                    let weld = sides.get(&key(p.weld[a as usize], p.weld[b as usize]))?.split?;
                    Some(*middles.entry(key(a, b)).or_insert_with(|| {
                        let (va, vb) = (p.verts[a as usize], p.verts[b as usize]);
                        let (joints, weights) = *bones.entry(weld).or_insert_with(|| both_bones(&va, &vb));
                        let normal = (Vec3::from(va.normal) + Vec3::from(vb.normal)).normalize_or_zero().to_array();
                        let uv = [(va.uv[0] + vb.uv[0]) * 0.5, (va.uv[1] + vb.uv[1]) * 0.5];
                        p.verts.push(SkinnedVertex { position: places[weld as usize].to_array(), normal, uv, joints, weights });
                        p.weld.push(weld);
                        p.verts.len() as u32 - 1
                    }))
                };
                let mut put = |at: [u32; 3]| tris.push(Tri { at, ..t });
                match (middle(a, b), middle(b, c), middle(c, a)) {
                    (None, None, None) => put([a, b, c]),
                    (Some(ab), Some(bc), Some(ca)) => [[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]].into_iter().for_each(put),
                    // One side: two triangles.
                    (Some(m), None, None) => [[a, m, c], [m, b, c]].into_iter().for_each(put),
                    (None, Some(m), None) => [[b, m, a], [m, c, a]].into_iter().for_each(put),
                    (None, None, Some(m)) => [[c, m, b], [m, a, b]].into_iter().for_each(put),
                    // Two sides: the corner between them, and the rest in two.
                    (Some(ab), Some(bc), None) => [[ab, b, bc], [a, ab, bc], [a, bc, c]].into_iter().for_each(put),
                    (None, Some(bc), Some(ca)) => [[bc, c, ca], [b, bc, ca], [b, ca, a]].into_iter().for_each(put),
                    (Some(ab), None, Some(ca)) => [[ca, a, ab], [c, ca, ab], [c, ab, b]].into_iter().for_each(put),
                }
            }
            p.tris = tris;
            for (v, &w) in p.verts.iter_mut().zip(&p.weld) {
                v.position = places[w as usize].to_array();
            }
        }
    }
    places.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn def(passes: u32) -> FinerDef {
        FinerDef { passes, longest_mm: 1.0, regions: Vec::new(), most_points: 1_000_000 }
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
            finer(&mut p, 6, &def(passes));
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
        finer(&mut p, 15, &def(1));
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
        assert_eq!(finer(&mut p, 6, &FinerDef { most_points: 1, ..def(1) }), 7);
        assert!(p[0].verts[6].position[0] > 0.1, "the long ones first: {:?}", p[0].verts[6].position);
        assert_eq!((p[0].tris.len(), sharpest(&p[0]).1), (10, 0), "two triangles cut in two, and no hole");
        let mut p = [block()];
        finer(&mut p, 6, &FinerDef { most_points: 40, ..def(3) });
        assert!(p[0].verts.len() == 46 && p[0].verts.len() > 6 + sides, "one time whole, the next as far as there is room: {}", p[0].verts.len());
        assert_eq!(sharpest(&p[0]).1, 0, "no hole");
        let mut p = [block()];
        p[0].tris.iter_mut().for_each(|t| t.fine = false);
        assert_eq!(finer(&mut p, 6, &def(2)), 6);
        assert_eq!(p[0].verts.len(), 6);
    }

    #[test]
    fn the_file_reads_and_a_wrong_one_says_what_is_wrong() {
        let known: Vec<String> = ["torso", "hips", "upper_arms", "forearms", "thighs", "shins"].map(String::from).to_vec();
        let text = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/characters/finer.ron")).expect("is there");
        assert!(FinerDef::read(&text, &known).expect("reads").passes > 0);
        let wrong = |from: &str, to: &str| FinerDef::read(&text.replace(from, to), &known).expect_err("refused");
        assert!(wrong("passes: 2", "passes: 9").contains("at most 4"));
        assert!(wrong("\"torso\"", "\"tail\"").contains("no region \"tail\""));
    }

    #[test]
    fn a_person_gets_what_settings_ask_for_and_no_more_than_their_room() {
        let file = FinerDef { passes: 2, longest_mm: 10.0, regions: Vec::new(), most_points: 18_000 };
        let of = |times: f32, room: usize| file.of(Asked { times, room });
        assert_eq!(file.of(Asked::default()), file, "1 is what the file says");
        assert_eq!(of(0.0, 9_999_999).passes, 0, "0 is the body as made");
        let twice = of(2.0, 9_999_999);
        assert_eq!((twice.passes, twice.longest_mm, twice.most_points), (3, 5.0, 36_000));
        assert_eq!(of(3.0, 9_999_999).passes, 4);
        assert_eq!(of(50.0, 9_999_999).passes, MOST_PASSES, "never past what the file itself may ask");
        assert_eq!(of(3.0, 20_000).most_points, 20_000, "what they wear leaves this much");
        assert_eq!(of(f32::NAN, 9_999_999), file);
        let off = FinerDef { passes: 0, ..file.clone() };
        assert_eq!(off.of(Asked { times: 3.0, room: 9 }).passes, 0, "a file that turns it off stays off");
    }
}
