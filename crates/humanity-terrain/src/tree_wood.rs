//! A TREE'S WOOD FROM A FEW NUMBERS (2026-12-25, docs/design/home-grid.md section 13.7): its trunk, its limbs, the branches on them and the
//! shoots on those, where every leaf sits, and where a gardener has cut. Lines, thicknesses and places, no triangles
//! (`renderer/tree_limbs.rs` makes those), so that a tree can be reckoned without being drawn.
//!
//! THE RULES, each a real tree's:
//! - A branch comes from where a leaf sat, so branches follow the leaves' own order (`Buds`): in turn, each 137.5 degrees round from the
//!   last, or two facing each other and the next two across them. One order from the limbs to the leaves of the last shoot.
//! - What a branch feeds is what makes it thick: its cross-section is as large as those of all that it carries together (Leonardo's rule).
//!   Only the trunk's foot is given; every other thickness follows from the leaves beyond it (`thickness`).
//! - It grows until it is out at the light: the crown's outline is an egg as wide and as tall as the recipe says, and no branch leaves it
//!   (`Egg::room`). The lower limbs are the longer ones because the egg is wider there.
//! - Its trunk goes on to the top, or its middle is open (`Wood::open`): a fruit tree's leader is taken out, and its limbs stand round an
//!   empty middle that the light falls into. No branch grows in there then.
//! - Or it has no trunk at all (`Wood::bare` 0): its limbs come out of the soil side by side, as a raspberry's canes do.
//! - How far apart leaves and branches stand goes by how large the leaves are: large leaves, few stout twigs.
//!
//! KEPT, OR LEFT TO ITSELF. `suckers` (shoots from the root) and `sprouts` (straight shoots from the limbs) are what a gardener cuts away
//! every winter. Aboard there are none; with numbers there the same tree is a neglected one.

use crate::det_math::{cos, sin};
use crate::plant_mesh::Rng;
use glam::Vec3;
use serde::Deserialize;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// How far round each leaf in turn stands from the last: the golden angle.
const GOLDEN: f32 = 2.399_963;
/// The lowest leaves hang so far over the lowest limb's foot, as a share of the tree's height.
const LEAVES_OVER_THE_FORK: f32 = 0.03;

/// The numbers of a kind's wood (`wood` in a crown's line of data/plants_visual.ron).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Wood {
    pub buds: Buds,
    /// How much of its height is bare trunk under its lowest limb, 0 to 1. At 0 it has no trunk, and each limb comes out of the soil.
    pub bare: f32,
    /// How many limbs leave the trunk.
    pub limbs: u32,
    /// The trunk ends at the last limb, and the crown's middle is empty. Else it goes on to the top.
    pub open: bool,
    /// How far a limb leans away from the trunk, degrees; the upper ones of a trunk that goes on lean a quarter less.
    pub limb_deg: f32,
    /// How many roots its foot runs out into.
    pub roots: u32,
    /// How many healed cuts its bare trunk shows, of the low branches it once had.
    #[serde(default)]
    pub cuts: u32,
    /// Shoots from the root beside the trunk, and straight ones up from its limbs: none on a tree that is looked after.
    #[serde(default)]
    pub suckers: u32,
    #[serde(default)]
    pub sprouts: u32,
}

/// Where a kind's leaves, and so its branches, sit on a stem.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Buds {
    /// One after the other, each 137.5 degrees round from the last: apple, cherry, oak, birch.
    InTurn,
    /// Two facing each other, the next two across them: maple, ash, olive.
    Facing,
}

impl Buds {
    /// How far round its stem the bud `n` sits.
    fn round(self, n: u32) -> f32 {
        match self {
            Buds::InTurn => n as f32 * GOLDEN,
            Buds::Facing => (n / 2) as f32 * FRAC_PI_2 + (n % 2) as f32 * PI,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    Trunk,
    Limb,
    /// What a limb carries; a sucker and a water sprout are such too.
    Branch,
    /// This year's wood, which the leaves sit on.
    Shoot,
}

impl Part {
    /// How far one point of its line is from the next, metres.
    fn step(self) -> f32 {
        [0.12, 0.09, 0.07, 0.06][self as usize]
    }

    /// How much its way wavers from point to point.
    fn wavers(self) -> f32 {
        [0.05, 0.09, 0.12, 0.10][self as usize]
    }
}

/// One stem: its line and how thick it is at each point of it.
#[derive(Debug, Clone)]
pub struct Stem {
    pub part: Part,
    pub line: Vec<Vec3>,
    /// Half its width at every point of the line.
    pub thick: Vec<f32>,
    pub long: f32,
    /// The stem it stands on, and how far along that, 0 to 1. None for what comes out of the ground.
    pub on: Option<(usize, f32)>,
    leaves: u32,
}

impl Stem {
    /// The point `t` of its way along it, 0 to 1, and which way it goes there.
    pub fn at(&self, t: f32) -> (Vec3, Vec3) {
        let (i, over) = part_of(t, self.line.len());
        (self.line[i].lerp(self.line[i + 1], over), (self.line[i + 1] - self.line[i]).normalize())
    }

    /// Half its width there.
    pub fn thick_at(&self, t: f32) -> f32 {
        let (i, over) = part_of(t, self.thick.len());
        self.thick[i] + (self.thick[i + 1] - self.thick[i]) * over
    }
}

/// Between which two of `points` the share `t` of a line lies: the first of them, and how far on from it.
fn part_of(t: f32, points: usize) -> (usize, f32) {
    let x = t.clamp(0.0, 1.0) * (points - 1) as f32;
    let i = (x as usize).min(points - 2);
    (i, x - i as f32)
}

/// Where a leaf sits, which way it points and how large it is of its kind's length.
#[derive(Debug, Clone, Copy)]
pub struct LeafPlace {
    pub foot: Vec3,
    pub way: Vec3,
    pub size: f32,
    /// The stem it sits on.
    pub on: usize,
}

/// Where a branch was taken off and has healed.
#[derive(Debug, Clone, Copy)]
pub struct Cut {
    /// In the middle of the trunk, and which way the branch went.
    pub at: Vec3,
    pub way: Vec3,
    /// Half as wide as the cut is.
    pub thick: f32,
    /// How far out from there the bark is; 0 where the trunk's own top was taken off.
    pub out: f32,
}

/// A whole tree, its foot at the origin and +y up.
#[derive(Debug, Clone)]
pub struct Limbs {
    /// The trunk first, if it has one, and each stem after the one it stands on.
    pub stems: Vec<Stem>,
    pub leaves: Vec<LeafPlace>,
    pub cuts: Vec<Cut>,
}

impl Limbs {
    /// The same tree `by` times as large: a younger one. Its leaves are full-grown at every age.
    pub fn scaled(mut self, by: f32) -> Limbs {
        for s in &mut self.stems {
            s.line.iter_mut().for_each(|p| *p *= by);
            s.thick.iter_mut().for_each(|r| *r *= by);
            s.long *= by;
        }
        self.leaves.iter_mut().for_each(|l| l.foot *= by);
        for c in &mut self.cuts {
            (c.at, c.thick, c.out) = (c.at * by, c.thick * by, c.out * by);
        }
        self
    }

    /// The middle of its leaves.
    pub fn middle(&self) -> Vec3 {
        self.leaves.iter().map(|l| l.foot).sum::<Vec3>() / self.leaves.len().max(1) as f32
    }
}

/// How large the whole tree is, in metres.
#[derive(Debug, Clone, Copy)]
pub struct Size {
    pub tall: f32,
    /// Its crown across.
    pub wide: f32,
    /// Half its trunk's width over its roots, or its first cane's.
    pub foot: f32,
    /// How many leaves, and how long one is.
    pub leaves: u32,
    pub leaf: f32,
}

/// The crown's outline.
struct Egg {
    middle: f32,
    half_tall: f32,
    half_wide: f32,
}

impl Egg {
    /// How far it is from `p` along `way` to the outline; 0 where that way leads past it.
    fn room(&self, p: Vec3, way: Vec3) -> f32 {
        let shape = Vec3::new(self.half_wide, self.half_tall, self.half_wide);
        let (q, e) = ((p - Vec3::Y * self.middle) / shape, way / shape);
        let (a, b, c) = (e.dot(e), q.dot(e), q.dot(q) - 1.0);
        let s = b * b - a * c;
        if s <= 0.0 { 0.0 } else { ((s.sqrt() - b) / a).max(0.0) }
    }
}

/// `way` turned `angle` away from itself, toward the side `round` it: the same side at every place along a straight stem.
fn lean(way: Vec3, angle: f32, round: f32) -> Vec3 {
    let a = way.cross(if way.y.abs() > 0.9 { Vec3::X } else { Vec3::Y }).normalize();
    let b = way.cross(a);
    (way * cos(angle) + (a * cos(round) + b * sin(round)) * sin(angle)).normalize()
}

struct Growing<'a> {
    wood: &'a Wood,
    size: Size,
    egg: Egg,
    /// How far one branch on a limb stands from the next, metres.
    apart: f32,
    rng: Rng,
    stems: Vec<Stem>,
}

impl Growing<'_> {
    /// A new stem from `from`, `long` metres along `way`, which turns up to the light by `up` on its way. Which one it is.
    fn lay(&mut self, from: Vec3, way: Vec3, long: f32, part: Part, up: f32, on: Option<(usize, f32)>) -> usize {
        let n = ((long / part.step()).ceil() as usize).max(2);
        let step = long / n as f32;
        let (mut line, mut way) = (vec![from], way);
        for i in 0..n {
            let waver = Vec3::new(self.rng.range(-1.0, 1.0), self.rng.range(-1.0, 1.0), self.rng.range(-1.0, 1.0));
            way = (way + Vec3::Y * (up * step / long) + waver * part.wavers()).normalize();
            line.push(line[i] + way * step);
        }
        self.stems.push(Stem { part, line, thick: Vec::new(), long, on, leaves: 0 });
        self.stems.len() - 1
    }

    /// Shoots all along the stem `on` from the share `from` of it, in the order of the buds.
    fn shoots(&mut self, on: usize, from: f32) {
        let leaf = self.size.leaf;
        let n = ((self.stems[on].long * (1.0 - from) / (self.apart * 0.72)).round() as u32).max(2);
        let first = self.rng.range(0.0, TAU);
        for i in 0..n {
            let t = from + (1.0 - from) * (i as f32 + 0.5) / n as f32;
            let (p, along) = self.stems[on].at(t);
            let angle = self.rng.range(38.0, 58.0).to_radians();
            let mut way = (lean(along, angle, first + self.wood.buds.round(i)) + Vec3::Y * 0.25).normalize();
            if way.y < -0.35 {
                way = Vec3::new(way.x, -0.1, way.z).normalize();
            }
            let long = (self.rng.range(1.05, 2.3) * leaf).min(self.egg.room(p, way) + leaf * 0.5);
            if long > leaf * 0.4 {
                self.lay(p, way, long, Part::Shoot, 0.35, Some((on, t)));
            }
        }
    }

    /// The branches of the limb `on`, each up to `share` of its length, and all their shoots.
    fn branches(&mut self, on: usize, share: f32) {
        const FROM: f32 = 0.16;
        let (limb, leaf) = (self.stems[on].long, self.size.leaf);
        let n = ((limb * (1.0 - FROM) / self.apart).round() as u32).max(3);
        let first = self.rng.range(0.0, TAU);
        for i in 0..n {
            let t = FROM + (1.0 - FROM) * (i as f32 + 0.35) / n as f32;
            let (p, along) = self.stems[on].at(t);
            let angle = self.rng.range(48.0, 62.0).to_radians();
            let mut way = lean(along, angle, first + self.wood.buds.round(i));
            let out = Vec3::new(p.x, 0.0, p.z).normalize_or_zero();
            let outward = way.dot(out);
            if self.wood.open && outward < -0.25 {
                way = (way + out * (0.15 - outward)).normalize();
            }
            // None hangs: it would be the first a gardener takes.
            if way.y < -0.1 {
                way = Vec3::new(way.x, 0.05 + self.rng.range(0.0, 0.15), way.z).normalize();
            }
            let long = (limb * share * (1.0 - 0.35 * t)).min(self.egg.room(p, way) * 0.86) * self.rng.range(0.8, 1.05);
            if long < leaf * 0.8 {
                continue;
            }
            let branch = self.lay(p, way, long, Part::Branch, 0.25, Some((on, t)));
            self.shoots(branch, 0.18);
        }
        self.shoots(on, 0.62);
    }

    /// Leaves at the buds of every shoot, and out along the branches, `size.leaves` in all or nearly.
    fn hang_leaves(&mut self) -> Vec<LeafPlace> {
        let bears = |s: &Stem| -> f32 {
            match s.part {
                Part::Trunk | Part::Limb => 0.0,
                Part::Branch => 0.55,
                Part::Shoot => 1.0,
            }
        };
        let gap = self.stems.iter().map(|s| s.long * bears(s)).sum::<f32>() / self.size.leaves.max(1) as f32;
        let mut out = Vec::new();
        for on in 0..self.stems.len() {
            let (part, long) = (self.stems[on].part, self.stems[on].long);
            let (from, more) = match part {
                Part::Trunk | Part::Limb => continue,
                Part::Branch => (0.45, 1.0),
                Part::Shoot => (0.12, 1.1),
            };
            let n = ((long * (1.0 - from) / gap * more).round() as u32).max(3);
            let first = self.rng.range(0.0, TAU);
            for j in 0..n {
                let t = (from + (1.0 - from) * (j as f32 + 0.7) / n as f32).min(1.0);
                let (foot, along) = self.stems[on].at(t);
                // Toward the tip they close up round the bud, and their weight pulls all of them down a little.
                let angle = self.rng.range(42.0, 72.0).to_radians() * (1.0 - 0.35 * t);
                let way = (lean(along, angle, first + self.wood.buds.round(j)) - Vec3::Y * 0.22).normalize();
                let young = if part == Part::Shoot { 1.0 - 0.25 * (t - 0.7).max(0.0) / 0.3 } else { 0.9 };
                out.push(LeafPlace { foot, way, size: self.rng.range(0.75, 1.15) * young, on });
            }
            self.stems[on].leaves = n;
        }
        out
    }

    /// How thick every stem is, from what it feeds.
    fn thickness(&mut self) {
        // The wood itself costs something too, so that a bare tip is a thin one and none is nothing.
        const WOOD: f32 = 6.0;
        const TIP: f32 = 1.2;
        let own: Vec<f32> = self.stems.iter().map(|s| s.leaves as f32 + s.long * WOOD).collect();
        let mut feeds: Vec<f32> = own.iter().map(|o| o + TIP).collect();
        let mut carries: Vec<Vec<(f32, usize)>> = vec![Vec::new(); self.stems.len()];
        // Each stands on one before it, so from the last to the first everything it carries is known.
        for i in (1..self.stems.len()).rev() {
            if let Some((on, t)) = self.stems[i].on {
                feeds[on] += feeds[i];
                carries[on].push((t, i));
            }
        }
        let share = self.size.foot * self.size.foot / feeds[0];
        for (i, s) in self.stems.iter_mut().enumerate() {
            let last = (s.line.len() - 1) as f32;
            s.thick = (0..s.line.len())
                .map(|n| {
                    let t = n as f32 / last;
                    let beyond: f32 = carries[i].iter().filter(|c| c.0 > t).map(|c| feeds[c.1]).sum();
                    ((own[i] * (1.0 - t) + TIP + beyond) * share).sqrt()
                })
                .collect();
        }
    }
}

/// The tree of the kind `wood`, grown to `size`: the same one for the same `seed`.
pub fn grow(wood: &Wood, size: Size, seed: u32) -> Limbs {
    let low = size.tall * (wood.bare + LEAVES_OVER_THE_FORK);
    let egg = Egg { middle: (low + size.tall) * 0.5, half_tall: (size.tall - low) * 0.5 - size.leaf * 0.3, half_wide: size.wide * 0.5 - size.leaf * 0.45 };
    let mut g = Growing { wood, size, egg, apart: size.leaf * 1.05, rng: Rng::new(seed as u64), stems: Vec::new() };
    let first = size.tall * wood.bare;
    let trunk = if wood.open { first + size.tall * 0.1 } else { size.tall * 0.93 };
    let canes = wood.bare == 0.0;
    if !canes {
        let way = Vec3::new(g.rng.range(-0.05, 0.05), 1.0, g.rng.range(-0.05, 0.05)).normalize();
        g.lay(Vec3::ZERO, way, trunk, Part::Trunk, 0.3, None);
    }

    let (round, count) = (g.rng.range(0.0, TAU), wood.limbs.max(1));
    let mut limbs = Vec::new();
    for k in 0..count {
        let u = k as f32 / (count - 1).max(1) as f32;
        if canes {
            // Out of the soil evenly over a small round, and the farther out the more it leans.
            let (out, side) = (((k as f32 + 0.5) / count as f32).sqrt(), round + wood.buds.round(k));
            let p = lean(Vec3::Y, FRAC_PI_2, side) * (size.wide * 0.09 * out);
            let way = lean(Vec3::Y, wood.limb_deg.to_radians() * (0.35 + 0.75 * out) * g.rng.range(0.9, 1.1), side);
            let long = g.egg.room(p, (way + Vec3::Y * 0.3).normalize()) * g.rng.range(0.8, 0.98);
            let cane = g.lay(p, way, long, Part::Limb, 0.3, None);
            limbs.push(cane);
            g.branches(cane, 0.45);
            continue;
        }
        let (t, way, reach, up, share) = if wood.open {
            // Evenly round the middle, and not each beside the last.
            let t = (first + (trunk - first) * u * 0.94) / trunk;
            let step = if count % 2 == 1 { 2.0 } else { 1.0 };
            let angle = wood.limb_deg.to_radians() * g.rng.range(0.88, 1.1);
            let way = lean(Vec3::Y, angle, round + k as f32 * step * TAU / count as f32 + g.rng.range(-0.2, 0.2));
            (t, way, 0.6, 0.8, 0.62)
        } else {
            let t = (first + (size.tall * 0.88 - first) * u) / trunk;
            let way = lean(g.stems[0].at(t).1, wood.limb_deg.to_radians() * (1.0 - 0.25 * u), round + wood.buds.round(k));
            (t, way, 0.15, 0.35, 0.6)
        };
        let p = g.stems[0].at(t).0;
        let full = if wood.open { g.rng.range(0.86, 0.98) } else { g.rng.range(0.8, 0.9) };
        let long = g.egg.room(p, (way + Vec3::Y * reach).normalize()) * full;
        if long > size.leaf {
            let limb = g.lay(p, way, long, Part::Limb, up, Some((0, t)));
            limbs.push(limb);
            g.branches(limb, share);
        }
    }
    if !wood.open && !canes {
        g.shoots(0, 0.72);
    }
    for k in 0..wood.sprouts as usize {
        let Some(&on) = limbs.get(k % limbs.len().max(1)) else { break };
        let t = g.rng.range(0.2, 0.6);
        let way = Vec3::new(g.rng.range(-0.08, 0.08), 1.0, g.rng.range(-0.08, 0.08)).normalize();
        let long = size.tall * g.rng.range(0.2, 0.34);
        let p = g.stems[on].at(t).0;
        g.lay(p, way, long, Part::Branch, 0.2, Some((on, t)));
    }
    for k in 0..wood.suckers {
        let q = round + 1.0 + wood.buds.round(k);
        let out = Vec3::new(cos(q), 0.0, sin(q));
        let p = out * (size.foot * g.rng.range(1.6, 3.0));
        let long = size.tall * g.rng.range(0.2, 0.4);
        g.lay(p, (Vec3::Y + out * 0.12).normalize(), long, Part::Branch, 0.2, None);
    }
    let leaves = g.hang_leaves();
    g.thickness();

    let mut cuts = Vec::new();
    if canes {
        return Limbs { stems: g.stems, leaves, cuts };
    }
    if let (true, Some(&top)) = (wood.open, limbs.last()) {
        let thick = g.stems[top].thick[0] * 0.8;
        let trunk = &mut g.stems[0];
        let (at, way) = trunk.at(1.0);
        *trunk.thick.last_mut().expect("a trunk") = thick;
        cuts.push(Cut { at, way, thick, out: 0.0 });
    }
    for i in 0..wood.cuts {
        let t = first * (0.45 + 0.5 * (i as f32 + 0.5) / wood.cuts as f32) / trunk;
        let (at, along) = g.stems[0].at(t);
        let way = (lean(along, FRAC_PI_2, round + 2.0 + i as f32 * GOLDEN) + along * 0.35).normalize();
        cuts.push(Cut { at, way, thick: size.foot * g.rng.range(0.26, 0.4), out: g.stems[0].thick_at(t) });
    }
    Limbs { stems: g.stems, leaves, cuts }
}

#[cfg(test)]
#[path = "tree_wood_tests.rs"]
mod tests;
