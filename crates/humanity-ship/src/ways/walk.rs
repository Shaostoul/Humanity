//! ON FOOT OVER THE LOWEST FLOOR (2027-01-01, docs/design/ship-network.md step 1f): the line a person walks between two places down there, for the
//! directions ("Guide me", route.rs). The floor is the same everywhere, halls and strips of pods by turns with a door in the fire
//! wall at every home, so the way is arithmetic and nothing of it is kept: along a hall beside its road, across a strip by
//! the doors nearest to where you are or to where you go, and through a strip down its middle, between the pods.

use glam::Vec3;

use super::kinds::Traffic;
use super::lowest::{Lowest, Side, Under};

/// How far from a hall's aft edge people walk: beside the road's drain.
const BESIDE_ROAD_M: f64 = 8.6;
/// How far fore of a strip's middle: clear of a tram stop's foot, which reaches nearly there.
const BESIDE_MIDDLE_M: f64 = 0.5;
/// A step before a door and one past it.
const STEP_M: f64 = 0.9;
/// So near to each other round the ring two places are walked between straight.
const STRAIGHT_M: f64 = 6.0;
/// How many plates round about a door is looked for.
const LOOKS: i64 = 12;

/// What the floor is called among the places of a walk (`route::WayPlace::id`).
pub const PLACE: &str = "lowest:floor";

type At = (f64, f64);

impl Lowest {
    /// The way on foot from `a` to `b`, both on this floor; none where no door leads there. `b` counted round the ring as near to `a` as it is.
    pub fn walk(&self, a: Vec3, b: Vec3) -> Option<Vec<Vec3>> {
        let (from, to) = ((f64::from(a.x), f64::from(a.z)), (f64::from(b.x), f64::from(b.z)));
        let ways = [from.1, to.1].into_iter().filter_map(|z| self.by_doors_at(from, to, z));
        let way = ways.min_by(|p, q| long(p).total_cmp(&long(q)))?;
        let mut out: Vec<Vec3> = way.into_iter().map(|(x, z)| Vec3::new(x as f32, self.y as f32, z as f32)).collect();
        out.dedup_by(|q, p| q.distance(*p) < 0.02);
        Some(out)
    }

    /// Halls and strips by turns from the glass end: 0 the first hall, 1 the first strip.
    fn space(&self, x: f64) -> usize {
        let k = self.strips.iter().position(|s| x < s[1]).unwrap_or(self.strips.len());
        if k < self.strips.len() && x > self.strips[k][0] { k * 2 + 1 } else { k * 2 }
    }

    /// The way through every wall between by the doors nearest to `z`.
    fn by_doors_at(&self, from: At, to: At, z: f64) -> Option<Vec<At>> {
        let (mut here, goal) = (self.space(from.0), self.space(to.0));
        let (mut out, mut z) = (vec![from], z);
        while here != goal {
            let next = if goal > here { here + 1 } else { here - 1 };
            let strip = if here % 2 == 1 { here / 2 } else { next / 2 };
            let side = if (here < next) == (here % 2 == 0) { Side::Fore } else { Side::Aft };
            let on = if here < next { 1.0 } else { -1.0 };
            let (wall, door) = (self.wall_x(strip, side), self.door_near(strip, side, z)?);
            self.within(here, &mut out, (wall - on * STEP_M, door));
            out.push((wall + on * STEP_M, door));
            (here, z) = (next, door);
        }
        self.within(goal, &mut out, to);
        Some(out)
    }

    /// On to `to` inside one hall or strip.
    fn within(&self, space: usize, out: &mut Vec<At>, to: At) {
        let Some(&from) = out.last() else { return };
        let far = (to.1 - from.1).abs() > STRAIGHT_M;
        if space % 2 == 1 && (to.1 - from.1).abs() > 0.6 {
            let s = self.strips[space / 2];
            let x = (s[0] + s[1]) * 0.5 - BESIDE_MIDDLE_M;
            out.extend([(x, from.1), (x, to.1)]);
        } else if far && space % 2 == 0 {
            let x = self.halls[space / 2][1] - BESIDE_ROAD_M;
            out.extend([(x, from.1), (x, to.1)]);
        }
        out.push(to);
    }

    /// Where a person goes through the wall on `side` of `strip` nearest to `z`.
    fn door_near(&self, strip: usize, side: Side, z: f64) -> Option<f64> {
        let n = self.floor.plate_at(z);
        // In a lane people walk where the carts drive, not among the cars.
        let feet = self.lane.across.iter().position(|b| b.takes.contains(&Traffic::Cart)).map(|k| k.checked_sub(1).map_or(0.0, |k| f64::from(self.lane.across[k].to_m)));
        let mut best: Option<f64> = None;
        // From the nearest plate outward, and one more after a door has been found.
        for k in (0..=LOOKS).flat_map(|d| [n - d, n + d]) {
            if best.is_some_and(|b| (b - z).abs() < self.floor.plate(k).z.map(|e| (e - z).abs()).into_iter().fold(f64::MAX, f64::min) && k != n) {
                break;
            }
            let lane = matches!(self.under(k), Under::Lane { .. });
            for o in self.openings(strip, side, k).into_iter().filter(|o| o.sill_m < 0.3) {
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

fn long(way: &[At]) -> f64 {
    way.windows(2).map(|w| crate::det_math::hypot(w[1].0 - w[0].0, w[1].1 - w[0].1)).sum()
}

#[cfg(test)]
#[path = "walk_tests.rs"]
mod tests;
