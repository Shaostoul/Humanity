//! THE PASTURE BELT'S FENCE (docs/design/ship-animals.md section 3, rung 3, 2026-12-23): posts, rails and gates
//! round every block of a ring's grass for its herds. How it is built is data/ship/pasture_fence.ron; where
//! it runs follows from the grid.
//!
//! A FENCE RUNS WHERE THE GRASS ENDS: along each side of a grass cell whose neighbour is not grass, or whose
//! neighbour is over a street. That one rule goes round the stairs, ramps and air shafts that stay in the belt, and
//! round any section a modder writes.
//!
//! IT IS PANELS, all alike but for the way they run: a plot's sides are 34 and 55 m, so there is one panel
//! that fits along the ring a whole number of times and one that fits round it, and a gate of each. The ring's panels
//! are listed once, in order round the ring, and those near the eye are found by looking the eye's own place up in the
//! list (`near`), so a ring's 13,000 cost nothing to have.

use crate::det_math;
use crate::ship_gen::{CellKind, GenRules, RingGrid};
use crate::street_lamps::Standing;
use glam::{DVec3, Vec3};
use humanity_core::vertex::Vertex;
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const PASTURE_FENCE_FILE: &str = "ship/pasture_fence.ron";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PastureFence {
    pub height_m: f32,
    pub post_every_m: f32,
    pub post_m: f32,
    /// How deep a rail is, up and down, and how thick.
    pub rail_m: (f32, f32),
    pub rails_m: Vec<f32>,
    pub inset_m: f32,
    pub look: String,
    pub gate_look: String,
    pub drawn_m: f32,
}

/// Which of the four panels one is. Its number is its place in `PastureFence::meshes`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Along,
    Round,
    GateAlong,
    GateRound,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Along, Kind::Round, Kind::GateAlong, Kind::GateRound];

    fn runs_along(self) -> bool {
        matches!(self, Kind::Along | Kind::GateAlong)
    }

    pub fn is_gate(self) -> bool {
        matches!(self, Kind::GateAlong | Kind::GateRound)
    }
}

/// One panel: where its middle stands, metres along the ring from its fore end and round the floor from its
/// lowest point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Panel {
    pub along: f64,
    pub round: f64,
    pub kind: Kind,
}

/// One ring's panels, in order round it.
#[derive(Debug, Clone, PartialEq)]
pub struct RingFence {
    pub panels: Vec<Panel>,
    radius_m: f64,
}

impl PastureFence {
    pub fn load(data_dir: &Path) -> Result<Self, String> {
        let path = data_dir.join(PASTURE_FENCE_FILE);
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_ron(&text)
    }

    pub fn from_ron(text: &str) -> Result<Self, String> {
        let f: PastureFence = ron::from_str(text).map_err(|e| format!("{PASTURE_FENCE_FILE}: {e}"))?;
        let (deep, thick) = f.rail_m;
        if !(f.post_m > 0.0 && deep > 0.0 && thick > 0.0 && f.post_every_m > 4.0 * f.post_m && f.inset_m >= 0.0 && f.drawn_m >= 0.0) {
            return Err(format!("{PASTURE_FENCE_FILE}: the posts and rails need a thickness, post_every_m must be more than four posts, inset_m and drawn_m 0 or more"));
        }
        if f.rails_m.is_empty() || f.rails_m.iter().any(|y| !(*y - deep / 2.0 > 0.0 && *y + deep / 2.0 <= f.height_m)) {
            return Err(format!("{PASTURE_FENCE_FILE}: every rail must be between the ground and the posts' top ({} m)", f.height_m));
        }
        Ok(f)
    }

    /// The panels to a side `m` long, and how long each is.
    fn share(&self, m: f64) -> (u64, f64) {
        let n = (m / f64::from(self.post_every_m)).round().max(1.0);
        (n as u64, m / n)
    }

    /// Every panel of a ring.
    pub fn of(&self, grid: &RingGrid, rules: &GenRules) -> RingFence {
        let (deep, wide) = (rules.grid.cell_along_m, rules.grid.cell_around_m);
        let ((n_along, l_along), (n_round, l_round)) = (self.share(deep), self.share(wide));
        let per = (grid.cells_around / grid.blocks.max(1)).max(1);
        let inset = f64::from(self.inset_m);
        let kinds = if grid.grass == 0 { Vec::new() } else { grid.cell_kinds(rules) };
        let grass = |row: u64, col: u64| matches!(kinds[(row * grid.cells_around + col) as usize].1, CellKind::Grass(_));
        let mut panels = Vec::new();
        for &((row, col), kind) in &kinds {
            if !matches!(kind, CellKind::Grass(_)) {
                continue;
            }
            let (x, s) = (grid.row_x(rules, row), grid.cell_s(col));
            // Its fore and aft sides: the other row of its pair is on one, a street on the other.
            for (aft, edge) in [(false, x + inset), (true, x + deep - inset)] {
                let beside = if aft { row % 2 == 0 } else { row % 2 == 1 };
                if beside && grass(if aft { row + 1 } else { row - 1 }, col) {
                    continue;
                }
                panels.extend((0..n_round).map(|k| Panel { along: edge, round: s + (k as f64 + 0.5) * l_round, kind: Kind::Round }));
            }
            // Its two ends round the ring: the next cell of its block, or a Main Street.
            for (last, edge) in [(false, s + inset), (true, s + wide - inset)] {
                let within = if last { col % per + 1 < per } else { col % per > 0 };
                if within && grass(row, if last { col + 1 } else { col - 1 }) {
                    continue;
                }
                panels.extend((0..n_along).map(|k| Panel { along: x + (k as f64 + 0.5) * l_along, round: edge, kind: Kind::Along }));
            }
        }
        self.gates(grid, rules, &mut panels);
        panels.sort_by(|a, b| a.round.total_cmp(&b.round).then(a.along.total_cmp(&b.along)));
        RingFence { panels, radius_m: grid.radius_m }
    }

    /// Turn a panel into a gate on each side of each block that has a fence: the one nearest its middle.
    fn gates(&self, grid: &RingGrid, rules: &GenRules, panels: &mut [Panel]) {
        let (deep, wide) = (rules.grid.cell_along_m, rules.grid.cell_around_m);
        let per = (grid.cells_around / grid.blocks.max(1)).max(1);
        let mut pairs: Vec<u64> = (0..rules.sections.len()).flat_map(|s| grid.section_rows(rules, s)).map(|row| row / 2).collect();
        pairs.sort_unstable();
        pairs.dedup();
        // Near enough to the side it is on: past the inset, and short of the next line of fence.
        let on = f64::from(self.inset_m) + 0.01;
        for (pair, block) in pairs.iter().flat_map(|&p| (0..grid.blocks).map(move |b| (p, b))) {
            let (x0, s0) = (grid.row_x(rules, pair * 2), grid.cell_s(block * per));
            let (x1, s1) = (x0 + 2.0 * deep, s0 + per as f64 * wide);
            let middle = ((x0 + x1) / 2.0, (s0 + s1) / 2.0);
            for (edge, kind) in [(x0, Kind::Round), (x1, Kind::Round), (s0, Kind::Along), (s1, Kind::Along)] {
                let here = |p: &Panel| {
                    let inside = p.along > x0 && p.along < x1 && p.round > s0 && p.round < s1;
                    inside && p.kind == kind && ((if kind == Kind::Round { p.along } else { p.round }) - edge).abs() < on
                };
                let off = |p: &Panel| if kind == Kind::Round { (p.round - middle.1).abs() } else { (p.along - middle.0).abs() };
                if let Some(p) = panels.iter_mut().filter(|p| here(p)).min_by(|a, b| off(a).total_cmp(&off(b))) {
                    p.kind = if kind == Kind::Round { Kind::GateRound } else { Kind::GateAlong };
                }
            }
        }
    }

    /// The four panels' meshes, by `Kind`: the middle of its foot at the origin, up +y, the ring's length along x and
    /// the way round it along z.
    pub fn meshes(&self, rules: &GenRules) -> [(Vec<Vertex>, Vec<u32>); 4] {
        let (along, round) = (self.share(rules.grid.cell_along_m).1 as f32, self.share(rules.grid.cell_around_m).1 as f32);
        Kind::ALL.map(|k| {
            let (run, long) = if k.runs_along() { (Vec3::X, along) } else { (Vec3::Z, round) };
            self.panel(run, long, k.is_gate())
        })
    }

    fn panel(&self, run: Vec3, long: f32, gate: bool) -> (Vec<Vertex>, Vec<u32>) {
        let mut out = (Vec::new(), Vec::new());
        let half = self.post_m / 2.0;
        let (deep, thick) = (self.rail_m.0 / 2.0, self.rail_m.1 / 2.0);
        for end in [-0.5, 0.5] {
            let foot = run * (end * long);
            bar(&mut out, foot - Vec3::Y * 0.1, foot + Vec3::Y * self.height_m, run, (half, half), true);
        }
        // A gate hangs clear of its posts, on an upright of its own at each end, with a brace from corner to corner.
        let reach = long / 2.0 - half - if gate { 0.04 } else { 0.0 };
        for &y in &self.rails_m {
            bar(&mut out, run * -reach + Vec3::Y * y, run * reach + Vec3::Y * y, Vec3::Y, (deep, thick), gate);
        }
        if gate {
            let least = self.rails_m.iter().copied().fold(f32::MAX, f32::min);
            let most = self.rails_m.iter().copied().fold(0.0, f32::max);
            for end in [-1.0, 1.0] {
                let at = run * (end * (reach - deep));
                bar(&mut out, at + Vec3::Y * (least - deep), at + Vec3::Y * (most + deep), run, (deep, thick * 1.2), true);
            }
            let (from, to) = (run * (deep * 2.0 - reach) + Vec3::Y * least, run * (reach - deep * 2.0) + Vec3::Y * most);
            let across = (to - from).normalize().cross(run.cross(Vec3::Y)).normalize();
            bar(&mut out, from, to, across, (deep, thick * 0.8), false);
        }
        out
    }
}

impl RingFence {
    /// Every panel within `reach_m` of `eye` (the ring's frame, its fore end at `x0`).
    pub fn near(&self, x0: f64, eye: DVec3, reach_m: f64, mut take: impl FnMut(Kind, Standing)) {
        let r = self.radius_m;
        let turn = std::f64::consts::TAU * r;
        let s = det_math::atan2(eye.z, -eye.y) * r;
        // What is within reach stands within this much of the floor's own way round: an arc is at most pi / 2 chords.
        // With a reach past the ring's axis it may be anywhere.
        let wide = if reach_m < r { reach_m * std::f64::consts::FRAC_PI_2 } else { turn / 2.0 };
        for k in [-1.0, 0.0, 1.0] {
            let (from, to) = (s - wide + k * turn, s + wide + k * turn);
            let first = self.panels.partition_point(|p| p.round < from);
            for p in self.panels[first..].iter().take_while(|p| p.round < to).filter(|p| (x0 + p.along - eye.x).abs() <= reach_m) {
                let angle = p.round / r;
                let (sin, cos) = det_math::sin_cos(angle);
                let foot = DVec3::new(x0 + p.along, -r * cos, r * sin);
                let from_eye_m = foot.distance(eye);
                if from_eye_m <= reach_m {
                    take(p.kind, Standing { foot, angle, from_eye_m });
                }
            }
        }
    }
}

/// A straight bar from `from` to `to`: `half.0` to each side of its middle along `side` (square on to it), `half.1`
/// the other way. `ends` closes it.
fn bar((v, i): &mut (Vec<Vertex>, Vec<u32>), from: Vec3, to: Vec3, side: Vec3, half: (f32, f32), ends: bool) {
    let run = (to - from).normalize();
    let other = run.cross(side);
    let (middle, long) = ((from + to) / 2.0, (to - from).length() / 2.0);
    // A face: outward `n`, `out` from the middle, with half sides along `a` and `b`, where a x b is n.
    let mut face = |n: Vec3, out: f32, a: Vec3, b: Vec3| {
        let first = v.len() as u32;
        let at = middle + n * out;
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            v.push(Vertex { position: (at + a * x + b * y).into(), normal: n.into(), uv: [x * a.length(), y * b.length()] });
        }
        i.extend([0, 1, 2, 0, 2, 3].map(|k| first + k));
    };
    for (n, out, wide) in [(side, half.0, half.1), (-side, half.0, half.1), (other, half.1, half.0), (-other, half.1, half.0)] {
        face(n, out, run * long, n.cross(run) * wide);
    }
    if ends {
        for n in [run, -run] {
            face(n, long, side * half.0, n.cross(side) * half.1);
        }
    }
}

#[cfg(test)]
#[path = "pasture_fence_tests.rs"]
mod tests;
