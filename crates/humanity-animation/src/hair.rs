//! Hair grown from its recipe (docs/design/bodies-from-bones.md, "Hair"; `data/characters/hair.ron`, read by
//! `humanity_core::hair_recipe`). Roots are strewn over the scalp inside the hairline. From each a guide line grows in
//! steps: out of the skin, the way it is combed, bending down as fast as its curl lets it, lying on whatever is under
//! it (the head, a collar, a shoulder it then slides off). A strip of the strands' picture follows each line, winding
//! round it where the hair curls. So one description makes long straight hair and an afro, on every head and body, over
//! whatever is worn.

use glam::{IVec3, Vec2, Vec3};
use humanity_core::hair_recipe::{Far, HairRecipe, HairStyle, HairValues, Head};

/// The most points and triangles one head of hair has: a fuller one is drawn with fewer pieces to a curl. (Until
/// 2026-12-25 it was 16,000 and 14,600, which left a wave four straight pieces and a ringlet two to a turn: up close
/// they were zigzags.)
pub const MOST: (usize, usize) = (27_000, 25_000);

/// The widest a strip is for its length, and one of the short coat.
const NARROW: (f32, f32) = (0.6, 0.7);
/// A stub at the hairline, one a barber's trimming has shortened or a fine hair shorter than `STUB_M`: a few hairs, no
/// more. (As wide as the others they were loose dabs at the nape, seen 2026-12-26.)
const STUB: f32 = 0.16;
const STUB_M: f32 = 0.016;
/// How far inside the hairline the coat of a trimmed style ends, millimetres.
const COAT_ENDS_MM: f32 = 5.0;
/// How much of its side to side a wave goes in and out.
const WAVES_OUT: f32 = 0.35;
/// Short strips along the hairline, so that it does not start all at once.
const FINE: u32 = 170;
/// How many more stand where a parting meets the forehead. (Taken out of those, they left gaps at the nape, 2026-12-26.)
const NOTCH: u32 = 24;
/// The share of the strips that start on the parting itself.
const ON_PART: f32 = 0.14;
/// How far to either side the strips of a parting's whorl lie, radians.
const WHORL: f32 = 1.35;
/// The fewest strips a parting takes to have hair all along both its sides.
const PARTED: u32 = 64;
/// How wide a strip is at its root beside its whole width, and one of the coat, which would show as a block at the
/// hairline; how much narrower a loose one's tip is.
const ROOT: f32 = 0.7;
const COAT_ROOT: f32 = 0.35;
const TIP: f32 = 0.45;

/// A point of the hair: where, which way it faces (out of the head, as one head of hair), its place in the picture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HairPoint {
    pub at: Vec3,
    pub out: Vec3,
    pub uv: [f32; 2],
}

/// A head of hair. Each triangle is there once; it is seen from both sides.
#[derive(Debug, Clone, Default)]
pub struct Hair {
    pub points: Vec<HairPoint>,
    pub triangles: Vec<[u32; 3]>,
    /// The strips it is made of, the short coat close to the scalp behind all the others.
    pub strips: Vec<HairStrip>,
    /// For each ring of two points, the middle of its strip as it runs without its curl, and how far along that it is.
    pub lines: Vec<(Vec3, f32)>,
}

/// One strip: `pieces` + 1 rings of two points, its left and its right side, from point `first` on, root to tip.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HairStrip {
    pub first: u32,
    pub pieces: u32,
    /// The column of the picture it is drawn with, whose hairs may be many or few.
    pub column: u32,
    pub coat: bool,
    /// How many tight coils lie side by side in it (`humanity_core::hair_recipe::Springs`), 0 for hair of any other kind.
    pub springs: u32,
    /// It ends as wide as it was: hair cut straight across, and tight coils.
    pub blunt: bool,
    /// How much it stands by itself, 0 falls to 1.
    pub stands: f32,
    /// How full of hairs it is beside the rest, 0 to 1: few at the hairline.
    pub full: f32,
}

/// Whose head it grows on.
pub struct Wearer<'a> {
    /// The base mesh as made: the recipe's heights and angles are read on it.
    pub raw: &'a [[f32; 3]],
    /// The same vertices on this person.
    pub at: &'a [Vec3],
    /// The triangles hair may grow from: the scalp, the head and the neck.
    pub scalp: &'a [[u32; 3]],
    /// What the hair lies on: the skin and everything worn over it.
    pub under: &'a Under,
    /// The hat they wear, where it has a crown.
    pub crown: Option<&'a Crown>,
    /// The head joint, and this person's size beside the base body's.
    pub head: Vec3,
    pub scale: f32,
}

/// A HAT WITH A CROWN (a garment tagged `crown`, 2026-12-31): how low its edge comes at each turn round the head. Over the edge hair is
/// pressed flat on the head (`hat_mm` in hair.ron), so that none grows through the hat; past it hair is free again.
pub struct Crown {
    middle: Vec3,
    edge: [f32; Crown::TURNS],
}

impl Crown {
    const TURNS: usize = 24;

    /// From the points of a hat as it is placed on somebody, the skin of whose head is `under`. Its edge is the lowest of it that is
    /// close to the head: a peak and a brim stand further off.
    pub fn new(hat: &[Vec3], under: &Under, scale: f32) -> Option<Self> {
        let close: Vec<Vec3> = hat.iter().copied().filter(|&p| under.below(p).is_some_and(|(high, _)| high < 0.014 * scale)).collect();
        let (low, high) = (close.iter().copied().reduce(Vec3::min)?, close.iter().copied().reduce(Vec3::max)?);
        let mut crown = Crown { middle: (low + high) * 0.5, edge: [f32::MAX; Self::TURNS] };
        for p in close {
            let k = crown.turn(p) as usize % Self::TURNS;
            crown.edge[k] = crown.edge[k].min(p.y);
        }
        Some(crown)
    }

    /// Which of the turns a place is at, and how far into it.
    fn turn(&self, p: Vec3) -> f32 {
        ((p.x - self.middle.x).atan2(p.z - self.middle.z) / std::f32::consts::TAU).rem_euclid(1.0) * Self::TURNS as f32
    }

    /// Is this place over the hat's edge?
    pub fn over(&self, p: Vec3) -> bool {
        let at = self.turn(p) - 0.5;
        let (k, t) = (at.floor(), at - at.floor());
        let edge = |k: f32| self.edge[(k.rem_euclid(Self::TURNS as f32)) as usize % Self::TURNS];
        p.y > edge(k) + (edge(k + 1.0) - edge(k)) * t
    }

    /// Where a point of hair comes to lie under it, at most `most` metres off the head.
    pub fn press(&self, p: Vec3, under: &Under, most: f32) -> Vec3 {
        match under.below(p).filter(|x| x.0 > most && self.over(p)) {
            Some((high, faces)) => p - faces * (high - most),
            None => p,
        }
    }
}

/// What hair lies on: points with their outward directions, sorted into the cells of a box.
pub struct Under {
    points: Vec<(Vec3, Vec3)>,
    /// The box's low corner in cells, its size, and where each cell's points begin (the last: where they end).
    low: IVec3,
    size: IVec3,
    begins: Vec<u32>,
}

impl Under {
    const CELL: f32 = 0.02;

    fn cell(p: Vec3) -> IVec3 {
        (p / Self::CELL).floor().as_ivec3()
    }

    /// (Points further than 3 m from the middle are left out: nobody's head is there.)
    pub fn new(mut points: Vec<(Vec3, Vec3)>) -> Self {
        points.retain(|(p, _)| p.abs().max_element() < 3.0);
        let low = points.iter().map(|(p, _)| Self::cell(*p)).reduce(IVec3::min).unwrap_or(IVec3::ZERO);
        let size = points.iter().map(|(p, _)| Self::cell(*p)).reduce(IVec3::max).unwrap_or(IVec3::ZERO) - low + IVec3::ONE;
        let at = |p: Vec3| {
            let c = Self::cell(p) - low;
            ((c.y * size.z + c.z) * size.x + c.x) as usize
        };
        points.sort_by_key(|(p, _)| at(*p));
        let mut begins = vec![0u32; (size.x * size.y * size.z) as usize + 1];
        points.iter().for_each(|(p, _)| begins[at(*p) + 1] += 1);
        (1..begins.len()).for_each(|i| begins[i] += begins[i - 1]);
        Under { points, low, size, begins }
    }

    /// How high `p` is over it and which way it faces there, by its four nearest points; None far from it.
    pub fn below(&self, p: Vec3) -> Option<(f32, Vec3)> {
        if !p.is_finite() {
            return None;
        }
        let c = Self::cell(p) - self.low;
        // (The four nearest, the first of them first.)
        let mut near = [(f32::MAX, 0u32); 4];
        for r in 1..=3i32 {
            near = [(f32::MAX, 0); 4];
            let (from, to) = ((c - r).max(IVec3::ZERO), (c + r).min(self.size - 1));
            for y in from.y..=to.y {
                for z in from.z..=to.z {
                    if from.x > to.x {
                        continue;
                    }
                    // A row of cells side by side is one run of points.
                    let row = (y * self.size.z + z) * self.size.x;
                    let run = self.begins[(row + from.x) as usize]..self.begins[(row + to.x) as usize + 1];
                    for i in run {
                        let d = self.points[i as usize].0.distance_squared(p);
                        if d < near[3].0 {
                            let k = near.iter().position(|x| d < x.0).unwrap_or(3);
                            near[k..].rotate_right(1);
                            near[k] = (d, i);
                        }
                    }
                }
            }
            if near[3].0 < f32::MAX {
                break;
            }
        }
        let (mut out, mut high, mut sum) = (Vec3::ZERO, 0.0, 0.0);
        for &(d, i) in near.iter().filter(|x| x.0 < f32::MAX) {
            let (q, n) = self.points[i as usize];
            let w = 1.0 / (d + 1.0e-6);
            out += n * w;
            high += (p - q).dot(n) * w;
            sum += w;
        }
        (sum > 0.0).then(|| (high / sum, out.normalize_or_zero()))
    }
}

/// Numbers from 0 up to 1, the same on every computer (mulberry32).
struct Dice(u32);

impl Dice {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x6D2B_79F5);
        let s = self.0;
        let mut t = (s ^ (s >> 15)).wrapping_mul(1 | s);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        ((t ^ (t >> 14)) >> 8) as f32 / 16_777_216.0
    }

    /// Any way, half as long as the widest.
    fn way(&mut self) -> Vec3 {
        Vec3::new(self.next() - 0.5, self.next() - 0.5, self.next() - 0.5)
    }
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// How far inside the hairline a place on the base head is with these sliders, metres; below 0 is outside.
pub fn inside(r: &HairRecipe, p: Vec3, v: &HairValues) -> f32 {
    within(&r.head, p, raised(r, v))
}

/// How far the hairline is moved up over the forehead, metres.
fn raised(r: &HairRecipe, v: &HairValues) -> f32 {
    v.line * r.sliders.line_cm * 0.01
}

fn within(head: &Head, p: Vec3, up: f32) -> f32 {
    let round = p.x.abs().atan2(p.z - head.axis_z).to_degrees();
    let i = head.line.iter().skip(1).position(|&(a, _)| round <= a).unwrap_or(head.line.len() - 2);
    let ((a0, y0), (a1, y1)) = (head.line[i], head.line[i + 1]);
    p.y - (y0 + (y1 - y0) * smooth((round - a0) / (a1 - a0))) - up * (1.0 - smooth((round - 50.0) / 20.0))
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Hair,
    Fine,
    Coat,
}

/// How far a parting's line stands from a straight one at a place from front to back, metres: as a comb leaves it.
fn wanders(z: f32) -> f32 {
    0.0008 * ((z * 210.0).sin() + (z * 97.0 + 1.0).sin())
}

/// Where a strip starts: on this person, on the base head, how far inside the hairline.
struct Root {
    at: Vec3,
    raw: Vec3,
    deep: f32,
    kind: Kind,
    /// Of the whorl at a parting's end: how far to the side it is combed from straight back, radians.
    fan: Option<f32>,
}

/// The roots, each the farthest of a few tries from those there are.
fn roots(r: &HairRecipe, style: &HairStyle, who: &Wearer, part: Option<f32>, up: f32, dice: &mut Dice) -> Vec<Root> {
    let raw = |v: u32| Vec3::from(who.raw[v as usize]);
    let tris: Vec<[u32; 3]> = who.scalp.iter().filter(|t| t.iter().all(|&v| within(&r.head, raw(v), up) > -0.012)).copied().collect();
    // On the parting: from the hairline back over the top.
    let over = r.head.crown - 0.087;
    let parting: Vec<[u32; 3]> = tris
        .iter()
        .filter(|t| {
            let p = t.map(raw);
            let most = p[0].max(p[1]).max(p[2]);
            part.is_some_and(|x| p[0].min(p[1]).min(p[2]).x <= x + 0.004 && most.x >= x - 0.004 && most.z >= 0.03 && most.y >= over)
        })
        .copied()
        .collect();
    // Each triangle with all the area up to its end, so that a place is as likely anywhere on them.
    let upto = |tris: Vec<[u32; 3]>| -> Vec<(f32, [u32; 3])> {
        let mut area = 0.0f32;
        let far = |t: [u32; 3]| {
            area += (raw(t[1]) - raw(t[0])).cross(raw(t[2]) - raw(t[0])).length() / 2.0;
            (area, t)
        };
        tris.into_iter().map(far).collect()
    };
    // THE PARTING'S OWN ROOTS stand evenly along it, close by a line that wanders as a comb leaves it, on both sides. (Drawn by chance
    // within four millimetres of a straight one they left a bare strip six millimetres wide over the forehead, seen 2026-12-28; within
    // one and a half, a gap of 10.7 mm.) Each with how far along the parting it lies.
    let beside = |side: f32| -> Vec<(f32, Vec3, Vec3, f32)> {
        const STEPS: usize = 240;
        let Some(x) = part else { return Vec::new() };
        let front = parting.iter().flatten().map(|&v| raw(v).z).fold(0.03, f32::max);
        let mut out: Vec<(f32, Vec3, Vec3, f32)> = Vec::new();
        for k in 0..=STEPS {
            let z = 0.03 + (front - 0.03) * k as f32 / STEPS as f32;
            let at = Vec2::new(x + wanders(z) + side * 0.0009, z);
            // The scalp there, from above.
            let there = parting.iter().filter_map(|t| {
                let [a, b, c] = t.map(|v| Vec2::new(raw(v).x, raw(v).z));
                let whole = (b - a).perp_dot(c - a);
                let (u, w) = ((at - a).perp_dot(c - a) / whole, (b - a).perp_dot(at - a) / whole);
                let on = |p: [Vec3; 3]| p[0] + (p[1] - p[0]) * u + (p[2] - p[0]) * w;
                (whole.abs() > 1.0e-12 && u >= 0.0 && w >= 0.0 && u + w <= 1.0).then(|| (on(t.map(raw)), on(t.map(|v| who.at[v as usize]))))
            });
            let Some((p, on)) = there.max_by(|a, b| a.0.y.total_cmp(&b.0.y)) else { continue };
            let deep = within(&r.head, p, up);
            if deep >= 0.004 && p.y >= over {
                let far = out.last().map_or(0.0, |l| l.0 + l.1.distance(p));
                out.push((far, p, on, deep));
            }
        }
        out
    };
    let combed = [beside(-1.0), beside(1.0)];
    let (tris, parting) = (upto(tris), upto(parting));
    let on_part = part.map_or(0, |_| ((style.strips as f32 * ON_PART) as u32).max(PARTED).min(style.strips));
    // (And on from there those of the whorl at its end on the crown.)
    let whorl = part.map_or(0, |_| r.head.whorl.min(style.strips - on_part));
    let mut out: Vec<Root> = Vec::new();
    let fine = FINE + part.map_or(0, |_| NOTCH);
    for i in 0..style.strips + fine + style.coat {
        let kind = if i < style.strips { Kind::Hair } else if i < style.strips + fine { Kind::Fine } else { Kind::Coat };
        if i < on_part {
            let line = &combed[(i % 2) as usize];
            let Some(&(long, ..)) = line.last() else { continue };
            let want = ((i / 2) as f32 + 0.4 + 0.2 * dice.next()) / on_part.div_ceil(2) as f32 * long;
            let (_, raw, at, deep) = line[line.partition_point(|l| l.0 < want).min(line.len() - 1)];
            out.push(Root { at, raw, deep, kind, fan: None });
            continue;
        }
        if i < on_part + whorl {
            let k = i - on_part;
            let Some(&(_, raw, at, deep)) = combed[(k % 2) as usize].first() else { continue };
            out.push(Root { at, raw, deep, kind, fan: Some(((k as f32 + 0.5) / whorl as f32 * 2.0 - 1.0) * WHORL) });
            continue;
        }
        // Where the parting meets the forehead the combed hair leaves to both sides: some of the fine hairs of the hairline stand
        // there, or a notch of bare skin does (seen 2026-12-26).
        let notch = kind == Kind::Fine && i - style.strips >= FINE;
        let mut best: Option<(f32, Root)> = None;
        let from = if notch { &parting } else { &tris };
        let tries = if kind == Kind::Fine { 70 } else { 8 };
        for _ in 0..tries {
            let Some(&(area, _)) = from.last() else { break };
            let want = dice.next() * area;
            let t = from[from.partition_point(|a| a.0 < want).min(from.len() - 1)].1;
            let (mut x, mut y) = (dice.next(), dice.next());
            if x + y > 1.0 {
                (x, y) = (1.0 - x, 1.0 - y);
            }
            let on = |a: Vec3, b: Vec3, c: Vec3| a + (b - a) * x + (c - a) * y;
            let p = on(raw(t[0]), raw(t[1]), raw(t[2]));
            let deep = within(&r.head, p, up);
            let fits = match kind {
                Kind::Hair => deep >= 0.004,
                Kind::Fine => (-0.002..=0.012).contains(&deep),
                Kind::Coat => deep >= 0.016,
            };
            let there = !notch || part.is_some_and(|x| (p.x - x).abs() <= 0.007 && p.z >= 0.03);
            if !fits || !there {
                continue;
            }
            let far = out.iter().filter(|o| (o.kind == Kind::Coat) == (kind == Kind::Coat)).map(|o| o.raw.distance_squared(p)).fold(f32::MAX, f32::min);
            if best.as_ref().is_none_or(|b| far > b.0) {
                let [a, b, c] = t.map(|v| who.at[v as usize]);
                best = Some((far, Root { at: on(a, b, c), raw: p, deep, kind, fan: None }));
            }
        }
        out.extend(best.map(|b| b.1));
    }
    out
}

/// A strip before it is drawn: its line, and how it lies along it.
struct Strip {
    /// Place, outward direction and length so far.
    line: Vec<(Vec3, Vec3, f32)>,
    /// How much of its length lies pressed flat under a hat.
    hat: f32,
    column: u32,
    coil: f32,
    turns: f32,
    start: f32,
    waves: bool,
    /// How far it turns with its curl, and a lean of its own.
    turn: f32,
    lean: f32,
    width: f32,
    root: f32,
    tip: f32,
    pieces: usize,
    coat: bool,
    springs: u32,
    /// How much hair the picture's whole height shows, metres; 0: the whole strip, however long.
    tall: f32,
    stands: f32,
    full: f32,
}

/// Which lock hair rooted here falls in, and three numbers of that lock, 0 to 1.
fn lock_of(raw: Vec3, wide: f32) -> (IVec3, [f32; 3]) {
    let cell = (raw / wide).floor().as_ivec3();
    let mut dice = Dice((cell.x.wrapping_mul(73_856_093) ^ cell.y.wrapping_mul(19_349_663) ^ cell.z.wrapping_mul(83_492_791)) as u32);
    (cell, [dice.next(), dice.next(), dice.next()])
}

/// Where a line is after this much of its length.
fn along(line: &[(Vec3, Vec3, f32)], s: f32) -> Vec3 {
    let k = line.partition_point(|x| x.2 < s).clamp(1, line.len() - 1);
    let (a, b) = (line[k - 1], line[k]);
    a.0.lerp(b.0, ((s - a.2) / (b.2 - a.2).max(1.0e-6)).clamp(0.0, 1.0))
}

/// Long hair falls in locks: below the ears the hairs of each come together, the further down the more (`gather`), so that
/// one sees between them. Hung each by itself they made one smooth sheet, a curtain either side of the face.
fn gather_locks(strips: &mut [Strip], locks: &[Option<IVec3>], gather: f32, under: &Under, size: f32) {
    let mut each: std::collections::BTreeMap<[i32; 3], Vec<usize>> = std::collections::BTreeMap::new();
    for (k, l) in locks.iter().enumerate() {
        if let Some(l) = l {
            each.entry(l.to_array()).or_default().push(k);
        }
    }
    for all in each.values().filter(|x| x.len() > 1) {
        let was: Vec<Vec<(Vec3, Vec3, f32)>> = all.iter().map(|&k| strips[k].line.clone()).collect();
        for (&k, own) in all.iter().zip(&was) {
            for (at, before) in strips[k].line.iter_mut().zip(own) {
                let share = gather * smooth((before.2 / size - 0.10) / 0.25);
                if share <= 0.0 {
                    continue;
                }
                let (mut sum, mut n) = (Vec3::ZERO, 0.0);
                for other in was.iter().filter(|o| o[o.len() - 1].2 >= before.2) {
                    let there = along(other, before.2);
                    // (One that went round the other side of the neck is no neighbour.)
                    if there.distance(before.0) < 0.06 * size {
                        (sum, n) = (sum + there, n + 1.0);
                    }
                }
                if n < 1.5 {
                    continue;
                }
                let mut to = before.0.lerp(sum / n, share);
                if let Some((high, faces)) = under.below(to) {
                    let had = under.below(before.0).map_or(0.004, |x| x.0).min(0.004);
                    to += faces * (had - high).max(0.0);
                }
                at.0 = to;
            }
        }
    }
}

/// Keep some of the strips and make them wider, each drawn with few pieces: the same hair for whoever stands far off
/// (`Far`). The strips are those of the whole head, in the same locks, so its outline is too.
fn thin(strips: &mut Vec<Strip>, far: &Far) {
    let all = strips.len();
    let (kept, wider) = far.keeps(all);
    let mut k = 0;
    strips.retain(|_| {
        k += 1;
        k * kept / all.max(1) > (k - 1) * kept / all.max(1)
    });
    for s in strips.iter_mut() {
        s.width *= wider;
        s.pieces = s.pieces.min(far.pieces);
        // A curl takes four pieces to a turn at the least: of a finer one so many turns are left, less wide, in a strip that is
        // as much wider and ends as wide. (Straight and pointed, ringlets were a head of spikes from afar, 2026-12-28.)
        if s.coil > 0.0 && s.turns * 4.0 > s.pieces as f32 {
            s.width += 1.2 * s.coil;
            s.coil *= 0.6;
            s.turns = s.pieces as f32 / 4.0;
            s.tip *= 0.3;
        }
    }
}

/// Grow a style on a head; `far`: as it is drawn from far off.
pub fn grow(r: &HairRecipe, style: &HairStyle, v: &HairValues, who: &Wearer, far: Option<&Far>) -> Hair {
    let reach = &r.sliders;
    let at = style.curl + v.curl * reach.curl;
    let k = r.curl(at);
    let (size, cm) = (who.scale, 0.01 * who.scale);
    let long = if v.length < 0.0 { reach.shorter.powf(-v.length) } else { reach.longer.powf(v.length) };
    let full = reach.fuller.powf(v.volume);
    let frizz = k.frizz * reach.frizzier.powf(v.frizz);
    let up = raised(r, v);
    let part = style.part_cm.map(|p| (p + v.part * reach.part_cm) * 0.01);
    let mut dice = Dice(1_402_026_007);
    let roots = roots(r, style, who, part, up, &mut dice);
    let middle = who.head + Vec3::new(0.0, 0.06, 0.03) * size;
    let level = style.level_m.map(|l| (l - v.length * 0.07) * size);

    let mut strips: Vec<Strip> = Vec::with_capacity(roots.len());
    let mut locks: Vec<Option<IVec3>> = Vec::with_capacity(roots.len());
    for root in &roots {
        let (coat, fine) = (root.kind == Kind::Coat, root.kind == Kind::Fine);
        let Some((_, n)) = who.under.below(root.at) else { continue };
        // How high on the head and how far to the front, 0 to 1.
        let y = (root.raw.y - r.head.nape) / (r.head.crown - r.head.nape);
        let z = (root.raw.z - r.head.back) / (r.head.front - r.head.back);
        let top = smooth((y - 0.45) / 0.35);
        let brow = if style.fringe_cm.is_some() { smooth((z - 0.70) / 0.06) * smooth((top - 0.5) / 0.2) * (1.0 - smooth((root.raw.x.abs() - 0.040) / 0.012)) } else { 0.0 };

        // How long it is here.
        let mut length = style.sides_cm + (style.top_cm - style.sides_cm) * top;
        length += (style.nape_cm - length) * smooth((0.35 - y) / 0.3) * smooth((0.5 - z) / 0.3);
        length += (style.fringe_cm.unwrap_or(0.0) - length) * brow;
        let lock = style.locks.filter(|_| root.kind == Kind::Hair && brow == 0.0).map(|l| (l, lock_of(root.raw, l.wide_cm * 0.01)));
        let u = dice.next();
        length *= cm * long * lock.map_or(1.0 - 0.12 * u, |(l, (_, own))| 1.0 - l.uneven * (0.65 * own[0] + 0.35 * u));
        // Whether this lock goes behind the shoulder (-1) or comes before it (1), wherever it would have fallen by itself.
        let goes_to = lock.and_then(|(l, (_, own))| match z {
            z if z > 0.45 => (own[1] < l.behind).then_some(-1.0_f32),
            z if z > 0.2 => (own[1] < l.before).then_some(1.0),
            _ => None,
        });
        let (coil, pitch) = (if coat { 0.0 } else { k.coil * 0.001 }, k.pitch * 0.001);
        // (Hair wound up reaches less far than it is long.)
        let wound = (1.0 + (std::f32::consts::TAU * coil / pitch).powi(2)).sqrt() * if coat { 1.0 } else { k.wound };
        let stand = if coat { 0.0 } else { k.stand * (1.0 - brow) };
        if let Some((radius, high, front)) = style.round_cm.filter(|_| !coat) {
            let from = root.at - (middle + Vec3::new(0.0, high, front) * cm);
            let (along, far) = (from.dot(n), radius * cm * long);
            let to = -along + (along * along - from.length_squared() + far * far).max(0.0).sqrt();
            length = to.max(0.01) * (1.0 - 0.22 * dice.next() * dice.next()) * wound;
        }
        length = match root.kind {
            Kind::Coat => length.min(0.045 + 0.01 * dice.next()),
            Kind::Fine => length.min(0.008 + 0.03 * dice.next() * dice.next().max(0.3)),
            Kind::Hair => length * (0.55 + 0.45 * smooth(root.deep / 0.02)),
        };

        // Which way it is combed: back and out, from the parting to its sides, a fringe forward, flat sides down.
        let flat = style.flat * (1.0 - top);
        let mut comb = Vec3::new((root.at.x - middle.x) * 4.0, -0.35, -1.0);
        if let Some(x) = part {
            // (From the line as it wanders: from the straight one the roots of both sides were combed to one of them where it strays
            // past, and left a bald patch two centimetres wide, seen 2026-12-28.)
            let off = root.raw.x - x - wanders(root.raw.z);
            comb = comb.lerp(Vec3::new(off.signum() * (1.1 - 0.4 * off.abs() / 0.07), -0.1, -0.55), smooth((z - 0.22) / 0.38));
        }
        if let Some(turned) = root.fan {
            comb = Vec3::new(turned.sin(), -0.1, -turned.cos());
        }
        comb = comb.lerp(Vec3::new((root.at.x - middle.x) * 6.0, -0.6, 1.0), brow);
        comb = comb.lerp(Vec3::new((root.at.x - middle.x) * 3.0, -1.0, -0.35), flat);
        comb = (comb - n * comb.dot(n)).normalize_or_zero();
        // Along a parting it lies close to the head at first: standing off it at once it left a valley two centimetres
        // wide that showed the bare scalp from in front (seen 2026-12-25).
        let near = part.filter(|_| !coat).map_or(0.0, |x| (1.0 - stand) * (1.0 - smooth(((root.raw.x - x - wanders(root.raw.z)).abs() - 0.004) / 0.016)) * smooth((z - 0.22) / 0.38));
        let lift = if coat { 0.0 } else { (stand + (1.0 - stand) * k.lift) * (1.0 - flat) * (1.0 - 0.8 * near) };
        let rank = y.max(0.0).powf(1.2);
        let over = if coat { 0.0015 } else { 0.003 + k.rise * 0.001 * full * (1.0 - flat) * (0.35 + 0.65 * rank) * (r.lies.lowest + (1.0 - r.lies.lowest) * dice.next().powf(0.6)) };
        // Past the jaw the fullness of the head is no more: hair lies on the shoulders, the locks from higher up on the others.
        let lies = ((r.lies.mm.0 + (r.lies.mm.1 - r.lies.mm.0) * rank) * 0.001 + coil * if k.wave > 0.5 { WAVES_OUT } else { 1.0 }).min(over);
        // (The fine hairs of the hairline lie every way: nobody combs them.)
        let stray = if coat { 0.0 } else if root.kind == Kind::Fine { frizz + 0.06 } else { frizz };
        let mut d = (n * lift + comb * (1.0 - lift) + dice.way() * if coat { 0.1 } else { frizz }).normalize_or_zero();

        // The line, in short steps over the head and long ones below it.
        let goes = length / wound;
        let mut p = root.at + n * (0.003 * near - 0.002);
        let mut s = 0.0;
        let mut line = vec![(p, n, 0.0f32)];
        let mut trimmed = false;
        // How many pieces it is drawn in, and whether it lies on something: there it goes in short steps, and is drawn in shorter
        // pieces. In long ones it went straight through a shirt's round back (seen 2026-12-28).
        let (mut cuts, mut on) = (0.0, false);
        let (mut hat, pressed) = (0.0, r.lies.hat_mm * 0.001 * size);
        while s < goes - 1.0e-6 {
            let step = (goes - s).min(if s < 0.12 { (goes / 4.0).clamp(0.012, 0.022) } else if on { 0.02 } else { 0.045 });
            cuts += if s < 0.12 { 1.0 } else if on { step / 0.03 } else { step / 0.045 };
            let fall = (1.0 - stand) * (step / k.soft).min(1.0) * (1.0 + 0.6 * s / goes);
            d = (d + Vec3::NEG_Y * fall + dice.way() * (stray * step / 0.03)).normalize_or_zero();
            let from = p;
            let mut to = p + d * step;
            s += step;
            // (Between the jaw and the shoulder, whose ridge is a little behind the head's joint.)
            if let Some(way) = goes_to.filter(|_| from.y < who.head.y + 0.05 * size) {
                let there = who.head.z + if way < 0.0 { -0.045 } else { 0.035 } * size;
                to.z += way * ((there - to.z) * way).clamp(0.0, step * 0.8);
            }
            let mut out = line[line.len() - 1].1;
            on = false;
            if let Some((high, faces)) = who.under.below(to) {
                let down = smooth((who.head.y - to.y) / (r.lies.over_cm * 0.01 * size)) * (1.0 - stand);
                let over = over + (lies - over) * down;
                let covered = who.crown.is_some_and(|c| c.over(to));
                let over = if covered { over.min(pressed) } else { over };
                let want = (over * (s / (0.025 + 0.055 * near)).min(1.0)).max(over.min(0.003 * near));
                on = high < want + 0.03;
                if high < want {
                    to += faces * (want - high);
                    // (Over something round the way out turns: once more from there.)
                    if let Some((high, faces)) = who.under.below(to).filter(|x| x.0 < want) {
                        to += faces * (want - high);
                    }
                } else if covered {
                    to -= faces * (high - pressed).max(0.0);
                } else if on {
                    // What faces up carries it: there it settles. Under the chest and the shoulder blades it hangs free.
                    let held = (faces.y * 4.0).clamp(0.0, 1.0) * smooth((want + 0.03 - high) / 0.015);
                    to -= faces * ((high - want) * held * down * r.lies.settles);
                }
                // (Pressed flat it lies with its whole width on the head: turned a little, an afro's wide strips had an edge 8 mm off it.)
                out = out.lerp(faces, if covered { 1.0 } else { 0.6 }).normalize_or_zero();
                // On a shoulder it slides to the front or to the back.
                if high < want * 1.5 && to.y < who.head.y - 0.03 * size && faces.y > 0.25 {
                    let to_front = goes_to.unwrap_or(if faces.z + (root.at.z - middle.z) * 3.0 < 0.0 { -1.0 } else { 1.0 });
                    to += Vec3::new(-(to.x - middle.x).signum() * step * 0.35, 0.0, to_front * step * 0.7) * faces.y;
                }
                if (high < 0.05 && stand < 0.5) || covered {
                    d = (to - from).normalize_or_zero();
                }
                if covered {
                    // (Hair that stands would only push at the hat: under it all of it is combed down.)
                    d = (d + Vec3::NEG_Y * 0.4).normalize_or_zero();
                    hat = s;
                }
            }
            // Trimmed round the ears and at the nape: it ends where it would hang further past the hairline.
            if let Some(past) = style.past_mm {
                // (The coat fills what lies behind the rest: past the line it is seen by itself, as solid dabs.)
                let past = if coat { -COAT_ENDS_MM } else { past };
                let left = |p: Vec3| within(&r.head, root.raw + (p - root.at) / size, up) + past * 0.001;
                let (a, b) = (left(from), left(to));
                if b < 0.0 {
                    let t = (a / (a - b).max(1.0e-6)).clamp(0.0, 1.0);
                    if t > 0.15 {
                        line.push((from.lerp(to, t), out, s - step + step * t));
                    }
                    trimmed = true;
                    break;
                }
            }
            // Cut straight across.
            if let Some(l) = level.filter(|&l| brow == 0.0 && to.y < l) {
                let t = ((from.y - l) / (from.y - to.y).max(1.0e-6)).min(1.0);
                if t > 0.15 {
                    line.push((from.lerp(to, t), out, s - step + step * t));
                }
                break;
            }
            p = to;
            line.push((p, out, s));
        }
        if line.len() < 2 {
            continue;
        }

        let turns = if coil > 0.0 { line[line.len() - 1].2 / pitch } else { 0.0 };
        let waves = k.wave > 0.5;
        // Neighbours wave together, or the waves would cancel out; coils each wind their own way.
        let start = if coil == 0.0 {
            0.0
        } else if waves {
            root.raw.dot(Vec3::new(22.0, 31.0, 17.0)) + (dice.next() - 0.5) * 0.9
        } else {
            dice.next() * std::f32::consts::TAU
        };
        let width = if coat { 0.034 } else { k.width * 0.001 * if fine { 0.6 } else { 1.0 } * (0.8 + 0.4 * dice.next()) };
        let lean = (dice.next() - 0.5) * if coat { 0.2 } else if style.round_cm.is_some() { 2.5 } else { 0.5 };
        let column = match root.kind {
            Kind::Coat => k.coat,
            Kind::Fine => k.fine,
            Kind::Hair => k.columns[(dice.next() * k.columns.len() as f32) as usize % k.columns.len()],
        };
        // (Along a parting there is no edge: its roots are in the middle of the hair.)
        let full = if root.kind == Kind::Coat { 1.0 } else { r.single.edge.0 + (1.0 - r.single.edge.0) * smooth(root.deep * 1000.0 / r.single.edge.1) };
        let tip = TIP * if level.is_some() || at > 0.8 { 0.2 } else { 1.0 };
        let pieces = (cuts.ceil() as usize).clamp(1, line.len() - 1).max((turns * k.per).ceil() as usize);
        let springs = r.single.springs.side(column);
        let tall = if springs > 0 { r.single.springs.tall_mm * 0.001 * size } else { 0.0 };
        // A strip wider than it is long shows as a block at the hairline: short hair is narrow too. (Not springs: how wide
        // those wind goes by their strip.)
        locks.push(lock.map(|x| x.1 .0));
        let long = line[line.len() - 1].2;
        let stub = trimmed || (fine && long < STUB_M);
        let widest = if springs > 0 { f32::MAX } else { long * if coat { NARROW.1 } else if stub { STUB } else { NARROW.0 } };
        strips.push(Strip { line, hat, column, coil, turns, start, waves, turn: k.turn, lean, width: (width * size).min(widest), root: if coat { COAT_ROOT } else { ROOT }, tip, pieces, coat, springs, tall, stands: k.stand, full });
    }

    if let Some(l) = style.locks {
        gather_locks(&mut strips, &locks, l.gather, who.under, size);
    }

    if let Some(far) = far {
        thin(&mut strips, far);
    }

    // The coat behind the rest: it is a mesh of its own, there however near one stands (`strands`).
    strips.sort_by_key(|s| s.coat);
    // Too many pieces for a head: every strip takes fewer, but for its first two.
    let first = |s: &Strip| s.pieces.min(2);
    let (kept, more) = strips.iter().fold((0, 0), |(k, m), s| (k + first(s), m + s.pieces - first(s)));
    let room = (MOST.0 / 2).saturating_sub(strips.len()).min(MOST.1 / 2).saturating_sub(kept);
    let share = (room as f32 / more.max(1) as f32).min(1.0);
    let mut hair = Hair::default();
    for s in &strips {
        let pieces = first(s) + ((s.pieces - first(s)) as f32 * share) as usize;
        draw(s, pieces, r.sheet.columns, middle, &mut hair);
    }
    hair
}

/// Where the picture starts on a strip this long (metres). Its hairs come in over the first fortieth of it, so a short
/// strip starts soft; on hair half a metre long that left a centimetre of bare scalp either side of a parting
/// (seen 2026-12-25).
fn picture_from(long: f32) -> f32 {
    0.025 * (1.0 - (0.08 / long.max(0.08)))
}

/// A smooth curve from `a` to `b`, which it leaves and reaches going `out` and `into` (Hermite's): where it is at
/// `t` from 0 to 1, and which way it goes there.
fn between(a: Vec3, b: Vec3, out: Vec3, into: Vec3, t: f32) -> (Vec3, Vec3) {
    let (t2, t3) = (t * t, t * t * t);
    let at = a * (2.0 * t3 - 3.0 * t2 + 1.0) + out * (t3 - 2.0 * t2 + t) + b * (3.0 * t2 - 2.0 * t3) + into * (t3 - t2);
    (at, (a - b) * (6.0 * t2 - 6.0 * t) + out * (3.0 * t2 - 4.0 * t + 1.0) + into * (3.0 * t2 - 2.0 * t))
}

/// A strip's points and triangles along its line.
fn draw(s: &Strip, pieces: usize, columns: u32, middle: Vec3, hair: &mut Hair) {
    let whole = s.line[s.line.len() - 1].2;
    // (Springs are as tight in short hair as in long: a short strip shows the picture's lower end. As long as it came out:
    // a strip the head pushed off itself is longer than its steps.)
    let from = if s.tall > 0.0 {
        let long: f32 = s.line.windows(2).map(|w| w[0].0.distance(w[1].0)).sum();
        1.0 - (long / s.tall).min(1.0)
    } else {
        picture_from(whole)
    };
    // Under a hat it lies flat: no curl, and it does not lean.
    let free = |along: f32| if s.hat > 0.0 { smooth((along - s.hat) / 0.03) } else { 1.0 };
    let mut j = 0;
    // The line's points stand up to 45 mm apart, so between them it runs as a smooth curve through them all: how
    // fast it goes at a point is by its two neighbours.
    let goes = |i: usize| {
        let (a, b) = (s.line[i.saturating_sub(1)], s.line[(i + 1).min(s.line.len() - 1)]);
        (b.0 - a.0) / (b.2 - a.2).max(1.0e-6)
    };
    // Each ring: its middle, which way is out there, and across.
    let mut lines = Vec::with_capacity(pieces + 1);
    let rings: Vec<(Vec3, Vec3, Vec3, f32, f32)> = (0..=pieces)
        .map(|i| {
            // Hair that winds is cut into even pieces; other hair where its line bends, which is most on the head.
            let f = i as f32 / pieces as f32;
            let f = if s.pieces + 1 > s.line.len() {
                f
            } else {
                let node = f * (s.line.len() - 1) as f32;
                let low = (node as usize).min(s.line.len() - 2);
                (s.line[low].2 + (s.line[low + 1].2 - s.line[low].2) * (node - low as f32)) / whole.max(1.0e-6)
            };
            let want = f * whole;
            while j + 2 < s.line.len() && s.line[j + 1].2 < want {
                j += 1;
            }
            let ((a, ao, a_s), (b, bo, b_s)) = (s.line[j], s.line[j + 1]);
            let t = ((want - a_s) / (b_s - a_s).max(1.0e-6)).clamp(0.0, 1.0);
            let (at, along) = between(a, b, goes(j) * (b_s - a_s), goes(j + 1) * (b_s - a_s), t);
            lines.push((at, want));
            let along = along.normalize_or_zero();
            let o = ao.lerp(bo, t);
            let o = (o - along * o.dot(along)).normalize_or_zero();
            let across = along.cross(o);
            let turn = s.start + s.turns * f * std::f32::consts::TAU;
            // The curl comes in over the first 3 cm; a wave goes side to side more than in and out.
            let wide = s.coil * smooth(want / 0.03) * free(want);
            let mid = at + o * (turn.cos() * wide * if s.waves { WAVES_OUT } else { 1.0 }) + across * (turn.sin() * wide);
            (mid, o, across, turn, f)
        })
        .collect();
    let first = hair.points.len() as u32;
    hair.lines.extend(lines);
    hair.strips.push(HairStrip { full: s.full, stands: s.stands, first, pieces: pieces as u32, column: s.column, coat: s.coat, springs: s.springs, blunt: s.tip < TIP * 0.5 });
    let u = [s.column as f32 + 0.02, s.column as f32 + 0.98].map(|u| u / columns as f32);
    for (i, &(mid, o, across, turn, f)) in rings.iter().enumerate() {
        let along = (rings[(i + 1).min(rings.len() - 1)].0 - rings[i.saturating_sub(1)].0).normalize_or_zero();
        let mut w = along.cross(o).normalize_or_zero();
        if s.coil > 0.0 && !s.waves {
            let faces = o * turn.cos() + across * turn.sin();
            w = w.lerp(along.cross(faces), s.turn * free(f * whole)).normalize_or_zero();
        }
        let lean = s.lean * free(f * whole);
        w = (w * lean.cos() + w.cross(along) * lean.sin()).normalize_or_zero();
        let half = s.width * 0.5 * if i == 0 { s.root } else { 1.0 } * (1.0 - s.tip * smooth((f - 0.5) / 0.5));
        for (side, u) in [(-1.0, u[0]), (1.0, u[1])] {
            let at = mid + w * (half * side);
            // Lit as one head of hair: mostly out of its middle, not each strip its own way.
            let out = ((at - middle).normalize_or_zero() * 0.55 + o * 0.45).normalize_or(Vec3::Y);
            hair.points.push(HairPoint { at, out, uv: [u, from + (1.0 - from) * f] });
        }
    }
    for i in 0..pieces as u32 {
        let a = first + i * 2;
        hair.triangles.extend([[a, a + 2, a + 1], [a + 1, a + 2, a + 3]]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recipe() -> HairRecipe {
        HairRecipe::parse(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/characters/hair.ron"))).unwrap()
    }

    /// A round head on a neck and shoulders, as the base mesh's numbers have them: points, triangles.
    fn dummy() -> (Vec<[f32; 3]>, Vec<[u32; 3]>) {
        let (rows, round) = (40u32, 48u32);
        let at = |r: u32, i: u32| {
            let up = r as f32 / (rows - 1) as f32;
            let a = i as f32 / round as f32 * std::f32::consts::TAU;
            // From 1.20 m on the chest to the crown: shoulders, neck, head.
            let y = 1.20 + up * 0.467;
            let wide = if y > 1.47 { 0.080 * (1.0 - ((y - 1.555) / 0.1125).powi(2)).max(0.0).sqrt().max(0.02) } else { 0.055 + 0.16 * smooth((1.47 - y) / 0.10) };
            [a.sin() * wide, y, 0.045 + a.cos() * wide * if y > 1.47 { 1.1 } else { 0.6 }]
        };
        let points = (0..rows).flat_map(|r| (0..round).map(move |i| at(r, i))).collect();
        let tris = (0..rows - 1).flat_map(|r| (0..round).map(move |i| (r * round + i, r * round + (i + 1) % round))).flat_map(|(a, b)| [[a, b, b + round], [a, b + round, a + round]]).collect();
        (points, tris)
    }

    fn on_dummy(style: &str, v: &HairValues) -> (Hair, Under) {
        let r = recipe();
        let style = r.styles.iter().find(|s| s.id == style).unwrap();
        grown_on_dummy(&r, style, v)
    }

    fn grown_on_dummy(r: &HairRecipe, style: &HairStyle, v: &HairValues) -> (Hair, Under) {
        seen_on_dummy(r, style, v, None)
    }

    fn seen_on_dummy(r: &HairRecipe, style: &HairStyle, v: &HairValues, far: Option<&Far>) -> (Hair, Under) {
        hatted_dummy(r, style, v, far, false)
    }

    /// `hat`: under a cap 7 mm off the head, down to 1.58 m, with a peak.
    fn hatted_dummy(r: &HairRecipe, style: &HairStyle, v: &HairValues, far: Option<&Far>, hat: bool) -> (Hair, Under) {
        let (raw, tris) = dummy();
        let at: Vec<Vec3> = raw.iter().map(|&p| Vec3::from(p)).collect();
        let mut n = vec![Vec3::ZERO; at.len()];
        for t in &tris {
            let f = (at[t[1] as usize] - at[t[0] as usize]).cross(at[t[2] as usize] - at[t[0] as usize]);
            t.iter().for_each(|&k| n[k as usize] += f);
        }
        let under = Under::new(at.iter().zip(&n).map(|(&p, &n)| (p, n.normalize_or_zero())).collect());
        let scalp: Vec<[u32; 3]> = tris.into_iter().filter(|t| raw[t[0] as usize][1] > 1.47).collect();
        let mut cap: Vec<Vec3> = at.iter().zip(&n).filter(|(p, _)| p.y > 1.58).map(|(&p, n)| p + n.normalize_or_zero() * 0.007).collect();
        cap.extend((0..40).map(|k| Vec3::new((k % 8) as f32 * 0.02 - 0.07, 1.56, 0.16 + (k / 8) as f32 * 0.01)));
        let crown = Crown::new(&cap, &under, 1.0).filter(|_| hat);
        let hair = grow(r, style, v, &Wearer { raw: &raw, at: &at, scalp: &scalp, under: &under, crown: crown.as_ref(), head: Vec3::new(0.0, 1.52, 0.03), scale: 1.0 }, far);
        (hair, under)
    }

    /// NO HAIR GROWS THROUGH A CAP (2026-12-31): over its edge every hair, straight, in ringlets or an afro, lies within its cloth, 7 mm
    /// off the head (one point in 200 up to 1.5 mm through it, by its edge: 8.0 mm, an afro); past the edge long hair still hangs to the shoulders and an afro still stands out. Red without the pressing: each
    /// stands centimetres through the cloth.
    #[test]
    fn hair_under_a_hat_lies_flat() {
        let r = recipe();
        for (id, hangs) in [("hair_long_straight", true), ("hair_ringlets", true), ("hair_afro", false)] {
            let style = r.styles.iter().find(|s| s.id == id).unwrap();
            let through = |hat: bool| {
                let (h, under) = hatted_dummy(&r, style, &Default::default(), None, hat);
                // (At the cloth's very edge a strip is on its way out.)
                let mut high: Vec<(f32, Vec3)> = h.points.iter().filter(|p| p.at.y > 1.60).filter_map(|p| under.below(p.at).map(|x| (x.0, p.at))).collect();
                high.sort_by(|a, b| a.0.total_cmp(&b.0));
                let (worst, at) = high[high.len() - 1 - high.len() / 200];
                eprintln!("{id}, hat {hat}: half within {:.1} mm, a twentieth past {:.1}, the 200th {:.1} at {at}", high[high.len() / 2].0 * 1e3, high[high.len() - 1 - high.len() / 20].0 * 1e3, worst * 1e3);
                (worst, h)
            };
            let ((flat, under_it), (free, _)) = (through(true), through(false));
            eprintln!("{id}: {:.1} mm off the head under a cap, {:.1} without", flat * 1e3, free * 1e3);
            assert!(flat < 0.0085 && free > 0.010, "{id}: {:.1} mm off the head under a cap, {:.1} without", flat * 1e3, free * 1e3);
            let (low, wide) = under_it.points.iter().fold((f32::MAX, 0.0f32), |(l, w), p| (l.min(p.at.y), w.max(p.at.x.abs())));
            assert!(if hangs { low < 1.42 } else { wide > 0.11 }, "{id}: past the cap it ends at {low} m and is {wide} m out");
        }
    }

    /// ONE RECIPE FROM LONG AND STRAIGHT TO AN AFRO (2026-12-25; the operator: "Like long straight vs afro bushing"):
    /// straight hair hangs far below the chin and close to the head, an afro stands out round it and does not hang,
    /// and none of either goes into the head or the shoulders. (On the round head the straight hair is 0.121 m out, the
    /// afro 0.186 m, from 1.467 to 1.794 m.) Seen red 2026-12-25 with one mistake at a time: the straight hair not falling
    /// 0.514 m out; the afro with its curls' own length not taken off 0.306 m, without its round shape 0.209 m, and not
    /// standing up 1.774 m high.
    #[test]
    fn straight_hair_hangs_and_an_afro_stands_out() {
        let far = |h: &Hair| h.points.iter().map(|p| p.at.x.abs()).fold(0.0, f32::max);
        let low = |h: &Hair| h.points.iter().map(|p| p.at.y).fold(f32::MAX, f32::min);
        let high = |h: &Hair| h.points.iter().map(|p| p.at.y).fold(f32::MIN, f32::max);
        let (straight, under) = on_dummy("hair_long_straight", &Default::default());
        let (afro, _) = on_dummy("hair_afro", &Default::default());
        assert!(low(&straight) < 1.30 && far(&straight) < 0.16, "the long hair ends at {} m and is {} m out", low(&straight), far(&straight));
        assert!(low(&afro) > 1.46 && high(&afro) > 1.78 && (0.16..0.20).contains(&far(&afro)), "the afro reaches from {} m up to {} and {} m out", low(&afro), high(&afro), far(&afro));
        for (what, h) in [("straight", &straight), ("afro", &afro)] {
            // (A strip of an afro leans its own way: its root's corners reach 14 mm in.)
            let deep = h.points.iter().filter(|p| under.below(p.at).is_some_and(|(high, _)| high < -0.016)).count();
            assert!(deep * 50 <= h.points.len(), "{what}: {deep} of {} points inside the head or the shoulders", h.points.len());
        }
    }

    /// LONG HAIR FALLS IN LOCKS (2026-12-26): their tips are not all at one height, hair that grows at the front does not all
    /// fall before the shoulder, and hairs of one lock end closer together than they would by themselves. Each against the same
    /// style without them, whose hair hung beside the face like two curtains.
    #[test]
    fn long_hair_falls_in_locks() {
        let r = recipe();
        let style = r.styles.iter().find(|s| s.id == "hair_long_straight").unwrap();
        let wide = style.locks.expect("has locks").wide_cm * 0.01;
        let look = |style: &HairStyle| {
            let (hair, _) = grown_on_dummy(&r, style, &Default::default());
            let mut ends: Vec<(Vec3, Vec3, Vec<(Vec3, f32)>)> = Vec::new();
            for s in hair.strips.iter().filter(|s| !s.coat) {
                let ring = s.first as usize / 2;
                let line = hair.lines[ring..=ring + s.pieces as usize].to_vec();
                let (tip, long) = line[line.len() - 1];
                if long > 0.25 {
                    ends.push((line[0].0, tip, line));
                }
            }
            let front: Vec<_> = ends.iter().filter(|e| (0.065..0.11).contains(&e.0.z)).collect();
            let long: std::collections::HashMap<[u32; 3], f32> = ends.iter().map(|e| (e.0.to_array().map(f32::to_bits), e.2[e.2.len() - 1].1)).collect();
            let behind = front.iter().filter(|e| e.1.z < 0.045).count() as f32 / front.len() as f32;
            // (Where the shorter of the two ends.)
            let there = |line: &[(Vec3, f32)], s: f32| {
                let k = line.partition_point(|x| x.1 < s).clamp(1, line.len() - 1);
                line[k - 1].0.lerp(line[k].0, ((s - line[k - 1].1) / (line[k].1 - line[k - 1].1).max(1.0e-6)).clamp(0.0, 1.0))
            };
            let (mut apart, mut pairs) = (0.0, 0.0);
            for (i, a) in ends.iter().enumerate() {
                for b in &ends[..i] {
                    if lock_of(a.0, wide).0 == lock_of(b.0, wide).0 && (a.1.z - 0.045) * (b.1.z - 0.045) > 0.0 && a.1.x * b.1.x > 0.0 {
                        let s = a.2[a.2.len() - 1].1.min(b.2[b.2.len() - 1].1);
                        (apart, pairs) = (apart + there(&a.2, s).distance(there(&b.2, s)), pairs + 1.0);
                    }
                }
            }
            (long, behind, apart / pairs)
        };
        let (with, without) = (look(style), look(&HairStyle { locks: None, ..style.clone() }));
        // Each hair against itself without locks: how much of its length it has, of the shortest tenth and of the longest.
        let mut left: Vec<f32> = with.0.iter().filter_map(|(root, l)| Some(l / without.0.get(root)?)).collect();
        left.sort_by(f32::total_cmp);
        let (short, whole) = (left[left.len() / 10], left[left.len() * 9 / 10]);
        let said = format!("with locks a hair has {short:.2} to {whole:.2} of its length, {:.2} of the front falls behind, neighbours end {:.4} m apart; without {:.2}, {:.4}", with.1, with.2, without.1, without.2);
        eprintln!("{said}");
        assert!(short < 0.87 && whole > short + 0.1, "{said}");
        assert!((0.2..0.6).contains(&with.1) && with.1 > without.1 + 0.15, "{said}");
        assert!(with.2 < without.2 * 0.8, "{said}");
    }

    /// EVERY STYLE AT EVERY SLIDER'S ENDS IS WITHIN WHAT A HEAD OF HAIR MAY HAVE, whole and the same each time.
    /// Seen red 2026-12-25 with the share of strips never under one: "hair_long_straight ... 21294 points, 20168
    /// triangles".
    #[test]
    fn every_style_stays_within_its_most_and_is_the_same_each_time() {
        let ends = |s: f32| [HairValues { length: s, ..Default::default() }, HairValues { curl: s, ..Default::default() }, HairValues { volume: s, frizz: s, part: s, line: s, ..Default::default() }];
        for style in recipe().styles {
            for v in [HairValues::default()].into_iter().chain(ends(-1.0)).chain(ends(1.0)) {
                let (h, _) = on_dummy(&style.id, &v);
                assert!(h.points.len() > 1000, "{} {v:?}: {} points", style.id, h.points.len());
                assert!(h.points.len() <= MOST.0 && h.triangles.len() <= MOST.1, "{} {v:?}: {} points, {} triangles", style.id, h.points.len(), h.triangles.len());
                for p in &h.points {
                    assert!(p.at.is_finite() && p.out.is_normalized() && (0.0..=1.0).contains(&p.uv[0]) && (0.0..=1.0).contains(&p.uv[1]), "{} {v:?}: {p:?}", style.id);
                }
                assert!(h.triangles.iter().flatten().all(|&k| (k as usize) < h.points.len()));
            }
            let (a, b) = (on_dummy(&style.id, &Default::default()).0, on_dummy(&style.id, &Default::default()).0);
            assert!(a.points == b.points, "{}: grown twice, two different heads of hair", style.id);
        }
    }

    /// A PARTING HAS HAIR ALL ALONG BOTH ITS SIDES (2026-12-25): with a third of its strips never placed, and long
    /// strips clear at their roots, a bald patch two centimetres wide stood over the forehead. The first points out of
    /// the skin lie along the parting, on both sides, without a gap; and the picture starts sooner on a longer strip.
    /// Seen red 2026-12-25 with no strips kept for it: "13 points along the parting, the widest gap 26.1 mm"; and with their
    /// places tried on the whole scalp: "hair_bob, side -1: 36 points along the parting, the widest gap 6.6 mm".
    #[test]
    fn a_parting_has_hair_all_along_both_its_sides() {
        for style in ["hair_long_straight", "hair_bob", "hair_side_part"] {
            let r = recipe();
            let part = r.styles.iter().find(|s| s.id == style).and_then(|s| s.part_cm).expect("a parting") * 0.01;
            let (h, _) = on_dummy(style, &Default::default());
            for side in [-1.0f32, 1.0] {
                // (The middle of each strip where it comes out of the skin: a strip combed straight back has its two sides far apart.)
                let roots = h.strips.iter().map(|s| (h.points[s.first as usize].at + h.points[s.first as usize + 1].at) * 0.5);
                let mut along: Vec<f32> = roots.filter(|p| (0.0..0.008).contains(&((p.x - part - wanders(p.z)) * side)) && p.y > 1.61 && p.z > 0.045).map(|p| p.z).collect();
                along.sort_by(f32::total_cmp);
                let gap = along.windows(2).map(|w| w[1] - w[0]).fold(0.0, f32::max);
                // And each is combed to its own side: 2 cm on it lies there. Seen red: combed from the straight line.
                let middle = |s: &HairStrip, k: u32| (h.points[(s.first + 2 * k) as usize].at + h.points[(s.first + 2 * k + 1) as usize].at) * 0.5;
                let off = |p: Vec3| (p.x - part - wanders(p.z)) * side;
                let mine = h.strips.iter().filter(|s| (0.0..0.008).contains(&off(middle(s, 0))) && middle(s, 0).y > 1.61 && middle(s, 0).z > 0.045);
                let (all, astray) = mine.fold((0, 0), |(all, astray), s| (all + 1, astray + u32::from(off(middle(s, s.pieces.min(2))) < 0.0)));
                assert!(all >= 20 && astray * 20 <= all, "{style}, side {side}: {astray} of {all} strips at the parting are combed over it");
                assert!(along.len() >= 20 && gap < 0.008, "{style}, side {side}: {} strips along the parting, the widest gap {:.1} mm", along.len(), gap * 1000.0);
            }
        }
        assert!(picture_from(0.05) == 0.0 && picture_from(0.5) > 0.02 && picture_from(3.0) < 0.025);
    }

    /// WAVES AND RINGLETS ARE ROUND (2026-12-25; the operator, of a picture from close: people "look very outside graphics
    /// wise compared to the rest of the ship"): from one piece of a strip to the next its edge turns by little.
    #[test]
    fn waves_and_ringlets_are_round() {
        for (style, most) in [("hair_wavy", 25.0f32), ("hair_ringlets", 60.0)] {
            let (h, _) = on_dummy(style, &Default::default());
            // One edge of each strip: every second point, as long as the picture runs on down it.
            let edge: Vec<&HairPoint> = h.points.iter().step_by(2).collect();
            let mut turns: Vec<f32> = edge
                .windows(3)
                .filter(|w| w[0].uv[1] < w[1].uv[1] && w[1].uv[1] < w[2].uv[1])
                .map(|w| (w[1].at - w[0].at).angle_between(w[2].at - w[1].at).to_degrees())
                .collect();
            turns.sort_by(f32::total_cmp);
            let usual = turns[turns.len() / 2];
            assert!(usual < most, "{style}: an edge turns by {usual:.1} degrees from piece to piece, half of them by more");
        }
    }

    /// TIGHT COILS ARE AS TIGHT IN SHORT HAIR AS IN LONG (2026-12-25; the operator's picture had an afro that was one black
    /// shape): on every strip of springs the picture runs on by the same share a millimetre, down to its very end at the
    /// tip. On a strip two centimetres long the whole picture had been squeezed in. And its thousand strips fit: with
    /// this many strips, a head that asks for more than `MOST` has pieces taken off each and ends near 23,200 triangles.
    #[test]
    fn tight_coils_are_as_tight_in_short_hair_as_in_long() {
        let tall = recipe().single.springs.tall_mm * 0.001;
        for style in ["hair_afro", "hair_short_coils"] {
            let (h, _) = on_dummy(style, &Default::default());
            let (mut springs, mut others) = (0, 0);
            for s in h.strips.iter().filter(|s| !s.coat) {
                if s.springs == 0 {
                    others += 1;
                    continue;
                }
                springs += 1;
                let ring = |k: u32| (h.points[(s.first + 2 * k) as usize], h.points[(s.first + 2 * k + 1) as usize]);
                let middle = |k: u32| (ring(k).0.at + ring(k).1.at) * 0.5;
                let long: f32 = (0..s.pieces).map(|k| middle(k).distance(middle(k + 1))).sum();
                let (from, to) = (ring(0).0.uv[1], ring(s.pieces).0.uv[1]);
                assert_eq!(to, 1.0, "{style}: the picture ends where the strip does");
                let a_height = long / (to - from);
                assert!(a_height > tall * 0.75 && (a_height < tall * 1.35 || from == 0.0), "{style}: a strip {:.0} mm long shows {:.0} mm to the picture's height", long * 1000.0, a_height * 1000.0);
            }
            assert!(springs > 600 && others == 0, "{style}: {springs} strips of springs and {others} others");
            assert!(h.triangles.len() < 22_500, "{style}: {} triangles, so its strips had pieces taken off", h.triangles.len());
        }
    }

    /// SHORT HAIR IS TRIMMED AT THE HAIRLINE (2026-12-25): the sides of the side parting hung into the ear and frayed at the
    /// nape once the line came down to the ear. No hair of a style with `past_mm` hangs further past the line than that (and
    /// 3 mm for the curve between two points). Seen red 2026-12-25 not trimmed: "hair_side_part: hair hangs 12.4 mm past the
    /// hairline".
    #[test]
    fn short_hair_is_trimmed_at_the_hairline() {
        let (r, plain) = (recipe(), HairValues::default());
        for style in r.styles.iter().filter(|s| s.past_mm.is_some() || s.id == "hair_side_part") {
            let (h, _) = on_dummy(&style.id, &plain);
            let past = style.past_mm.unwrap_or(4.0) * 0.001;
            for s in &h.strips {
                let middle = |i: u32| (h.points[(s.first + i * 2) as usize].at + h.points[(s.first + i * 2 + 1) as usize].at) * 0.5;
                let lowest = (0..=s.pieces).map(|i| inside(&r, middle(i), &plain)).fold(f32::MAX, f32::min);
                assert!(lowest > -past - 0.003, "{}: hair hangs {:.1} mm past the hairline", style.id, -lowest * 1000.0);
            }
        }
    }

    /// THE COAT OF A TRIMMED STYLE ENDS UNDER THE REST (2026-12-26): it is dark and full, and up close it stays a strip where
    /// the rest turns to single hairs; past the hairline it is seen by itself. Seen red 2026-12-26 trimmed where the rest is:
    /// "hair_side_part: the coat hangs 2.4 mm past the hairline".
    #[test]
    fn a_trimmed_styles_coat_ends_inside_the_hairline() {
        let (r, plain) = (recipe(), HairValues::default());
        let mut coats = 0;
        for style in r.styles.iter().filter(|s| s.past_mm.is_some()) {
            let (h, _) = on_dummy(&style.id, &plain);
            for s in h.strips.iter().filter(|s| s.coat) {
                let middle = |i: u32| (h.points[(s.first + i * 2) as usize].at + h.points[(s.first + i * 2 + 1) as usize].at) * 0.5;
                let lowest = (0..=s.pieces).map(|i| inside(&r, middle(i), &plain)).fold(f32::MAX, f32::min);
                assert!(lowest > 0.0, "{}: the coat hangs {:.1} mm past the hairline", style.id, -lowest * 1000.0);
                coats += 1;
            }
        }
        assert!(coats > 100, "{coats} strips of coat looked at");
    }

    /// A NARROW STRIP HAS FEW HAIRS (2026-12-26): drawn as single hairs no strip is fuller of them for its width than the
    /// middle one of its head, for which they are counted. As many in a stub 2 mm wide as in a strip of 25 are a solid dab.
    /// Seen red 2026-12-26 with as many in every strip: "hair_long_straight: 13 hairs in a strip 1.6 mm wide cover 0.74 of
    /// it, in the middle strip 0.27".
    #[test]
    fn a_narrow_strip_has_few_single_hairs() {
        let r = recipe();
        for style in &r.styles {
            let (h, _) = on_dummy(&style.id, &Default::default());
            let s = crate::strands::strands(&h, &r.single, 0, 0);
            let most = r.single.hair.hairs(r.single.levels.last().unwrap().most, s.wide_m, 0.0);
            let covers = |hairs: f32, wide: f32| hairs * r.single.hair.thick_mm * 0.001 / wide;
            for strip in h.strips.iter().filter(|s| !s.coat && s.springs == 0 && s.pieces > 0) {
                let ring = (strip.first + 2 * (strip.pieces / 2)) as usize;
                let wide = h.points[ring].at.distance(h.points[ring + 1].at);
                let run = s.runs.iter().find(|r| r[0] == strip.first).expect("a run on every strip");
                let hairs = most * (run[3] & 255) as f32 / 255.0;
                let (own, middle) = (covers(hairs, wide), covers(most, s.wide_m));
                assert!(hairs <= 1.0 || own < middle * 1.1, "{}: {hairs:.0} hairs in a strip {:.1} mm wide cover {own:.2} of it, in the middle strip {middle:.2}", style.id, wide * 1000.0);
            }
        }
    }

    /// FULL HAIR IS NO HOLLOW SHELL (the operator's picture of 2027-01-01: loops on the crown with the night sky between them). With the
    /// fullness slider at its end the strips that grow on top of a head lie at every height between the head and the uppermost: a good share in the
    /// lower half, and no more than 45 percent of the whole height free of any. By the numbers before (all from 0.6 of the height up) none lay below
    /// it, which is the red arm.
    #[test]
    fn full_hair_is_no_hollow_shell() {
        // (The share of them in the lower half, the widest height free of any as a share of the whole, and how many there are.)
        let lie = |r: &HairRecipe, style: &HairStyle| {
            let (h, under) = grown_on_dummy(r, style, &HairValues { volume: 1.0, ..Default::default() });
            let mut high: Vec<f32> = Vec::new();
            for s in h.strips.iter().filter(|s| !s.coat && s.pieces > 2 && h.points[s.first as usize].at.y > 1.63) {
                // How far it stands off the upper half of the head, where it does so the most.
                let over = (s.first..=s.first + 2 * s.pieces).step_by(2).map(|k| h.points[k as usize].at);
                high.extend(over.filter_map(|p| under.below(p).filter(|(up, out)| p.y - up * out.y > 1.56)).map(|x| x.0).reduce(f32::max));
            }
            high.sort_by(f32::total_cmp);
            let top = high[high.len() * 19 / 20];
            let widest = high.windows(2).filter(|w| w[1] <= top).map(|w| w[1] - w[0]).fold(high[0], f32::max);
            (high.iter().filter(|h| **h < 0.5 * top).count() as f32 / high.len() as f32, widest / top, high.len())
        };
        let now = recipe();
        let mut before = now.clone();
        before.lies.lowest = 0.6;
        for id in ["hair_long_straight", "hair_wavy", "hair_bob"] {
            let style = now.styles.iter().find(|s| s.id == id).expect("a style of the file");
            let (new, old) = (lie(&now, style), lie(&before, style));
            eprintln!("{id}: {new:.2?}, from 0.6 up {old:.2?}");
            assert!(new.0 > 0.12 && new.1 < 0.45 && new.2 > 30, "{id}: {new:.2?}");
            assert!(old.0 < 0.5 * new.0, "{id}: the red arm, {old:.2?} beside {new:.2?}");
        }
    }

    /// THE HAIRLINE BEGINS THIN: the strips along it have a few hairs each, and those further in as many as ever.
    #[test]
    fn the_hairline_begins_thin() {
        let (h, _) = on_dummy("hair_wavy", &Default::default());
        let full: Vec<f32> = h.strips.iter().filter(|s| !s.coat).map(|s| s.full).collect();
        let share = |of: &dyn Fn(f32) -> bool| full.iter().filter(|f| of(**f)).count() as f32 / full.len() as f32;
        assert!(share(&|f| f < 0.5) > 0.1 && share(&|f| f > 0.95) > 0.5 && full.iter().all(|f| (0.0..=1.0).contains(f)), "{:.2} thin, {:.2} full", share(&|f| f < 0.5), share(&|f| f > 0.95));
    }

    /// Whoever walks up to somebody sees the same hair from further off, thinned: as wide, as high and as long as it is near, and
    /// no more points and triangles than `Far::size` says.
    #[test]
    fn far_hair_has_the_outline_of_the_near() {
        let r = recipe();
        for style in &r.styles {
            let outline = |hair: &Hair| {
                [0, 1, 2].map(|axis| {
                    let mut at: Vec<f32> = hair.points.iter().map(|p| p.at[axis]).collect();
                    at.sort_by(f32::total_cmp);
                    [0.02, 0.98].map(|share| at[(share * (at.len() - 1) as f32) as usize])
                })
            };
            let (near, _) = grown_on_dummy(&r, style, &HairValues::default());
            let (far, _) = seen_on_dummy(&r, style, &HairValues::default(), Some(&r.far));
            let (most_points, most_indices) = r.far.size();
            assert!(far.points.len() <= most_points && far.triangles.len() * 6 <= most_indices, "{}: {} points, {} triangles", style.id, far.points.len(), far.triangles.len());
            assert!(far.triangles.len() * 3 < near.triangles.len(), "{}: {} triangles from afar, {} near", style.id, far.triangles.len(), near.triangles.len());
            for (axis, (a, b)) in outline(&near).iter().zip(outline(&far)).enumerate() {
                for (a, b) in a.iter().zip(b) {
                    assert!((a - b).abs() < 0.03, "{}: axis {axis}: near {a:.3} m, from afar {b:.3} m", style.id);
                }
            }
        }
    }

    /// NO STRIP IS WIDER THAN IT IS LONG (2026-12-25), but for springs: at the hairline such strips showed as blocks.
    /// Seen red 2026-12-25 with any width allowed: "hair_wavy: a strip 12.4 mm long is 12.7 mm wide".
    #[test]
    fn short_hair_is_narrow_hair() {
        for style in &recipe().styles {
            let (h, _) = on_dummy(&style.id, &Default::default());
            for s in h.strips.iter().filter(|s| s.springs == 0) {
                let middle = |i: u32| (h.points[(s.first + i * 2) as usize].at + h.points[(s.first + i * 2 + 1) as usize].at) * 0.5;
                let long: f32 = (0..s.pieces).map(|i| middle(i).distance(middle(i + 1))).sum();
                let wide = (0..=s.pieces).map(|i| h.points[(s.first + i * 2) as usize].at.distance(h.points[(s.first + i * 2 + 1) as usize].at)).fold(0.0, f32::max);
                assert!(wide < long, "{}: a strip {:.1} mm long is {:.1} mm wide", style.id, long * 1000.0, wide * 1000.0);
            }
        }
    }

    /// THE LENGTH SLIDER: longer hair reaches lower, shorter hair not as low.
    /// Seen red 2026-12-25 with the slider left out: "ends at 1.1736734, 1.1736734 and 1.1736734 m".
    #[test]
    fn the_length_slider_lengthens_and_shortens() {
        let low = |v: f32| on_dummy("hair_wavy", &HairValues { length: v, ..Default::default() }).0.points.iter().map(|p| p.at.y).fold(f32::MAX, f32::min);
        let [short, usual, long] = [-1.0, 0.0, 1.0].map(low);
        assert!(short > usual + 0.05 && long < usual - 0.05, "ends at {short}, {usual} and {long} m");
    }
}
