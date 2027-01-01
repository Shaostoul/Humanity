//! THE CARTS THAT GO ROUND THE HOMES' PODS (2027-01-01, docs/design/ship-network.md section 3.2 and step 1c): where each one is at a
//! moment. Like the trams (crates/humanity-ship/src/tram.rs): a time goes in, a place comes out; nobody drives it, nothing is
//! sent, and whoever joins sees what everybody sees. A cart nobody is near is not worked out at all.
//!
//! A ROUND is two strips of pods and the two blocks between two lanes: in through the one strip with the ring's turn, over by
//! the lane, back through the other, and home by the other lane. In a strip it winds between the pods, which stand by turns on
//! either side of it, and stops at each home's shelf beside its roller door. The numbers are data/ways/carts.ron's; the pods', the
//! strips' and the lanes' places are `Lowest`'s, so a pod moved in its file moves its shelf and its cart.

use std::path::Path;

use glam::Vec3;
use serde::{Deserialize, Serialize};

use super::lowest::{Lowest, Under};
use crate::tram::Running;

pub const CARTS_FILE: &str = "ways/carts.ron";

/// A piece of the cart that rolls by itself, metres.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rolls {
    pub long_m: f32,
    pub wide_m: f32,
    /// How high its deck is over the floor.
    pub deck_m: f32,
}

/// The shelf outside every pod, where a crate waits for the cart or for you.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shelf {
    pub long_m: f32,
    pub deep_m: f32,
    /// How far it stands from the pod's corner by the roller door.
    pub from_corner_m: f32,
    /// How high its boards are.
    pub boards_m: Vec<f32>,
}

/// data/ways/carts.ron.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Carts {
    pub every_s: f64,
    pub running: Running,
    pub blocks: i64,
    pub turn_m: f32,
    pub tug: Rolls,
    pub trolley: Rolls,
    pub trolleys: u32,
    pub gap_m: f32,
    pub shelf: Shelf,
    pub beside_m: f32,
    pub crate_m: (f32, f32, f32),
}

impl Carts {
    pub fn load(data_dir: &Path) -> Result<Carts, String> {
        let text = std::fs::read_to_string(data_dir.join(CARTS_FILE)).map_err(|e| format!("data/{CARTS_FILE}: {e}"))?;
        Carts::from_ron(&text)
    }

    pub fn from_ron(text: &str) -> Result<Carts, String> {
        let c: Carts = ron::from_str(text).map_err(|e| format!("data/{CARTS_FILE}: {e}"))?;
        c.check().map_err(|e| format!("data/{CARTS_FILE}: {e}"))?;
        Ok(c)
    }

    fn check(&self) -> Result<(), String> {
        self.running.validate()?;
        if self.blocks < 2 || self.blocks % 2 != 0 {
            return Err(format!("`blocks` is {}: a round turns at every second avenue or every fourth, which have lanes", self.blocks));
        }
        let sizes = [self.turn_m, self.tug.long_m, self.tug.wide_m, self.trolley.long_m, self.trolley.wide_m, self.gap_m, self.shelf.long_m, self.shelf.deep_m];
        if sizes.iter().any(|v| !(*v > 0.0 && v.is_finite())) || self.every_s < 60.0 {
            return Err("every size must be over 0, and a round at least a minute".into());
        }
        Ok(())
    }

    /// How far from the tug's middle the middles of the trolleys are, one after another.
    pub fn behind_m(&self) -> impl Iterator<Item = f32> + '_ {
        let first = (self.tug.long_m + self.trolley.long_m) * 0.5 + self.gap_m;
        (0..self.trolleys).map(move |k| first + k as f32 * (self.trolley.long_m + self.gap_m))
    }

    /// The shelf of a pod as a box from its plot's corner, in the way of a home of the fore row.
    pub fn shelf_box(&self, low: &Lowest) -> (Vec3, Vec3) {
        let (_, to) = low.pod.room;
        let z = to.z - self.shelf.from_corner_m;
        let top = self.shelf.boards_m.iter().copied().fold(0.0, f32::max) + self.crate_m.2 + 0.12;
        (Vec3::new(to.x, 0.0, z - self.shelf.long_m), Vec3::new(to.x + self.shelf.deep_m, top, z))
    }

    /// The shelves near `p`, ship metres: the row and the plate of each one's home, its box, and whether it is turned half round.
    pub fn shelves_near(&self, low: &Lowest, p: Vec3, reach: f64) -> Vec<(usize, i64, (Vec3, Vec3), bool)> {
        let b = self.shelf_box(low);
        let (along, round) = low.cell_m();
        let at = |(row, n, corner): (usize, i64, Vec3)| {
            let turned = row % 2 == 1;
            let (lo, hi) = if turned { low.pod.turned((along as f32, round as f32), b) } else { b };
            (row, n, (corner + lo, corner + hi), turned)
        };
        low.pods_near(p, reach).into_iter().map(at).collect()
    }
}

/// Which round: its pair of strips from the glass end, and which pair of blocks, counted from the one Main Street lies in the middle of.
pub type Which = (usize, i64);

/// A place on a round.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    at_m: f64,
    x: f64,
    z: f64,
}

/// A stop on a round: the home whose shelf it is at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stop {
    /// Where the tug's middle stands, metres along the round from the charger.
    pub at_m: f64,
    pub row: usize,
    /// The plate of the home's cell.
    pub plate: i64,
}

/// One round, as a cart drives it.
#[derive(Debug, Clone, PartialEq)]
pub struct Round {
    pub which: Which,
    points: Vec<Point>,
    pub long_m: f64,
    pub stops: Vec<Stop>,
    y: f64,
    running: Running,
    every_s: f64,
}

/// A cart at a moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CartAt {
    pub along_m: f64,
    pub speed_m_s: f64,
    /// The stop it stands at, by its place in `Round::stops`.
    pub stands: Option<usize>,
}

impl Round {
    /// The rounds whose way may come within `reach` metres of `p`.
    pub fn near(carts: &Carts, low: &Lowest, p: Vec3, reach: f64) -> Vec<Which> {
        let (x, z) = (f64::from(p.x), f64::from(p.z));
        let per = low.floor.per();
        let middle = carts.blocks / 2;
        let strips = (0..low.strips.len() / 2).filter(|k| low.strips[k * 2][0] - reach < x && x < low.strips[k * 2 + 1][1] + reach);
        let here = (low.floor.plate_at(z) as f64 / (per * carts.blocks) as f64).round() as i64;
        let within = |j: &i64| low.floor.plate((j * carts.blocks - middle) * per).z[0] - reach < z && z < low.floor.plate((j * carts.blocks + middle) * per).z[1] + reach;
        let blocks: Vec<i64> = (here - 1..=here + 1).filter(within).collect();
        strips.flat_map(|k| blocks.iter().map(move |j| (k, *j))).collect()
    }

    /// Round `which`; None where the floor has no lanes to turn in, or no such strips.
    pub fn of(carts: &Carts, low: &Lowest, which: Which) -> Option<Round> {
        let (pair, j) = which;
        let per = low.floor.per();
        let (from, to) = ((j * carts.blocks - carts.blocks / 2) * per, (j * carts.blocks + carts.blocks / 2) * per);
        let lane = |n: i64| matches!(low.under(n), Under::Lane { .. });
        if !lane(from) || !lane(to) {
            return None;
        }
        let strips = [low.strips.get(pair * 2)?, low.strips.get(pair * 2 + 1)?];
        // Where carts drive in a lane, the band beside the cars': a round that turns there on its way out keeps to the near side of
        // it and the next one, on its way back, to the far side, so two never meet.
        let band = low.lane.across.iter().rposition(|b| b.takes.contains(&super::kinds::Traffic::Cart))?;
        let (b0, b1) = (band.checked_sub(1).map_or(0.0, |k| f64::from(low.lane.across[k].to_m)), f64::from(low.lane.across[band].to_m));
        let out_z = low.floor.plate(to).z[0] + b0 + (b1 - b0) * 0.25;
        let back_z = low.floor.plate(from).z[0] + b0 + (b1 - b0) * 0.75;
        // Beside the shelves of the fore row's pods it drives on one side of a strip's middle, beside the aft row's on the other.
        let shelf = carts.shelf_box(low);
        let aside = f64::from(shelf.1.x + carts.beside_m + carts.trolley.wide_m * 0.5);
        let ways = |s: usize| {
            let [fore, aft] = Lowest::rows_of(pair * 2 + s);
            [low.row_x(fore) + aside, low.row_x(aft) + low.cell_m().0 - aside]
        };
        // The pods it passes in a strip, in the order round the ring: how far it has to be on which side of the middle.
        let (pod_z0, pod_z1) = (f64::from(low.pod.room.0.z), f64::from(low.pod.room.1.z) + 1.5);
        let deep = low.cell_m().1;
        let passes = |s: usize| {
            let mut out: Vec<(f64, f64, f64)> = Vec::new();
            for n in (from + 1..to).filter(|n| matches!(low.under(*n), Under::Cell(_))) {
                let z = low.floor.plate(n).z[0];
                let [even, odd] = ways(s);
                // (Nothing stands so far into a cell past the aft row's pod: a tram stop's foot, at most.)
                // And in the first cell it is only just out of the lane.
                let z0 = z.max(back_z + f64::from(carts.turn_m));
                out.push((z0, z + (deep - pod_z0).max(25.0), odd));
                out.push((z + pod_z0 - 1.0, z + pod_z1, even));
            }
            out
        };
        let mut way = Way::default();
        let r = f64::from(carts.turn_m);
        let middle_x = (strips[0][1] + strips[1][0]) * 0.5;
        way.to(middle_x, back_z);
        let (first, last) = (passes(0), passes(1));
        let (x0, x1) = (first.first()?.2, first.last()?.2);
        way.turn((x0 + r, back_z), (x0 + r, back_z + r), (x0, back_z + r));
        way.winds(first.iter().copied(), 1.0);
        way.turn((x1, out_z - r), (x1 + r, out_z - r), (x1 + r, out_z));
        let (x2, x3) = (last.last()?.2, last.first()?.2);
        way.turn((x2 - r, out_z), (x2 - r, out_z - r), (x2, out_z - r));
        way.winds(last.iter().rev().map(|(a, b, x)| (*b, *a, *x)), -1.0);
        way.turn((x3, back_z + r), (x3 - r, back_z + r), (x3 - r, back_z));
        way.to(middle_x, back_z);
        let long_m = way.0.last()?.at_m;
        // It stops with its first trolley beside the shelf.
        let trolley = f64::from(carts.behind_m().next().unwrap_or(0.0));
        let beside = f64::from(shelf.0.z + shelf.1.z) * 0.5;
        let mut stops = Vec::new();
        for (s, on) in [(0usize, 1.0), (1, -1.0)] {
            for (k, row) in Lowest::rows_of(pair * 2 + s).into_iter().enumerate() {
                for n in from + 1..to {
                    let Under::Cell(col) = low.under(n) else { continue };
                    if !low.is_home(row, col) {
                        continue;
                    }
                    let z = low.floor.plate(n).z[0] + if k == 0 { beside } else { deep - beside };
                    if let Some(at_m) = way.at(ways(s)[k], z, on) {
                        stops.push(Stop { at_m: at_m + trolley, row, plate: low.floor.nearest(n) });
                    }
                }
            }
        }
        stops.sort_by(|a, b| a.at_m.total_cmp(&b.at_m));
        let round = Round { which, points: way.0, long_m, stops, y: low.y, running: carts.running.clone(), every_s: carts.every_s };
        Some(round)
    }

    /// The legs of it in order: where each ends, metres along, how long it drives there, and the stop it then stands at.
    fn legs(&self) -> impl Iterator<Item = (f64, f64, Option<usize>)> + '_ {
        let ends = self.stops.iter().enumerate().map(|(k, s)| (s.at_m, Some(k))).chain([(self.long_m, None)]);
        let mut from = 0.0;
        ends.map(move |(to, stop)| {
            let was = std::mem::replace(&mut from, to);
            (was, to, stop)
        })
    }

    /// How long it is on its way, all its stops and hops, seconds: the rest of `every_s` it stands at its charger.
    pub fn busy_s(&self) -> f64 {
        self.legs().map(|(a, b, stop)| self.running.hop_s(b - a) + if stop.is_some() { self.running.stand_s } else { 0.0 }).sum()
    }

    /// The cart at `now_s` seconds: it sets off on every whole `every_s`.
    pub fn at(&self, now_s: f64) -> CartAt {
        let mut t = now_s.rem_euclid(self.every_s);
        for (a, b, stop) in self.legs() {
            let hop = self.running.hop_s(b - a);
            if t < hop {
                let (d, v) = self.running.along(b - a, t);
                return CartAt { along_m: a + d, speed_m_s: v, stands: None };
            }
            t -= hop;
            if let Some(k) = stop {
                if t < self.running.stand_s {
                    return CartAt { along_m: b, speed_m_s: 0.0, stands: Some(k) };
                }
                t -= self.running.stand_s;
            }
        }
        CartAt { along_m: self.long_m, speed_m_s: 0.0, stands: None }
    }

    /// Seconds from `now_s` until it stands at stop `k`: 0 while it does.
    pub fn until(&self, k: usize, now_s: f64) -> f64 {
        let mut comes = 0.0;
        for (a, b, stop) in self.legs() {
            comes += self.running.hop_s(b - a);
            if stop == Some(k) {
                break;
            }
            comes += self.running.stand_s;
        }
        let t = now_s.rem_euclid(self.every_s);
        if (comes..comes + self.running.stand_s).contains(&t) { 0.0 } else { (comes - t).rem_euclid(self.every_s) }
    }

    /// Where a wheel `along_m` metres along the round is, ship metres, and which way it points there, radians about y from +z toward
    /// +x. A trolley is where the tug was: that many metres back.
    pub fn place(&self, along_m: f64) -> (Vec3, f32) {
        let s = along_m.rem_euclid(self.long_m.max(1e-6));
        let k = self.points.partition_point(|p| p.at_m <= s).clamp(1, self.points.len() - 1);
        let (a, b) = (self.points[k - 1], self.points[k]);
        let t = ((s - a.at_m) / (b.at_m - a.at_m).max(1e-9)).clamp(0.0, 1.0);
        (Vec3::new((a.x + (b.x - a.x) * t) as f32, self.y as f32, (a.z + (b.z - a.z) * t) as f32), (b.x - a.x).atan2(b.z - a.z) as f32)
    }
}

/// A way being laid, point by point.
#[derive(Default)]
struct Way(Vec<Point>);

impl Way {
    fn to(&mut self, x: f64, z: f64) {
        let at_m = self.0.last().map_or(0.0, |p| p.at_m + (x - p.x).hypot(z - p.z));
        if self.0.last().is_none_or(|p| at_m - p.at_m > 1e-6) {
            self.0.push(Point { at_m, x, z });
        }
    }

    /// A quarter of a circle from `a` to `b` round `mid`, after the straight that leads to it.
    fn turn(&mut self, a: (f64, f64), mid: (f64, f64), b: (f64, f64)) {
        const STEPS: i32 = 14;
        let (u, v) = ((a.0 - mid.0, a.1 - mid.1), (b.0 - mid.0, b.1 - mid.1));
        for k in 0..=STEPS {
            let (s, c) = (f64::from(k) / f64::from(STEPS) * std::f64::consts::FRAC_PI_2).sin_cos();
            self.to(mid.0 + u.0 * c + v.0 * s, mid.1 + u.1 * c + v.1 * s);
        }
    }

    /// Along a strip, `on` +1 or -1 round the ring: straight past each pod at its own x, and from one to the next in a soft bend.
    fn winds(&mut self, passes: impl Iterator<Item = (f64, f64, f64)>, on: f64) {
        const STEP_M: f64 = 0.4;
        for (from, to, x) in passes {
            let Some(last) = self.0.last().copied() else { return };
            let from = if on > 0.0 { from.max(last.z) } else { from.min(last.z) };
            let long = (from - last.z).abs();
            if (x - last.x).abs() > 1e-6 {
                let n = (long / STEP_M).ceil().max(1.0);
                for k in 1..=n as i32 {
                    let t = f64::from(k) / n;
                    self.to(last.x + (x - last.x) * t * t * (3.0 - 2.0 * t), last.z + on * long * t);
                }
            }
            self.to(x, from);
            self.to(x, if on > 0.0 { to.max(from) } else { to.min(from) });
        }
    }

    /// How far along it passes (`x`, `z`) while it goes `on` round the ring.
    fn at(&self, x: f64, z: f64, on: f64) -> Option<f64> {
        self.0.windows(2).find_map(|w| {
            let (a, b) = (w[0], w[1]);
            let there = (a.x - x).abs() < 0.01 && (b.x - x).abs() < 0.01 && (b.z - a.z) * on > 0.0 && (z - a.z) * (z - b.z) <= 0.0;
            there.then(|| a.at_m + (z - a.z).abs())
        })
    }
}

#[cfg(test)]
#[path = "carts_tests.rs"]
mod tests;
