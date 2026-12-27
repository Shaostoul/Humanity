//! PAINTINGS ON THE WALLS (2026-12-26, docs/design/home-grid.md section 13.7, "Murals"): where an outside wall is bare enough for one, and
//! which hangs there. What is painted is data/art/murals.ron, drawn by crates/humanity-art as the chalk on the streets is; the engine
//! (engine/wall_art.rs) puts the pictures on the walls.
//!
//! WHICH WALLS are worked out from the building's own (`HomeStructure::bare_walls`), as its flowers are (window_flowers.rs), so a new design
//! has its paintings too: a stretch of outside wall with nothing in it, nothing built against it, room to stand before it, and on the
//! building's own ground, or, for a home's back wall, before the garden behind.
//!
//! WHICH PAINTING hangs on which (`hang`) is dealt from a number, so everybody aboard sees the same ones and nothing is sent. The same one
//! hangs as far from itself as there are others to hang between, and a long wall takes a row of them.

use glam::Vec3;

use crate::home_exterior::FRAME_M;
use crate::home_fence::Chance;
use crate::home_structure::{HomeStructure, InteriorWall, ShellPart};
use crate::window_flowers::line;

/// How high over the ground a painting begins, and how much of the wall is left over it, metres.
const FOOT_M: f32 = 0.8;
const OVER_M: f32 = 0.2;
/// How far it keeps from a door's or a window's frame, a corner, and the next painting, metres.
const CLEAR_M: f32 = 0.2;
const BETWEEN_M: f32 = 0.7;
/// The least a bare stretch is wide and high for one, metres.
const LEAST_M: (f32, f32) = (1.8, 1.6);
/// How much smaller or larger than it was painted it may hang.
const SIZES: (f32, f32) = (0.5, 1.35);
/// How much of its place's height a painting must fill.
const FILLS: f32 = 0.6;
/// How many homes have one, of every one.
const HOMES: f32 = 0.45;

/// A bare piece of a building's outside wall.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BareWall {
    /// Its middle, on the wall's face.
    pub at: Vec3,
    /// To the right as somebody sees it who stands before it, and out from the wall toward them.
    pub right: Vec3,
    pub out: Vec3,
    pub wide: f32,
    pub high: f32,
}

/// A painting on its wall.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hung {
    /// Which of the paintings.
    pub which: usize,
    /// Its middle, on the wall's face.
    pub at: Vec3,
    pub right: Vec3,
    pub out: Vec3,
    /// How many times as large as it was painted.
    pub size: f32,
}

impl HomeStructure {
    /// The bare pieces of its outside walls on the ground floor, in its own metres.
    pub fn bare_walls(&self) -> Vec<BareWall> {
        const STEP_M: f32 = 0.1;
        let mut out = Vec::new();
        for (n, wall) in self.walls.iter().enumerate().filter(|(_, w)| w.part == ShellPart::Walls && w.base < 0.1) {
            let (a, along, len, half) = line(wall);
            let high = wall.height - FOOT_M - OVER_M;
            if len < LEAST_M.0 || high < LEAST_M.1 {
                continue;
            }
            // Only what stands within two metres of it can be in the way.
            let near = |p: Vec3, more: f32| {
                let off = Vec3::new(p.x - a.x, 0.0, p.z - a.z);
                let s = off.dot(along);
                s > -more && s < len + more && (off - along * s).length() < more
            };
            let others: Vec<&InteriorWall> = self
                .walls
                .iter()
                .enumerate()
                .filter(|(i, w)| {
                    let (from, way, long, _) = line(w);
                    let middle = (from + way * (0.5 * long)).with_y(0.0);
                    *i != n && near(middle, 0.5 * long + 2.0)
                })
                .map(|(_, w)| w)
                .collect();
            let things: Vec<Vec3> = self.structures.iter().filter(|s| s.pos.1 < 2.0).map(|s| Vec3::new(s.pos.0, 0.0, s.pos.2)).filter(|p| near(*p, 2.0)).collect();
            for side in [Vec3::new(-along.z, 0.0, along.x), Vec3::new(along.z, 0.0, -along.x)] {
                let bare = |s: f32| {
                    let p = a + along * s;
                    let before = |m: f32| p + side * (half + m);
                    // A home's back wall stands on its plot's edge, and the garden behind it looks at it.
                    let on_edge = if side.x > 0.5 { (before(0.0).x - self.width).abs() < 0.15 } else { side.x < -0.5 && before(0.0).x.abs() < 0.15 };
                    let opens = wall.openings.iter().any(|o| s > o.at - FRAME_M.0 - CLEAR_M && s < o.at + o.width + FRAME_M.0 + CLEAR_M);
                    let room = [0.05, 0.4, 0.8, 1.6].map(before);
                    !opens
                        && self.roofed(p - side * (half + 0.3))
                        && room.iter().all(|q| !self.roofed(*q) && (on_edge || self.on_its_ground(*q)))
                        && room[..3].iter().all(|q| !others.iter().any(|w| hides(w, *q)))
                        && !things.iter().any(|t| (*t - p).dot(side) > 0.0 && t.distance(p.with_y(0.0)) < 1.0)
                };
                // From one bare step to the last after it.
                let steps = (len / STEP_M) as usize;
                let mut from = None;
                for k in 0..=steps + 1 {
                    let s = k as f32 * STEP_M;
                    match (from, k <= steps && bare(s)) {
                        (None, true) => from = Some(s),
                        (Some(first), false) => {
                            from = None;
                            let (first, last) = (first + CLEAR_M, s - STEP_M - CLEAR_M);
                            if last - first >= LEAST_M.0 {
                                let at = a + along * ((first + last) * 0.5) + side * half + Vec3::Y * (FOOT_M + high * 0.5);
                                out.push(BareWall { at, right: Vec3::Y.cross(side), out: side, wide: last - first, high });
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        out
    }
}

/// Whether `wall` stands at `p`, and is high enough to hide some of a painting there.
fn hides(wall: &InteriorWall, p: Vec3) -> bool {
    let (a, along, len, half) = line(wall);
    let off = Vec3::new(p.x - a.x, 0.0, p.z - a.z);
    let s = off.dot(along);
    wall.base < 2.0 && wall.top() > FOOT_M + 0.1 && s > -half - 0.05 && s < len + half + 0.05 && (off - along * s).length() < half + 0.05
}

/// Which of the paintings, as large as `sizes` says (metres wide and high), hang on `walls`: a row of them on a long one, and none where
/// none fits.
pub fn hang(walls: &[BareWall], sizes: &[(f32, f32)], seed: u32) -> Vec<Hung> {
    let mut chance = Chance(seed);
    let mut out: Vec<Hung> = Vec::new();
    // The largest walls choose first.
    let mut order: Vec<usize> = (0..walls.len()).collect();
    order.sort_by(|a, b| walls[*b].wide.total_cmp(&walls[*a].wide).then(a.cmp(b)));
    for w in order.into_iter().map(|i| &walls[i]) {
        let first = out.len();
        let mut left = w.wide;
        loop {
            let on = w.at + w.right * ((w.wide - left) * 0.5);
            // Of those that fit, one whose like hangs farthest from here.
            let best = (0..sizes.len())
                .filter_map(|which| {
                    let (wide, high) = sizes[which];
                    let size = (left / wide).min(w.high / high).min(SIZES.1);
                    let fits = size >= SIZES.0 && size * high >= FILLS * w.high && size * wide >= LEAST_M.0 * 0.8;
                    let like = out.iter().filter(|h| h.which == which).map(|h| h.at.distance(on)).fold(1.0e4, f32::min);
                    fits.then_some((which, size, like + chance.next()))
                })
                .max_by(|a, b| a.2.total_cmp(&b.2));
            let Some((which, size, _)) = best else { break };
            out.push(Hung { which, at: w.at, right: w.right, out: w.out, size });
            left -= size * sizes[which].0 + BETWEEN_M;
        }
        // As much room before the first and after the last as between two.
        let taken: f32 = out[first..].iter().map(|h| h.size * sizes[h.which].0).sum();
        let gap = (w.wide - taken) / (out.len() - first + 1) as f32;
        let mut s = -0.5 * w.wide;
        for h in &mut out[first..] {
            let wide = h.size * sizes[h.which].0;
            h.at = w.at + w.right * (s + gap + 0.5 * wide);
            s += gap + wide;
        }
    }
    out
}

/// What a home has: one painting on one of its walls, or, as more than half of them, none.
pub fn hang_at_home(walls: &[BareWall], sizes: &[(f32, f32)], seed: u32) -> Option<Hung> {
    let mut chance = Chance(seed);
    if walls.is_empty() || chance.next() > HOMES {
        return None;
    }
    let wall = walls[(chance.next() * walls.len() as f32) as usize % walls.len()];
    // No more than the one, on a wall that would take a row.
    let hung = hang(&[wall], sizes, chance.0);
    let one = hung.get((chance.next() * hung.len() as f32) as usize)?;
    Some(Hung { at: wall.at, ..*one })
}

/// The one somebody chose for their home, `size_m` large as it was painted: in the middle of the wall where it hangs the largest. None where no
/// bare wall takes it even at half its size, which a page can say beforehand.
pub fn hang_picked(walls: &[BareWall], which: usize, size_m: (f32, f32)) -> Option<Hung> {
    let on = |w: &BareWall| (w.wide / size_m.0).min(w.high / size_m.1).min(SIZES.1);
    let (wall, size) = walls.iter().map(|w| (w, on(w))).filter(|(_, size)| *size >= SIZES.0).reduce(|a, b| if b.1 < a.1 { b } else { a })?;
    Some(Hung { which, at: wall.at, right: wall.right, out: wall.out, size })
}

/// A number to deal by, from the numbers of a place and the four weeks it hangs there.
pub fn seed(of: &[u64]) -> u32 {
    let all = of.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, v| v.to_le_bytes().iter().fold(h, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)));
    (all ^ (all >> 32)) as u32
}

#[cfg(test)]
#[path = "wall_paintings_tests.rs"]
mod tests;
