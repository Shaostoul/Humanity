//! NO FENCES BETWEEN HOMES (operator, 2026-12-31: "I can't hop fences. At this point they mostly just seem like a waste on a
//! ship where everyone is united in peaceful harmony."; docs/design/home-grid.md 17.6). Everybody walks through everybody's
//! garden and over their grass; the house is its household's (indoors.rs says where it stands). What marks a garden's edge is a strip in the
//! ground (data/homes/homestead.ron `open_shell`), and the walk crosses it (`neighbours::NeighbourView::garden_lines`).
//!
//! Here is what a person may do about that edge, a fence of their own ([`HomeStructure::put_fence`], the page Home), and the metre of
//! ground between the gardens and their street, which runs on from home to home ([`join_verges`]).

use crate::home_structure::{HomeStructure, OpenSpan, ShellPart};
use crate::ship_structure::CorridorGeom;

/// Two edges nearer to each other than this lie on one line, metres.
const E: f32 = 1e-3;

/// No fence round a garden is higher than this, metres. What is, is the hens': a fox climbs no 2 m of it.
const GARDEN_FENCE_M: f32 = 1.5;

/// A garden's edge as every home has it: a mowing strip of concrete, 3 cm proud of the ground.
fn strip(s: &OpenSpan) -> OpenSpan {
    OpenSpan { height: 0.03, material: 2, thickness: None, part: ShellPart::Fixed, ..s.clone() }
}

/// The same edge with a fence on it, of what its person picked (`home_variety::FENCE_CHOICE`).
fn fence(s: &OpenSpan) -> OpenSpan {
    OpenSpan { height: 0.9, material: 3, thickness: Some(0.06), part: ShellPart::Fence, ..s.clone() }
}

/// Whether `s` is an edge somebody put a fence on.
fn put_up(s: &OpenSpan) -> bool {
    s.part == ShellPart::Fence && s.height <= GARDEN_FENCE_M
}

impl HomeStructure {
    /// Whether it is open ground with lines in it and nothing more: a meadow, which the far pictures draw on the floor alone.
    pub fn nothing_stands(&self) -> bool {
        self.walls.is_empty() && self.floors.is_empty() && self.structures.is_empty() && self.open_shell.iter().all(|s| s.height <= 0.0)
    }

    /// Whether its person put a fence round their garden.
    pub fn is_fenced(&self) -> bool {
        self.open_shell.iter().any(put_up)
    }

    /// Put a fence round the garden, or take it away: along every edge that is marked, so the gap stays where the front
    /// walk comes in, and the house, whose own walls stand there, gets none.
    pub fn put_fence(&mut self, fenced: bool) {
        for s in &mut self.open_shell {
            let marked = s.height > 0.0 && s.height <= crate::wall_collision::STEP_UP_M;
            if fenced && marked {
                *s = fence(s);
            } else if !fenced && put_up(s) {
                *s = strip(s);
            }
        }
    }
}

/// Let the metre of ground between two gardens and their street run on from the one home to the next: each front walk's open
/// ground (`ship_structure::OpenGround`) is held at its two ends, and where the next one begins on the very line it ends at, a wall
/// nobody sees would stand across the way along the gardens.
pub(crate) fn join_verges(walks: &mut [&mut CorridorGeom], round_m: Option<f32>) {
    let on_one_line = |a: f32, b: f32| {
        let off = (a - b).abs();
        off < E || round_m.is_some_and(|r| (off - r).abs() < 0.01)
    };
    for i in 0..walks.len() {
        for k in 0..walks.len() {
            let (a, b) = (&*walks[i], &*walks[k]);
            let (Some(ga), Some(gb)) = (a.ground, b.ground) else { continue };
            let beside = i != k && a.axis == b.axis && a.start < b.end - E && b.start < a.end - E && (a.floor_y - b.floor_y).abs() <= crate::wall_collision::STEP_UP_M;
            if beside && on_one_line(ga.hi, gb.lo) {
                walks[i].ground.iter_mut().for_each(|g| g.held[1] = false);
                walks[k].ground.iter_mut().for_each(|g| g.held[0] = false);
            }
        }
    }
}

#[cfg(test)]
#[path = "garden_edge_tests.rs"]
mod tests;
