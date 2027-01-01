//! ON FOOT OVER THE LOWEST FLOOR (2027-01-01, docs/design/ship-network.md step 1f): the line a person walks between two places down there, for the
//! directions ("Guide me", route.rs). The floor is the same everywhere, halls and strips of pods by turns with a door in the fire
//! wall at every home, so the way is arithmetic and nothing of it is kept: along a hall beside its road or its fore wall, across a strip by
//! the doors nearest to where you are or to where you go, and through a strip down its middle, a step aside of every pod that stands there:
//! those of its two rows of homes reach its middle from both sides, each at its own place round the ring.

use glam::Vec3;

use super::kinds::Traffic;
use super::lowest::{Lowest, Side, Under, AGAINST_M};

/// How far from a hall's aft edge people walk: beside the road's drain.
const BESIDE_ROAD_M: f64 = 8.6;
/// Between two places so near a hall's fore wall people walk along it, and how far from it: clear of the posts there, and outside the
/// landing fields' line.
const NEAR_WALL_M: f64 = 3.0;
const BESIDE_WALL_M: f64 = 1.4;
/// How far fore of a strip's middle: clear of a tram stop's foot, which reaches nearly there.
const BESIDE_MIDDLE_M: f64 = 0.5;
/// How far from a strip's middle where a pod stands on the other side: clear of the shelf at its side.
const ASIDE_M: f64 = 1.2;
/// So far before a pod somebody is beside its wall's line, and so much farther they begin to step aside.
const BEFORE_POD_M: (f64, f64) = (0.5, 2.0);
/// A step before a door and one past it.
const STEP_M: f64 = 0.9;
/// So near a door's middle round the ring somebody at its wall goes straight on through it.
const IN_ITS_WAY_M: f64 = 0.6;
/// So far along the ship and round it a straight way through a yard keeps from a pod: clear of the shelf at its side, and of its walls.
const ROUND_POD_M: (f64, f64) = (1.1, 0.5);
/// So near to each other round the ring two places are walked between straight.
const STRAIGHT_M: f64 = 6.0;
/// How many plates round about a door is looked for.
const LOOKS: i64 = 12;
/// Up to how many walls between two places the way is also looked for by their own nearest doors.
const NEAR_WALLS: usize = 12;

/// What the floor is called among the places of a walk (`route::WayPlace::id`).
pub const PLACE: &str = "lowest:floor";

type At = (f64, f64);

impl Lowest {
    /// The way on foot from `a` to `b`, both on this floor; none where no door leads there. `b` counted round the ring as near to `a` as it is.
    pub fn walk(&self, a: Vec3, b: Vec3) -> Option<Vec<Vec3>> {
        let (here, there) = ((f64::from(a.x), f64::from(a.z)), (f64::from(b.x), f64::from(b.z)));
        // In a stop's own doorway you are on your way out of it, into the hall: no other way leads from there.
        let (from, to) = (self.out_of_a_stops_door(here), self.out_of_a_stops_door(there));
        // (And who is between that step and somebody there goes straight on to them.)
        if there != to && (here.0 - there.0).abs() <= (to.0 - there.0).abs() && (here.1 - there.1).abs() < IN_ITS_WAY_M {
            return Some(vec![a, b]);
        }
        // The first wall and the last one also by the doors nearest to where you are and where you go; not on a long walk, where it is a few
        // metres in a thousand and work for every wall between.
        let ends = [(false, false), (true, false), (false, true), (true, true)];
        let tries = if self.space(from.0).abs_diff(self.space(to.0)) <= NEAR_WALLS { &ends[..] } else { &ends[..1] };
        let ways = [from.1, to.1].into_iter().flat_map(|z| self.crossings(z)).flat_map(|z| tries.iter().map(move |e| (z, *e))).filter_map(|(z, e)| self.by_doors_at(from, to, z, e));
        let way = ways.min_by(|p, q| long(p).total_cmp(&long(q)))?;
        let way = std::iter::once(here).chain(way).chain([there]);
        let mut out: Vec<Vec3> = way.map(|(x, z)| Vec3::new(x as f32, self.y as f32, z as f32)).collect();
        out.dedup_by(|q, p| q.distance(*p) < 0.02);
        Some(out)
    }

    /// Where `p` is, or, between a stop's own door and the fire wall it stands against, the step past that wall.
    fn out_of_a_stops_door(&self, p: At) -> At {
        let space = self.space(p.0);
        let its = |side: Side| (self.wall_x(space / 2, side) - p.0).abs() < AGAINST_M;
        let door = self.through.iter().find(|t| space == t.strip * 2 + 1 && its(t.side) && (t.opening.z[0]..=t.opening.z[1]).contains(&p.1));
        door.map_or(p, |t| (self.wall_x(t.strip, t.side) + if t.side == Side::Aft { STEP_M } else { -STEP_M }, p.1))
    }

    /// Where somebody at `z` may cross halls and strips: right there, where their plate meets the next ones (the doors of the homes on both
    /// sides of a joint are 5 m apart), and by the nearest lane each way, which runs straight through them all.
    fn crossings(&self, z: f64) -> impl Iterator<Item = f64> + '_ {
        let n = self.floor.plate_at(z);
        let lane = move |on: i64| (0..=LOOKS).map(|k| n + on * k).find(|k| matches!(self.under(*k), Under::Lane { .. })).map(|k| self.floor.plate(k).middle());
        std::iter::once(z).chain(self.floor.plate(n).z).chain(lane(-1)).chain(lane(1))
    }

    /// Halls and strips by turns from the glass end: 0 the first hall, 1 the first strip.
    fn space(&self, x: f64) -> usize {
        let k = self.strips.iter().position(|s| x < s[1]).unwrap_or(self.strips.len());
        if k < self.strips.len() && x > self.strips[k][0] { k * 2 + 1 } else { k * 2 }
    }

    /// The way through every wall between by the doors nearest to `z`; with `ends`, the first wall by the door nearest to `from` and the
    /// last by the one nearest to `to`.
    fn by_doors_at(&self, from: At, to: At, z: f64, ends: (bool, bool)) -> Option<Vec<At>> {
        let (mut here, goal) = (self.space(from.0), self.space(to.0));
        let (mut out, mut z, start) = (vec![from], z, here);
        while here != goal {
            let next = if goal > here { here + 1 } else { here - 1 };
            let strip = if here % 2 == 1 { here / 2 } else { next / 2 };
            let side = if (here < next) == (here % 2 == 0) { Side::Fore } else { Side::Aft };
            let on = if here < next { 1.0 } else { -1.0 };
            let end = if ends.0 && here == start { Some(from.1) } else if ends.1 && next == goal { Some(to.1) } else { None };
            let (wall, door) = (self.wall_x(strip, side), self.door_near(strip, side, end.unwrap_or(z))?);
            let step = (wall - on * STEP_M, door);
            // Somebody between the step before the door and its wall goes straight on, not back to the step first.
            if out.len() > 1 || (from.0 - step.0) * on <= 0.0 || (from.1 - door).abs() > IN_ITS_WAY_M {
                self.within(here, &mut out, step);
            }
            out.push((wall + on * STEP_M, door));
            (here, z) = (next, if end.is_some() { z } else { door });
        }
        self.within(goal, &mut out, to);
        Some(out)
    }

    /// On to `to` inside one hall or strip.
    fn within(&self, space: usize, out: &mut Vec<At>, to: At) {
        let Some(&from) = out.last() else { return };
        let far = (to.1 - from.1).abs() > STRAIGHT_M;
        if space % 2 == 1 && (to.1 - from.1).abs() > 0.6 && (far || !self.open_yard(space / 2, from, to)) {
            self.past_the_pods(space / 2, out, from.1, to.1);
        } else if far && space % 2 == 0 {
            let [fore, aft] = self.halls[space / 2];
            // (The last hall is turned half round: its road is at its fore wall.)
            let along_the_wall = space / 2 + 1 < self.halls.len() && from.0.max(to.0) < fore + NEAR_WALL_M;
            let x = if along_the_wall { fore + BESIDE_WALL_M } else { aft - BESIDE_ROAD_M };
            out.extend([(x, from.1), (x, to.1)]);
        }
        out.push(to);
    }

    /// Whether the straight way from `a` to `b` in `strip` goes over the yards alone: past every pod, and where no tram stops.
    fn open_yard(&self, strip: usize, a: At, b: At) -> bool {
        let mut plates = self.floor.plate_at(a.1.min(b.1) - ROUND_POD_M.1)..=self.floor.plate_at(a.1.max(b.1) + ROUND_POD_M.1);
        plates.all(|n| {
            let (Under::Cell(col), [z0, z1]) = (self.under(n), self.floor.plate(n).z) else { return false };
            let pods = Self::rows_of(strip).into_iter().zip([false, true]).filter(|(row, _)| self.is_home(*row, col));
            let mut boxes = pods.flat_map(|(row, aft)| [self.pod.room, self.pod.refuge, self.pod.shaft].map(|b| (row, if aft { self.pod.turned((self.cell.0 as f32, self.cell.1 as f32), b) } else { b })));
            let stop = self.through.iter().any(|t| t.strip == strip && (z0..z1).contains(&t.opening.z[0]));
            !stop && !boxes.any(|(row, (lo, hi))| {
                let (x, z) = (self.row_x(row), z0);
                let lo = (x + f64::from(lo.x) - ROUND_POD_M.0, z + f64::from(lo.z) - ROUND_POD_M.1);
                let hi = (x + f64::from(hi.x) + ROUND_POD_M.0, z + f64::from(hi.z) + ROUND_POD_M.1);
                crosses(a, b, lo, hi)
            })
        })
    }

    /// Through `strip` from `a` to `b` round the ring.
    fn past_the_pods(&self, strip: usize, out: &mut Vec<At>, a: f64, b: f64) {
        let s = self.strips[strip];
        let middle = (s[0] + s[1]) * 0.5;
        // Each pod on the way: where one is beside it, and the line past it.
        let (near, far) = (self.floor.plate_at(a.min(b) - BEFORE_POD_M.1), self.floor.plate_at(a.max(b) + BEFORE_POD_M.1));
        let mut pods: Vec<([f64; 2], f64)> = Vec::new();
        for n in near..=far {
            let Under::Cell(col) = self.under(n) else { continue };
            let z0 = self.floor.plate(n).z[0];
            let (from, to) = (f64::from(self.pod.room.0.z) - BEFORE_POD_M.0, f64::from(self.pod.refuge.1.z) + BEFORE_POD_M.0);
            for (_, aft) in Self::rows_of(strip).into_iter().zip([false, true]).filter(|(row, _)| self.is_home(*row, col)) {
                let (z, x) = if aft { ([z0 + self.cell.1 - to, z0 + self.cell.1 - from], middle - ASIDE_M) } else { ([z0 + from, z0 + to], middle + ASIDE_M) };
                pods.push((z, x));
            }
        }
        // Where the line turns, and where it lies at `z`: the middle, or aside of a pod, and slantwise from one to the other.
        let mut turns: Vec<f64> = pods.iter().flat_map(|(p, _)| [p[0] - BEFORE_POD_M.1, p[0], p[1], p[1] + BEFORE_POD_M.1]).collect();
        turns.sort_by(f64::total_cmp);
        let turn = |z: f64| pods.iter().find(|(p, _)| (p[0]..=p[1]).contains(&z)).map_or(middle - BESIDE_MIDDLE_M, |(_, x)| *x);
        let line = |z: f64| {
            let k = turns.partition_point(|t| *t <= z);
            match (k.checked_sub(1).map(|k| turns[k]), turns.get(k)) {
                (Some(p), Some(q)) => turn(p) + (turn(*q) - turn(p)) * (z - p) / (q - p).max(1e-6),
                _ => turn(z),
            }
        };
        let mut turns: Vec<f64> = turns.iter().copied().filter(|z| (a.min(b)..a.max(b)).contains(z)).collect();
        if a > b {
            turns.reverse();
        }
        out.extend(std::iter::once(a).chain(turns).chain([b]).map(|z| (line(z), z)));
    }

    /// Where a person goes through the wall on `side` of `strip` nearest to `z`.
    fn door_near(&self, strip: usize, side: Side, z: f64) -> Option<f64> {
        let n = self.floor.plate_at(z);
        // In a lane people walk where the carts drive, not among the cars.
        let feet = self.lane.across.iter().position(|b| b.takes.contains(&Traffic::Cart)).map(|k| k.checked_sub(1).map_or(0.0, |k| f64::from(self.lane.across[k].to_m)));
        let mut best: Option<f64> = None;
        // From the nearest plate outward on both sides, as long as one may hold a nearer door than was found.
        for k in (0..=LOOKS).flat_map(|d| [n - d, n + d]) {
            if best.is_some_and(|b| (b - z).abs() < self.floor.plate(k).z.map(|e| (e - z).abs()).into_iter().fold(f64::MAX, f64::min) && k != n) {
                continue;
            }
            let lane = matches!(self.under(k), Under::Lane { .. });
            for o in self.yard_openings(strip, side, k).into_iter().filter(|o| o.sill_m < 0.3) {
                let (lo, hi) = if lane { (o.z[0] + feet.unwrap_or(0.0) + 0.8, o.z[1] - 0.8) } else { ((o.z[0] + o.z[1]) * 0.5, (o.z[0] + o.z[1]) * 0.5) };
                let at = z.clamp(lo, hi);
                if best.is_none_or(|b| (at - z).abs() < (b - z).abs()) {
                    best = Some(at);
                }
            }
        }
        best
    }
}

/// Whether the line from `a` to `b` touches the box from `lo` to `hi`.
fn crosses(a: At, b: At, lo: At, hi: At) -> bool {
    let (mut from, mut to) = (0.0_f64, 1.0_f64);
    for (a, b, lo, hi) in [(a.0, b.0, lo.0, hi.0), (a.1, b.1, lo.1, hi.1)] {
        let d = b - a;
        if d.abs() < 1e-9 {
            if a < lo || a > hi {
                return false;
            }
            continue;
        }
        let (p, q) = ((lo - a) / d, (hi - a) / d);
        (from, to) = (from.max(p.min(q)), to.min(p.max(q)));
    }
    from <= to
}

fn long(way: &[At]) -> f64 {
    way.windows(2).map(|w| crate::det_math::hypot(w[1].0 - w[0].0, w[1].1 - w[0].1)).sum()
}

#[cfg(test)]
#[path = "walk_tests.rs"]
mod tests;
