//! NO FENCES BETWEEN HOMES (operator, 2026-12-31: "I can't hop fences. At this point they mostly just seem like a waste on a
//! ship where everyone is united in peaceful harmony."; docs/design/home-grid.md 13.1). Everybody walks through everybody's
//! garden and over their grass. What is a household's own is its HOUSE: the rooms under its roofs, the greenhouses
//! among them.
//!
//! Two sides read this file, so that nobody is stopped by something they cannot see:
//!
//! * THE SERVER asks [`Houses::inside`] whether a step into somebody's home is a step into their house
//!   (src/relay/handlers/move_check.rs), and lets everybody onto the rest of the plot.
//! * THE GAME opens the line between two places wherever both mark it by no more than a step ([`line_cuts`]: a kerb, a strip of
//!   flowers; a fence somebody put there stops you as it looks), and gives the houses round you their walls
//!   (`neighbours::walked_onto`) and their doors ([`house_doors`]), which open to you once you were let in.
//!
//! A house's place is the one of the design its plot was dealt, which is what strangers see there: what a person builds at home is
//! shown to those they let in (shown_home.rs).

use std::collections::BTreeMap;
use std::path::Path;

use glam::Vec3;

use crate::door_panels::PanelPlacement;
use crate::home_structure::{FloorSlab, HomeStructure, OpenSpan, ShellCut, ShellPart};
use crate::ship_structure::{along_edge, open_stretches, CorridorGeom, HomeDesign, ShipStructure};

/// Two edges nearer to each other than this lie on one line, metres.
const E: f32 = 1e-3;

/// A garden's edge as every home has it: a mowing strip of concrete, 3 cm proud of the ground.
fn strip(s: &OpenSpan) -> OpenSpan {
    OpenSpan { height: 0.03, material: 2, thickness: None, part: ShellPart::Fixed, ..s.clone() }
}

/// The same edge with a fence on it, of what its person picked (`home_variety::FENCE_CHOICE`).
fn fence(s: &OpenSpan) -> OpenSpan {
    OpenSpan { height: 0.9, material: 3, thickness: Some(0.06), part: ShellPart::Fence, ..s.clone() }
}

impl HomeStructure {
    /// Whether its person put a fence round their garden.
    pub fn is_fenced(&self) -> bool {
        self.open_shell.iter().any(|s| s.part == ShellPart::Fence)
    }

    /// Put a fence round the garden, or take it away: along every edge that is marked, so the gap stays where the front
    /// walk comes in, and the house, whose own walls stand there, gets none.
    pub fn put_fence(&mut self, fenced: bool) {
        for s in &mut self.open_shell {
            let marked = s.height > 0.0 && s.height <= crate::wall_collision::STEP_UP_M;
            if fenced && marked {
                *s = fence(s);
            } else if !fenced && s.part == ShellPart::Fence {
                *s = strip(s);
            }
        }
    }

    /// The roofs of the house: what has eaves, and the greenhouses' glass. A balcony is neither.
    pub fn house_roofs(&self) -> impl Iterator<Item = &FloorSlab> {
        self.floors.iter().filter(|s| s.roof_eaves.is_some() || s.greenhouse.is_some())
    }

    /// Whether (`x`, `z`), this home's own metres, is in its house and not in its garden. A home that is roofed over whole (a
    /// room off a corridor, a cabin) is a house to its edges, and so is one that has no roof at all.
    pub fn indoors(&self, x: f32, z: f32) -> bool {
        !self.open_roof || self.house_roofs().next().is_none() || self.house_roofs().any(|r| r.contains(x, z))
    }
}

/// Where the house stands on every home's plot of a ship, as dealt (home_variety.rs).
#[derive(Debug, Clone, Default)]
pub struct Houses {
    of: BTreeMap<String, ((f32, f32, f32), &'static HomeDesign)>,
}

impl Houses {
    /// Those on ship `ship_id`, `plots` its homes: each one's id, kind, origin and whether it is turned half round
    /// (`ship_structure::Plot`). The recipes are read from disk once.
    pub fn of<'a>(data_dir: &Path, ship_id: &str, plots: impl Iterator<Item = (&'a str, &'a str, (f32, f32, f32), bool)> + Clone) -> Houses {
        let looks = crate::home_variety::looks_of_plots(data_dir, ship_id, plots.clone().map(|(id, kind, ..)| (id, kind)));
        let stands = |(plot, kind, origin, turned): (&str, &str, (f32, f32, f32), bool)| {
            let (id, design) = crate::home_variety::design_of(kind, looks.get(plot))?;
            Some((plot.to_string(), (origin, if turned { HomeDesign::built_in_turned(id)? } else { design })))
        };
        Houses { of: plots.filter_map(stands).collect() }
    }

    /// Whether `p`, ship metres, is in the house on `plot` and not in its garden. A plot with no house anybody knows of is all
    /// house: nobody is let onto what cannot be told.
    pub fn inside(&self, plot: &str, p: Vec3) -> bool {
        self.of.get(plot).is_none_or(|(o, design)| design.body.indoors(p.x - o.0, p.z - o.2))
    }
}

/// A place with edges: what stands there, and where, ship metres.
pub(crate) type Place<'a> = (&'a HomeStructure, (f32, f32, f32));

/// Where the walk crosses from `a` to `b`, two places side by side on one deck (floors a step apart or nearer): the cuts in `a`'s
/// edges over every stretch of their common line that both leave open or mark by no more than a step
/// (`ship_structure::open_stretches`), from the floor to the lower of the two roofs.
pub(crate) fn line_cuts((mine, o): Place, (theirs, oo): Place) -> Vec<ShellCut> {
    let (w, d, ow, od) = (mine.width, mine.depth, theirs.width, theirs.depth);
    let mut out = Vec::new();
    // Most places are nowhere near this one, whatever line their edges lie on.
    if (oo.1 - o.1).abs() > crate::wall_collision::STEP_UP_M + E || oo.0 > o.0 + w + E || oo.0 + ow < o.0 - E || oo.2 > o.2 + d + E || oo.2 + od < o.2 - E {
        return out;
    }
    let facing = [
        (0usize, 2usize, (o.2 - (oo.2 + od)).abs() < E),
        (2, 0, (o.2 + d - oo.2).abs() < E),
        (1, 3, (o.0 + w - oo.0).abs() < E),
        (3, 1, (o.0 - (oo.0 + ow)).abs() < E),
    ];
    let height = (o.1 + mine.height).min(oo.1 + theirs.height) - o.1;
    for (ei, ej, _) in facing.into_iter().filter(|f| f.2) {
        let beyond = open_stretches(theirs, oo, ej);
        for (a0, a1) in open_stretches(mine, o, ei) {
            for &(b0, b1) in &beyond {
                let (lo, hi) = (a0.max(b0), a1.min(b1));
                if hi - lo > E {
                    out.push(ShellCut { edge: ei, at: along_edge(ei, (w, d), o, lo, hi), width: hi - lo, base: 0.0, height });
                }
            }
        }
    }
    out
}

/// `to` as a place at `at` meets it: the same spot, counted the other way round the ring where that is nearer.
pub(crate) fn nearest_round(round_m: Option<f32>, at: (f32, f32, f32), to: (f32, f32, f32)) -> (f32, f32, f32) {
    let turns = round_m.map_or(0.0, |r| r * ((at.2 - to.2) / r).round());
    (to.0, to.1, to.2 + turns)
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

/// The doors of the houses round you, the home that is shown left out (it has all of its own, `ShownHome::panels`): those
/// from a house or a greenhouse out into the garden. Each opens for whoever comes home to it, and for this player where the
/// household let them in (`ShipStructure::open`). None on a ship whose homes do not stand round you, a
/// server's for one.
pub fn house_doors(ship: &ShipStructure) -> Vec<PanelPlacement> {
    if ship.stand.is_none() {
        return Vec::new();
    }
    let view = crate::neighbours::neighbour_view(ship);
    let shown = |plot: &str| ship.shown.as_ref().is_some_and(|s| s.plot == plot);
    let homes = view.neighbours.iter().filter(|n| n.garden_is_open() && !shown(&n.plot.id));
    homes
        .flat_map(|n| {
            let shut = !ship.open.plots.contains(&n.plot.id);
            outside_doors(&n.design.body).into_iter().map(move |p| PanelPlacement { others_only: shut, ..p }.moved(Vec3::from(n.plot.origin)))
        })
        .collect()
}

/// The doors of `body`'s house that lead outside, in its own metres: one side of each is under a roof and the other is not.
pub fn outside_doors(body: &HomeStructure) -> Vec<PanelPlacement> {
    const BESIDE_M: f32 = 0.4;
    let side = |p: &PanelPlacement, by: f32| {
        let q = p.center + p.rotation * Vec3::new(0.0, 0.0, by);
        body.indoors(q.x, q.z)
    };
    let on_the_ground = |p: &PanelPlacement| p.center.y < crate::wall_collision::STEP_UP_M;
    crate::door_panels::panel_placements(body).into_iter().filter(|p| !p.is_window && on_the_ground(p) && side(p, BESIDE_M) != side(p, -BESIDE_M)).collect()
}

#[cfg(test)]
#[path = "open_gardens_tests.rs"]
mod tests;
