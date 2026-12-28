//! WHERE NEWCOMERS ARRIVE (operator, 2026-12-27: "Our main focus is getting the mmo test without home claiming
//! up and running"). While a server's homes are closed everybody who joins is a guest, and every guest arrived
//! at one point, inside each other. Now each arrives on a free spot of their own on the paving of a public
//! place, the nearest to the place's arrival point that is clear of everybody.
//!
//! The rule is data/ship/arrivals.ron. The spots are worked out once, when the server reads the ship
//! (`ShipPlots::load`); which one is free is asked at each join (`free`), under the lock the newcomer is then
//! put into the world with, so two people joining at once never get the same one.

use std::path::Path;

use glam::Vec3;
use serde::{Deserialize, Serialize};

use crate::crowd_nav::Footprint;
use crate::machines::MachineHome;
use crate::ship_structure::{ShipStructure, SPAWN_EYE_HEIGHT_M};
use crate::wall_collision::{wall_segments_with_shell_cuts, WallSegment};

/// The file, under data/.
pub const ARRIVALS_FILE: &str = "ship/arrivals.ron";
/// Whoever is this much higher or lower stands on another storey, metres.
const STOREY_M: f32 = 2.0;

/// The rule (`ARRIVALS_FILE`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub places: Vec<String>,
    pub apart_m: Vec<f32>,
    pub step_m: f32,
    pub from_rooms_m: f32,
    pub from_things_m: f32,
}

impl Rule {
    pub fn load(data_dir: &Path) -> Result<Rule, String> {
        humanity_core::embedded_data::load_text_or_embedded(data_dir, ARRIVALS_FILE, Self::parse)
    }

    pub fn parse(text: &str) -> Result<Rule, String> {
        let r: Rule = ron::from_str(text).map_err(|e| format!("{ARRIVALS_FILE}: {e}"))?;
        if !(0.25..=5.0).contains(&r.step_m) {
            return Err(format!("{ARRIVALS_FILE}: step_m is 0.25 to 5, not {}", r.step_m));
        }
        let lengths = r.apart_m.iter().chain([&r.from_rooms_m, &r.from_things_m]);
        if r.apart_m.is_empty() || lengths.into_iter().any(|m| !(0.0..=20.0).contains(m)) {
            return Err(format!("{ARRIVALS_FILE}: apart_m takes one length or more, and every length is 0 to 20"));
        }
        if r.apart_m.windows(2).any(|w| w[1] >= w[0]) {
            return Err(format!("{ARRIVALS_FILE}: each length of apart_m is smaller than the one before it"));
        }
        Ok(r)
    }
}

/// Where newcomers can arrive on one ship.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Arrivals {
    /// Where a newcomer's eye can be, ship metres: place by place, the nearest to its arrival point first.
    pub spots: Vec<Vec3>,
    /// `Rule::apart_m`.
    pub apart_m: Vec<f32>,
}

impl Arrivals {
    /// Those of `ship` with `machines` standing in it.
    pub fn of(ship: &ShipStructure, machines: Option<&MachineHome>, rule: &Rule) -> Arrivals {
        let zones: Vec<usize> = rule.places.iter().filter_map(|id| ship.zone_index(id)).collect();
        let prints: Vec<Footprint> = if zones.is_empty() {
            Vec::new()
        } else {
            machines.map(|m| m.placements(&Default::default(), Some(&ship.zone_rects()))).unwrap_or_default().iter().map(Footprint::of_placed).collect()
        };
        let spots = zones.into_iter().flat_map(|zi| on_the_paving_of(ship, zi, &prints, rule)).collect();
        Arrivals { spots, apart_m: rule.apart_m.clone() }
    }

    /// The spot for somebody arriving while others are at `people` (their eyes, ship metres): the first that is
    /// `apart_m`'s first length from everybody, else the first that is the next one, and with every spot nearer
    /// than the last to somebody, the one farthest from anybody. None on a ship without spots.
    pub fn free(&self, people: impl Iterator<Item = Vec3>) -> Option<Vec3> {
        let most = self.apart_m.first().copied().unwrap_or(0.0);
        let (lo, hi) = self.spots.iter().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(lo, hi), s| (lo.min(*s), hi.max(*s)));
        let (lo, hi) = (lo - Vec3::new(most, STOREY_M, most), hi + Vec3::new(most, STOREY_M, most));
        let near: Vec<Vec3> = people.filter(|p| p.cmpge(lo).all() && p.cmple(hi).all()).collect();
        let mut found: Vec<Option<Vec3>> = vec![None; self.apart_m.len()];
        let mut farthest: Option<(f32, Vec3)> = None;
        for &s in &self.spots {
            let there = |p: &&Vec3| (p.y - s.y).abs() < STOREY_M;
            let gap = near.iter().filter(there).map(|p| (p.x - s.x) * (p.x - s.x) + (p.z - s.z) * (p.z - s.z)).fold(f32::INFINITY, f32::min).sqrt();
            match self.apart_m.iter().position(|a| gap >= *a) {
                Some(0) => return Some(s),
                Some(i) => {
                    found[i].get_or_insert(s);
                }
                None if farthest.is_none_or(|(most, _)| gap > most) => farthest = Some((gap, s)),
                None => {}
            }
        }
        found.into_iter().flatten().next().or(farthest.map(|(_, s)| s))
    }
}

/// The spots on the paving of the open place `zi`: its floor but for its rooms, its lawns and beds among them
/// (paved_ways.rs lays the same), clear of its walls (a lamp's post is one), what stands there and the openings in it.
fn on_the_paving_of(ship: &ShipStructure, zi: usize, prints: &[Footprint], rule: &Rule) -> Vec<Vec3> {
    let z = &ship.zones[zi];
    let (w, d) = (z.body.width, z.body.depth);
    let holes = crate::lifts::floor_openings(ship, zi);
    let rooms: Vec<(f32, f32, f32, f32)> =
        z.body.zones.iter().filter(|r| r.origin.1.abs() < 1e-3).map(|r| (r.origin.0, r.origin.2, r.origin.0 + r.size.0, r.origin.2 + r.size.2)).collect();
    // A body's walls are in its own metres; one that stands across a person counts, a lintel over them does not.
    let walls: Vec<WallSegment> =
        wall_segments_with_shell_cuts(&z.body, &ship.shell_cuts_for_zone(zi)).into_iter().filter(|s| s.stops_body(SPAWN_EYE_HEIGHT_M)).collect();
    let things: Vec<&Footprint> = prints.iter().filter(|p| p.stops_body(z.origin.1)).collect();
    let clear = |x: f32, y: f32| {
        let m = rule.from_things_m;
        rooms.iter().all(|r| from_box((x, y), *r) >= rule.from_rooms_m)
            && holes.iter().all(|h| from_box((x, y), *h) >= m)
            && walls.iter().all(|s| from_line((x, y), s.a, s.b) - s.half_thickness >= m)
            && things.iter().all(|p| p.distance(z.origin.0 + x, z.origin.2 + y) >= m)
    };
    let at = z.body.spawn.unwrap_or((w * 0.5, d * 0.5));
    let m = rule.from_things_m;
    let (across, along) = (steps(w - 2.0 * m, rule.step_m), steps(d - 2.0 * m, rule.step_m));
    let mut out: Vec<(f32, Vec3)> = Vec::new();
    for i in 0..across {
        for j in 0..along {
            let (x, y) = (m + i as f32 * rule.step_m, m + j as f32 * rule.step_m);
            if clear(x, y) {
                out.push((from_line((x, y), at, at), z.origin_vec() + Vec3::new(x, SPAWN_EYE_HEIGHT_M, y)));
            }
        }
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out.into_iter().map(|(_, at)| at).collect()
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

#[cfg(test)]
#[path = "arrivals_tests.rs"]
mod tests;
