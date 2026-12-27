//! THE MAP'S HOUSES ON THE GROUND (2026-12-26, docs/design/whole-earth-maps.md, "Rung 8 in detail"): each building of a region
//! made by `houses::build` and stood at its place, all faces of one colour in one mesh.
//!
//! A house is flat on its own bit of ground: its up is the planet's at its first corner, which for a building's size is the
//! planet's everywhere in it. Its floor and how far its walls go down are `osm_region::building_levels`, the rule the boxes had
//! and the bed probe judges by. The planet's metres are f64 until a corner is taken from the anchor.

use std::collections::BTreeMap;

use glam::DVec3;
use humanity_core::vertex::Vertex;

use crate::houses::{build, Face, Outline, Style, Wears};
use crate::map_tiles::tile_containing_dir;
use crate::planet_chunks::PatchId;
use crate::osm_region::{building_levels, latlon_to_dir_f64, region_meters_to_latlon, MeshGround, OsmBuilding, OsmRegion};

/// Every face of one colour.
#[derive(Clone, Debug, Default)]
pub struct HouseMesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

/// Which of a house's two layers (`houses`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    Far,
    Near,
}

/// How far under the lowest ground at it a house's walls go on, metres.
const INTO_GROUND_M: f64 = 0.3;

/// Whether a building is made here: the taller ones are the map's boxes (`osm_region::build_region_meshes`).
pub fn is_house(b: &OsmBuilding) -> bool {
    b.height_m < 12.0
}

/// The triangle `depth` splits down that holds a building's first corner: a pack files its buildings by that corner.
pub fn filed_in(region: &OsmRegion, b: &OsmBuilding, depth: u8) -> Option<PatchId> {
    let p = b.ring.first()?;
    let (lat, lon) = region_meters_to_latlon(region.origin_lat, region.origin_lon, p.0 as f64, p.1 as f64);
    Some(tile_containing_dir(latlon_to_dir_f64(lat, lon), depth))
}

/// The houses of `region` in the layer `which`, as offsets from `anchor`, by what they wear.
pub fn mesh(region: &OsmRegion, ground: &MeshGround, style: &Style, which: Which, anchor: DVec3) -> BTreeMap<Wears, HouseMesh> {
    let mut out: BTreeMap<Wears, HouseMesh> = BTreeMap::new();
    let to_dir = |p: &(f32, f32)| {
        let (lat, lon) = region_meters_to_latlon(region.origin_lat, region.origin_lon, p.0 as f64, p.1 as f64);
        latlon_to_dir_f64(lat, lon)
    };
    for b in region.buildings.iter().filter(|b| is_house(b)) {
        let dirs: Vec<DVec3> = b.ring.iter().map(to_dir).collect();
        let Some((bottom, floor, _)) = building_levels(ground, &dirs, 0.0) else { continue };
        let outline = Outline { id: b.house, ring: &b.ring, height_m: b.height_m, levels: b.levels, foot_m: (floor - bottom + INTO_GROUND_M) as f32 };
        let Some(house) = build(&outline, style) else { continue };
        let up = to_dir(&(house.corner.x, house.corner.y));
        let east = DVec3::Y.cross(up).normalize_or(DVec3::X);
        let north = up.cross(east);
        let turned = |p: glam::Vec3| east * p.x as f64 + north * p.y as f64 + up * p.z as f64;
        let from = up * floor - anchor;
        for f in if which == Which::Far { &house.far } else { &house.near } {
            let normal = turned(f.normal()).as_vec3();
            put(out.entry(f.wears).or_default(), f, normal, |p| (from + turned(p)).as_vec3());
        }
    }
    out
}

fn put(m: &mut HouseMesh, f: &Face, normal: glam::Vec3, at: impl Fn(glam::Vec3) -> glam::Vec3) {
    let n = m.vertices.len() as u32;
    let corners = if f.is_triangle() { 3 } else { 4 };
    m.vertices.extend((0..corners).map(|i| Vertex { position: at(f.corners[i]).to_array(), normal: normal.to_array(), uv: f.uv[i].to_array() }));
    m.indices.extend([n, n + 1, n + 2]);
    if corners == 4 {
        m.indices.extend([n, n + 2, n + 3]);
    }
}
