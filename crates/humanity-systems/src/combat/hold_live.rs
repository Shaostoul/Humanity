//! LIVE HOLD (2027-01-02; docs/design/combat-on-two-rings.md, after B2): the server reads the
//! bodies standing on each ring 2 street and updates street and town hold. The numbers stay
//! `data/combat/hold.ron`. Ring 1 stays held. Peaceful stays as it is today: this never hurts
//! anybody.
//!
//! Streets run along the ring; towns sit round it. Each town of ring 2 has the ring's 37 streets,
//! as B2's town rule already counts them.

use serde::{Deserialize, Serialize};

use humanity_ship::at_home::Homes;
use humanity_ship::floor::Floor;
use humanity_ship::home_cells::RingMap;
use humanity_ship::ship_structure::ShipStructure;

use super::hold::{self, Crowd, Hold, Holds};
use super::places::Spot;

/// How far from the street floor feet still count, metres. JUDGEMENT.
pub const NEAR_M: f32 = 2.0;
/// Hold is counted and stepped this often, seconds. JUDGEMENT.
pub const EVERY_S: f32 = 5.0;

/// Hold of every ring 2 street, town by town. Index 0 is town 1, street 1.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Live {
    pub streets: Vec<Vec<f64>>,
}

/// Where a body stands, for counting who is on a street.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Body {
    pub feet: glam::Vec3,
    /// True for a person, false for an alien.
    pub person: bool,
}

/// The ship's maps, for naming the town and street of a pair of feet.
pub struct Maps<'a> {
    pub floor: Option<&'a Floor>,
    pub rings: &'a [RingMap],
    pub homes: &'a Homes,
    /// Ring 2's ship x minus the same row on ring 1: ring 2 lies further along the ship.
    pub ring2_shift: f64,
    /// Ring 1's fore end, ship x: map.row_x is counted from the ring's own start, not from ship x 0.
    pub ring1_x0: f64,
    /// Ring 2's two ends on the plane, ship x. None: hold is not counted.
    pub ring2_x: Option<(f64, f64)>,
}

impl Live {
    /// Ring 2 starts lost, every street of every town.
    pub fn start(rules: &Hold) -> Live {
        let street = rules.start(2);
        Live { streets: vec![vec![street; rules.streets as usize]; rules.towns as usize] }
    }

    pub fn street(&self, town: u8, street: u16) -> f64 {
        town.checked_sub(1)
            .and_then(|t| self.streets.get(t as usize))
            .and_then(|row| street.checked_sub(1).and_then(|s| row.get(s as usize).copied()))
            .unwrap_or(0.0)
    }

    /// Whole percents of every street, for the welcome.
    pub fn percents(&self) -> Vec<Vec<u8>> {
        self.streets.iter().map(|row| row.iter().map(|&h| percent(h)).collect()).collect()
    }

    /// True when this save fits the rules in play.
    pub fn fits(&self, rules: &Hold) -> bool {
        self.streets.len() == rules.towns as usize && self.streets.iter().all(|row| row.len() == rules.streets as usize)
    }
}

/// Hold as a whole percent, 0 to 100.
pub fn percent(hold: f64) -> u8 {
    (hold.clamp(0.0, 1.0) * 100.0).round() as u8
}

impl<'a> Maps<'a> {
    pub fn of(ship: &'a ShipStructure, homes: &'a Homes) -> Maps<'a> {
        Maps {
            floor: ship.floor.as_ref(),
            rings: &ship.rings,
            homes,
            ring2_shift: ring2_shift(ship).unwrap_or(0.0),
            ring1_x0: ship.floor.as_ref().map(|f| f.ends_x[0]).unwrap_or(0.0),
            ring2_x: ring2_ends(ship),
        }
    }
}

fn ring_ends_x(ship: &ShipStructure) -> Option<Vec<f64>> {
    let low = ship.lowest.as_ref()?;
    let mut xs: Vec<f64> = low.ends.iter().map(|e| e.under_m).collect();
    xs.sort_by(|a, b| a.total_cmp(b));
    xs.dedup_by(|a, b| (*a - *b).abs() < 1.0);
    (xs.len() >= 4).then_some(xs)
}

/// Ring 2's two ends, ship x.
pub fn ring2_ends(ship: &ShipStructure) -> Option<(f64, f64)> {
    let xs = ring_ends_x(ship)?;
    Some((xs[2], xs[3]))
}

/// How far ring 2's rows sit past the same rows of ring 1, in ship metres.
/// None when the ship has no second ring to measure: then nobody is counted.
pub fn ring2_shift(ship: &ShipStructure) -> Option<f64> {
    let xs = ring_ends_x(ship)?;
    Some(xs[2] - xs[0])
}

/// Feet on ring 2, town `town`, street `street`, in ship metres.
pub fn feet_on(maps: &Maps<'_>, town: u8, street: u16) -> Option<glam::Vec3> {
    let floor = maps.floor?;
    let map = maps.rings.iter().find(|m| m.ring + 1 == 2).or(maps.rings.get(1))?;
    if town == 0 || town as usize > map.squares.len() || street == 0 {
        return None;
    }
    let col = map.squares[(town - 1) as usize].1;
    let z = floor.plate(floor.plate_of(col)).middle() as f32;
    let row = (u64::from(street - 1) * 2).min(map.rows.saturating_sub(1));
    let x = (maps.ring1_x0 + maps.ring2_shift + map.row_x(row) + map.along_m / 2.0) as f32;
    Some(glam::Vec3::new(x, 0.0, z))
}

/// Town and street of feet on ring 2. None: not standing on a ring 2 street.
pub fn ring2_place(maps: &Maps<'_>, feet: glam::Vec3) -> Option<(u8, u16)> {
    if maps.ring2_x.is_none() {
        return None;
    }
    if feet.y.abs() > NEAR_M {
        return None;
    }
    let (x0, x1) = maps.ring2_x?;
    let x = f64::from(feet.x);
    if x < x0 || x > x1 {
        return None;
    }
    let map = maps.rings.iter().find(|m| m.ring + 1 == 2).or(maps.rings.get(1))?;
    let local = (x - maps.ring1_x0 - maps.ring2_shift) as f32;
    if !within_rows(map, local) {
        return None;
    }
    let street = street_of(map, local)?;
    let spot = Spot::on(maps.floor, maps.rings, maps.homes, feet);
    if spot.town == 0 {
        return None;
    }
    Some((spot.town, street))
}

/// Within the rows of the ring, no further than half a street past the first and the last.
fn within_rows(map: &RingMap, local_x: f32) -> bool {
    if map.rows == 0 {
        return false;
    }
    let first = map.row_x(0);
    let last = map.row_x(map.rows - 1) + map.along_m;
    let half = map.path_m / 2.0;
    let x = f64::from(local_x);
    x >= first - half && x <= last + half
}

/// Same numbering as harm by place: streets counted from 1 at the glass end.
fn street_of(map: &RingMap, x: f32) -> Option<u16> {
    let x = f64::from(x);
    let mut best = None;
    let mut best_d = f64::MAX;
    for row in 0..map.rows {
        let mid = map.row_x(row) + map.along_m / 2.0;
        let d = (x - mid).abs();
        if d < best_d {
            best_d = d;
            best = Some(row);
        }
    }
    best.map(|row| ((row + 1) / 2 + 1) as u16)
}

/// How many people and aliens stand on each ring 2 street of each town.
pub fn crowds(rules: &Hold, maps: &Maps<'_>, bodies: &[Body]) -> Vec<Vec<Crowd>> {
    let mut out = vec![vec![Crowd { people: 0, aliens: 0 }; rules.streets as usize]; rules.towns as usize];
    for body in bodies {
        let Some((town, street)) = ring2_place(maps, body.feet) else { continue };
        let Some(row) = out.get_mut((town - 1) as usize) else { continue };
        let Some(crowd) = row.get_mut((street - 1) as usize) else { continue };
        if body.person {
            crowd.people = crowd.people.saturating_add(1);
        } else {
            crowd.aliens = crowd.aliens.saturating_add(1);
        }
    }
    out
}

/// `dt` seconds more, with this crowd on each street. Ring 1 is not in `live`.
pub fn step(rules: &Hold, live: &mut Live, crowds: &[Vec<Crowd>], dt: f32) {
    if !(dt.is_finite() && dt > 0.0) {
        return;
    }
    let hours = f64::from(dt) / 3600.0;
    let empty = Crowd { people: 0, aliens: 0 };
    for (t, row) in live.streets.iter_mut().enumerate() {
        for (s, hold) in row.iter_mut().enumerate() {
            let crowd = crowds.get(t).and_then(|r| r.get(s)).copied().unwrap_or(empty);
            *hold = hold::after_hours(rules, 2, *hold, crowd, hours);
        }
    }
}

/// Who holds this town of ring 2.
pub fn town_who(rules: &Hold, live: &Live, town: u8) -> Holds {
    let Some(streets) = town.checked_sub(1).and_then(|t| live.streets.get(t as usize)) else {
        return Holds::Neither;
    };
    hold::town_who(rules, streets)
}

/// Bodies the server's attack world holds: people who are up, and living aliens.
/// `people` is `(feet, out)`: down or away is out, and does not count.
pub fn bodies_of(world: &hecs::World, people: &[(glam::Vec3, bool)]) -> Vec<Body> {
    let mut out: Vec<Body> = people.iter().filter(|(_, gone)| !*gone).map(|(feet, _)| Body { feet: *feet, person: true }).collect();
    for (tf, dead, attacker) in world
        .query::<(&humanity_core::ecs::components::Transform, Option<&humanity_core::ecs::components::Dead>, Option<&crate::attacks::Attacker>)>()
        .iter()
    {
        if attacker.is_none() || dead.is_some() {
            continue;
        }
        out.push(Body { feet: tf.position, person: false });
    }
    out
}

/// Streets whose whole percent changed, as (town, street, percent), towns counted from 1.
pub fn changed_percents(before: &[Vec<u8>], after: &[Vec<u8>]) -> Vec<(u8, u16, u8)> {
    let mut out = Vec::new();
    for (t, row) in after.iter().enumerate() {
        for (s, &pct) in row.iter().enumerate() {
            let was = before.get(t).and_then(|r| r.get(s)).copied();
            if was != Some(pct) {
                out.push(((t + 1) as u8, (s + 1) as u16, pct));
            }
        }
    }
    out
}

#[cfg(test)]
#[path = "hold_live_tests.rs"]
mod tests;
