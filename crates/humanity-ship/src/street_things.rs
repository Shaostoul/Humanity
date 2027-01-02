//! THE THINGS ALONG THE STREETS (2027-01-01, docs/design/ship-network.md section 4): benches, taps, bins and notice boards, set out by
//! rule along every street and every avenue of a ring. What stands where is data/ship/street_things.ron; what each thing is, its size, its
//! model and its seats, is its row of data/machines/catalog.ron.
//!
//! NO LIST OF THEM, as the lamps have none (street_lamps.rs): a ring has tens of thousands, in the same places in every stretch, so
//! whoever draws, sits down or walks asks for the ones near a place (`StreetThings::near`) and keeps nothing. They are the same for
//! every player, and nothing is sent or saved.

use std::path::Path;

use glam::Vec3;
use serde::Deserialize;

use crate::floor::Floor;
use crate::home_cells::RingMap;
use crate::machines::{MachineHome, MachineInstance, RoomGeom};
use crate::shown_home::Shown;
use crate::streets::Way;

pub const STREET_THINGS_FILE: &str = "ship/street_things.ron";

/// data/ship/street_things.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StreetThings {
    pub drawn_m: f32,
    pub rows: Vec<Row>,
}

/// One thing, again and again along one kind of street.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Row {
    pub machine: String,
    on: String,
    pub across_m: f64,
    pub faces: f32,
    pub at_m: Vec<f64>,
    #[serde(default = "all")]
    pub every: (i64, i64),
}

fn all() -> (i64, i64) {
    (1, 0)
}

/// One that stands near somebody: which row it is of, the middle of its foot in ship metres, and the way its front looks, degrees (0 is
/// toward z growing, 90 toward x growing).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stand {
    pub row: usize,
    pub foot: Vec3,
    pub faces: f32,
}

impl Row {
    /// The kind of street it stands on.
    pub fn way(&self) -> Option<Way> {
        Way::ALL.into_iter().find(|w| w.kind() == self.on)
    }
}

impl StreetThings {
    pub fn load(data_dir: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(data_dir.join(STREET_THINGS_FILE)).map_err(|e| format!("data/{STREET_THINGS_FILE}: {e}"))?;
        Self::from_ron(&text)
    }

    /// Err says what is wrong, and in which row.
    pub fn from_ron(text: &str) -> Result<Self, String> {
        let t: StreetThings = ron::from_str(text).map_err(|e| format!("data/{STREET_THINGS_FILE}: {e}"))?;
        if !(5.0..=400.0).contains(&t.drawn_m) {
            return Err(format!("data/{STREET_THINGS_FILE}: drawn_m is 5 to 400, not {}", t.drawn_m));
        }
        for (n, r) in t.rows.iter().enumerate() {
            let wrong = |what: String| Err(format!("data/{STREET_THINGS_FILE}: row {} ({}): {what}", n + 1, r.machine));
            if r.way().is_none() {
                return wrong(format!("`on` is one of {}, not '{}'", Way::ALL.map(Way::kind).join(", "), r.on));
            }
            if r.at_m.is_empty() || r.at_m.iter().chain([&r.across_m]).any(|m| !(0.0..1_000.0).contains(m)) || !r.faces.is_finite() {
                return wrong("`at_m` and `across_m` are metres from 0 up".to_string());
            }
            if r.every.0 < 1 || !(0..r.every.0).contains(&r.every.1) {
                return wrong(format!("`every` is (so many, which of them from 0), not {:?}", r.every));
            }
        }
        Ok(t)
    }

    /// Every one of them within `reach` metres of `p` (ship metres, along the floor) on the ring whose floor and map these are.
    pub fn near(&self, floor: &Floor, map: &RingMap, p: Vec3, reach: f32, mut take: impl FnMut(Stand)) {
        let (x, z, reach) = (f64::from(p.x), f64::from(p.z), f64::from(reach));
        if x + reach < floor.ends_x[0] || x - reach > floor.ends_x[1] {
            return;
        }
        let (first, pitch) = floor.streets_x();
        let street = |x: f64| ((x - first) / pitch).floor() as i64;
        let (streets, per) = (street(x - reach).max(0)..=street(x + reach), floor.per());
        let blocks = floor.plates() / per;
        for block in floor.plate_at(z - reach).div_euclid(per)..=floor.plate_at(z + reach).div_euclid(per) {
            let avenue = block * per;
            for (row, r) in self.rows.iter().enumerate() {
                let on = r.way();
                let nth = |k: i64| k.rem_euclid(r.every.0) == r.every.1;
                let mut put = |x1: f64, z1: f64| {
                    let (dx, dz) = (x1 - x, z1 - z);
                    if dx * dx + dz * dz <= reach * reach {
                        if let Some(y) = floor.ground_y(x1, z1) {
                            take(Stand { row, foot: Vec3::new(x1 as f32, y as f32, z1 as f32), faces: r.faces });
                        }
                    }
                };
                if on == Some(Way::Street) {
                    if !nth(block.rem_euclid(blocks)) {
                        continue;
                    }
                    let from = floor.plate(avenue + 1).z[0];
                    for k in streets.clone() {
                        for z1 in r.at_m.iter().map(|m| from + m) {
                            if beside_a_home(floor, map, k, r.across_m, z1) {
                                put(first + k as f64 * pitch + r.across_m, z1);
                            }
                        }
                    }
                } else if on == Some(floor.way(avenue)) {
                    for k in streets.clone().filter(|k| nth(*k)) {
                        r.at_m.iter().for_each(|m| put(first + k as f64 * pitch + m, floor.plate(avenue).z[0] + r.across_m));
                    }
                }
            }
        }
    }
}

/// The machine `kind` as it stands at `s`, for whoever draws it, walks into it or sits down on it. None where this app has no such machine.
pub fn placed(home: &MachineHome, kind: &str, s: &Stand) -> Option<Shown> {
    let row = MachineInstance {
        id: String::new(),
        machine: kind.to_string(),
        room: String::new(),
        offset: (0.0, 0.0, 0.0),
        rotation: s.faces,
        zone: String::new(),
        screen_source: None,
        screen_size_m: None,
    };
    let ground = RoomGeom { center_x: s.foot.x, center_z: s.foot.z, floor_y: s.foot.y, ceiling_y: s.foot.y };
    Some(Shown { kind: kind.to_string(), placed: home.place(&row, Some(&ground), None)? })
}

/// Whether a home's plot begins at the edge of street `k` that is nearer to `across` metres over it, `z` metres round: in front of a town
/// hall, a park or the herds' grass the street is another matter.
fn beside_a_home(floor: &Floor, map: &RingMap, k: i64, across: f64, z: f64) -> bool {
    let fore = across < floor.street_at(floor.streets_x().0).1 * 0.5;
    let Some(row) = u64::try_from(k * 2 - i64::from(fore)).ok().filter(|r| *r < map.rows) else { return false };
    let Some(col) = floor.cell_col(floor.plate_at(z)) else { return false };
    map.is_home(row, col)
}

#[cfg(test)]
#[path = "street_things_tests.rs"]
mod tests;
