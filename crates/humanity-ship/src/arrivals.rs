//! WHERE NEWCOMERS ARRIVE. The operator, 2026-12-27: "Our main focus is getting the mmo test without home claiming up
//! and running", and of the place: "Let's have people spawn randomly at the town square at the map of the ring. Town 1."
//! While a server's homes are closed everybody who joins is a guest, and every guest arrived at one point, inside each
//! other. Now each arrives at a random free spot on or round the map in the first town's square (floor_map.rs), and
//! further out on the square when the near ones are taken.
//!
//! The rule is data/ship/newcomers.ron. The spots are worked out once, when the server reads the ship
//! (`ShipPlots::load`); which one is free is asked at each join (`free`), under the lock the newcomer is then
//! put into the world with, so two people joining at once never get the same one. The game stands them there and
//! turns them to the map (`facing`). The town's own people step aside for whoever stands in their way (town_life/aside.rs).

use std::path::Path;

use glam::Vec3;
use serde::{Deserialize, Serialize};

use crate::crowd_nav::Footprint;
use crate::floor_map::{lies_in, FloorMapFile};
use crate::gardens::GardenPlan;
use crate::machines::MachineHome;
use crate::ship_structure::{ShipStructure, SPAWN_EYE_HEIGHT_M};
use crate::wall_collision::{wall_segments_with_shell_cuts, WallSegment};

/// The file, under data/.
pub const NEWCOMERS_FILE: &str = "ship/newcomers.ron";
/// Whoever is this much higher or lower stands on another storey, metres.
const STOREY_M: f32 = 2.0;
/// Two spots a length apart are that far apart, whatever the last digit of a ship's metre says.
const CLOSE_M: f32 = 0.01;

/// The rule (`NEWCOMERS_FILE`, which says what each line is).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub place: String,
    pub room: String,
    pub round_map_m: f32,
    pub apart_m: Vec<f32>,
    pub step_m: f32,
    pub from_things_m: f32,
    pub look_down_deg: f32,
    pub alone: Alone,
}

/// Where and when somebody begins who is new in a world of their own.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Alone {
    pub from_the_middle: (f32, f32),
    pub hour: f64,
}

impl Rule {
    pub fn load(data_dir: &Path) -> Result<Rule, String> {
        humanity_core::embedded_data::load_text_or_embedded(data_dir, NEWCOMERS_FILE, Self::parse)
    }

    pub fn parse(text: &str) -> Result<Rule, String> {
        let r: Rule = ron::from_str(text).map_err(|e| format!("{NEWCOMERS_FILE}: {e}"))?;
        if !(0.25..=5.0).contains(&r.step_m) {
            return Err(format!("{NEWCOMERS_FILE}: step_m is 0.25 to 5, not {}", r.step_m));
        }
        let lengths = r.apart_m.iter().chain([&r.round_map_m, &r.from_things_m]);
        if r.apart_m.is_empty() || lengths.into_iter().any(|m| !(0.0..=20.0).contains(m)) {
            return Err(format!("{NEWCOMERS_FILE}: apart_m takes one length or more, and every length is 0 to 20"));
        }
        if !(0.0..=60.0).contains(&r.look_down_deg) {
            return Err(format!("{NEWCOMERS_FILE}: look_down_deg is 0 to 60, not {}", r.look_down_deg));
        }
        if !(0.0..24.0).contains(&r.alone.hour) {
            return Err(format!("{NEWCOMERS_FILE}: alone.hour is 0 to under 24, not {}", r.alone.hour));
        }
        if !(r.alone.from_the_middle.0.is_finite() && r.alone.from_the_middle.1.is_finite()) {
            return Err(format!("{NEWCOMERS_FILE}: alone.from_the_middle is two lengths"));
        }
        if r.apart_m.windows(2).any(|w| w[1] >= w[0]) {
            return Err(format!("{NEWCOMERS_FILE}: each length of apart_m is smaller than the one before it"));
        }
        Ok(r)
    }
}

/// Where newcomers can arrive on one ship.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Arrivals {
    /// Where a newcomer's eye can be, ship metres: those at the map first.
    pub spots: Vec<Vec3>,
    /// How many of them are at the map.
    pub at_the_map: usize,
    /// `Rule::apart_m`.
    pub apart_m: Vec<f32>,
}

impl Arrivals {
    /// Those of `ship` by `rule`, with `machines` standing in it, the gardens of `data_dir` growing and the map lying as `map`
    /// says. Without a map the whole square is as good.
    pub fn of(ship: &ShipStructure, machines: Option<&MachineHome>, data_dir: &Path, map: Option<&FloorMapFile>, rule: &Rule) -> Arrivals {
        let none = Arrivals { apart_m: rule.apart_m.clone(), ..Default::default() };
        let Some(zi) = ship.zone_index(&rule.place) else { return none };
        let z = &ship.zones[zi];
        let Some(room) = z.body.zones.iter().find(|r| r.id == rule.room) else { return none };
        // All of it from the place's corner, x along the ship and z round it.
        let square = (room.origin.0, room.origin.2, room.origin.0 + room.size.0, room.origin.2 + room.size.2);
        let on_map = map.and_then(|f| lies_in(ship, f)).filter(|(lo, _)| z.origin.1 == lo.y).map(|(lo, hi)| {
            let (lo, hi) = (lo - z.origin_vec(), hi - z.origin_vec());
            (lo.x, lo.z, hi.x, hi.z)
        });
        let m = rule.from_things_m;
        let holes = crate::lifts::floor_openings(ship, zi);
        // One that stands across a person counts, a lintel over them does not.
        let walls: Vec<WallSegment> =
            wall_segments_with_shell_cuts(&z.body, &ship.shell_cuts_for_zone(zi)).into_iter().filter(|s| s.stops_body(SPAWN_EYE_HEIGHT_M)).collect();
        let prints: Vec<Footprint> = machines.map(|m| m.placements(&Default::default(), Some(&ship.zone_rects()))).unwrap_or_default().iter().map(Footprint::of_placed).collect();
        let things: Vec<&Footprint> = prints.iter().filter(|p| p.stops_body(z.origin.1)).collect();
        // What grows there: raised soil, and a stem wherever one stands.
        let garden = GardenPlan::for_place(data_dir, &rule.place).into_iter().map(|(_, plan)| plan).find(|p| p.zone == rule.room);
        let from_room = |(x, y): (f32, f32)| (room.origin.0 + x, room.origin.2 + y);
        let (soil, stems): (Vec<_>, Vec<_>) = garden.map_or_else(Default::default, |g| {
            let raised = g.ground.iter().filter(|a| a.height > 0.0).map(|a| a.rect());
            let soil = raised.map(|(x0, z0, x1, z1)| { let (a, b) = (from_room((x0, z0)), from_room((x1, z1))); (a.0, a.1, b.0, b.1) }).collect();
            (soil, g.plants.iter().map(|p| from_room(p.at)).collect())
        });
        let clear = |p: (f32, f32)| {
            holes.iter().chain(&soil).all(|h| from_box(p, *h) >= m)
                && stems.iter().all(|s| from_line(p, *s, *s) >= m)
                && walls.iter().all(|s| from_line(p, s.a, s.b) - s.half_thickness >= m)
                && things.iter().all(|t| t.distance(z.origin.0 + p.0, z.origin.2 + p.1) >= m)
        };
        // Out in the open: no wall between a spot and the map, so nobody arrives in the station's glass house or behind a planter.
        let sees = |p: (f32, f32)| on_map.is_none_or(|b| { let to = (p.0.clamp(b.0, b.2), p.1.clamp(b.1, b.3)); walls.iter().all(|s| !crosses(p, to, s.a, s.b)) });
        let (across, along) = (steps(square.2 - square.0 - 2.0 * m, rule.step_m), steps(square.3 - square.1 - 2.0 * m, rule.step_m));
        let mut found = [Vec::new(), Vec::new()];
        for (i, j) in (0..across).flat_map(|i| (0..along).map(move |j| (i, j))) {
            let p = (square.0 + m + i as f32 * rule.step_m, square.1 + m + j as f32 * rule.step_m);
            if clear(p) && sees(p) {
                let further = on_map.is_some_and(|b| from_box(p, b) > rule.round_map_m);
                found[usize::from(further)].push(z.origin_vec() + Vec3::new(p.0, SPAWN_EYE_HEIGHT_M, p.1));
            }
        }
        let [mut spots, further] = found;
        let at_the_map = spots.len();
        spots.extend(further);
        Arrivals { spots, at_the_map, ..none }
    }

    /// A spot for somebody arriving while others are at `people` (their eyes, ship metres): any at the map that is `apart_m`'s
    /// first length from everybody, else any on the square that is; then the same with the next length; and with every spot
    /// nearer than the last to somebody, the one farthest from anybody. Which of those as good it is, `deal` says, a new number
    /// from 0 to 1 each time. None on a ship without spots.
    pub fn free(&self, people: impl Iterator<Item = Vec3>, deal: f32) -> Option<Vec3> {
        let most = self.apart_m.first().copied().unwrap_or(0.0);
        let (lo, hi) = self.spots.iter().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(lo, hi), s| (lo.min(*s), hi.max(*s)));
        let (lo, hi) = (lo - Vec3::new(most, STOREY_M, most), hi + Vec3::new(most, STOREY_M, most));
        let near: Vec<Vec3> = people.filter(|p| p.cmpge(lo).all() && p.cmple(hi).all()).collect();
        let gap = |s: &Vec3| {
            let there = near.iter().filter(|p| (p.y - s.y).abs() < STOREY_M);
            there.map(|p| (p.x - s.x) * (p.x - s.x) + (p.z - s.z) * (p.z - s.z)).fold(f32::INFINITY, f32::min).sqrt()
        };
        let gaps: Vec<f32> = self.spots.iter().map(gap).collect();
        for apart in &self.apart_m {
            for upto in [self.at_the_map, self.spots.len()] {
                let free: Vec<usize> = (0..upto).filter(|i| gaps[*i] >= apart - CLOSE_M).collect();
                if let Some(last) = free.len().checked_sub(1) {
                    return Some(self.spots[free[((deal * free.len() as f32) as usize).min(last)]]);
                }
            }
        }
        (0..self.spots.len()).max_by(|a, b| gaps[*a].total_cmp(&gaps[*b])).map(|i| self.spots[i])
    }

    /// The spot of somebody new in a world of their own: the one nearest to where `alone` says, from the middle of the map as
    /// it lies in `ship`. None on a ship without spots or without a map.
    pub fn alone(&self, ship: &ShipStructure, map: &FloorMapFile, alone: &Alone) -> Option<Vec3> {
        let (lo, hi) = lies_in(ship, map)?;
        let want = ((lo.x + hi.x) * 0.5 + alone.from_the_middle.0, (lo.z + hi.z) * 0.5 + alone.from_the_middle.1);
        let off = |s: &Vec3| (s.x - want.0) * (s.x - want.0) + (s.z - want.1) * (s.z - want.1);
        self.spots.iter().copied().min_by(|a, b| off(a).total_cmp(&off(b)))
    }
}

/// Which way somebody who arrives at `at` is turned: to the middle of the map, so that it lies before them; right on its middle, to the
/// town hall. None away from the square with the map.
pub fn facing(ship: &ShipStructure, map: &FloorMapFile, at: Vec3) -> Option<Vec3> {
    let (lo, hi) = lies_in(ship, map)?;
    /// The square goes on no further than this past the map.
    const SQUARE_M: f32 = 14.0;
    let near = |v: f32, lo: f32, hi: f32| v > lo - SQUARE_M && v < hi + SQUARE_M;
    let there = near(at.x, lo.x, hi.x) && near(at.z, lo.z, hi.z) && (at.y - lo.y).abs() < STOREY_M;
    let to = Vec3::new((lo.x + hi.x) * 0.5 - at.x, 0.0, (lo.z + hi.z) * 0.5 - at.z);
    there.then(|| if to.length() > 1.0 { to.normalize() } else { Vec3::NEG_X })
}

/// How many points `step` apart fit along `length`, both ends counted.
fn steps(length: f32, step: f32) -> usize {
    if length < 0.0 { 0 } else { (length / step).floor() as usize + 1 }
}

/// How far `p` is from the box (min x, min z, max x, max z), metres; 0 in it.
fn from_box(p: (f32, f32), b: (f32, f32, f32, f32)) -> f32 {
    let (dx, dz) = ((b.0 - p.0).max(p.0 - b.2).max(0.0), (b.1 - p.1).max(p.1 - b.3).max(0.0));
    (dx * dx + dz * dz).sqrt()
}

/// How far `p` is from the line from `a` to `b`, metres.
fn from_line(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (ex, ez) = (b.0 - a.0, b.1 - a.1);
    let long = ex * ex + ez * ez;
    let t = if long > 0.0 { (((p.0 - a.0) * ex + (p.1 - a.1) * ez) / long).clamp(0.0, 1.0) } else { 0.0 };
    let (dx, dz) = (p.0 - a.0 - t * ex, p.1 - a.1 - t * ez);
    (dx * dx + dz * dz).sqrt()
}

/// Whether the way from `p` to `q` goes through the line from `a` to `b`.
fn crosses(p: (f32, f32), q: (f32, f32), a: (f32, f32), b: (f32, f32)) -> bool {
    let side = |o: (f32, f32), d: (f32, f32), c: (f32, f32)| (d.0 - o.0) * (c.1 - o.1) - (d.1 - o.1) * (c.0 - o.0);
    side(p, q, a) * side(p, q, b) < 0.0 && side(a, b, p) * side(a, b, q) < 0.0
}

#[cfg(test)]
#[path = "arrivals_tests.rs"]
mod tests;
