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
use humanity_ship::home_cells::{PlotKey, RingMap};
use humanity_ship::ship_structure::ShipStructure;

use super::hold::{self, Crowd, Hold, Holds};
use super::places::Spot;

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

    /// True while an empty step still has work: a street above the ring 2 start has to go back.
    pub fn going_back(&self, rules: &Hold) -> bool {
        let start = rules.start(2);
        self.streets.iter().flatten().any(|&h| h > start + 1e-12)
    }
}

impl<'a> Maps<'a> {
    pub fn of(ship: &'a ShipStructure, homes: &'a Homes) -> Maps<'a> {
        Maps {
            floor: ship.floor.as_ref(),
            rings: &ship.rings,
            homes,
            ring2_shift: ring2_shift(ship),
        }
    }
}

/// How far ring 2's rows sit past the same rows of ring 1, in ship metres.
/// The shipped ship's plots stand on ring 1 alone; the lowest floor keeps both rings' ends.
pub fn ring2_shift(ship: &ShipStructure) -> f64 {
    if let Some(low) = ship.lowest.as_ref() {
        let mut xs: Vec<f64> = low.ends.iter().map(|e| e.under_m).collect();
        xs.sort_by(|a, b| a.total_cmp(b));
        xs.dedup_by(|a, b| (*a - *b).abs() < 1.0);
        // Fore of ring 1, aft of ring 1, fore of ring 2, aft of ring 2.
        if xs.len() >= 3 {
            return xs[2] - xs[0];
        }
    }
    let Some(map) = ship.rings.get(1) else { return 0.0 };
    for plot in &ship.plots {
        let Some(key) = PlotKey::of(&plot.id) else { continue };
        if key.ring != 1 {
            continue;
        }
        if let Some((row, _)) = map.row_col(key) {
            return f64::from(plot.origin.0) - map.row_x(row);
        }
    }
    0.0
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
    let row = u64::from(street - 1) * 2;
    let x = (map.row_x(row) + map.along_m / 2.0 + maps.ring2_shift) as f32;
    Some(glam::Vec3::new(x, 0.0, z))
}

/// Town and street of feet on ring 2. None: not on a ring 2 street.
pub fn ring2_place(maps: &Maps<'_>, feet: glam::Vec3) -> Option<(u8, u16)> {
    let spot = Spot::on(maps.floor, maps.rings, maps.homes, feet);
    if spot.ring != 2 {
        return None;
    }
    let street = street_on_ring2(maps, feet)?;
    if spot.town == 0 {
        return None;
    }
    Some((spot.town, street))
}

fn street_on_ring2(maps: &Maps<'_>, feet: glam::Vec3) -> Option<u16> {
    let map = maps.rings.iter().find(|m| m.ring + 1 == 2).or(maps.rings.get(1))?;
    street_of(map, (f64::from(feet.x) - maps.ring2_shift) as f32)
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

/// Bodies the server's attack world holds: people who are on, and living aliens.
pub fn bodies_of(world: &hecs::World, people: &[(glam::Vec3, bool)]) -> Vec<Body> {
    let mut out: Vec<Body> = people.iter().filter(|(_, away)| !*away).map(|(feet, _)| Body { feet: *feet, person: true }).collect();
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

#[cfg(test)]
#[path = "hold_live_tests.rs"]
mod tests;
