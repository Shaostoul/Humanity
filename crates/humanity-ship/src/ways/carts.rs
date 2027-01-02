//! THE CARTS THAT GO ROUND THE HOMES' PODS (2027-01-01, docs/design/ship-network.md section 3.2 and step 1c): where each one is at a
//! moment. Like the trams (crates/humanity-ship/src/tram.rs): a time goes in, a place comes out; nobody drives it, nothing is
//! sent, and whoever joins sees what everybody sees. A cart nobody is near is not worked out at all.
//!
//! A ROUND is two strips of pods and the two blocks between two lanes: in through the one strip with the ring's turn, over by
//! the lane, back through the other, and home by the other lane. In a strip it winds between the pods, which stand by turns on
//! either side of it, and stops at each home's shelf beside its roller door. The numbers are data/ways/carts.ron's; the pods', the
//! strips' and the lanes' places are `Lowest`'s, so a pod moved in its file moves its shelf and its cart.

use std::collections::BTreeMap;
use std::path::Path;

use glam::Vec3;
use humanity_core::audio::electric_drive::Sound;
use serde::{Deserialize, Serialize};

use super::cargo::Cargo;
use super::goods::Goods;
use super::halls::signs::Signs;
use super::halls::Halls;
use super::lowest::{Lowest, Under};
use super::sets::Sets;
use super::things::Things;
use crate::det_math;
use crate::tram::Running;

/// How far past its stand at a dock a cart goes before it turns back: its own length.
const AFTER_DOCK_M: f64 = 8.0;

/// How long after the cart has come to stand a crate starts across, and how long it takes, seconds.
const HAND_S: (f64, f64) = (6.0, 5.0);
/// How long a crate stands on a shelf after it came and before it goes, seconds.
const SHELF_S: f64 = 7200.0;

pub const CARTS_FILE: &str = "ways/carts.ron";

/// Where a crate may stand on something, the middle of its foot: x, y, z.
pub type Hold = (f32, f32, f32);

/// A piece of the cart that rolls by itself, metres.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rolls {
    /// A thing of data/ways/things.ron.
    pub is: String,
    pub long_m: f32,
    pub wide_m: f32,
    #[serde(default)]
    pub holds: Vec<Hold>,
    /// How high the floor is that somebody can stand on and ride; None is in the way.
    #[serde(default)]
    pub rides: Option<f32>,
    /// The rails on it, each from (x, z) to (x, z).
    #[serde(default)]
    pub rails: Vec<((f32, f32), (f32, f32))>,
    /// Things it always carries, and where.
    #[serde(default)]
    pub with: Vec<(String, Hold)>,
}

/// The shelf outside every pod, where a crate waits for the cart or for you.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shelf {
    pub long_m: f32,
    pub deep_m: f32,
    pub high_m: f32,
    /// How far it stands from the pod's corner by the roller door.
    pub from_corner_m: f32,
    pub holds: Vec<Hold>,
}

/// What a cart does when somebody is in its way.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Waits {
    pub before_m: f32,
    pub brake_m_s2: f32,
    /// How many times faster it goes on afterwards, until it is on time again.
    pub after: f32,
}

/// data/ways/carts.ron.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Carts {
    pub every_s: f64,
    pub running: Running,
    pub blocks: i64,
    pub turn_m: f32,
    /// The tug first.
    pub train: Vec<Rolls>,
    pub gap_m: f32,
    pub shelf: Shelf,
    pub beside_m: f32,
    pub waits: Waits,
    pub crates_a_week: u32,
}

pub const SOUNDS_FILE: &str = "ways/sounds.ron";

/// What moves and stands on the lowest floor: its shapes, the carts and the cargo hall.
#[derive(Debug, Clone, PartialEq)]
pub struct Moving {
    pub things: Things,
    pub carts: Carts,
    pub cargo: Cargo,
    /// What fills the halls.
    pub sets: Sets,
    /// The goods lift up into the town.
    pub goods: Goods,
    pub signs: Signs,
    /// How each kind sounds, by its name.
    pub sounds: BTreeMap<String, Sound>,
}

impl Moving {
    /// Their files, and that each names only what the others and the halls have.
    pub fn load(data_dir: &Path, halls: &Halls) -> Result<Moving, String> {
        let (things, carts) = (Things::load(data_dir)?, Carts::load(data_dir)?);
        things.check(halls)?;
        let with = carts.train.iter().flat_map(|r| r.with.iter().map(|w| w.0.as_str()));
        for id in carts.train.iter().map(|r| r.is.as_str()).chain(with).chain(["shelf", "crate"]) {
            things.of(id).ok_or_else(|| format!("data/{} has no '{id}', which the carts need", super::things::THINGS_FILE))?;
        }
        let cargo = Cargo::load(data_dir, halls, &things)?;
        let sets = Sets::load(data_dir, &things)?;
        let goods = Goods::load(data_dir, &things)?;
        let signs = Signs::load(data_dir, halls)?;
        let sounds: BTreeMap<String, Sound> = ron::from_str(&std::fs::read_to_string(data_dir.join(SOUNDS_FILE)).map_err(|e| format!("data/{SOUNDS_FILE}: {e}"))?).map_err(|e| format!("data/{SOUNDS_FILE}: {e}"))?;
        for (id, s) in &sounds {
            s.check().map_err(|e| format!("data/{SOUNDS_FILE}: {id}: {e}"))?;
        }
        Ok(Moving { things, carts, cargo, sets, goods, signs, sounds })
    }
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
        if self.train.is_empty() || !self.train.iter().any(|r| !r.holds.is_empty()) {
            return Err("`train` needs a tug first and something behind it that `holds` crates".into());
        }
        let sizes = [self.turn_m, self.gap_m, self.shelf.long_m, self.shelf.deep_m, self.shelf.high_m, self.waits.before_m, self.waits.brake_m_s2];
        let sizes = sizes.into_iter().chain(self.train.iter().flat_map(|r| [r.long_m, r.wide_m]));
        if sizes.into_iter().any(|v| !(v > 0.0 && v.is_finite())) || !(60.0..=86_400.0).contains(&self.every_s) || self.crates_a_week > 20 || self.waits.after < 1.0 {
            return Err("every size must be over 0, a round a minute to a day, at most 20 crates a week, and `after` at least 1".into());
        }
        Ok(())
    }

    /// How many crates have a place on one trolley.
    pub fn on_one(&self) -> usize {
        self.train.iter().map(|r| r.holds.len()).find(|n| *n > 0).unwrap_or(1)
    }

    /// A home gets a crate once in so many rounds.
    fn turns(&self) -> i64 {
        (604_800.0 / self.every_s / f64::from(self.crates_a_week.max(1))).round().max(2.0) as i64
    }

    /// What goes behind what: each with how far its middle is behind the tug's.
    pub fn parts(&self) -> impl Iterator<Item = (f32, &Rolls)> {
        let mut end = -self.train[0].long_m * 0.5;
        self.train.iter().enumerate().map(move |(k, r)| {
            let mid = end + if k == 0 { 0.0 } else { self.gap_m } + r.long_m * 0.5;
            end = mid + r.long_m * 0.5;
            (mid, r)
        })
    }

    /// How far behind the tug's middle is what a crate goes onto at a shelf: the first of the train with room for one.
    pub fn hands_over_m(&self) -> f32 {
        self.parts().find(|(_, r)| !r.holds.is_empty()).map_or(0.0, |(back, _)| back)
    }

    /// The shelf of a pod as a box from its plot's corner, in the way of a home of the fore row.
    pub fn shelf_box(&self, low: &Lowest) -> (Vec3, Vec3) {
        let (_, to) = low.pod.room;
        let z = to.z - self.shelf.from_corner_m;
        (Vec3::new(to.x, 0.0, z - self.shelf.long_m), Vec3::new(to.x + self.shelf.deep_m, self.shelf.high_m, z))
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
    /// How long after the cart sets off it comes to stand here, seconds.
    pub comes_s: f64,
}

/// A crate that somebody sees: one on a cart, or one on a shelf.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seen {
    /// The stop it is for or from, by its place in `Round::stops`.
    pub stop: usize,
    /// How much of the way from the cart to the shelf it is: 0 on the cart, 1 on the shelf.
    pub over: f32,
    /// Which place it has on the cart, counted through all its trolleys: the same one on the first of them as on the shelf.
    pub hold: usize,
    pub on_shelf: usize,
}

/// When a crate on a cart changes hands at a cargo hall's dock: its place on the cart, whether it is for a home, and the moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Handed {
    pub hold: usize,
    pub comes: bool,
    pub at_s: f64,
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
    /// A crate comes to each home once in so many rounds.
    turns: i64,
    /// How many trolleys have room for crates, and how many places each.
    trolleys: usize,
    holds: usize,
    /// Crates besides those: the round they go on, their stop, and whether they come to that home. For your own, which nobody else sees.
    pub own: Vec<(i64, usize, bool)>,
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
    /// The rounds whose way may come as near to `p` as `reach`, metres along the ship and round it.
    pub fn near(carts: &Carts, low: &Lowest, p: Vec3, reach: (f64, f64)) -> Vec<Which> {
        let (x, z) = (f64::from(p.x), f64::from(p.z));
        let per = low.floor.per();
        let middle = carts.blocks / 2;
        let strips = (0..low.strips.len() / 2).filter(|k| low.strips[k * 2][0] - reach.0 < x && x < low.strips[k * 2 + 1][1] + reach.0);
        let here = (low.floor.plate_at(z) as f64 / (per * carts.blocks) as f64).round() as i64;
        let within = |j: &i64| low.floor.plate((j * carts.blocks - middle) * per).z[0] - reach.1 < z && z < low.floor.plate((j * carts.blocks + middle) * per).z[1] + reach.1;
        let blocks: Vec<i64> = (here - 1..=here + 1).filter(within).collect();
        strips.flat_map(|k| blocks.iter().map(move |j| (k, *j))).collect()
    }

    /// Round `which`; None where the floor has no lanes to turn in, or no such strips. `dock` is a cargo hall's (x, z, ship metres): a
    /// cart that comes by it stands there between two rounds, and another at its charger, in the hall between its two strips.
    pub fn of(carts: &Carts, low: &Lowest, which: Which, dock: Option<(f64, f64)>) -> Option<Round> {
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
        let wide = carts.train.iter().map(|r| r.wide_m).fold(0.0, f32::max);
        let aside = f64::from(shelf.1.x + carts.beside_m + wide * 0.5);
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
        let (first, last) = (passes(0), passes(1));
        let (x0, x1) = (first.first()?.2, first.last()?.2);
        let (x2, x3) = (last.last()?.2, last.first()?.2);
        let lane_z = low.floor.plate(to).z[0];
        let dock = dock.filter(|(x, z)| low.hall_at(*x) == low.hall_at(strips[1][1] + 1.0) && (lane_z - 100.0..lane_z).contains(z));
        // From the charger back to it, or from the dock: both ways along the one lane then, out on its near side and back on its far one.
        let home_z = lane_z + b0 + (b1 - b0) * 0.75;
        match dock {
            None => way.to(middle_x, back_z),
            Some((x, z)) => {
                way.to(x, z);
                way.turn((x, z - AFTER_DOCK_M), (x - r, z - AFTER_DOCK_M), (x - r, z - AFTER_DOCK_M - r));
                way.turn((x - r, z - AFTER_DOCK_M - r), (x - r, z - AFTER_DOCK_M), (x - 2.0 * r, z - AFTER_DOCK_M));
                way.turn((x - 2.0 * r, home_z - r), (x - 3.0 * r, home_z - r), (x - 3.0 * r, home_z));
            }
        }
        let out = |way: &mut Way| {
            way.turn((x0 + r, back_z), (x0 + r, back_z + r), (x0, back_z + r));
            way.winds(first.iter().copied(), 1.0);
            way.turn((x1, out_z - r), (x1 + r, out_z - r), (x1 + r, out_z));
        };
        let back = |way: &mut Way| {
            way.winds(last.iter().rev().map(|(a, b, x)| (*b, *a, *x)), -1.0);
            way.turn((x3, back_z + r), (x3 - r, back_z + r), (x3 - r, back_z));
        };
        match dock {
            None => {
                out(&mut way);
                way.turn((x2 - r, out_z), (x2 - r, out_z - r), (x2, out_z - r));
                back(&mut way);
                way.to(middle_x, back_z);
            }
            Some((x, z)) => {
                way.turn((x2 + r, home_z), (x2 + r, home_z - r), (x2, home_z - r));
                back(&mut way);
                out(&mut way);
                way.turn((x - r, out_z), (x - r, out_z - r), (x, out_z - r));
                way.to(x, z);
            }
        }
        let long_m = way.0.last()?.at_m;
        // It stops with its first trolley beside the shelf.
        let trolley = f64::from(carts.hands_over_m());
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
                        stops.push(Stop { at_m: at_m + trolley, row, plate: low.floor.nearest(n), comes_s: 0.0 });
                    }
                }
            }
        }
        stops.sort_by(|a, b| a.at_m.total_cmp(&b.at_m));
        let mut round = Round { which, points: way.0, long_m, stops, y: low.y, running: carts.running.clone(), every_s: carts.every_s, turns: carts.turns(), trolleys: carts.train.iter().filter(|r| !r.holds.is_empty()).count(), holds: carts.on_one(), own: Vec::new() };
        let mut t = 0.0;
        let comes: Vec<f64> = round.legs().filter(|l| l.2.is_some()).map(|(a, b, _)| {
            let comes = t + round.running.hop_s(b - a);
            t = comes + round.running.stand_s;
            comes
        }).collect();
        round.stops.iter_mut().zip(comes).for_each(|(s, c)| s.comes_s = c);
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

    /// Whether it goes on round the ring, the way the plots' numbers go up, where it stands at stop `k`, or back.
    pub fn goes_on(&self, k: usize) -> bool {
        self.place(self.stops[k].at_m).1.abs() < std::f32::consts::FRAC_PI_2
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

    pub fn every_s(&self) -> f64 {
        self.every_s
    }

    /// How long until it stands at its dock, or its charger: 0 while it does.
    pub fn docks_in(&self, now_s: f64) -> f64 {
        (self.busy_s() - now_s.rem_euclid(self.every_s)).max(0.0)
    }

    /// Which of its rounds the moment `s` is in.
    pub fn number(&self, s: f64) -> i64 {
        s.div_euclid(self.every_s) as i64
    }

    /// The next moment after `now_s` that a crate has been handed over at stop `k`. One that is being handed over as you ask has gone.
    pub fn hands_over(&self, k: usize, now_s: f64) -> f64 {
        let at = self.stops[k].comes_s + HAND_S.0 + HAND_S.1;
        let n = ((now_s - at + HAND_S.1) / self.every_s).floor() + 1.0;
        n * self.every_s + at
    }

    /// Seconds from `now_s` until it stands at stop `k`: 0 while it does.
    pub fn until(&self, k: usize, now_s: f64) -> f64 {
        let comes = self.stops[k].comes_s;
        let t = now_s.rem_euclid(self.every_s);
        if (comes..comes + self.running.stand_s).contains(&t) { 0.0 } else { (comes - t).rem_euclid(self.every_s) }
    }

    /// What the cart carries on its round number `n`: the stop, whether the crate comes to that home or goes from it, and its place on the
    /// cart. What comes stands on the upper boards and what goes on the lower ones, on the cart as on the shelf.
    fn carries(&self, n: i64) -> Vec<(usize, bool, usize)> {
        let half = (self.holds / 2).max(1);
        let mut out: Vec<(usize, bool, usize)> = Vec::new();
        for (k, s) in self.stops.iter().enumerate() {
            for comes in [true, false] {
                let p = self.phase(n, s);
                if p != (if comes { 0 } else { self.turns / 2 }) && !self.own.contains(&(n, k, comes)) {
                    continue;
                }
                let first = own_phase(s.row, s.plate, 7919) as usize % half;
                // Another in its place on the first trolley: then the next one that is free there, and then on the next trolley.
                let places = (0..self.trolleys).flat_map(|t| (0..half).map(move |i| t * self.holds + (first + i) % half + if comes { half } else { 0 }));
                out.extend(places.into_iter().find(|h| out.iter().all(|o| o.2 != *h)).map(|h| (k, comes, h)));
            }
        }
        out
    }

    /// The place on the cart of the crate that goes to or from `stop` on round `n`.
    pub fn held(&self, n: i64, stop: usize, comes: bool) -> Option<usize> {
        self.carries(n).into_iter().find(|c| (c.0, c.1) == (stop, comes)).map(|c| c.2)
    }

    fn phase(&self, n: i64, s: &Stop) -> i64 {
        (n + own_phase(s.row, s.plate, self.turns)).rem_euclid(self.turns)
    }

    /// THE CRATES between the ship's stores and its homes, as anybody sees them: those on the cart and those on the shelves of its stops. Each
    /// home gets one every `turns` rounds and sends one back half that time later. It stands on the shelf for two hours after it came
    /// and before it goes, and inside the house between. Counted from the clock alone, so everybody sees the same ones; nobody sees whose
    /// they are but by the shelf they stand on. `handed` says when the crates change hands at the cargo hall's dock, if it stands there
    /// between two rounds.
    pub fn crates(&self, now_s: f64, handed: &[Handed]) -> Vec<Seen> {
        let (n, t) = (now_s.div_euclid(self.every_s) as i64, now_s.rem_euclid(self.every_s));
        let when = |hold: usize, comes: bool| handed.iter().find(|h| (h.hold, h.comes) == (hold, comes)).map(|h| h.at_s);
        let on_shelf = |hold: usize| hold % self.holds;
        let mut out = Vec::new();
        for (stop, comes, hold) in self.carries(n) {
            // Slid across while the cart stands there.
            let slid = (((t - self.stops[stop].comes_s - HAND_S.0) / HAND_S.1).clamp(0.0, 1.0)) as f32;
            let slid = slid * slid * (3.0 - 2.0 * slid);
            if comes || when(hold, false).is_none_or(|at| now_s < at) {
                out.push(Seen { stop, over: if comes { slid } else { 1.0 - slid }, hold, on_shelf: on_shelf(hold) });
            }
        }
        // What goes along on the next round, as soon as it stands on the cart.
        let next = self.carries(n + 1).into_iter().filter(|(_, comes, hold)| *comes && when(*hold, true).is_some_and(|at| now_s >= at));
        out.extend(next.map(|(stop, _, hold)| Seen { stop, over: 0.0, hold, on_shelf: on_shelf(hold) }));
        // What waits on the shelves: what came on a round before this, and what goes on one after it.
        let stays = (SHELF_S / self.every_s).ceil() as i64;
        for (stop, s) in self.stops.iter().enumerate() {
            let p = self.phase(n, s);
            let waits = if (1..=stays).contains(&p) {
                Some((n - p, true))
            } else if (1..=stays).contains(&(self.turns / 2 - p)) {
                Some((n + self.turns / 2 - p, false))
            } else {
                None
            };
            let Some((m, comes)) = waits else { continue };
            out.extend(self.held(m, stop, comes).map(|hold| Seen { stop, over: 1.0, hold, on_shelf: on_shelf(hold) }));
        }
        for &(m, stop, comes) in self.own.iter().filter(|(m, _, comes)| if *comes { *m < n && n <= *m + stays } else { *m > n }) {
            out.extend(self.held(m, stop, comes).map(|hold| Seen { stop, over: 1.0, hold, on_shelf: on_shelf(hold) }));
        }
        out
    }

    /// What changes hands at the dock after round `n`: the places on the cart whose crates it gives there; those it takes along on the next;
    /// and from when until when it stands there.
    pub fn at_dock(&self, n: i64) -> (Vec<usize>, Vec<usize>, (f64, f64)) {
        let of = |n: i64, comes: bool| self.carries(n).into_iter().filter(|c| c.1 == comes).map(|c| c.2).collect();
        (of(n, false), of(n + 1, true), (n as f64 * self.every_s + self.busy_s(), (n + 1) as f64 * self.every_s))
    }

    /// Where a wheel `along_m` metres along the round is, ship metres, and which way it points there, radians about y from +z toward
    /// +x. A trolley is where the tug was: that many metres back.
    pub fn place(&self, along_m: f64) -> (Vec3, f32) {
        let s = along_m.rem_euclid(self.long_m.max(1e-6));
        let k = self.points.partition_point(|p| p.at_m <= s).clamp(1, self.points.len() - 1);
        let (a, b) = (self.points[k - 1], self.points[k]);
        let t = ((s - a.at_m) / (b.at_m - a.at_m).max(1e-9)).clamp(0.0, 1.0);
        (Vec3::new((a.x + (b.x - a.x) * t) as f32, self.y as f32, (a.z + (b.z - a.z) * t) as f32), det_math::atan2(b.x - a.x, b.z - a.z) as f32)
    }
}

/// Where in its turn a home is: as good as drawn by lot, and the same on every computer.
fn own_phase(row: usize, plate: i64, turns: i64) -> i64 {
    (crate::town_life::mix(0xCA27, &[row as u64, plate as u64]) % turns.max(1) as u64) as i64
}

/// A way being laid, point by point.
#[derive(Default)]
struct Way(Vec<Point>);

impl Way {
    fn to(&mut self, x: f64, z: f64) {
        let at_m = self.0.last().map_or(0.0, |p| p.at_m + det_math::hypot(x - p.x, z - p.z));
        if self.0.last().is_none_or(|p| at_m - p.at_m > 1e-6) {
            self.0.push(Point { at_m, x, z });
        }
    }

    /// A quarter of a circle from `a` to `b` round `mid`, after the straight that leads to it.
    fn turn(&mut self, a: (f64, f64), mid: (f64, f64), b: (f64, f64)) {
        const STEPS: i32 = 14;
        let (u, v) = ((a.0 - mid.0, a.1 - mid.1), (b.0 - mid.0, b.1 - mid.1));
        for k in 0..=STEPS {
            let (s, c) = det_math::sin_cos(f64::from(k) / f64::from(STEPS) * std::f64::consts::FRAC_PI_2);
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
