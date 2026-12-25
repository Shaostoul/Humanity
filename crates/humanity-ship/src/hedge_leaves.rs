//! A HEDGE CLOSE BY, LEAF BY LEAF (2026-12-24; docs/design/home-grid.md section 13.1).
//!
//! WHY. A hedge's own body (home_fence.rs) carries seventy leaves a square metre, which breaks it up from
//! across a garden. A step away it was a smooth green bolster with a few flat leaves on it: a clipped hedge
//! is a skin of small leaves over each other, hundreds to a square metre, with the dark of its inside
//! between them and no straight edge along its top.
//!
//! HOW. All the leaves of one home's hedges would be over a million triangles, and a street has many such
//! homes, so they are laid only near the eye: a few pieces two metres long, made once for each height a
//! hedge has, are drawn again and again along every hedge within reach (src/engine/hedges.rs). So what they
//! cost follows how much hedge is near you, never how many homes there are. A piece is two meshes: the
//! leaves in the hedge's own look, and what shows between them, a dark skin over the body with the leaves
//! that sit deep on it, in a look of its own (`Leaves::inside`). Two details: every leaf, folded along its
//! middle, and farther off fewer and larger ones.
//!
//! Which leaves a hedge has is a row of data/homes/finishes.ron (`fence_shapes`): a hedge of another plant
//! is another row.

use glam::Vec3;
use serde::{Deserialize, Serialize};

use crate::home_exterior::{face, plain_face, smooth_face};
use crate::home_fence::{Chance, End, FenceRun, FenceShape, Mesh, Outline, Run};

/// What a hedge's leaves are.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Leaves {
    /// How long its shortest and its longest leaves are, centimetres.
    pub long_cm: (f32, f32),
    /// How wide a leaf is for each unit of its length.
    pub wide: f32,
    /// How many leaves a square metre of hedge has, its deep ones too.
    pub per_m2: f32,
    /// The look (data/ship/looks.ron) of what shows between them.
    pub inside: String,
}

impl Leaves {
    /// What is wrong with these numbers, if anything: leaves no plant has, or more than can be drawn.
    pub fn wrong(&self) -> Option<String> {
        let (short, long) = self.long_cm;
        if !(short >= 1.0 && long >= short && long <= 15.0) {
            return Some(format!("long_cm must go from 1 to 15, the shorter first, not {:?}", self.long_cm));
        }
        if !(0.1..=1.0).contains(&self.wide) {
            return Some(format!("wide must be 0.1 to 1, not {}", self.wide));
        }
        if !(1.0..=4000.0).contains(&self.per_m2) {
            return Some(format!("per_m2 must be 1 to 4000, not {}", self.per_m2));
        }
        None
    }
}

/// How long a piece is, metres, before it is stretched a little to fit its run.
pub const PIECE_M: f32 = 2.0;
/// How many pieces there are of each height and detail, so that no two side by side are alike.
pub const KINDS: u32 = 3;
/// How far outside the body the dark skin lies, metres: past the body's own unevenness.
const SKIN_M: f32 = 0.015;
/// How far outside the body the outermost leaves sit, metres.
const OUT_M: f32 = 0.055;
/// How much farther out the clipped face stands where it stands out most, metres.
const LUMP_M: f32 = 0.02;
/// How many of its leaves sit deep, on the skin and as dark; none on its top, which stands in the light.
const DEEP: f32 = 0.25;

/// How finely a hedge's leaves are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Detail {
    /// Every leaf, folded along its middle and rounded to its tip.
    Each,
    /// Nine leaves in twenty, each over half as long again, so that they cover as much.
    Fewer,
}

/// The two meshes of a piece: its leaves, and the dark between them.
#[derive(Debug, Clone, Default)]
pub struct Piece {
    pub leaves: Mesh,
    pub inside: Mesh,
}

/// One piece as it is laid: its start on the hedge's middle line, the way its length goes, how much it is
/// stretched along it, and which of the `KINDS` it is; None is a hedge's end, facing back along its way.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Laid {
    pub at: Vec3,
    pub along: Vec3,
    pub stretch: f32,
    pub kind: Option<u32>,
}

/// The pieces along `run`: its length in twos as near as they fit, and an end wherever the hedge ends and does
/// not go on as another home's.
fn laid(run: Run) -> impl Iterator<Item = Laid> {
    let n = (run.len / PIECE_M).round().max(1.0);
    let long = run.len / n;
    // The first piece's kind goes by where the run starts, so that two hedges side by side differ.
    let first = (run.from.x + run.from.z * 3.0).abs() as u32;
    let ends = [(run.from, run.along, run.ends.0), (run.from + run.along * run.len, -run.along, run.ends.1)];
    (0..n as u32)
        .map(move |i| Laid { at: run.from + run.along * (long * i as f32), along: run.along, stretch: long / PIECE_M, kind: Some((first + i) % KINDS) })
        .chain(ends.into_iter().filter(|e| e.2 != End::Joined).map(|(at, along, _)| Laid { at, along, stretch: 1.0, kind: None }))
}

/// The pieces of the hedges among `fences` within `reach` metres of `eye`, each with its hedge and how far off
/// its face is. A line two neighbours share is one hedge in `fences` (home_fence.rs `each_once`).
pub fn laid_near(fences: &[FenceRun], eye: Vec3, reach: f32) -> Vec<(&FenceRun, Laid, f32)> {
    let mut out = Vec::new();
    for f in fences.iter().filter(|f| f.shape.leaves.is_some()) {
        let face = |r: Run| (r.distance(eye) - f.shape.thick_m * 0.5).max(0.0);
        if face(f.run) >= reach {
            continue;
        }
        for l in laid(f.run) {
            let long = l.kind.map_or(0.0, |_| PIECE_M * l.stretch);
            let d = face(Run { from: l.at, along: l.along, len: long, ..f.run });
            if d < reach {
                out.push((f, l, d));
            }
        }
    }
    out
}

/// Leaves of `leaves` at `detail`, over `area` square metres of hedge: `spot` picks each one's place on the
/// body, the way the hedge faces there, and how much it stands out (0 to 1).
fn grow(piece: &mut Piece, leaves: &Leaves, detail: Detail, area: f32, chance: &mut Chance, mut spot: impl FnMut(&mut Chance) -> (Vec3, Vec3, f32)) {
    // `top`: how many more leaves its top has than its sides, for each one there. Lit from straight above, a gap
    // up there shows the skin gray instead of dark (seen in the game, 2026-12-24).
    let (share, longer, top) = match detail {
        Detail::Each => (1.0, 1.0, 0.6),
        Detail::Fewer => (0.45, 1.6, 1.2),
    };
    for _ in 0..(area * leaves.per_m2 * share * (1.0 + top)) as usize {
        let (p, out, lump) = spot(chance);
        let up = out.y.max(0.0);
        if chance.next() * (1.0 + top) > 1.0 + top * up {
            continue;
        }
        let deep = chance.next() < DEEP * (1.0 - up);
        let off = if deep { chance.within(SKIN_M + 0.002, SKIN_M + 0.015) } else { chance.within(SKIN_M + 0.01, OUT_M) };
        let mid = p + out * (off + lump * LUMP_M);
        // A leaf holds its face out to the light, and up to it.
        let faces = (out + Vec3::Y * 0.45 + chance.way() * 0.6).try_normalize().unwrap_or(out);
        let long = faces.cross(chance.way()).try_normalize().unwrap_or(Vec3::X);
        let wide = faces.cross(long);
        // Half of its length and of its width.
        let l = chance.within(leaves.long_cm.0, leaves.long_cm.1) * 0.005 * longer;
        let w = l * leaves.wide;
        let shade = [chance.shade(); 4];
        let mesh = if deep { &mut piece.inside } else { &mut piece.leaves };
        let (stalk, tip) = (mid - long * l, mid + long * l);
        // Its two halves hang a little either side of its middle.
        let edge = |side: f32, t: f32, w: f32| mid + long * (l * t) + wide * (side * w) - faces * (w * 0.35);
        for side in [-1.0f32, 1.0] {
            match detail {
                Detail::Each => face(mesh, [stalk, edge(side, -0.3, w), edge(side, 0.35, w * 0.8), tip], shade, faces),
                Detail::Fewer => face(mesh, [stalk, edge(side, 0.0, w), tip, tip], shade, faces),
            }
        }
    }
}

/// Piece `kind` of a hedge of `shape` as tall as `height`: it lies along +x from the origin, `PIECE_M` long.
/// The same on every computer.
pub fn piece(shape: &FenceShape, leaves: &Leaves, height: f32, kind: u32, detail: Detail) -> Piece {
    let line = Outline::of(shape.thick_m, height);
    let last = line.points.len() - 1;
    let mut out = Piece::default();
    let mut chance = Chance(1 + kind);
    let normal: Vec<Vec3> = line.normal.iter().map(|n| Vec3::new(0.0, n.y, n.x)).collect();
    let skin = |t: f32, k: usize| Vec3::new(t, line.points[k].1, line.points[k].0) + normal[k] * SKIN_M;
    for k in 0..last {
        let (u, v) = (line.up[k], line.up[k + 1]);
        let corners = [skin(0.0, k), skin(PIECE_M, k), skin(PIECE_M, k + 1), skin(0.0, k + 1)];
        smooth_face(&mut out.inside, corners, [[0.0, u], [PIECE_M, u], [PIECE_M, v], [0.0, v]], [normal[k], normal[k], normal[k + 1], normal[k + 1]]);
    }
    // Where it was clipped less: a height every quarter of a metre along it and every seventh of the way
    // over it, even at both its ends so that any kind meets any other.
    const ALONG: usize = 8;
    const OVER: usize = 7;
    let lumps: [[f32; OVER + 1]; ALONG + 1] = std::array::from_fn(|i| std::array::from_fn(|_| if i == 0 || i == ALONG { 0.5 } else { chance.next() }));
    let lump = |t: f32, r: f32| {
        let (x, y) = (t / PIECE_M * ALONG as f32, r / line.length() * OVER as f32);
        let (i, j) = ((x as usize).min(ALONG - 1), (y as usize).min(OVER - 1));
        let (fx, fy) = (x - i as f32, y - j as f32);
        let row = |i: usize| lumps[i][j] + (lumps[i][j + 1] - lumps[i][j]) * fy;
        row(i) + (row(i + 1) - row(i)) * fx
    };
    grow(&mut out, leaves, detail, line.length() * PIECE_M, &mut chance, |c| {
        let (t, r) = (c.within(0.0, PIECE_M), c.within(0.0, line.length()));
        let (s, y, n) = line.spot(r);
        (Vec3::new(t, y, s), Vec3::new(0.0, n.y, n.x), lump(t, r))
    });
    out
}

/// The end of a hedge of `shape` as tall as `height`: it stands across the origin and faces -x.
pub fn end_piece(shape: &FenceShape, leaves: &Leaves, height: f32, detail: Detail) -> Piece {
    let line = Outline::of(shape.thick_m, height);
    let last = line.points.len() - 1;
    let mut out = Piece::default();
    let at = |k: usize| Vec3::new(-SKIN_M, line.points[k].1, line.points[k].0);
    for k in 0..last / 2 {
        plain_face(&mut out.inside, [at(k), at(k + 1), at(last - k - 1), at(last - k)], Vec3::NEG_X);
    }
    // A leaf's height by how much of the end lies under it: as many over each square metre of it.
    let half = shape.thick_m * 0.5;
    let area = 2.0 * (0..last / 2).map(|k| (line.points[k + 1].1 - line.points[k].1) * -(line.points[k].0 + line.points[k + 1].0) * 0.5).sum::<f32>();
    grow(&mut out, leaves, detail, area, &mut Chance(1 + KINDS), |c| {
        // Tried again until it lies inside the outline, twenty times at most.
        let mut p = Vec3::new(0.0, height * 0.5, 0.0);
        for _ in 0..20 {
            let (s, y) = (c.within(-half, half), c.within(0.0, height));
            let k = (0..last / 2).rposition(|k| line.points[k].1 <= y).unwrap_or(0);
            let ((s0, y0), (s1, y1)) = (line.points[k], line.points[k + 1]);
            if s.abs() <= -(s0 + (s1 - s0) * (y - y0) / (y1 - y0).max(1e-4)) {
                p = Vec3::new(0.0, y, s);
                break;
            }
        }
        (p, Vec3::NEG_X, 0.5)
    });
    out
}

#[cfg(test)]
#[path = "hedge_leaves_tests.rs"]
mod tests;
