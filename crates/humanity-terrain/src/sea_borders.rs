//! WHERE TWO PIECES OF THE SEA MEET (2026-12-23, BUG-727). The sea is drawn as patches of [`PATCH_TESS`] steps a
//! side, small ones near the eye and larger ones farther off. Where a small one lies beside a larger one, it had
//! points on their common edge that the larger one has not: each stood on its wave, the larger one's edge went
//! straight past it, and the ground or the sky showed through between them.
//!
//! So every drawn patch is told which of its neighbours are coarser and by how many levels ([`borders`]):
//!
//! - its triangles then use only those points of that edge which the neighbour has too ([`triangles`], one list
//!   for each way three edges can be), so the two share every point and there is nothing to open;
//! - a point on the border lets through the waves that the coarsest patch at it lets through
//!   (00-bindings-vertex.wgsl `sea_cell_m`: how far apart a patch's points are decides which waves it can carry),
//!   so both patches put the point at the same height.
//!
//! Nobody has to guess from the distance where the levels change. (Until then a finer patch moved its points
//! onto the coarser one's edge where the choice of patches was expected to change over. Over open sea there are more
//! patches to draw than the limit allows, so it changed over nearer than that, and nothing met.)

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use crate::planet_chunks::{root_face_corners, PatchId, PATCH_TESS};

/// How many levels coarser a neighbour can be and still have only points that the finer patch has (it has 2^4
/// steps a side).
pub const MOST_LEVELS: u8 = 4;

/// How many different lists of triangles there are: each of three edges 0 to [`MOST_LEVELS`] levels.
pub const LISTS: usize = 125;

/// How many points a patch has.
pub const POINTS: usize = ((PATCH_TESS + 1) * (PATCH_TESS + 2) / 2) as usize;

/// A corner's place on a root face is counted in this many steps along each side: fine enough for level 24.
const STEPS: u32 = 1 << 24;

/// How a patch meets the others drawn this frame. Edge `k` lies opposite corner `k`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Borders {
    /// How many levels coarser the patch past each edge is, at most [`MOST_LEVELS`]; 0 for one as fine or finer.
    pub edges: [u8; 3],
    /// How many levels coarser the coarsest patch at each corner is.
    pub corners: [u8; 3],
}

impl Borders {
    /// The one number the vertex step is told: three bits an edge, then four a corner. A whole number an f32 holds.
    pub fn code(&self) -> f32 {
        let edges = self.edges.iter().rev().fold(0u32, |n, &e| n << 3 | u32::from(e.min(MOST_LEVELS)));
        let corners = self.corners.iter().rev().fold(0u32, |n, &c| n << 4 | u32::from(c.min(15)));
        (corners << 9 | edges) as f32
    }

    /// Which list of triangles it is drawn with, below [`LISTS`].
    pub fn list(&self) -> usize {
        self.edges.iter().rev().fold(0, |n, &e| n * (usize::from(MOST_LEVELS) + 1) + usize::from(e.min(MOST_LEVELS)))
    }
}

/// The edges a list is for.
pub fn list_edges(list: usize) -> [u8; 3] {
    let each = usize::from(MOST_LEVELS) + 1;
    [list % each, list / each % each, list / (each * each) % each].map(|e| e as u8)
}

fn point(r: u32, c: u32) -> u32 {
    r * (r + 1) / 2 + c
}

/// What the vertex step is told of a point: 0 inside the patch, 1 to 3 on edge 0 to 2, 4 to 6 at corner 0 to 2.
pub fn mark(r: u32, c: u32) -> u8 {
    let n = PATCH_TESS;
    match (r, c) {
        (0, _) => 4,
        _ if r == n && c == 0 => 5,
        _ if r == n && c == n => 6,
        _ if r == n => 1,
        _ if c == r => 2,
        (_, 0) => 3,
        _ => 0,
    }
}

/// The patch's triangles, where the patch past each edge is so many levels coarser: a point of the edge which that
/// one has not is left out, and its triangles go to the nearest point they share, of two the one nearer a corner
/// (at a corner two edges meet, and no triangle may be left between them that is all on one line).
pub fn triangles(edges: [u8; 3]) -> Vec<u32> {
    let shared = |i: u32, edge: usize| {
        let step = 1u32 << edges[edge].min(MOST_LEVELS);
        let down = |i: u32| (i + step.saturating_sub(1) / 2) / step * step;
        if i > PATCH_TESS / 2 { PATCH_TESS - down(PATCH_TESS - i) } else { down(i) }
    };
    let at = |r: u32, c: u32| match mark(r, c) {
        1 => point(r, shared(c, 0)),
        2 => {
            let r = shared(r, 1);
            point(r, r)
        }
        3 => point(shared(r, 2), 0),
        _ => point(r, c),
    };
    let mut out = Vec::with_capacity((PATCH_TESS * PATCH_TESS * 3) as usize);
    let mut face = |t: [u32; 3]| {
        if t[0] != t[1] && t[1] != t[2] && t[2] != t[0] {
            out.extend(t);
        }
    };
    for r in 0..PATCH_TESS {
        for c in 0..=r {
            face([at(r, c), at(r + 1, c), at(r + 1, c + 1)]);
        }
        for c in 0..r {
            face([at(r, c), at(r + 1, c + 1), at(r, c + 1)]);
        }
    }
    out
}

/// A place on a root face: its share of each of the face's corners, [`STEPS`] in all.
type Place = [u32; 3];

/// The corners of the 20 root faces, as numbers of the 12 points they are.
fn root_points() -> &'static [[u8; 3]; 20] {
    static POINTS: OnceLock<[[u8; 3]; 20]> = OnceLock::new();
    POINTS.get_or_init(|| {
        let mut seen = Vec::new();
        root_face_corners().map(|face| {
            face.map(|p| {
                let known = seen.iter().position(|&q: &glam::DVec3| q == p);
                known.unwrap_or_else(|| {
                    seen.push(p);
                    seen.len() - 1
                }) as u8
            })
        })
    })
}

/// A name for a place which every face that has it gives it: which root points it lies between, and how near each.
fn name(face: u8, p: Place) -> u64 {
    let points = root_points()[usize::from(face)];
    let mut parts = [0, 1, 2].map(|i| if p[i] == 0 { (15u8, 0u32) } else { (points[i], p[i]) });
    parts.sort_unstable();
    let [(a, wa), (b, wb), (c, _)] = parts;
    u64::from(a) << 60 | u64::from(b) << 56 | u64::from(c) << 52 | u64::from(wa) << 26 | u64::from(wb)
}

fn between(a: Place, b: Place) -> Place {
    [0, 1, 2].map(|i| (a[i] + b[i]) / 2)
}

/// The corners of a patch, in `planet_chunks::patch_corners`' order.
fn corners(id: &PatchId) -> [Place; 3] {
    let mut c = [[STEPS, 0, 0], [0, STEPS, 0], [0, 0, STEPS]];
    for level in 0..id.depth {
        let (m01, m12, m20) = (between(c[0], c[1]), between(c[1], c[2]), between(c[2], c[0]));
        c = match which_child(id, level) {
            0 => [c[0], m01, m20],
            1 => [c[1], m12, m01],
            2 => [c[2], m20, m12],
            _ => [m01, m12, m20],
        };
    }
    c
}

fn which_child(id: &PatchId, level: u8) -> usize {
    (id.path >> (2 * u32::from(level)) & 3) as usize
}

type Edge = (u64, u64);

fn edge_name(face: u8, a: Place, b: Place) -> Edge {
    let (a, b) = (name(face, a), name(face, b));
    (a.min(b), a.max(b))
}

/// How many levels coarser the drawn patch past an edge is: the edge of the larger one is the edge of one of the
/// patches this one was cut out of, as long as this one's edge lies on it. 0 where no coarser one is.
fn levels_past(id: &PatchId, edge: usize, corners: &[Place; 3], drawn: &HashSet<Edge>) -> u8 {
    let (mut a, mut b, mut edge) = (corners[(edge + 1) % 3], corners[(edge + 2) % 3], edge);
    for up in 1..=id.depth {
        let child = which_child(id, id.depth - up);
        if child == 3 || edge == 0 {
            // It is a cut through the larger patch, not an edge of it.
            return 0;
        }
        // A corner child's first corner is the larger patch's own; the edge goes on past its other end.
        let further = |end: Place, from: Place| [0, 1, 2].map(|i| 2 * end[i] - from[i]);
        if edge == 1 {
            a = further(a, b);
        } else {
            b = further(b, a);
        }
        edge = (child + edge) % 3;
        if drawn.contains(&edge_name(id.face, a, b)) {
            return up;
        }
    }
    0
}

/// How each of the patches drawn together meets the others, in their order, and the most levels between two
/// neighbours. More than [`MOST_LEVELS`] can only be while patches are still being built; such an edge stays open.
pub fn borders(drawn: &[PatchId]) -> (Vec<Borders>, u8) {
    let corners: Vec<[Place; 3]> = drawn.iter().map(corners).collect();
    let mut all = HashSet::with_capacity(drawn.len() * 3);
    for (id, c) in drawn.iter().zip(&corners) {
        all.extend((0..3).map(|k| edge_name(id.face, c[(k + 1) % 3], c[(k + 2) % 3])));
    }
    let past: Vec<[u8; 3]> = drawn.iter().zip(&corners).map(|(id, c)| [0, 1, 2].map(|k| levels_past(id, k, c, &all))).collect();
    // The coarsest level at each corner: that of the patches which have it for a corner, and of those in the middle of
    // whose edge it lies, which the finer ones beside them know.
    let mut coarsest: HashMap<u64, u8> = HashMap::with_capacity(drawn.len() * 2);
    for ((id, c), past) in drawn.iter().zip(&corners).zip(&past) {
        for k in 0..3 {
            let level = id.depth - past[(k + 1) % 3].max(past[(k + 2) % 3]);
            coarsest.entry(name(id.face, c[k])).and_modify(|l| *l = level.min(*l)).or_insert(level);
        }
    }
    let most = past.iter().flatten().copied().max().unwrap_or(0);
    let out = drawn.iter().zip(&corners).zip(past).map(|((id, c), past)| Borders {
        edges: past.map(|e| e.min(MOST_LEVELS)),
        corners: [0, 1, 2].map(|k| id.depth - coarsest[&name(id.face, c[k])]),
    });
    (out.collect(), most)
}

#[cfg(test)]
#[path = "sea_borders_tests.rs"]
mod tests;
