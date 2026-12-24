//! WHERE WATER WOULD STAND round a point (2026-12-24, docs/design/water-effects.md, section 5): the Pool tool's own eye.
//!
//! You click a spot; from there the water spreads over the floor until walls, rims and things stop it. Cells are taken
//! lowest first ("priority-flood": Soille and Gratin 1994; Barnes, Lehman and Mulla 2014), so the height at which the
//! water first gets away is the lowest part of the rim, and that is where a full pool runs over. At any level under it
//! the water's face is cut again at that height, so a bowl's is wider at the top than at its foot.
//!
//! No graphics and nothing of the ship here: what stands where is asked of `floor`, the height of the highest thing at a
//! point, infinite where a wall is.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use super::pool::Grid;

/// Water runs away where the ground falls by this much past what held it, and two floors less than this apart are one, metres.
const STEP_M: f32 = 0.02;
/// As wide as a tap's arm may be, metres.
const ARM_M: f32 = 0.12;

/// Where a pool ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Edge {
    /// Nothing stops it: an open floor.
    Open,
    /// It can stand this high; there, it runs over first.
    Brim { high_m: f32, at: (f32, f32) },
    /// Walls all round.
    Walls,
}

/// The ground round a point, cell by cell.
#[derive(Clone, Debug, PartialEq)]
pub struct Basin {
    pub corner: (f32, f32),
    pub cell_m: f32,
    pub nx: usize,
    pub nz: usize,
    /// How high the ground is in each cell, row after row along x.
    pub floor: Vec<f32>,
    /// What holds the water, and what does once it has run over that, and so on.
    edges: Vec<Edge>,
    start: usize,
}

/// A height that sorts.
#[derive(Clone, Copy, PartialEq)]
struct High(f32);
impl Eq for High {}
impl PartialOrd for High {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for High {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        self.0.total_cmp(&o.0)
    }
}

impl Basin {
    /// The ground as it was seen from above: `n` by `n` heights from `corner` on, row after row along x. The water comes from
    /// the middle one. `over`: the top of what hangs over the ground there, less than any height where nothing does. A
    /// tap's arm is that, and no ground; but a bowl's side is too, and one tells them apart from where the water comes: the
    /// bowl's goes on from the ground beside it.
    pub fn seen(corner: (f32, f32), cell_m: f32, n: usize, floor: Vec<f32>, over: &[f32]) -> Self {
        debug_assert!(floor.len() == n * n && over.len() == n * n);
        let mut b = Self { corner, cell_m, nx: n, nz: n, floor, edges: Vec::new(), start: n / 2 + n / 2 * n };
        let (mut seen, mut raised) = (vec![false; n * n], vec![false; n * n]);
        seen[b.start] = true;
        let mut next = vec![b.start];
        while let Some(c) = next.pop() {
            for o in b.beside(c).collect::<Vec<_>>() {
                let goes_on = over[o] > b.floor[o] && (over[o] - b.floor[c]).abs() <= 3.0 * cell_m + 0.005;
                if goes_on {
                    b.floor[o] = over[o];
                    raised[o] = true;
                }
                if goes_on || !seen[o] {
                    seen[o] = true;
                    next.push(o);
                }
            }
        }
        let hidden: Vec<bool> = (0..n * n).map(|c| over[c] > b.floor[c] && !raised[c]).collect();
        b.under_arms(&hidden);
        let mut level = f32::MIN;
        for _ in 0..12 {
            let edge = b.edge_past(level);
            b.edges.push(edge);
            let Edge::Brim { high_m, .. } = edge else { break };
            level = high_m + STEP_M;
        }
        b
    }

    /// Where a tap's arm lies across a bowl's side one sees neither from above: the side goes on under it as it is on both
    /// sides of it. `hidden`: whether something hangs over a cell.
    fn under_arms(&mut self, hidden: &[bool]) {
        let most = (ARM_M / self.cell_m).ceil() as isize;
        let (nx, nz) = (self.nx as isize, self.nz as isize);
        let past = |c: usize, (dx, dz): (isize, isize)| {
            let (x, z) = ((c % self.nx) as isize, (c / self.nx) as isize);
            (1..=most).map(|k| (x + k * dx, z + k * dz)).take_while(|(x, z)| (0..nx).contains(x) && (0..nz).contains(z)).map(|(x, z)| (x + z * nx) as usize).find(|c| !hidden[*c])
        };
        let higher = |c: usize| {
            let across = [(1, 0), (0, 1)].into_iter().filter_map(|(x, z)| Some(self.floor[past(c, (x, z))?].min(self.floor[past(c, (-x, -z))?])));
            across.fold(self.floor[c], f32::max)
        };
        let raised: Vec<(usize, f32)> = (0..self.floor.len()).filter(|c| hidden[*c]).map(|c| (c, higher(c))).collect();
        raised.into_iter().for_each(|(c, high)| self.floor[c] = high);
    }

    /// What holds the water first.
    pub fn edge(&self) -> Edge {
        self.edges[0]
    }

    /// Whether it ends only because one looked no farther: from farther up more might be seen to hold it.
    pub fn is_open(&self) -> bool {
        self.edge() == Edge::Open
    }

    /// The highest the water can stand without going farther than it does at `level`.
    pub fn brim(&self, level: f32) -> f32 {
        match self.edge_over(level - STEP_M) {
            Edge::Brim { high_m, .. } => high_m.max(level),
            Edge::Walls => level + STEP_M,
            Edge::Open => level,
        }
    }

    /// The cell a point lies in.
    fn cell(&self, x: f32, z: f32) -> Option<usize> {
        let (i, k) = ((x - self.corner.0) / self.cell_m, (z - self.corner.1) / self.cell_m);
        (i >= 0.0 && k >= 0.0 && i < self.nx as f32 && k < self.nz as f32).then(|| i as usize + k as usize * self.nx)
    }

    /// How high the ground is at a point; None where one did not look, or saw none.
    pub fn floor_at(&self, x: f32, z: f32) -> Option<f32> {
        self.cell(x, z).map(|c| self.floor[c]).filter(|f| f.is_finite())
    }

    /// Whether a point is under water, given which cells are `wet`.
    pub(super) fn is_wet(&self, x: f32, z: f32, wet: &[bool]) -> bool {
        self.cell(x, z).is_some_and(|c| wet[c])
    }

    /// Which way the ground falls outside, from the point where the water runs over: away from the water beside it.
    pub fn outwards(&self, at: (f32, f32), level: f32) -> Option<(f32, f32)> {
        let wet = self.wet(level);
        let from = |c: usize| {
            let p = self.middle(c);
            (at.0 - p.0, at.1 - p.1)
        };
        let far = |c: &usize| from(*c).0.hypot(from(*c).1);
        let all = || (0..wet.len()).filter(|c| wet[*c]);
        // The water nearest to it, a hand's breadth of it, says where it comes from.
        let near = all().map(|c| far(&c)).fold(f32::MAX, f32::min) + 0.1;
        let (x, z) = all().filter(|c| far(c) <= near).map(from).fold((0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
        let long = x.hypot(z);
        (long > 1.0e-3).then(|| (x / long, z / long))
    }

    /// How high it is beside the water, given which cells are `wet`; None in that water.
    pub(super) fn dry_at(&self, x: f32, z: f32, wet: &[bool]) -> Option<f32> {
        self.cell(x, z).filter(|c| !wet[*c]).map(|c| self.floor[c]).filter(|f| f.is_finite())
    }

    /// How high water that is asked to stand at `level` does stand: over a brim with nothing behind it, no higher than
    /// that. None where nothing holds it.
    pub fn stands(&self, level: f32) -> Option<f32> {
        let mut held = None;
        for edge in &self.edges {
            match edge {
                Edge::Brim { high_m, .. } if level > *high_m => held = Some(*high_m),
                Edge::Brim { .. } | Edge::Walls => return Some(level),
                Edge::Open => return held,
            }
        }
        held
    }

    /// The lowest ground beside the water: where drops that miss it come down.
    pub fn around(&self, level: f32) -> f32 {
        let wet = self.wet(level);
        let dry = self.floor.iter().zip(&wet).filter(|(f, w)| !**w && f.is_finite()).map(|(f, _)| *f);
        dry.fold(level, f32::min)
    }

    /// The box round the water: its lowest and its highest x and z.
    pub fn span(&self, level: f32) -> Option<[(f32, f32); 2]> {
        let (lo, hi) = self.cells_round(&self.wet(level))?;
        let at = |c: (usize, usize), more: usize| (self.corner.0 + (c.0 + more) as f32 * self.cell_m, self.corner.1 + (c.1 + more) as f32 * self.cell_m);
        Some([at(lo, 0), at(hi, 1)])
    }

    /// The first and the last cell of those that are `wet`, each way.
    fn cells_round(&self, wet: &[bool]) -> Option<((usize, usize), (usize, usize))> {
        let mut all = (0..wet.len()).filter(|c| wet[*c]).map(|c| (c % self.nx, c / self.nx));
        let one = all.next()?;
        Some(all.fold((one, one), |(lo, hi), (x, z)| ((lo.0.min(x), lo.1.min(z)), (hi.0.max(x), hi.1.max(z)))))
    }

    /// The ground within `reach_m` of `at`, asked point by point.
    #[cfg(test)]
    pub fn round(at: (f32, f32), reach_m: f32, cell_m: f32, floor: impl Fn(f32, f32) -> f32) -> Self {
        let half = (reach_m / cell_m).ceil() as usize;
        let n = 2 * half + 1;
        let corner = (at.0 - (half as f32 + 0.5) * cell_m, at.1 - (half as f32 + 0.5) * cell_m);
        let mid = |i: usize| (i as f32 + 0.5) * cell_m;
        let floor = (0..n * n).map(|c| floor(corner.0 + mid(c % n), corner.1 + mid(c / n))).collect();
        Self::seen(corner, cell_m, n, floor, &vec![f32::MIN; n * n])
    }

    fn middle(&self, c: usize) -> (f32, f32) {
        let at = |i: usize, from: f32| from + (i as f32 + 0.5) * self.cell_m;
        (at(c % self.nx, self.corner.0), at(c / self.nx, self.corner.1))
    }

    /// The cells beside one; none past the grid's own end.
    fn beside(&self, c: usize) -> impl Iterator<Item = usize> {
        let (nx, nz) = (self.nx, self.nz);
        let (x, z) = (c % nx, c / nx);
        [(x > 0).then(|| c - 1), (x + 1 < nx).then_some(c + 1), (z > 0).then(|| c - nx), (z + 1 < nz).then_some(c + nx)].into_iter().flatten()
    }

    /// What holds the water next when it has got as high as `level`: a pool that has run over its own rim may still be held
    /// by the room it stands in.
    pub fn edge_over(&self, level: f32) -> Edge {
        let holds = |e: &&Edge| !matches!(e, Edge::Brim { high_m, .. } if *high_m <= level);
        self.edges.iter().find(holds).copied().unwrap_or(Edge::Open)
    }

    fn edge_past(&self, level: f32) -> Edge {
        let mut seen = vec![false; self.floor.len()];
        let mut next = BinaryHeap::from([Reverse((High(self.floor[self.start]), self.start))]);
        seen[self.start] = true;
        // How high the water stands by now, and the cell that made it rise so high.
        let (mut high, mut by) = (self.floor[self.start], self.start);
        while let Some(Reverse((High(floor), c))) = next.pop() {
            if floor.is_infinite() {
                return Edge::Walls;
            }
            let held = high > level && high > self.floor[self.start] + STEP_M;
            // Past what held it the ground falls again, or it has come as far as one looks.
            if (held && floor < high - STEP_M) || self.beside(c).count() < 4 {
                return if held { Edge::Brim { high_m: high, at: self.middle(by) } } else { Edge::Open };
            }
            if floor > high {
                (high, by) = (floor, c);
            }
            for o in self.beside(c) {
                if !seen[o] {
                    seen[o] = true;
                    next.push(Reverse((High(self.floor[o]), o)));
                }
            }
        }
        Edge::Walls
    }

    /// The cells that are under water when it stands `level` high.
    pub fn wet(&self, level: f32) -> Vec<bool> {
        let level = self.brim(level);
        let mut wet = vec![false; self.floor.len()];
        if self.floor[self.start] >= level {
            return wet;
        }
        wet[self.start] = true;
        let mut next = vec![self.start];
        while let Some(c) = next.pop() {
            for o in self.beside(c) {
                if !wet[o] && self.floor[o] < level {
                    wet[o] = true;
                    next.push(o);
                }
            }
        }
        wet
    }

    /// How much water that is, litres.
    pub fn litres(&self, level: f32) -> f64 {
        let deep: f64 = self.wet(level).iter().zip(&self.floor).filter(|(w, _)| **w).map(|(_, f)| f64::from(level - f)).sum();
        deep * f64::from(self.cell_m) * f64::from(self.cell_m) * 1000.0
    }

    /// The deepest it is, metres.
    pub fn deepest(&self, level: f32) -> f32 {
        self.wet(level).iter().zip(&self.floor).filter(|(w, _)| **w).map(|(_, f)| level - f).fold(0.0, f32::max)
    }

    /// The lines round the water's face, from one point to the next, for the tool to draw.
    pub fn shore(&self, level: f32) -> Vec<[(f32, f32); 2]> {
        let wet = self.wet(level);
        let d = 0.5 * self.cell_m;
        let mut out = Vec::new();
        for c in (0..wet.len()).filter(|c| wet[*c]) {
            let (x, z) = self.middle(c);
            for (to, line) in [
                (c.checked_sub(1).filter(|_| c % self.nx > 0), [(x - d, z - d), (x - d, z + d)]),
                (Some(c + 1).filter(|_| c % self.nx + 1 < self.nx), [(x + d, z - d), (x + d, z + d)]),
                (c.checked_sub(self.nx), [(x - d, z - d), (x + d, z - d)]),
                (Some(c + self.nx).filter(|o| *o < wet.len()), [(x - d, z + d), (x + d, z + d)]),
            ] {
                if to.is_none_or(|o| !wet[o]) {
                    out.push(line);
                }
            }
        }
        out
    }

    /// The pool's own cells: all that is under water when it stands as high as it can, so that it drains and fills without
    /// new ones, and a wall two cells wide round them, so that its face runs on into what holds it. `cell_m` wide at
    /// most; a small pool's are smaller, down to those of this map.
    pub(super) fn grid(&self, level: f32, cell_m: f32) -> Option<Grid> {
        let (now, most) = (self.wet(level), self.brim(level));
        self.cells_round(&now)?;
        let full = self.wet(most);
        let (lo, hi) = self.cells_round(&full)?;
        let (wide, long) = (hi.0 - lo.0 + 1, hi.1 - lo.1 + 1);
        let fits = |k: usize| (wide / k + 5) * (long / k + 5) <= super::pool::MOST_CELLS as usize;
        let wanted = (wide.max(long) as f32 * self.cell_m / 160.0).min(cell_m);
        let k = (1..).find(|k| fits(*k) && (*k as f32 + 0.5) * self.cell_m > wanted)?;
        let (nx, nz) = (wide.div_ceil(k) + 4, long.div_ceil(k) + 4);
        let bottom = (0..nx * nz).map(|c| {
            let (x, z) = ((c % nx).checked_sub(2), (c / nx).checked_sub(2));
            let (mut sum, mut n) = (0.0, 0);
            if let Some((x, z)) = x.zip(z) {
                for i in 0..k * k {
                    let (x, z) = (lo.0 + x * k + i % k, lo.1 + z * k + i / k);
                    let c = x + z * self.nx;
                    // A hollow of its own beside this water is none of it.
                    if x < self.nx && z < self.nz && full[c] && (now[c] || self.floor[c] >= level) {
                        (sum, n) = (sum + self.floor[c], n + 1);
                    }
                }
            }
            if 2 * n >= k * k { sum / n as f32 } else { most + Grid::WALL_M }
        });
        let from = |i: usize, corner: f32| corner + (i as f32 - 2.0 * k as f32) * self.cell_m;
        Some(Grid {
            nx: nx as u32,
            nz: nz as u32,
            cell_m: k as f32 * self.cell_m,
            corner: (from(lo.0, self.corner.0), from(lo.1, self.corner.1)),
            level,
            bottom: bottom.collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WALL: f32 = f32::INFINITY;

    fn look(floor: impl Fn(f32, f32) -> f32) -> Basin {
        Basin::round((0.0, 0.0), 4.0, 0.05, floor)
    }

    /// The town's basin: a rim 0.45 m high and wide on a floor that goes on for ever.
    fn basin(x: f32, z: f32) -> f32 {
        let out = x.abs().max(z.abs());
        if out < 1.5 { 0.06 } else if out < 1.95 { 0.45 } else { 0.0 }
    }

    #[test]
    fn a_basin_is_found_and_runs_over_at_its_rim() {
        let b = look(basin);
        let Edge::Brim { high_m, .. } = b.edge() else { panic!("{:?}", b.edge()) };
        assert_eq!(high_m, 0.45);
        // 3 by 3 metres and 31 cm deep are 2,790 litres.
        assert!((b.litres(0.37) - 2790.0).abs() < 100.0, "{} litres", b.litres(0.37));
        assert!((b.deepest(0.37) - 0.31).abs() < 1.0e-5);
        let round: f32 = b.shore(0.37).iter().map(|[a, b]| (a.0 - b.0).hypot(a.1 - b.1)).sum();
        assert!((round - 12.0).abs() < 0.25, "its edge is {round} m long");
    }

    #[test]
    fn it_runs_over_at_the_lowest_part_of_the_rim() {
        // A notch 10 cm wide and 5 cm deep on the +x side.
        let b = look(|x, z| if x > 1.48 && x < 1.95 && z.abs() < 0.06 { 0.40 } else { basin(x, z) });
        let Edge::Brim { high_m, at } = b.edge() else { panic!("{:?}", b.edge()) };
        assert_eq!(high_m, 0.40);
        assert!(at.0 > 1.45 && at.1.abs() < 0.06, "it runs over at {at:?}");
    }

    #[test]
    fn what_stands_in_the_pool_is_cut_out_of_it() {
        let b = look(|x, z| if x.hypot(z - 0.8) < 0.4 { 2.0 } else { basin(x, z) });
        assert_eq!(b.edge(), Edge::Brim { high_m: 0.45, at: match b.edge() { Edge::Brim { at, .. } => at, _ => (0.0, 0.0) } });
        let gone = look(basin).litres(0.37) - b.litres(0.37);
        // A pillar 80 cm across takes the room of 156 litres.
        assert!((gone - 156.0).abs() < 15.0, "{gone} litres");
    }

    #[test]
    fn a_bowl_is_wider_the_higher_it_is_filled() {
        // A bowl of 1 m across whose rim stands 0.5 m over the floor.
        let b = look(|x, z| { let r = x.hypot(z); if r < 0.55 { 0.5 * (r / 0.5).powi(2).min(1.0) } else { 0.0 } });
        assert!(matches!(b.edge(), Edge::Brim { high_m, .. } if (0.45..=0.5).contains(&high_m)), "{:?}", b.edge());
        let cells = |l| b.wet(l).iter().filter(|w| **w).count();
        // As high as four times, twice as wide: four times the face.
        let more = cells(0.4) as f32 / cells(0.1) as f32;
        assert!((3.6..4.4).contains(&more), "{more} times");
    }

    /// A bowl with thick sides that lean out stands on a table: from above its side hides the table, as a tap's arm hides the
    /// bowl, and only the side is ground.
    #[test]
    fn a_bowls_side_is_ground_and_a_taps_arm_is_not() {
        let (n, cell) = (200, 0.01);
        let mid = |i: usize| (i as f32 + 0.5) * cell - 1.0;
        let inner = |r: f32| 0.02 + 0.5 * (r - 0.2).max(0.0);
        let (mut floor, mut over) = (Vec::new(), Vec::new());
        for c in 0..n * n {
            let (x, z) = (mid(c % n), mid(c / n));
            let r = x.hypot(z);
            // It is cut 6 cm up: farther out than 28 cm all of the side is over that.
            let side = r < 0.6 && r >= 0.28;
            let arm = z.abs() < 0.03 && x > 0.05;
            floor.push(if r < 0.28 { inner(r) } else { 0.0 });
            over.push(if arm { 0.4 } else if side { inner(r) } else { f32::MIN });
        }
        let b = Basin::seen((-1.0, -1.0), cell, n, floor, &over);
        assert!(matches!(b.edge(), Edge::Brim { high_m, .. } if (0.19..0.23).contains(&high_m)), "{:?}", b.edge());
        assert!(b.floor_at(0.1, 0.0).is_some_and(|f| f < 0.03), "under the arm there is water");
    }

    /// It runs over away from the water, square to a straight rim.
    #[test]
    fn it_runs_outwards() {
        let b = look(|x, z| if x > 1.48 && x < 1.95 && z.abs() < 0.06 { 0.40 } else { basin(x, z) });
        let Edge::Brim { at, high_m } = b.edge() else { panic!() };
        let out = b.outwards(at, high_m).expect("there is water beside it");
        assert!(out.0 > 0.95 && out.1.abs() < 0.3, "{out:?}");
        let far = b.outwards((1.9, 0.0), 0.37).expect("from the rim's outer side too");
        assert!(far.0 > 0.95, "{far:?}");
    }

    /// A sunken pool has the ground itself for a rim, a hollow in its floor is a part of it, an open floor holds nothing, and
    /// a shut room holds all.
    #[test]
    fn sunk_open_and_walled_in() {
        let sunk = look(|x, z| if x.abs().max(z.abs()) < 1.0 { if x > 0.5 { -1.5 } else { -0.8 } } else { 0.0 });
        assert!(matches!(sunk.edge(), Edge::Brim { high_m, .. } if high_m == 0.0), "{:?}", sunk.edge());
        assert_eq!(look(|_, _| 0.0).edge(), Edge::Open);
        assert_eq!(look(|x, z| if x.abs().max(z.abs()) < 1.2 { 0.0 } else { WALL }).edge(), Edge::Walls);
    }

    /// Asked to stand higher than its rim on an open floor, it stands as high as the rim, and in a room as high as asked.
    #[test]
    fn it_stands_no_higher_than_something_holds_it() {
        let room = look(|x, z| if x.abs().max(z.abs()) < 3.0 { basin(x, z) } else { WALL });
        assert_eq!((look(basin).stands(0.3), look(basin).stands(0.9)), (Some(0.3), Some(0.45)));
        assert_eq!((room.stands(0.9), look(|_, _| 0.0).stands(0.2)), (Some(0.9), None));
    }

    /// Filled over its rim in a shut room, the room holds it; on an open floor nothing does.
    #[test]
    fn past_its_own_rim_the_room_holds_it() {
        let room = look(|x, z| if x.abs().max(z.abs()) < 3.0 { basin(x, z) } else { WALL });
        assert!(matches!(room.edge(), Edge::Brim { high_m, .. } if high_m == 0.45), "{:?}", room.edge());
        assert_eq!(room.edge_over(0.5), Edge::Walls);
        assert_eq!(look(basin).edge_over(0.5), Edge::Open);
    }

    /// The pool the solver gets: all of its water, and a wall two cells wide on every side.
    #[test]
    fn its_grid_holds_the_same_water() {
        let b = look(basin);
        let g = b.grid(0.37, 0.025).expect("there is water");
        let deep: f32 = g.bottom.iter().map(|f| (g.level - f).max(0.0)).sum();
        assert!((f64::from(deep * g.cell_m * g.cell_m * 1000.0) - b.litres(0.37)).abs() < 1.0);
        let wet = |c: usize| g.bottom[c] < g.level;
        let (nx, nz) = (g.nx as usize, g.nz as usize);
        assert!((0..nx * nz).filter(|c| wet(*c)).all(|c| (2..nx - 2).contains(&(c % nx)) && (2..nz - 2).contains(&(c / nx))));
        // Its cells lie where the ground's do.
        let i = (0..nx * nz).find(|c| wet(*c)).unwrap();
        let x = g.corner.0 + ((i % nx) as f32 + 0.5) * g.cell_m;
        assert!((x + 1.475).abs() < 0.03, "the first of them is at {x}");
        assert!(b.grid(0.01, 0.025).is_none(), "dry under its bottom");
    }

    /// A bowl: the cells are the same however full it is, so it can be filled while one looks on; and coarser ones hold as
    /// much.
    #[test]
    fn a_bowl_keeps_its_cells_while_it_fills() {
        let bowl = |x: f32, z: f32| { let r = x.hypot(z); if r < 2.0 { 0.125 * r * r } else { 0.0 } };
        let b = look(bowl);
        let (low, high) = (b.grid(0.1, 0.05).unwrap(), b.grid(0.4, 0.05).unwrap());
        assert_eq!(Grid { level: high.level, ..low.clone() }, high);
        let holds = |g: &Grid| g.bottom.iter().map(|f| (g.level - f).max(0.0)).sum::<f32>() * g.cell_m * g.cell_m * 1000.0;
        let coarse = Basin::round((0.0, 0.0), 4.0, 0.0125, bowl).grid(0.4, 0.05).unwrap();
        // Four of the small ones each way are one.
        assert!((coarse.cell_m - 0.025).abs() < 1.0e-6, "{} m", coarse.cell_m);
        assert!((holds(&coarse) / holds(&high) - 1.0).abs() < 0.03, "{} and {} litres", holds(&coarse), holds(&high));
        // Over the rim it goes on to where the room holds it, or to nothing.
        assert!((b.brim(0.1) - 0.5).abs() < 0.03, "{}", b.brim(0.1));
        assert_eq!(b.brim(0.6), 0.6);
    }

    #[test]
    fn the_stone_beside_the_water_is_known() {
        let b = look(basin);
        let wet = b.wet(0.37);
        assert_eq!(b.dry_at(0.0, 0.0, &wet), None);
        assert_eq!(b.dry_at(1.7, 0.0, &wet), Some(0.45));
        assert_eq!(b.dry_at(2.5, 0.0, &wet), Some(0.0));
        assert_eq!((b.around(0.37), b.floor_at(9.0, 0.0)), (0.0, None));
        let [lo, hi] = b.span(0.37).unwrap();
        assert!((lo.0 + 1.5).abs() < 0.06 && (hi.1 - 1.5).abs() < 0.06, "{lo:?} to {hi:?}");
    }
}
