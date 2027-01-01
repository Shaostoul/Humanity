//! THE FLOOR LAID FLAT (2026-12-23, docs/design/ship-generator.md section 11; the operator: "Let's make
//! every plot assignable."): the whole floor of a ring as one level plane, and the ring it really is.
//!
//! SHIP METRES ARE THE PLANE. x runs along the ship and z round the floor, both from the corner of r0-32-0's
//! cell; y is height over the homes' floors. Every cell lies level and square on it, so walking, walls,
//! building, the server and the saves need no turn. On the plane a cross path's width is rounded to half a metre
//! (on the steel ship 11.5 for a town centre's and 7.5 for the others, 7.501 in the ring), so every cell's corner
//! is on half a metre.
//!
//! THE RING IS FLAT PLATES, one under each cell and one under each cross path, side by side round it, each
//! turned a little from the next. On a plate the plane and the ring are the same thing, turned and moved
//! (`Floor::pose`), so what stands on one is drawn true. Neighbours meet along their edges, on the circle
//! the grid was sized on: nothing floats and nothing steps, but for the thickness of a finger where the
//! numbers were rounded. A cell's middle is 17 cm nearer the axis than the circle; the deck
//! under it is as flat, so the soil on it is as deep and weighs the same.
//!
//! THE PLANE GOES ON FOR EVER, the ring round and round under it: a plate's number goes up and down from
//! the first path's, 0, with no end, and one a whole way round from another is the same place in the ring.
//! What the game keeps is counted the way that is nearest to r0-32-0 (`Floor::plate_of`, `Floor::to_plane`).
//!
//! LOOKING FROM ONE PLATE AT ANOTHER: `Floor::seen_from` puts what stands on any plate where it is for
//! somebody standing on this one (`crate::home_frame` draws with it).

use glam::{DQuat, DVec3, Vec3};

use crate::det_math;
use crate::ship_gen::{RingPlan, WaysRound, LEVEL_M, PATH_DEPTH_M};
use crate::streets::Way;

const TAU: f64 = std::f64::consts::TAU;

/// r0-32-0's plate, on which ship metres are what they are.
pub const HOME: i64 = 1;

/// Over how long a way before a joint and after it what moves under the homes is eased across (`Floor::over_a_joint`), metres.
const EASES_M: f64 = 6.0;

/// One flat plate of a ring's floor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plate {
    /// Its two edges on the plane, z.
    pub z: [f64; 2],
    /// Where its middle is round the ring, radians from straight down.
    pub turn: f64,
    /// How far y 0 is from the axis there, metres.
    pub level_m: f64,
}

impl Plate {
    pub fn middle(&self) -> f64 {
        (self.z[0] + self.z[1]) / 2.0
    }
}

/// A turn and a move: `turn * p + off`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub turn: DQuat,
    pub off: DVec3,
}

impl Pose {
    pub const NONE: Pose = Pose { turn: DQuat::IDENTITY, off: DVec3::ZERO };

    pub fn point(&self, p: DVec3) -> DVec3 {
        self.turn * p + self.off
    }

    /// The way back.
    pub fn back(&self) -> Pose {
        let turn = self.turn.inverse();
        Pose { turn, off: -(turn * self.off) }
    }

    /// `first`, then this.
    pub fn after(&self, first: &Pose) -> Pose {
        Pose { turn: self.turn * first.turn, off: self.point(first.off) }
    }
}

/// A turn of `by` radians round the ship's axis, with the maths every computer does alike.
pub(crate) fn round_the_axis(by: f64) -> DQuat {
    let (s, c) = det_math::sin_cos(by / 2.0);
    DQuat::from_xyzw(s, 0.0, 0.0, c)
}

/// One ring's floor. Its plates are numbered round it from the cross path at the lowest point (0), each
/// block's path before its cells, and back from it the other way; every one is worked out when asked for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Floor {
    /// The plan's x (`ShipPlan`) where the plane's x is 0: the fore edge of r0-32-0's row, whichever ring this is.
    pub origin_x: f64,
    /// The ring's two ends on the plane, x.
    pub ends_x: [f64; 2],
    /// How far from the axis its circle is, metres.
    pub radius_m: f64,
    /// The ring's own spin (`RingPlan::spin_rad_s`), over 0 when the floor moves towards z growing on the plane: once in 96
    /// seconds on the steel ship. What a fountain's water and a dropped thing are pushed to the side by, and what the stars pass by.
    pub spin_rad_s: f64,
    /// How many blocks round.
    blocks: i64,
    /// The cross paths and the cells on the plane, metres, and as shares of the turn, radians.
    plane: WaysRound,
    round: WaysRound,
    /// The streets, which run the whole way round: the first one's fore edge on the plane, from one to the next, how
    /// wide each is, metres, and the last one's number.
    street_x: f64,
    street_pitch_m: f64,
    street_m: f64,
    last_street: f64,
}

impl Floor {
    /// The floor of `ring`, the plane's x counted from the plan's `origin_x`. None for a ring with no cells.
    pub fn new(ring: &RingPlan, origin_x: f64) -> Option<Floor> {
        let grid = &ring.grid;
        if grid.blocks == 0 || grid.cells_around < grid.blocks || grid.radius_m <= 0.0 {
            return None;
        }
        let ways = grid.ways_round();
        let half = |m: f64| ((m * 2.0).round() / 2.0).max(1.0);
        Some(Floor {
            origin_x,
            ends_x: [ring.x0 - origin_x, ring.x1 - origin_x],
            radius_m: grid.radius_m,
            spin_rad_s: ring.spin_rad_s,
            blocks: grid.blocks as i64,
            plane: WaysRound { town: half(ways.town), path: half(ways.path), cell: ways.cell.round().max(1.0), ..ways },
            round: WaysRound { town: ways.town / grid.radius_m, path: ways.path / grid.radius_m, cell: ways.cell / grid.radius_m, ..ways },
            street_x: ring.x0 - origin_x + grid.round_path_x(0),
            street_pitch_m: grid.pair_pitch_m,
            street_m: grid.round_path_m,
            last_street: grid.pairs as f64,
        })
    }

    /// How many plates there are.
    pub fn plates(&self) -> i64 {
        self.blocks * self.per()
    }

    /// How many to a block: its path and its cells.
    pub fn per(&self) -> i64 {
        self.plane.per + 1
    }

    /// How many groups of blocks there are, one to every town centre's cross path.
    fn groups(&self) -> i64 {
        self.blocks / self.plane.every
    }

    pub fn plate(&self, n: i64) -> Plate {
        let (z, wide_m) = self.plane.start(n);
        let z = z - self.plane.town;
        let (turn, wide) = self.first_edge(n);
        Plate { z: [z, z + wide_m], turn: turn + wide / 2.0, level_m: self.radius_m * det_math::cos(wide / 2.0) - LEVEL_M }
    }

    /// Where plate `n`'s first edge is, radians from straight down, and how wide the plate is. Each group is counted from
    /// its own share of the turn, so a whole way round comes out as one.
    fn first_edge(&self, n: i64) -> (f64, f64) {
        let group = self.per() * self.plane.every;
        let (into, wide) = self.round.start(n.rem_euclid(group));
        (n.div_euclid(group) as f64 * TAU / self.groups() as f64 - self.round.town / 2.0 + into, wide)
    }

    /// The plate under the cells of column `col`, counted the way round that is nearest to r0-32-0.
    pub fn plate_of(&self, col: u64) -> i64 {
        let col = col as i64;
        let cells = self.plane.per;
        self.nearest(col / cells * self.per() + 1 + col % cells)
    }

    /// The cross path that plate `n` is, by its block (0 is Main Street, counted on round the ring); None under a cell.
    pub fn cross_path(&self, n: i64) -> Option<u64> {
        (n.rem_euclid(self.per()) == 0).then(|| n.div_euclid(self.per()).rem_euclid(self.blocks) as u64)
    }

    /// The column of the cell that plate `n` is under, counted round from Main Street as the grid does (`plate_of`'s way back); None
    /// under a cross path.
    pub fn cell_col(&self, n: i64) -> Option<u64> {
        let (block, k) = (n.div_euclid(self.per()).rem_euclid(self.blocks), n.rem_euclid(self.per()));
        (k > 0).then(|| (block * self.plane.per + k - 1) as u64)
    }

    /// The same plate as `n`, counted the way round that is nearest to the first.
    pub fn nearest(&self, n: i64) -> i64 {
        let half = self.plates() / 2;
        (n + half).rem_euclid(self.plates()) - half
    }

    /// The way round the floor on the plane, metres.
    pub fn round_m(&self) -> f64 {
        self.plane.group() * self.groups() as f64
    }

    /// The plate under `z` on the plane. A joint's own z is the next plate's.
    pub fn plate_at(&self, z: f64) -> i64 {
        self.plane.plate_at(z + self.plane.town)
    }

    /// The plate `turn` radians round the ring from straight down, counted on past a whole turn.
    pub fn plate_at_turn(&self, turn: f64) -> i64 {
        self.round.plate_at(turn + self.round.town / 2.0)
    }

    /// How far the plates' ground stands over the circle `turn` radians round, metres: nothing at a joint,
    /// 17 cm in the middle of a cell.
    pub fn rise(&self, turn: f64) -> f64 {
        let p = self.plate(self.plate_at_turn(turn));
        self.radius_m - (p.level_m + LEVEL_M) / det_math::cos(turn - p.turn)
    }

    /// The most `rise` comes to, metres.
    pub fn most_rise_m(&self) -> f64 {
        self.radius_m * (1.0 - det_math::cos(self.round.town.max(self.round.path).max(self.round.cell) / 2.0))
    }

    /// A thing standing on the ground (`LEVEL_M` under y 0) `turn` radians round the ring and at `x` along the
    /// plan: where it is in the plan's metres, and how far the plate there is turned from straight down, which is
    /// how far the thing is.
    pub fn standing(&self, x: f64, turn: f64) -> (DVec3, f64) {
        let p = self.plate(self.plate_at_turn(turn));
        let r = (p.level_m + LEVEL_M) / det_math::cos(turn - p.turn);
        let (s, c) = det_math::sin_cos(turn);
        (DVec3::new(x, -r * c, r * s), p.turn)
    }

    /// How far round the circle from its lowest point the plane's `z` is, metres, counted on past a whole turn.
    pub fn round_at(&self, z: f64) -> f64 {
        let p = self.plate(self.plate_at(z));
        self.radius_m * (p.turn + det_math::atan2(z - p.middle(), p.level_m + LEVEL_M))
    }

    /// THE GROUND ANYWHERE ON THE RING, y on the plane: the paving's top on a street or a cross path, the grass between
    /// them. None past the ring's ends. What stands on it (a home's floor, a place's) is higher and is not here.
    pub fn ground_y(&self, x: f64, z: f64) -> Option<f64> {
        if !(self.ends_x[0]..=self.ends_x[1]).contains(&x) {
            return None;
        }
        let along = x - self.street_x;
        let street = (along / self.street_pitch_m).floor().clamp(0.0, self.last_street);
        let on_street = (0.0..=self.street_m).contains(&(along - street * self.street_pitch_m));
        let on_path = self.plate_at(z).rem_euclid(self.per()) == 0;
        Some(if on_street || on_path { PATH_DEPTH_M - LEVEL_M } else { -LEVEL_M })
    }

    /// The street round the ring that `x` is on or past, the plane's x: its fore edge, and how wide it is.
    pub fn street_at(&self, x: f64) -> (f64, f64) {
        let n = ((x - self.street_x) / self.street_pitch_m).floor().clamp(0.0, self.last_street);
        (self.street_x + n * self.street_pitch_m, self.street_m)
    }

    /// The fore edge of the first street round the ring, and how far it is from one to the next.
    pub fn streets_x(&self) -> (f64, f64) {
        (self.street_x, self.street_pitch_m)
    }

    /// What kind of street along the ring the cross path that is plate `n` is.
    pub fn way(&self, n: i64) -> Way {
        Way::of_path(&self.plane, n.div_euclid(self.per()))
    }

    /// `z` counted the way round that is nearest to r0-32-0, as the numbers that are kept are: somebody who has walked half
    /// way round goes on from the other side.
    pub fn nearest_z(&self, z: f64) -> f64 {
        let plate = self.plate_at(z);
        z + ((self.nearest(plate) - plate) / self.plates()) as f64 * self.round_m()
    }

    /// A way in ship metres with a point at every joint it goes over, so that each stretch of it lies on one plate.
    pub fn over_joints(&self, way: &[Vec3]) -> Vec<Vec3> {
        let mut out: Vec<Vec3> = way.first().copied().into_iter().collect();
        for w in way.windows(2) {
            let (a, b) = (self.plate_at(f64::from(w[0].z)), self.plate_at(f64::from(w[1].z)));
            let joint = |n: i64| self.plate(n).z[0] as f32;
            let at = |z: f32| w[0].lerp(w[1], ((z - w[0].z) / (w[1].z - w[0].z)).clamp(0.0, 1.0)).with_z(z);
            if a < b {
                out.extend((a + 1..=b).map(joint).filter(|z| *z < w[1].z).map(at));
            } else {
                out.extend((b + 1..=a).rev().map(joint).filter(|z| *z < w[0].z).map(at));
            }
            out.push(w[1]);
        }
        out
    }

    /// How many joints there are past `from` and up to `to` radians round.
    pub fn joints_between(&self, from: f64, to: f64) -> usize {
        (self.plate_at_turn(to) - self.plate_at_turn(from)).max(0) as usize
    }

    /// Those joints, in order: their turns from straight down.
    pub fn joints(&self, from: f64, to: f64) -> impl Iterator<Item = f64> + '_ {
        (self.plate_at_turn(from) + 1..=self.plate_at_turn(to)).map(move |n| self.first_edge(n).0)
    }

    /// The corner of cell (`row`, `col`) on the plane, y 0: its fore edge and its first edge round.
    /// `row_x`: where the row's fore edge is in the plan.
    pub fn cell_corner(&self, row_x: f64, col: u64) -> DVec3 {
        DVec3::new(row_x - self.origin_x, 0.0, self.plate(self.plate_of(col)).z[0])
    }

    /// From the plane to the plan's metres (the axis at y 0, z 0, straight down -y) for what stands on
    /// `plate`.
    pub fn pose(&self, plate: i64) -> Pose {
        let p = self.plate(plate);
        let turn = round_the_axis(-p.turn);
        Pose { turn, off: DVec3::new(self.origin_x, 0.0, 0.0) + turn * DVec3::new(0.0, -p.level_m, -p.middle()) }
    }

    /// UNDER THE HOMES THE RING IS WIDER: 18 m down a plate is 43 cm longer than the plane says, so what goes over a joint there
    /// would skip that far. How much farther round than its numbers (`p`, ship metres) something that moves is seen: nothing in the middle of
    /// a plate, over its last metres more and more, so that it is where the next plate begins when it comes to the joint. What
    /// stands still is where its numbers say, all of a plate together.
    pub fn over_a_joint(&self, p: DVec3) -> f64 {
        if p.y >= 0.0 {
            return 0.0;
        }
        let plate = self.plate(self.plate_at(p.z));
        let (into, half) = (p.z - plate.middle(), (plate.z[1] - plate.z[0]) / 2.0);
        let run = half.min(EASES_M);
        let near = ((into.abs() - (half - run)) / run).clamp(0.0, 1.0);
        half * -p.y / self.radius_m * near * near * (3.0 - 2.0 * near) * into.signum()
    }

    /// Where a place on the plane is in the plan's metres.
    pub fn to_plan(&self, p: DVec3) -> DVec3 {
        self.pose(self.plate_at(p.z)).point(p)
    }

    /// The plate under a place of the plan's metres, and where the place is on the plane: both counted
    /// the way round that is nearest to r0-32-0.
    pub fn to_plane(&self, p: DVec3) -> (i64, DVec3) {
        let plate = self.nearest(self.plate_at_turn(det_math::atan2(p.z, -p.y)));
        (plate, self.pose(plate).back().point(p))
    }

    /// What stands on the plate `on`, put where it is for somebody on the plate `from`: the plane's numbers
    /// to the plane's numbers, as if `from`'s plate went on flat. Nothing at all for the same plate.
    pub fn seen_from(&self, from: i64, on: i64) -> Pose {
        self.seen_turned(from, on, 0.0)
    }

    /// The same where what `on` is a plate of has turned `by` radians further than what `from` is a plate of
    /// (`crate::ring_turns`).
    pub fn seen_turned(&self, from: i64, on: i64, by: f64) -> Pose {
        if from == on && by == 0.0 {
            return Pose::NONE;
        }
        let (f, o) = (self.plate(from), self.plate(on));
        let turn = round_the_axis(f.turn - o.turn - by);
        Pose { turn, off: turn * DVec3::new(0.0, -o.level_m, -o.middle()) + DVec3::new(0.0, f.level_m, f.middle()) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drums::Drums;
    use crate::ship_gen::{generate, GenData, RingPlan};

    /// The steel ship's rings, its rules, and each ring's floor with r0-32-0's row at the plane's x 0.
    fn floors() -> (GenData, Vec<RingPlan>, Vec<Floor>) {
        let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let d = GenData::load(&dir).expect("the generator's data loads");
        let drums = Drums::load(&dir).expect("drums.ron loads");
        let order = &d.orders.iter().find(|(id, _)| *id == drums.world_ship).expect("the world ship's order").1;
        let rings = generate(&drums.world_ship, order, &d.rules, &d.bow).rings;
        let origin = rings[0].x0 + rings[0].grid.row_x(&d.rules, 32);
        let floors = rings.iter().map(|r| Floor::new(r, origin).expect("a ring has a floor")).collect();
        (d, rings, floors)
    }

    /// A WAY BENDS WHERE THE FLOOR DOES (2026-12-24, found by a review: a way drawn straight from end to end went under the
    /// floor past a joint): both ways round, each stretch lies on one plate, on the same straight way over the plane, and a way on
    /// one plate or along a joint is as it was.
    #[test]
    fn floor_a_way_has_a_point_at_every_joint() {
        let (.., floors) = floors();
        let f = &floors[0];
        let (a, b) = (Vec3::new(3.0, 0.2, -30.0), Vec3::new(33.0, 0.2, 270.0));
        for way in [[a, b], [b, a]] {
            let cut = f.over_joints(&way);
            assert_eq!((cut[0], cut[cut.len() - 1]), (way[0], way[1]));
            assert!(cut.len() > 6, "{cut:?}");
            for w in cut.windows(2) {
                let mid = (w[0] + w[1]) * 0.5;
                let [lo, hi] = f.plate(f.plate_at(f64::from(mid.z))).z;
                assert!(w.iter().all(|p| (lo - 1e-3..=hi + 1e-3).contains(&f64::from(p.z))), "{w:?} over {lo} to {hi}");
                assert!((mid.x - (3.0 + (mid.z + 30.0) / 10.0)).abs() < 1e-3, "{mid} is off the way");
            }
        }
        let still = [Vec3::new(1.0, 0.0, 3.0), Vec3::new(9.0, 0.0, 55.0), Vec3::new(20.0, 0.0, 55.0)];
        assert_eq!(f.over_joints(&still), still);
        assert!(f.over_joints(&[]).is_empty());
    }

    /// EVERY PLATE MEETS ITS NEIGHBOUR (section 11.1: nothing floats and nothing steps): the ways' top on
    /// both sides of each joint, the last one's back to the first included, is the same place in the ring
    /// to 2 cm along the floor and 1 mm up or down.
    #[test]
    fn floor_plates_meet_all_the_way_round() {
        let (_, rings, floors) = floors();
        for (ring, f) in rings.iter().zip(&floors) {
            assert_eq!(f.plates() as u64, ring.grid.cells_around + ring.grid.blocks);
            assert!((f.pose(0).point(DVec3::new(5.0, 1.0, -3.0)) - f.pose(f.plates()).point(DVec3::new(5.0, 1.0, f.round_m() - 3.0))).length() < 1e-6, "a whole way round is the same place");
            for k in 0..f.plates() {
                let next = k + 1;
                let (a, b) = (f.plate(k), f.plate(next));
                let here = f.pose(k).point(DVec3::new(10.0, 0.0, a.z[1]));
                let there = f.pose(next).point(DVec3::new(10.0, 0.0, b.z[0]));
                let out = |p: DVec3| p.y.hypot(p.z);
                assert!((here - there).length() < 0.02, "plates {k} and {next} are {} m apart", (here - there).length());
                assert!((out(here) - out(there)).abs() < 0.001, "a step of {} m from plate {k} to {next}", out(here) - out(there));
            }
        }
    }

    /// The ground never lies outside the circle the grid was sized on, so whatever reaches down to it reaches
    /// the ground: from nothing at a joint to 17 cm in the middle of a cell. `rise` says the same as the plates.
    #[test]
    fn floor_the_ground_is_on_the_circle_or_inside_it() {
        let (_, rings, floors) = floors();
        let (r, f) = (rings[0].radius_m, &floors[0]);
        for i in 0..=20_000 {
            let p = f.to_plan(DVec3::new(0.0, -LEVEL_M, -11.5 + 459.0 * f64::from(i) / 20_000.0));
            let over = r - p.y.hypot(p.z);
            assert!((-1e-4..0.17).contains(&over), "{over} m over the circle");
            assert!((f.rise(p.z.atan2(-p.y)) - over).abs() < 2e-4, "rise says {}, the plate {over}", f.rise(p.z.atan2(-p.y)));
        }
        let middle = f.rise(f.plate(1).turn);
        assert!((0.16..0.17).contains(&middle), "{middle}");
    }

    /// UNDER THE HOMES NOTHING SKIPS: a walker or a cart that goes over a joint on the lowest floor, or on a tram's platform, is where it was a moment
    /// ago, though the plates are longer there than the plane says; and it never goes more than a tenth faster or slower for it.
    #[test]
    fn floor_what_moves_under_the_homes_goes_over_a_joint_without_a_skip() {
        let (_, _, floors) = floors();
        let f = &floors[0];
        let seen = |plate: i64, z: f64, y: f64| f.pose(plate).point(DVec3::new(3.0, y, z + f.over_a_joint(DVec3::new(3.0, y, z))));
        for (plate, y) in (-3..9).flat_map(|n| [(n, -18.0), (n, -9.0), (n, -16.4)]) {
            let joint = f.plate(plate).z[1];
            let plain = (f.pose(plate).point(DVec3::new(3.0, y, joint)) - f.pose(plate + 1).point(DVec3::new(3.0, y, joint))).length();
            let skips = (seen(plate, joint - 1e-4, y) - seen(plate + 1, joint + 1e-4, y)).length();
            assert!(skips < 0.004 && plain > 0.1, "{y} m, over the end of {plate}: {skips} m, and {plain} without");
        }
        for k in 0..2_400 {
            let z = -14.0 + f64::from(k) * 0.1;
            if f.plate_at(z) == f.plate_at(z + 0.1) {
                let on = 0.1 + f.over_a_joint(DVec3::new(0.0, -18.0, z + 0.1)) - f.over_a_joint(DVec3::new(0.0, -18.0, z));
                assert!((0.09..0.11).contains(&on), "{z}: {on}");
            }
        }
        assert_eq!(f.over_a_joint(DVec3::new(0.0, 0.0, 54.9)), 0.0, "at home nothing is moved");
    }

    /// What stands on the ground stands where the plane says, up straight from its plate, and `round_at` is where a
    /// place on the plane is round the ring.
    #[test]
    fn floor_a_thing_stands_on_its_plate() {
        let (_, _, floors) = floors();
        let f = &floors[0];
        for z in [-60.0, -4.0, 0.5, 27.5, 54.0, 200.0, 7_000.0, -7_000.0] {
            let (foot, turn) = f.standing(100.0 + f.origin_x, f.round_at(z) / f.radius_m);
            let plate = f.pose(f.plate_at(z));
            assert!((foot - plate.point(DVec3::new(100.0, -LEVEL_M, z))).length() < 1e-6, "{z}: {foot}");
            assert!((DQuat::from_rotation_x(-turn) * DVec3::Y - plate.turn * DVec3::Y).length() < 1e-9, "{z}: it leans");
        }
    }

    /// THE GROUND HAS NO END (F2): all the way round every street and along every cross path there is paving
    /// a centimetre under the homes' floors, on the plots grass, and past the ring's ends nothing. And somebody
    /// walking on past half way comes back to their own door in the numbers they left it in.
    #[test]
    fn floor_the_streets_run_right_round() {
        let (d, rings, floors) = floors();
        for (ring, f) in rings.iter().zip(&floors) {
            let g = &ring.grid;
            let x = |from_end: f64| ring.x0 - f.origin_x + from_end;
            for street in [0, 1, 17, g.pairs] {
                let middle = x(g.round_path_x(street) + g.round_path_m / 2.0);
                for i in 0..7_200 {
                    assert_eq!(f.ground_y(middle, f64::from(i) * 2.0 + 0.3), Some(PATH_DEPTH_M - LEVEL_M), "street {street}, {} m round", i * 2);
                }
            }
            for row in [0, 1, 32, g.rows - 1] {
                let plot = x(g.row_x(&d.rules, row) + d.rules.grid.cell_along_m / 2.0);
                assert_eq!((f.ground_y(plot, 20.0), f.ground_y(plot, -4.0)), (Some(-LEVEL_M), Some(PATH_DEPTH_M - LEVEL_M)), "row {row}: a plot, and Main Street beside it");
            }
            assert_eq!((f.ground_y(x(-0.5), 0.0), f.ground_y(x(g.length_m + 0.5), 0.0)), (None, None), "past the ends");
            // Once round, a metre at a time.
            let (mut z, mut most) = (20.0, 0.0f64);
            for _ in 0..f.round_m() as usize {
                z = f.nearest_z(z + 1.0);
                most = most.max(z.abs());
            }
            assert!((z - 20.0).abs() < 1e-6, "home again at {z}");
            assert!(most < f.round_m() / 2.0 + 60.0, "{most} m from p1");
        }
    }

    /// The joints are where the plates change, each once: a block has five, the ring 320.
    #[test]
    fn floor_joints_are_where_the_plates_change() {
        let (_, _, floors) = floors();
        let f = &floors[0];
        let joints: Vec<f64> = f.joints(1e-9, TAU + 1e-9).collect();
        let all = f.plates() as usize;
        assert_eq!((joints.len(), f.joints_between(1e-9, TAU + 1e-9)), (all, all));
        for (k, t) in joints.iter().enumerate() {
            assert_eq!((f.plate_at_turn(t - 1e-9), f.plate_at_turn(t + 1e-9)), (k as i64, k as i64 + 1), "joint {k}");
            assert!(f.rise(*t).abs() < 1e-9, "the ground is on the circle at joint {k}");
        }
        assert_eq!(f.joints(joints[3] - 1e-6, joints[7] + 1e-6).collect::<Vec<_>>(), joints[3..=7]);
        assert_eq!((f.joints_between(joints[3] + 1e-6, joints[4] - 1e-6), f.joints_between(0.0, 0.0)), (0, 0));
        assert!((f.most_rise_m() - f.rise(f.plate(1).turn)).abs() < 1e-9);
    }

    /// THERE AND BACK, anywhere: a place at head height in every plate of both rings comes back from the
    /// plan's metres to the same plate and the same numbers, and the pictures of it from another plate and
    /// from its own agree.
    #[test]
    fn floor_goes_to_the_ring_and_back() {
        let (_, _, floors) = floors();
        for f in &floors {
            let first = -(f.plates() / 2);
            for k in first..first + f.plates() {
                let p = f.plate(k);
                for share in [0.02, 0.5, 0.98] {
                    let at = DVec3::new(-900.0, 1.7, p.z[0] + share * (p.z[1] - p.z[0]));
                    let plan = f.to_plan(at);
                    let (plate, back) = f.to_plane(plan);
                    assert_eq!((plate, f.plate_at(at.z)), (k, k));
                    assert!((back - at).length() < 1e-6, "plate {k}: {at} came back as {back}");
                    // Seen from the plate a quarter of the way round, and put in the ring from there.
                    let from = k + f.plates() / 4;
                    let seen = f.pose(from).point(f.seen_from(from, k).point(at));
                    assert!((seen - plan).length() < 1e-6, "plate {k} seen from {from}: {seen}, not {plan}");
                }
            }
        }
    }

    /// The plane's numbers: r0-32-0's corner is its zero, every cell's corner is on a half metre from it, Main
    /// Street is the 11.5 m before column 0 with the last column across it, the next avenue is 7.5 m wide and the next town
    /// centre's as wide as Main Street, and both rings lie on it.
    #[test]
    fn floor_every_cell_starts_on_a_half_metre() {
        let (d, rings, floors) = floors();
        let corner = |i: usize, row: u64, col: u64| floors[i].cell_corner(rings[i].x0 + rings[i].grid.row_x(&d.rules, row), col);
        assert_eq!(corner(0, 32, 0), DVec3::ZERO);
        let g = &rings[0].grid;
        for (row, col) in [(0, 0), (1, 1), (33, 4), (70, 100), (12, 32), (12, 31), (g.rows - 1, g.cells_around - 1)] {
            let c = corner(0, row, col);
            assert!((c.x - c.x.round()).abs() < 1e-6 && (c.z * 2.0 - (c.z * 2.0).round()).abs() < 1e-6, "row {row} column {col} starts at {c}");
            assert_eq!(corner(1, row, col).z, c.z);
            assert!(corner(1, row, col).x > c.x + rings[0].grid.length_m, "the second ring is further along");
        }
        let f = &floors[0];
        assert_eq!(f.plate(0).z, [-11.5, 0.0]);
        assert_eq!((f.plate(5).z, f.plate(40).z), ([220.0, 227.5], [1812.5, 1824.0]), "the avenue after the first block, and the next town centre's");
        assert_eq!(corner(0, 32, g.cells_around - 1).z, -11.5 - 55.0, "the last column is across Main Street");
        assert_eq!((f.plate_at(-66.0), f.plate_at(-4.0), f.plate_at(1.0), f.plate_of(0)), (-1, 0, HOME, HOME));
        assert_eq!((f.plate_at(f.round_m() + 1.0), f.nearest(f.plates() + 1)), (f.plates() + 1, 1), "the plane goes on, the ring comes round");
    }
}
