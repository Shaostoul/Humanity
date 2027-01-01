//! HARM BY PLACE (2027-01-01; docs/design/combat-on-two-rings.md, piece P1): for a spot on the ship,
//! whether guns fire there and whether a person may be hurt. The rows are `data/combat/places.ron`,
//! read by the server and the game alike. A home stays safe, whosever it is (game-modes.md 7.5).
//!
//! A spot is what the ship already names: the ring, the town, the street, and whether it is a home
//! or the Arena. [`Spot::aboard`] reads those from feet on the ship.

use serde::Deserialize;

use humanity_ship::at_home::Homes;
use humanity_ship::floor::Floor;
use humanity_ship::home_cells::RingMap;
use humanity_ship::ship_structure::ShipStructure;

/// data/combat/places.ron
pub const FILE: &str = "combat/places.ron";
/// The data store's name for the rows in play.
pub const KEY: &str = "combat_places";

/// Whether guns fire here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Guns {
    /// They put themselves away.
    Away,
    /// They fire.
    Yes,
    /// Every weapon, as the Arena has.
    Every,
}

/// Whether aliens come here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Aliens {
    Never,
    Yes,
    /// As the match says.
    Match,
}

/// Whether a person may be hurt by a person here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Hurt {
    No,
    Yes,
    /// Inside the match only.
    Match,
}

/// One row of places.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Row {
    pub name: String,
    /// Ring 1 or 2 as a person counts them; None for the Arena.
    pub ring: Option<u8>,
    /// Towns 1 to 8. Empty: every town of that ring.
    pub towns: Vec<u8>,
    #[serde(default)]
    pub arena: bool,
    pub guns: Guns,
    pub aliens: Aliens,
    pub hurt: Hurt,
    #[serde(default)]
    pub blast_knocks: bool,
}

/// The rows of places.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Places {
    pub rows: Vec<Row>,
}

/// A spot on the ship, in the names the ship already uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spot {
    /// Ring 1 (front) or 2 (back), as a person counts them. 0: not on a ring.
    pub ring: u8,
    /// Town 1 to 8, Main Street's first. 0: no town.
    pub town: u8,
    /// The street, counted from 1 at the ring's glass end. None: not on a street of a home's row.
    pub street: Option<u16>,
    /// At a home, whosever it is: its plot, its garden and the rooms under it.
    pub home: bool,
    /// In the Arena.
    pub arena: bool,
    /// A match is under way. Only the Arena reads it.
    pub in_match: bool,
}

/// What holds at a spot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HarmHere {
    pub guns: Guns,
    pub aliens: Aliens,
    pub hurt: Hurt,
    /// A blast may knock you over. It still takes no health where `hurt` is No.
    pub blast_knocks: bool,
}

impl Places {
    pub fn from_ron(bytes: &[u8]) -> Result<Places, String> {
        let p: Places = ron::from_str(std::str::from_utf8(bytes).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        p.check()?;
        Ok(p)
    }

    pub fn load(data_dir: &std::path::Path) -> Result<Places, String> {
        humanity_core::embedded_data::load_data_or_embedded(data_dir, FILE, Places::from_ron)
    }

    fn check(&self) -> Result<(), String> {
        if self.rows.is_empty() {
            return Err("places.ron has no rows".into());
        }
        let mut arena = 0;
        let mut ring1 = [0u8; 9];
        let mut ring2 = false;
        for row in &self.rows {
            if row.arena {
                arena += 1;
                if row.ring.is_some() || !row.towns.is_empty() {
                    return Err(format!("{}: the Arena is not a ring's towns", row.name));
                }
                continue;
            }
            let ring = row.ring.ok_or_else(|| format!("{}: a row of the ship names its ring", row.name))?;
            if ring != 1 && ring != 2 {
                return Err(format!("{}: ring is 1 or 2", row.name));
            }
            if row.towns.iter().any(|&t| t == 0 || t > 8) {
                return Err(format!("{}: a town is 1 to 8", row.name));
            }
            if ring == 2 {
                ring2 = true;
            }
            if ring == 1 {
                let towns: Vec<u8> = if row.towns.is_empty() { (1..=8).collect() } else { row.towns.clone() };
                for t in towns {
                    ring1[t as usize] += 1;
                }
            }
        }
        if arena != 1 {
            return Err("places.ron names the Arena once".into());
        }
        if !ring2 {
            return Err("places.ron names ring 2".into());
        }
        if ring1[1..=8].iter().any(|&n| n != 1) {
            return Err("places.ron names each town of ring 1 once".into());
        }
        Ok(())
    }
}

/// For a spot on the ship: whether guns fire there and whether a person may be hurt.
/// A home stays safe: nobody there may be hurt, and nobody there hurts anybody.
pub fn harm_by_place(places: &Places, spot: Spot) -> HarmHere {
    let row = if spot.arena {
        places.rows.iter().find(|r| r.arena)
    } else {
        places.rows.iter().find(|r| !r.arena && r.ring == Some(spot.ring) && (r.towns.is_empty() || r.towns.contains(&spot.town)))
    };
    let Some(row) = row else {
        return HarmHere { guns: Guns::Away, aliens: Aliens::Never, hurt: Hurt::No, blast_knocks: false };
    };
    let mut hurt = row.hurt;
    if spot.arena && !spot.in_match {
        hurt = Hurt::No;
    }
    if spot.home {
        hurt = Hurt::No;
    }
    HarmHere { guns: row.guns, aliens: row.aliens, hurt, blast_knocks: row.blast_knocks && !spot.home }
}

impl Spot {
    /// The spot these feet stand on. `homes` says whether they are at a home.
    pub fn aboard(ship: &ShipStructure, homes: &Homes, feet: glam::Vec3) -> Spot {
        Spot::on(ship.floor.as_ref(), &ship.rings, homes, feet)
    }

    /// The same, from the floor and the ring maps a server already holds.
    pub fn on(floor: Option<&Floor>, rings: &[RingMap], homes: &Homes, feet: glam::Vec3) -> Spot {
        let home = homes.hold(feet);
        let Some(floor) = floor else {
            return Spot { ring: 0, town: 0, street: None, home, arena: false, in_match: false };
        };
        let ring = ring_of(rings.len(), floor, feet.x);
        let map = rings.iter().find(|m| m.ring + 1 == ring as u64).or(rings.first());
        let town = map.map(|m| town_of(m, floor, feet.z)).unwrap_or(0);
        let street = map.and_then(|m| street_of(m, feet.x));
        Spot { ring, town, street, home, arena: false, in_match: false }
    }

    /// The Arena, in a match or not.
    pub fn arena(in_match: bool) -> Spot {
        Spot { ring: 0, town: 0, street: None, home: false, arena: true, in_match }
    }
}

/// Ring 1 while `x` is on the first ring's floor; ring 2 past its aft end, when the ship has a second ring.
fn ring_of(rings: usize, floor: &Floor, x: f32) -> u8 {
    let x = f64::from(x);
    if x >= floor.ends_x[0] && x <= floor.ends_x[1] {
        1
    } else if rings > 1 && x > floor.ends_x[1] {
        2
    } else {
        1
    }
}

fn town_of(map: &RingMap, floor: &Floor, z: f32) -> u8 {
    if map.squares.is_empty() {
        return 1;
    }
    let col = column_of(floor, map, f64::from(z));
    let mut best = 0u64;
    let mut best_d = u64::MAX;
    for (i, &(_, town_col)) in map.squares.iter().enumerate() {
        let d = col.abs_diff(town_col);
        let around = d.min(map.cols.saturating_sub(d));
        if around < best_d {
            best_d = around;
            best = i as u64;
        }
    }
    (best + 1) as u8
}

fn column_of(floor: &Floor, map: &RingMap, z: f64) -> u64 {
    let plate = floor.plate_at(z);
    if let Some(path) = floor.cross_path(plate) {
        // The first column past this path, or the last of the block before Main Street.
        let per = map.block.max(1);
        return (path * per) % map.cols.max(1);
    }
    for col in 0..map.cols {
        if floor.plate_of(col) == plate || floor.nearest(floor.plate_of(col)) == floor.nearest(plate) {
            return col;
        }
    }
    0
}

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

#[cfg(test)]
#[path = "places_tests.rs"]
mod tests;
