//! TOWNS ON EARTH (2026-12-26, docs/design/towns-on-earth.md): one file a town in `data/towns/`, which says what the town lies
//! in, which of the planet's own triangles it is made of, and where its town hall stands.
//!
//! A TRIANGLE'S NAME is its patch of the terrain, as the map packs' files are named (`map_pack::pack_file_name`):
//! `f00-320230121201` is face 0 and the way down from it, a digit a split. A triangle, and all those inside it, belongs to
//! one town only (`problems`).
//!
//! THE LOT OF A HALL is a rectangle: the house `house_m` wide and deep, and in front of it a green as wide and `green_m`
//! deep. Its own metres are the building's (`HomeStructure`): x from 0 to the width, z from 0 at the back to the front, the
//! house first and then the green. `lat` and `lon` are the lot's middle, and `faces_deg` the way its front looks,
//! clockwise from north. The map's ground is held level under the lot as under a real building (map_beds.rs), and no tree
//! stands on it (`map_ground::BuiltMask`).
//!
//! f64 throughout: a place on a planet never passes through f32.

use crate::map_pack::parse_pack_file_name;
use crate::map_tiles::{ancestor_at, tile_containing_dir};
use crate::osm_region::latlon_to_dir_f64;
use crate::planet_chunks::PatchId;
use glam::DVec3;
use serde::Deserialize;
use std::path::Path;

/// The folder of the towns' files, under `data/`.
pub const TOWNS_DIR: &str = "towns";
/// The triangles a town may list: sides of about 7 km down to 110 m.
const DEPTHS: std::ops::RangeInclusive<u8> = 10..=16;
/// The planet's radius the map packs reckon with, metres (`map_ground`).
const R: f64 = 6_371_000.0;

/// One town.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Town {
    /// Its file's name without the ending.
    pub id: String,
    pub name: String,
    /// What it lies in, the smallest first: county, state, country.
    pub within: Vec<String>,
    /// Where its town hall stands. None until it has one.
    #[serde(default)]
    pub hall: Option<HallPlace>,
    /// The names of the triangles it is made of.
    pub triangles: Vec<String>,
}

/// Where a town's hall stands, and which way round.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct HallPlace {
    /// The building: `data/towns/halls/<design>.ron`.
    pub design: String,
    /// The lot's middle, degrees.
    pub lat: f64,
    pub lon: f64,
    /// Which way the front looks, degrees clockwise from north.
    pub faces_deg: f64,
    /// The house, metres wide and deep: the design's own width and depth.
    pub house_m: (f64, f64),
    /// How deep the level green in front of it is, metres.
    pub green_m: f64,
    /// The town's map in the floor: its middle in the house's metres, and how far across it is.
    pub map_at: (f32, f32),
    pub map_m: f32,
    /// Why it stands there, for whoever reads the file.
    pub why: String,
}

impl HallPlace {
    /// The lot's middle, from the planet's centre.
    pub fn middle(&self) -> DVec3 {
        latlon_to_dir_f64(self.lat, self.lon)
    }

    /// The lot's middle in its own metres.
    pub fn middle_m(&self) -> (f64, f64) {
        (self.house_m.0 * 0.5, (self.house_m.1 + self.green_m) * 0.5)
    }

    /// The turn about up that takes the building's axes to a site's (`construction::site`: x east, z south), radians.
    pub fn yaw(&self) -> f64 {
        std::f64::consts::PI - self.faces_deg.to_radians()
    }

    /// Metres (east, north) of the lot's middle for the spot (`x`, `z`) of the lot.
    pub fn east_north(&self, x: f64, z: f64) -> (f64, f64) {
        let (s, c) = (crate::det_math::sin(self.faces_deg.to_radians()), crate::det_math::cos(self.faces_deg.to_radians()));
        let (dx, dz) = (x - self.middle_m().0, z - self.middle_m().1);
        (dz * s - dx * c, dz * c + dx * s)
    }

    /// The place on Earth of the spot (`x`, `z`) of the lot, degrees.
    pub fn lat_lon(&self, x: f64, z: f64) -> (f64, f64) {
        let (e, n) = self.east_north(x, z);
        let a_degree = R * std::f64::consts::PI / 180.0;
        (self.lat + n / a_degree, self.lon + e / (a_degree * crate::det_math::cos(self.lat.to_radians())))
    }

    /// A rectangle of the lot, `z0` to `z1` from its back and as wide as it is, as the map's own integers.
    fn ring_e7(&self, z0: f64, z1: f64) -> Vec<(i32, i32)> {
        let w = self.house_m.0;
        let e7 = |v: f64| (v * 1.0e7).round() as i32;
        [(0.0, z0), (0.0, z1), (w, z1), (w, z0)].iter().map(|&(x, z)| self.lat_lon(x, z)).map(|(la, lo)| (e7(la), e7(lo))).collect()
    }

    /// The whole lot's corners.
    pub fn lot_ring(&self) -> Vec<(i32, i32)> {
        self.ring_e7(0.0, self.house_m.1 + self.green_m)
    }

    /// The house's corners.
    pub fn house_ring(&self) -> Vec<(i32, i32)> {
        self.ring_e7(0.0, self.house_m.1)
    }

    /// Whether the lot may reach a map tile round `dir`: a tile's side is under 2 km.
    pub fn near(&self, dir: DVec3) -> bool {
        self.middle().dot(dir.normalize()) > 0.999_999
    }
}

impl Town {
    pub fn parse(text: &str) -> Result<Self, String> {
        ron::from_str(text).map_err(|e| e.to_string())
    }

    /// Its triangles; a name that is none is left out (`problems` tells of it).
    pub fn patches(&self) -> Vec<PatchId> {
        self.triangles.iter().filter_map(|n| parse_pack_file_name(n)).collect()
    }

    /// Whether the ground under `dir` is this town's.
    pub fn holds(&self, dir: DVec3) -> bool {
        self.patches().iter().any(|t| tile_containing_dir(dir, t.depth) == *t)
    }
}

/// Every town, in the order of their files' names. A file that does not read is told of in the log and left out, so that one
/// slip in one town's file takes no other town away.
pub fn load(data_dir: &Path) -> Vec<Town> {
    let Ok(dir) = std::fs::read_dir(data_dir.join(TOWNS_DIR)) else { return Vec::new() };
    let mut files: Vec<_> = dir.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "ron")).collect();
    files.sort();
    let read = |p: &std::path::PathBuf| std::fs::read_to_string(p).map_err(|e| e.to_string()).and_then(|t| Town::parse(&t));
    let mut towns: Vec<Town> = Vec::new();
    for p in &files {
        match read(p) {
            Ok(town) => towns.push(town),
            Err(e) => log::warn!("[Towns] {}: left out: {e}", p.display()),
        }
    }
    for wrong in problems(&towns) {
        log::warn!("[Towns] {wrong}");
    }
    towns
}

/// What is wrong with the towns, in words: a triangle that is none or belongs to two, a hall outside its own town.
pub fn problems(towns: &[Town]) -> Vec<String> {
    let mut wrong = Vec::new();
    let mut all: Vec<(&str, PatchId)> = Vec::new();
    for (n, t) in towns.iter().enumerate() {
        if towns[..n].iter().any(|o| o.id == t.id) {
            wrong.push(format!("two towns are called {}", t.id));
        }
        for name in &t.triangles {
            match parse_pack_file_name(name).filter(|p| DEPTHS.contains(&p.depth)) {
                None => wrong.push(format!("{}: {name} is no triangle of depth {} to {}", t.id, DEPTHS.start(), DEPTHS.end())),
                Some(p) => {
                    let shared = |o: &PatchId| ancestor_at(*o, p.depth) == Some(p) || ancestor_at(p, o.depth) == Some(*o);
                    for (other, _) in all.iter().filter(|(_, o)| shared(o)) {
                        wrong.push(format!("{}: {name} is in {other} already", t.id));
                    }
                    all.push((t.id.as_str(), p));
                }
            }
        }
        if let Some(h) = &t.hall {
            if !t.holds(h.middle()) {
                wrong.push(format!("{}: its hall stands outside its triangles", t.id));
            }
            let sizes = [h.house_m.0, h.house_m.1, h.green_m, f64::from(h.map_m)];
            if sizes.iter().any(|m| !(0.0..=200.0).contains(m)) || !(0.0..360.0).contains(&h.faces_deg) {
                wrong.push(format!("{}: its hall's sizes are 0 to 200 m, and it faces 0 to 360 degrees", t.id));
            }
        }
    }
    wrong
}

#[cfg(test)]
#[path = "towns_tests.rs"]
mod tests;
