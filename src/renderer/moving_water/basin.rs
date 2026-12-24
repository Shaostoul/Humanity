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

use super::fountain::PoolDef;
use super::pool::Grid;

/// Water runs away where the ground falls by this much past what held it, and two floors less than this apart are one, metres.
const STEP_M: f32 = 0.02;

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
    pub edge: Edge,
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
    /// The ground within `reach_m` of `at`.
    pub fn round(at: (f32, f32), reach_m: f32, cell_m: f32, floor: impl Fn(f32, f32) -> f32) -> Self {
        let half = (reach_m / cell_m).ceil() as usize;
        let n = 2 * half + 1;
        let corner = (at.0 - (half as f32 + 0.5) * cell_m, at.1 - (half as f32 + 0.5) * cell_m);
        let mid = |i: usize| (i as f32 + 0.5) * cell_m;
        let floor = (0..n * n).map(|c| floor(corner.0 + mid(c % n), corner.1 + mid(c / n))).collect();
        let mut b = Self { corner, cell_m, nx: n, nz: n, floor, edge: Edge::Open, start: half + half * n };
        b.edge = b.edge_over(f32::MIN);
        b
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

    /// The pool's own cells at that level: a wall two cells wide round the water, so its face runs on into what holds it.
    pub(super) fn grid(&self, level: f32) -> Option<Grid> {
        let wet = self.wet(level);
        let (mut lo, mut hi) = ((self.nx, self.nz), (0, 0));
        for c in (0..wet.len()).filter(|c| wet[*c]) {
            let (x, z) = (c % self.nx, c / self.nx);
            (lo, hi) = ((lo.0.min(x), lo.1.min(z)), (hi.0.max(x), hi.1.max(z)));
        }
        if lo.0 > hi.0 {
            return None;
        }
        let (nx, nz) = (hi.0 - lo.0 + 5, hi.1 - lo.1 + 5);
        let bottom = (0..nx * nz).map(|c| {
            let (x, z) = ((c % nx + lo.0).checked_sub(2), (c / nx + lo.1).checked_sub(2));
            let here = x.zip(z).filter(|(x, z)| *x < self.nx && *z < self.nz).map(|(x, z)| x + z * self.nx);
            here.filter(|c| wet[*c]).map_or(level + Grid::WALL_M, |c| self.floor[c])
        });
        let from = |i: usize, corner: f32| corner + (i as f32 - 2.0) * self.cell_m;
        Some(Grid { nx: nx as u32, nz: nz as u32, cell_m: self.cell_m, corner: (from(lo.0, self.corner.0), from(lo.1, self.corner.1)), level, bottom: bottom.collect() })
    }
}

impl PoolDef {
    /// A round pool on an open floor, for where nothing holds one: `wide_m` across, its water `deep_m` over `floor`.
    pub fn round(at: (f32, f32), wide_m: f32, deep_m: f32, floor: f32) -> Self {
        const CORNERS: usize = 48;
        let corner = |i| {
            let a = std::f32::consts::TAU * i as f32 / CORNERS as f32;
            (at.0 + 0.5 * wide_m * a.cos(), at.1 + 0.5 * wide_m * a.sin())
        };
        Self { outline: (0..CORNERS).map(corner).collect(), bottom_m: floor, level_m: floor + deep_m }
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
        let Edge::Brim { high_m, .. } = b.edge else { panic!("{:?}", b.edge) };
        assert_eq!(high_m, 0.45);
        // 3 by 3 metres and 31 cm deep are 2,790 litres.
        assert!((b.litres(0.37) - 2790.0).abs() < 60.0, "{} litres", b.litres(0.37));
        assert!((b.deepest(0.37) - 0.31).abs() < 1.0e-5);
        let round: f32 = b.shore(0.37).iter().map(|[a, b]| (a.0 - b.0).hypot(a.1 - b.1)).sum();
        assert!((round - 12.0).abs() < 0.25, "its edge is {round} m long");
    }

    #[test]
    fn it_runs_over_at_the_lowest_part_of_the_rim() {
        // A notch 10 cm wide and 5 cm deep on the +x side.
        let b = look(|x, z| if x > 1.5 && x < 1.95 && z.abs() < 0.05 { 0.40 } else { basin(x, z) });
        let Edge::Brim { high_m, at } = b.edge else { panic!("{:?}", b.edge) };
        assert_eq!(high_m, 0.40);
        assert!(at.0 > 1.45 && at.1.abs() < 0.06, "it runs over at {at:?}");
    }

    #[test]
    fn what_stands_in_the_pool_is_cut_out_of_it() {
        let b = look(|x, z| if x.hypot(z - 0.8) < 0.4 { 2.0 } else { basin(x, z) });
        assert_eq!(b.edge, Edge::Brim { high_m: 0.45, at: match b.edge { Edge::Brim { at, .. } => at, _ => (0.0, 0.0) } });
        let gone = look(basin).litres(0.37) - b.litres(0.37);
        // A pillar 80 cm across takes the room of 156 litres.
        assert!((gone - 156.0).abs() < 15.0, "{gone} litres");
    }

    #[test]
    fn a_bowl_is_wider_the_higher_it_is_filled() {
        // A bowl of 1 m across whose rim stands 0.5 m over the floor.
        let b = look(|x, z| { let r = x.hypot(z); if r < 0.55 { 0.5 * (r / 0.5).powi(2).min(1.0) } else { 0.0 } });
        assert!(matches!(b.edge, Edge::Brim { high_m, .. } if (0.45..=0.5).contains(&high_m)), "{:?}", b.edge);
        let cells = |l| b.wet(l).iter().filter(|w| **w).count();
        // As high as four times, twice as wide: four times the face.
        let more = cells(0.4) as f32 / cells(0.1) as f32;
        assert!((3.6..4.4).contains(&more), "{more} times");
    }

    /// A sunken pool has the ground itself for a rim, a hollow in its floor is a part of it, an open floor holds nothing, and
    /// a shut room holds all.
    #[test]
    fn sunk_open_and_walled_in() {
        let sunk = look(|x, z| if x.abs().max(z.abs()) < 1.0 { if x > 0.5 { -1.5 } else { -0.8 } } else { 0.0 });
        assert!(matches!(sunk.edge, Edge::Brim { high_m, .. } if high_m == 0.0), "{:?}", sunk.edge);
        assert_eq!(look(|_, _| 0.0).edge, Edge::Open);
        assert_eq!(look(|x, z| if x.abs().max(z.abs()) < 1.2 { 0.0 } else { WALL }).edge, Edge::Walls);
    }

    /// Filled over its rim in a shut room, the room holds it; on an open floor nothing does.
    #[test]
    fn past_its_own_rim_the_room_holds_it() {
        let room = look(|x, z| if x.abs().max(z.abs()) < 3.0 { basin(x, z) } else { WALL });
        assert!(matches!(room.edge, Edge::Brim { high_m, .. } if high_m == 0.45), "{:?}", room.edge);
        assert_eq!(room.edge_over(0.5), Edge::Walls);
        assert_eq!(look(basin).edge_over(0.5), Edge::Open);
    }

    /// The pool the solver gets: all of its water, and a wall two cells wide on every side.
    #[test]
    fn its_grid_holds_the_same_water() {
        let b = look(basin);
        let g = b.grid(0.37).expect("there is water");
        let deep: f32 = g.bottom.iter().map(|f| (g.level - f).max(0.0)).sum();
        assert!((f64::from(deep * g.cell_m * g.cell_m * 1000.0) - b.litres(0.37)).abs() < 1.0);
        let wet = |c: usize| g.bottom[c] < g.level;
        let (nx, nz) = (g.nx as usize, g.nz as usize);
        assert!((0..nx * nz).filter(|c| wet(*c)).all(|c| (2..nx - 2).contains(&(c % nx)) && (2..nz - 2).contains(&(c / nx))));
        // Its cells lie where the ground's do.
        let i = (0..nx * nz).find(|c| wet(*c)).unwrap();
        let x = g.corner.0 + ((i % nx) as f32 + 0.5) * g.cell_m;
        assert!((x + 1.475).abs() < 0.03, "the first of them is at {x}");
        assert!(b.grid(0.01).is_none(), "dry under its bottom");
    }

    #[test]
    fn a_round_one_can_be_put_on_an_open_floor() {
        let p = PoolDef::round((2.0, -1.0), 3.0, 0.4, 0.1);
        let g = Grid::of(&p, 0.05);
        let litres: f32 = g.bottom.iter().map(|f| (g.level - f).max(0.0)).sum::<f32>() * g.cell_m * g.cell_m * 1000.0;
        assert!((litres - 2827.0).abs() < 40.0, "{litres} litres");
    }
}
