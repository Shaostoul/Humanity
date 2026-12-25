//! FENCES THICKER THAN BOARDS (2026-12-23; docs/design/home-grid.md section 13.1): a clipped hedge and
//! a dry-stone wall, which a plot can be dealt, or a person can pick, for the edges of their plot.
//!
//! WHY. The homesteads' gardens lie side by side with a low fence between them, and from the street
//! those fences were what a person saw most of: long flat boards, in four colours. Country gardens are
//! parted by hedges and field walls as often as by boards.
//!
//! WHERE ONE STANDS. On the plot's own edges, where the design has a fence on an open edge
//! (`OpenSpan` whose part is `Fence`), in its place and at its height, centred on the line two
//! neighbours share. The fences inside a plot (the hens' run, a screen, a balcony's rail) are boards
//! whatever stands on the edge (`ShellPart::Screen`; a finish's `within` says which boards): half a
//! metre of hedge has no room there, and hens walk through one.
//!
//! WHAT IT IS MADE OF. Near: a hedge is a rounded, uneven body with seventy leaves a square
//! metre over it, each leaf two triangles, and each takes its own shade, because it reads its look's
//! patches (data/ship/looks.ron) at a place of its own. A dry-stone wall is its core, a plain body narrower
//! at the top than at the foot and a little inside its faces: its stones are laid over that one by one
//! round the eye (stone_wall.rs), since one home's are some ten thousand. Within a few steps a hedge's body is
//! covered the same way, leaf by leaf (hedge_leaves.rs). Far (`near` false): either one's
//! outline in a few faces.
//!
//! WHERE THE NEXT HOME'S HOUSE STANDS ON THE LINE there is none (BUG-788): a house and its warm glass
//! stand with their backs on their plot's edge, and the fence of the home behind runs on past them. Boards 6 cm thick
//! are hidden in such a wall; a hedge or a stone wall would stand a quarter of a metre deep in the room behind it, so it
//! ends where that wall begins (`Lines`).
//!
//! THE WALK is stopped at the edge's own line, as by any fence there (wall_collision.rs), which holds a
//! body 40 cm off it: past a hedge's face by 15 cm, so a person brushes the leaves and no more.
//!
//! The leaves are placed by a fixed count of numbers (`Chance`), so every computer lays the
//! same hedge.

use glam::{Vec2, Vec3};
use humanity_core::vertex::Vertex;
use serde::{Deserialize, Serialize};

use crate::hedge_leaves::Leaves;
use crate::home_exterior::{face, plain_face, smooth_face};
use crate::home_structure::{perimeter_pieces, HomeStructure, ShellCut, ShellGroup, ShellPart};
use crate::ship_structure::{ShipStructure, ShipZone};
use crate::stone_wall::LaidStones;

/// How a thick fence is built.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FenceForm {
    /// Shrubs clipped to one body.
    Hedge,
    /// Field stones laid without mortar.
    DryStone,
}

/// One thick fence: its name, how it is built, and how thick it is at its foot, metres.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FenceShape {
    pub id: String,
    pub form: FenceForm,
    pub thick_m: f32,
    /// A hedge's leaves, drawn one by one close by (hedge_leaves.rs).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leaves: Option<Leaves>,
    /// A dry-stone wall's stones, laid one by one near the eye (stone_wall.rs).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stones: Option<LaidStones>,
}

/// The thinnest and the thickest a `FenceShape` may be, metres. Over the thickest the walk, which is
/// stopped at the line, would be well inside it.
pub const THICK_M: (f32, f32) = (0.2, 0.7);

/// How far a hedge's leaves stand out of its body at most, metres.
const LEAF_OUT_M: f32 = 0.05;
/// How many leaves a square metre of hedge has.
const LEAVES_PER_M2: f32 = 70.0;
/// How far inside its faces a dry-stone wall's core is, metres: how deep the joints between its stones go.
pub(crate) const JOINT_M: f32 = 0.06;
/// How far under the wall's top its core ends, metres: under the lowest of the stones on edge there.
pub(crate) const TOP_M: f32 = 0.08;
/// How much of its foot's thickness a dry-stone wall has left at its top.
const BATTER: f32 = 0.72;

/// How far from an edge of its plot a wall stands on it, metres: a house's outer face is on the line, and a greenhouse's
/// frame a few centimetres in.
const ON_LINE_M: f32 = 0.3;

/// A stretch of one edge of a home's plot: which edge, from where along it, and to where (metres, the way a
/// `ShellCut` counts).
pub type Stretch = (usize, f32, f32);

pub(crate) type Mesh = (Vec<Vertex>, Vec<u32>);

/// Numbers from 0 to 1, the same ones on every computer: a counter through a 32-bit mixer.
pub(crate) struct Chance(pub(crate) u32);

impl Chance {
    pub(crate) fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9);
        let mut z = self.0;
        z = (z ^ (z >> 16)).wrapping_mul(0x21f0_aaad);
        z = (z ^ (z >> 15)).wrapping_mul(0x735a_2d97);
        ((z ^ (z >> 15)) >> 8) as f32 / 16_777_216.0
    }

    /// From `lo` to `hi`.
    pub(crate) fn within(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.next()
    }

    /// A direction, any.
    pub(crate) fn way(&mut self) -> Vec3 {
        Vec3::new(self.within(-1.0, 1.0), self.within(-1.0, 1.0), self.within(-1.0, 1.0)).try_normalize().unwrap_or(Vec3::Y)
    }

    /// Texture coordinates of a place of its own in the look's patches.
    pub(crate) fn shade(&mut self) -> [f32; 2] {
        [self.within(0.0, 90.0), self.within(0.0, 90.0)]
    }
}

/// What is at the end of a run of fence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// Nothing: a gate, or a wall of the house.
    Open,
    /// Another run, at a corner of the plot. The two cross there.
    Corner,
    /// The rest of the same fence, which another home stands (`each_once`).
    Joined,
}

/// One straight run of fence on a plot's edge: its start, the way it goes, how long it is, how tall, what
/// is at its start and its end, and its design's own colour.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Run {
    pub from: Vec3,
    pub along: Vec3,
    pub len: f32,
    pub height: f32,
    pub ends: (End, End),
    pub colour: [f32; 3],
}

impl Run {
    /// `t` along it, `s` across it, `y` up.
    pub fn at(&self, t: f32, s: f32, y: f32) -> Vec3 {
        self.from + self.along * t + self.across() * s + Vec3::Y * y
    }

    pub fn across(&self) -> Vec3 {
        Vec3::new(-self.along.z, 0.0, self.along.x)
    }

    /// How far `p` is from the nearest of its middle line, up to its height.
    pub fn distance(&self, p: Vec3) -> f32 {
        let t = (p - self.from).dot(self.along).clamp(0.0, self.len);
        (p - self.at(t, 0.0, (p.y - self.from.y).clamp(0.0, self.height))).length()
    }
}

/// A run of thick fence as it stands: what it is and the look it is drawn in. What is too fine for a home's own
/// meshes, a wall's stones or a hedge's leaves, is laid along these near the eye.
#[derive(Debug, Clone, PartialEq)]
pub struct FenceRun {
    pub run: Run,
    pub shape: FenceShape,
    pub look: String,
}

/// `runs` moved `by`: a home's own to where its plot is.
pub(crate) fn moved(runs: Vec<FenceRun>, by: Vec3) -> impl Iterator<Item = FenceRun> {
    runs.into_iter().map(move |f| FenceRun { run: Run { from: f.run.from + by, ..f.run }, ..f })
}

/// `runs` with each stretch of ground given to one of them: two neighbours each stand their fence on the
/// line they share, and where both are of one shape the second is left out.
pub fn each_once(runs: Vec<FenceRun>) -> Vec<FenceRun> {
    let mut kept: Vec<FenceRun> = Vec::new();
    for f in runs {
        let r = f.run;
        // The stretches of its line that are taken, as metres along it.
        let mut taken: Vec<(f32, f32)> = kept
            .iter()
            .filter(|k| k.shape == f.shape && k.run.along.dot(r.along).abs() > 0.99 && (k.run.from - r.from).dot(r.across()).abs() < 0.05 && (k.run.from.y - r.from.y).abs() < 0.05)
            .map(|k| {
                let a = (k.run.from - r.from).dot(r.along);
                let b = a + k.run.len * k.run.along.dot(r.along);
                (a.min(b), a.max(b))
            })
            .filter(|(a, b)| *a < r.len - 0.05 && *b > 0.05)
            .collect();
        taken.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (mut from, mut end) = (0.0, r.ends.0);
        for (a, b) in taken.into_iter().chain([(r.len, r.len)]) {
            if a > from + 0.05 {
                let to = if a < r.len { End::Joined } else { r.ends.1 };
                kept.push(FenceRun { run: Run { from: r.at(from, 0.0, 0.0), len: a.min(r.len) - from, ends: (end, to), ..r }, shape: f.shape.clone(), look: f.look.clone() });
            }
            if b > from {
                (from, end) = (b, End::Joined);
            }
        }
    }
    kept
}

/// The homes whose walls stand on the lines between plots, each at its place: what a thick fence must leave out.
pub(crate) struct Lines<'a> {
    /// Where each home's plot begins, ship metres (x, z), and the home on it as it stands.
    homes: Vec<((f32, f32), &'a HomeStructure)>,
}

impl<'a> Lines<'a> {
    /// Every home of `ship`, those drawn as copies too: which homes stand as themselves changes as you walk.
    pub(crate) fn of(ship: &'a ShipStructure) -> Lines<'a> {
        let at = |o: (f32, f32, f32)| (o.0, o.2);
        let own = own_home(ship).map(|z| (at(z.origin), &z.body));
        let theirs = crate::neighbours::designs_as_they_stand(ship).into_iter().map(|(p, d)| (at(p.origin), &d.body));
        Lines { homes: own.into_iter().chain(theirs).collect() }
    }

    /// The stretches of the edges of `body`, whose plot begins at `origin`, where a wall of another home stands.
    pub(crate) fn taken(&self, origin: (f32, f32, f32), body: &HomeStructure) -> Vec<Stretch> {
        let mut out = Vec::new();
        for (at, other) in &self.homes {
            let off = Vec3::new(at.0 - origin.0, 0.0, at.1 - origin.2);
            // Only a plot that touches this one: every line is asked about a handful of the ship's homes.
            if off.x.abs() > body.width.max(other.width) + 0.1 || off.z.abs() > body.depth.max(other.depth) + 0.1 {
                continue;
            }
            for (edge, from, to) in other.walls_on_edges() {
                // The other side of one line is the opposite edge, which runs the other way.
                let mine = (edge + 2) % 4;
                let ((corner, along, len), (theirs, way, _)) = (body.edge(mine), other.edge(edge));
                let to_it = theirs + off - corner;
                if (to_it - along * to_it.dot(along)).length() > 0.01 || way.dot(along) > -0.99 {
                    continue;
                }
                let start = to_it.dot(along);
                let (a, b) = ((start - to).max(0.0), (start - from).min(len));
                if b > a {
                    out.push((mine, a, b));
                }
            }
        }
        out
    }
}

/// The player's own home, when it stands on a plot.
fn own_home(ship: &ShipStructure) -> Option<&ShipZone> {
    ship.home_plot().and_then(|_| ship.zones.get(ship.home_zone_index()))
}

/// Where the walls of the player's own home stand on its plot's edges: what a neighbour's thick fence goes by, and so
/// what the neighbours' view is held against (`neighbours::NeighbourKey`). Nothing while no home of theirs stands.
pub(crate) fn own_walls(ship: &ShipStructure) -> impl Iterator<Item = Stretch> + '_ {
    own_home(ship).into_iter().flat_map(|z| z.body.walls_on_edges())
}

impl HomeStructure {
    /// Edge `ei` of this body's box: the corner it starts at, the way it runs, and its length.
    fn edge(&self, ei: usize) -> (Vec3, Vec3, f32) {
        let (w, d) = (self.width.max(1.0), self.depth.max(1.0));
        let corners = [Vec3::ZERO, Vec3::new(w, 0.0, 0.0), Vec3::new(w, 0.0, d), Vec3::new(0.0, 0.0, d)];
        let len = if ei % 2 == 0 { w } else { d };
        (corners[ei], (corners[(ei + 1) % 4] - corners[ei]) / len, len)
    }

    /// Where a wall of this body stands on an edge of its plot: its shell where that is not open, and every wall of a room
    /// or a greenhouse along the line, from the ground and taller than a fence.
    pub(crate) fn walls_on_edges(&self) -> impl Iterator<Item = Stretch> + '_ {
        let (w, d) = (self.width.max(1.0), self.depth.max(1.0));
        (0..4).flat_map(move |ei| {
            let (corner, along, len) = self.edge(ei);
            let shell = perimeter_pieces(&self.open_shell, w, d, ei, len).into_iter().filter(|p| p.2.is_none()).map(move |(from, to, _)| (ei, from, to));
            let rooms = self.walls.iter().filter(|w| !matches!(w.part, ShellPart::Fence | ShellPart::Screen) && w.base < 0.5 && w.height > 1.5).filter_map(move |w| {
                let [a, b] = [w.a, w.b].map(|(x, z)| Vec3::new(x, 0.0, z) - corner);
                let on_it = |p: Vec3| (p - along * p.dot(along)).length() < ON_LINE_M;
                let (from, to) = (a.dot(along).min(b.dot(along)), a.dot(along).max(b.dot(along)));
                // A greenhouse's last post stands a few centimetres short of the plot's corner: no fence fits between.
                let (from, to) = (if from < ON_LINE_M { 0.0 } else { from }, if to > len - ON_LINE_M { len } else { to });
                (on_it(a) && on_it(b) && to - from > 2.0 * ON_LINE_M).then_some((ei, from, to))
            });
            shell.chain(rooms)
        })
    }

    /// The fences on this body's edges as `shape`, in the body's own metres, one group; empty for a body
    /// with none. Drawn in place of the `Fence` pieces of its shell (`bake_shell`). `cuts` are the gaps
    /// something passes through, as the shell's are; `walled`: where the next home's house stands on the line
    /// (`Lines::taken`); `near`: a hedge with its leaves and a wall's core, which its stones are laid over, else the
    /// outline.
    pub fn bake_fence(&self, shape: &FenceShape, cuts: &[ShellCut], walled: &[Stretch], near: bool) -> Vec<ShellGroup> {
        let runs = self.edge_fences(shape.thick_m, cuts, walled);
        let Some(first) = runs.first() else { return Vec::new() };
        let mut mesh = Mesh::default();
        let mut chance = Chance(1);
        for run in &runs {
            match shape.form {
                FenceForm::Hedge => hedge(&mut mesh, run, shape.thick_m, near.then_some(&mut chance)),
                FenceForm::DryStone if near && shape.stones.is_some() => core(&mut mesh, run, shape.thick_m),
                FenceForm::DryStone => tapered(&mut mesh, run, run.height, |y| stone_half(shape.thick_m, y / run.height)),
            }
        }
        vec![ShellGroup { part: ShellPart::Fence, vertices: mesh.0, indices: mesh.1, colour: first.colour, floor: None }]
    }

    /// The thick fences on this body's edges as `shape`, in `look`, less the `cuts` and what is `walled`, in the body's own metres:
    /// what is laid along them near the eye goes by these. Empty for a shape with nothing laid along it.
    pub fn fence_runs(&self, shape: &FenceShape, look: &str, cuts: &[ShellCut], walled: &[Stretch]) -> Vec<FenceRun> {
        if shape.stones.is_none() && shape.leaves.is_none() {
            return Vec::new();
        }
        self.edge_fences(shape.thick_m, cuts, walled).into_iter().map(|run| FenceRun { run, shape: shape.clone(), look: look.to_string() }).collect()
    }

    /// The runs of fence on this body's edges, less the `cuts` and what is `walled`. Where two meet at a corner of the plot
    /// each goes on past it by half of `thick`, so that they close it.
    fn edge_fences(&self, thick: f32, cuts: &[ShellCut], walled: &[Stretch]) -> Vec<Run> {
        let (w, d) = (self.width.max(1.0), self.depth.max(1.0));
        let mut runs: Vec<Run> = Vec::new();
        for ei in 0..4 {
            let (corner, along, len) = self.edge(ei);
            for (s, e, span) in perimeter_pieces(&self.open_shell, w, d, ei, len) {
                let Some(sp) = span.filter(|sp| sp.part == ShellPart::Fence && sp.height > 1e-3) else { continue };
                // A cut over the whole piece is the walk's join to a zone open there too, no gap (as in
                // `HomeStructure::wall_groups`).
                let mut gaps: Vec<(f32, f32)> = cuts
                    .iter()
                    .filter(|c| c.edge == ei && c.base < sp.height && c.at < e - 1e-3 && c.at + c.width > s + 1e-3)
                    .filter(|c| c.at > s + 1e-3 || c.at + c.width < e - 1e-3)
                    .map(|c| (c.at, c.at + c.width))
                    .chain(walled.iter().filter(|(edge, a, b)| *edge == ei && *a < e - 1e-3 && *b > s + 1e-3).map(|(_, a, b)| (*a, *b)))
                    .map(|(a, b)| (a.max(s), b.min(e)))
                    .collect();
                gaps.sort_by(|a, b| a.0.total_cmp(&b.0));
                gaps.push((e, e));
                let c = Self::material_color(sp.material);
                let mut from = s;
                for (a, b) in gaps {
                    if a > from + 0.05 {
                        runs.push(Run { from: corner + along * from, along, len: a - from, height: sp.height, ends: (End::Open, End::Open), colour: [c[0], c[1], c[2]] });
                    }
                    from = from.max(b);
                }
            }
        }
        let ends: Vec<(Vec3, Vec3)> = runs.iter().flat_map(|r| [(r.from, r.along), (r.from + r.along * r.len, r.along)]).collect();
        let turns = |p: Vec3, along: Vec3| ends.iter().any(|(q, way)| (p - *q).length() < 0.01 && way.dot(along).abs() < 0.1);
        for r in &mut runs {
            let (start, end) = (turns(r.from, r.along), turns(r.from + r.along * r.len, r.along));
            if start {
                r.from -= r.along * (thick * 0.5);
                r.len += thick * 0.5;
                r.ends.0 = End::Corner;
            }
            if end {
                r.len += thick * 0.5;
                r.ends.1 = End::Corner;
            }
        }
        runs
    }
}

/// A clipped hedge's outline across, from one foot over the top to the other: a little narrower as it
/// rises, so that light reaches its foot, and rounded over.
pub(crate) struct Outline {
    /// How far across from its middle line, and how high.
    pub(crate) points: Vec<(f32, f32)>,
    /// The way it faces at each point: across, and up.
    pub(crate) normal: Vec<Vec2>,
    /// How far each point is from the first foot, metres along the outline.
    pub(crate) up: Vec<f32>,
}

impl Outline {
    pub(crate) fn of(thick: f32, h: f32) -> Outline {
        let half = thick * 0.5;
        let side = [(1.0, 0.0), (0.94, h - 0.14), (0.7, h - 0.04)];
        let points: Vec<(f32, f32)> = side.iter().map(|(s, y)| (-s * half, *y)).chain([(0.0, h)]).chain(side.iter().rev().map(|(s, y)| (s * half, *y))).collect();
        let last = points.len() - 1;
        let out = |k: usize| {
            let ((s0, y0), (s1, y1)) = (points[k], points[k + 1]);
            Vec2::new(y0 - y1, s1 - s0).normalize_or_zero()
        };
        let normal = (0..=last).map(|k| (out(k.saturating_sub(1)) + out(k.min(last - 1))).normalize_or_zero()).collect();
        let mut up = vec![0.0];
        for k in 0..last {
            up.push(up[k] + Vec2::new(points[k + 1].0 - points[k].0, points[k + 1].1 - points[k].1).length());
        }
        Outline { points, normal, up }
    }

    /// Its length, from foot to foot.
    pub(crate) fn length(&self) -> f32 {
        self.up[self.up.len() - 1]
    }

    /// The place `r` along it: across, up, and the way it faces there.
    pub(crate) fn spot(&self, r: f32) -> (f32, f32, Vec2) {
        let k = self.up.iter().rposition(|u| *u <= r).unwrap_or(0).min(self.points.len() - 2);
        let f = (r - self.up[k]) / (self.up[k + 1] - self.up[k]).max(1e-4);
        let ((s0, y0), (s1, y1)) = (self.points[k], self.points[k + 1]);
        (s0 + (s1 - s0) * f, y0 + (y1 - y0) * f, self.normal[k].lerp(self.normal[k + 1], f).normalize_or_zero())
    }
}

/// A clipped hedge along `run`: its body, and with `chance` the unevenness and the leaves of one near by.
fn hedge(mesh: &mut Mesh, run: &Run, thick: f32, chance: Option<&mut Chance>) {
    let line = Outline::of(thick, run.height);
    let (outline, up) = (&line.points, &line.up);
    let last = outline.len() - 1;
    let way = |n: Vec2| run.across() * n.x + Vec3::Y * n.y;
    let normal: Vec<Vec3> = line.normal.iter().map(|n| way(*n)).collect();
    let steps = if chance.is_some() { (run.len / 0.3).ceil().max(1.0) as usize } else { 1 };
    let mut chance = chance;
    let rows: Vec<Vec<Vec3>> = (0..=steps)
        .map(|i| {
            let t = run.len * i as f32 / steps as f32;
            let uneven = |c: &mut Chance| c.within(-0.03, 0.01);
            (0..=last).map(|k| run.at(t, outline[k].0, outline[k].1) + normal[k] * chance.as_deref_mut().filter(|_| k > 0 && k < last).map_or(0.0, uneven)).collect()
        })
        .collect();
    for (i, pair) in rows.windows(2).enumerate() {
        let (t0, t1) = (run.len * i as f32 / steps as f32, run.len * (i + 1) as f32 / steps as f32);
        for k in 0..last {
            let corners = [pair[0][k], pair[1][k], pair[1][k + 1], pair[0][k + 1]];
            smooth_face(mesh, corners, [[t0, up[k]], [t1, up[k]], [t1, up[k + 1]], [t0, up[k + 1]]], [normal[k], normal[k], normal[k + 1], normal[k + 1]]);
        }
    }
    // Its two ends, across from one side of the outline to the other.
    for (row, way) in [(&rows[0], -run.along), (&rows[steps], run.along)] {
        for k in 0..last / 2 {
            plain_face(mesh, [row[k], row[k + 1], row[last - k - 1], row[last - k]], way);
        }
    }
    let Some(chance) = chance else { return };
    // The leaves, each a flat lozenge as long as a hornbeam's (4 to 9 cm), turned any way but inward.
    for _ in 0..(up[last] * run.len * LEAVES_PER_M2) as usize {
        let (t, r) = (chance.within(0.0, run.len), chance.within(0.03, up[last] - 0.03));
        let (s, y, n) = line.spot(r);
        let n = way(n);
        let mid = run.at(t, s, y) + n * chance.within(0.0, LEAF_OUT_M - 0.02);
        let faces = (n + chance.way() * 0.7).normalize_or_zero();
        let long = faces.cross(chance.way()).try_normalize().unwrap_or(run.along);
        let wide = faces.cross(long);
        let (l, w) = (chance.within(0.025, 0.042), chance.within(0.014, 0.022));
        face(mesh, [mid - long * l, mid + wide * w, mid + long * l, mid - wide * w], [chance.shade(); 4], faces);
    }
}

/// How far a dry-stone wall `thick` at its foot stands from its middle line, `up` its height (0 its foot, 1
/// its top).
pub(crate) fn stone_half(thick: f32, up: f32) -> f32 {
    thick * 0.5 * (1.0 + (BATTER - 1.0) * up)
}

/// A plain body along `run`, `height` tall, `half` its half thickness at a height: its two sides, its
/// top and its ends.
fn tapered(mesh: &mut Mesh, run: &Run, height: f32, half: impl Fn(f32) -> f32) {
    let (foot, top) = (half(0.0), half(height));
    let at = |t: f32, s: f32, y: f32| run.at(t, s, y);
    for side in [-1.0f32, 1.0] {
        plain_face(mesh, [at(0.0, side * foot, 0.0), at(run.len, side * foot, 0.0), at(run.len, side * top, height), at(0.0, side * top, height)], run.across() * side);
    }
    plain_face(mesh, [at(0.0, -top, height), at(run.len, -top, height), at(run.len, top, height), at(0.0, top, height)], Vec3::Y);
    for (t, way) in [(0.0, -run.along), (run.len, run.along)] {
        plain_face(mesh, [at(t, -foot, 0.0), at(t, foot, 0.0), at(t, top, height), at(t, -top, height)], way);
    }
}

/// What a dry-stone wall `thick` at its foot has inside its stones: a plain body, as deep in as the joints go
/// and ending under the stones on edge along its top.
fn core(mesh: &mut Mesh, run: &Run, thick: f32) {
    let inner = Run { from: run.at(JOINT_M, 0.0, 0.0), len: run.len - 2.0 * JOINT_M, ..*run };
    tapered(mesh, &inner, run.height - TOP_M, |y| stone_half(thick, y / run.height) - JOINT_M);
}

#[cfg(test)]
#[path = "home_fence_tests.rs"]
mod tests;
