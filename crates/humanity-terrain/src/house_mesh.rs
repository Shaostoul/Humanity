//! THE MAP'S HOUSES ON THE GROUND (2026-12-26, docs/design/whole-earth-maps.md, "Rung 8 in detail"): each building of a region
//! made by `houses::build` and stood at its place, all faces of one colour in one mesh.
//!
//! A house is flat on its own bit of ground: its up is the planet's at its first corner, which for a building's size is the
//! planet's everywhere in it. Its floor and how far its walls go down are `osm_region::building_levels`, the rule the boxes had
//! and the bed probe judges by. The planet's metres are f64 until a corner is taken from the anchor.
//!
//! What lies round a house (`houses::Face::laid`) follows the ground: each corner stands on the ground under it.

use std::collections::{BTreeMap, HashMap};

use glam::{DVec3, Vec2};
use humanity_core::vertex::Vertex;

use crate::houses::{build, Around, Face, House, Outline, Part, Street, Style, Wears};
use crate::map_tiles::tile_containing_dir;
use crate::planet_chunks::{patch_edge_arc_m, PatchId};
use crate::street_details;
use crate::osm_region::{building_levels, latlon_to_dir_f64, region_meters_to_latlon, road_half_width_m, MeshGround, OsmBuilding, OsmRegion};

/// Every face of one colour.
#[derive(Clone, Debug, Default)]
pub struct HouseMesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

/// One layer of a region's houses and streets.
#[derive(Clone, Debug, Default)]
pub struct Layer {
    /// Its meshes as offsets from its anchor, by what they wear.
    pub meshes: BTreeMap<Wears, HouseMesh>,
    /// Where its street lamps shine from, offsets from the anchor too.
    pub lamps: Vec<glam::Vec3>,
}

/// Which of a house's three layers (`houses`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    Far,
    Near,
    Close,
}

/// How far under the lowest ground at it a house's walls go on, metres.
const INTO_GROUND_M: f64 = 0.3;

/// How far round a house its streets are looked for, and its neighbours, metres.
pub const STREETS_M: f32 = 90.0;
const NEIGHBOURS_M: f32 = 25.0;
/// The squares both are sorted into, metres.
const CELL_M: f32 = 64.0;

/// The streets and the buildings of a region, by where they are.
pub(crate) struct Round<'a> {
    streets: Vec<Street>,
    rings: Vec<&'a [(f32, f32)]>,
    /// Which of each lie in a square.
    cells: HashMap<(i32, i32), (Vec<u32>, Vec<u32>)>,
}

/// The squares a box lies in.
fn squares(lo: (f32, f32), hi: (f32, f32)) -> impl Iterator<Item = (i32, i32)> {
    let c = |v: f32| (v / CELL_M).floor() as i32;
    let (y0, y1) = (c(lo.1), c(hi.1));
    (c(lo.0)..=c(hi.0)).flat_map(move |x| (y0..=y1).map(move |y| (x, y)))
}

fn box_of(ring: &[(f32, f32)]) -> ((f32, f32), (f32, f32)) {
    ring.iter().fold(((f32::MAX, f32::MAX), (f32::MIN, f32::MIN)), |b, p| ((b.0 .0.min(p.0), b.0 .1.min(p.1)), (b.1 .0.max(p.0), b.1 .1.max(p.1))))
}

impl<'a> Round<'a> {
    /// The streets of `region` and, for what lies round a house, its paths and buildings (`yards`).
    pub(crate) fn of(region: &'a OsmRegion, yards: bool) -> Self {
        let mut r = Round { streets: Vec::new(), rings: Vec::new(), cells: HashMap::new() };
        for way in region.roads.iter().filter(|w| !w.tunnel && !w.bridge && w.class <= if yards { 5 } else { 4 }) {
            for ab in way.points.windows(2) {
                let n = r.streets.len() as u32;
                r.streets.push(Street { a: ab[0], b: ab[1], half_m: road_half_width_m(way.width_m, way.class), class: way.class });
                let (lo, hi) = box_of(ab);
                squares(lo, hi).for_each(|s| r.cells.entry(s).or_default().0.push(n));
            }
        }
        for b in region.buildings.iter().filter(|_| yards) {
            let n = r.rings.len() as u32;
            r.rings.push(&b.ring);
            let (lo, hi) = box_of(&b.ring);
            squares(lo, hi).for_each(|s| r.cells.entry(s).or_default().1.push(n));
        }
        r
    }

    /// The streets and buildings near an outline or a line, a building's own outline left out.
    pub(crate) fn near(&self, ring: &[(f32, f32)]) -> (Vec<Street>, Vec<&'a [(f32, f32)]>) {
        let (lo, hi) = box_of(ring);
        let grown = |m: f32| ((lo.0 - m, lo.1 - m), (hi.0 + m, hi.1 + m));
        let sorted = |mut v: Vec<u32>| {
            v.sort_unstable();
            v.dedup();
            v
        };
        let (a, b) = grown(STREETS_M);
        let streets = sorted(squares(a, b).filter_map(|s| self.cells.get(&s)).flat_map(|c| c.0.iter().copied()).collect());
        let (a, b) = grown(NEIGHBOURS_M);
        let rings = sorted(squares(a, b).filter_map(|s| self.cells.get(&s)).flat_map(|c| c.1.iter().copied()).collect());
        let close = |r: &&[(f32, f32)]| {
            let (p, q) = box_of(r);
            p.0 < b.0 && q.0 > a.0 && p.1 < b.1 && q.1 > a.1 && r.as_ptr() != ring.as_ptr()
        };
        (streets.iter().map(|i| self.streets[*i as usize]).collect(), rings.iter().map(|i| self.rings[*i as usize]).filter(close).collect())
    }
}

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

/// The houses of `region` in the layer `which`, as offsets from `anchor`, by what they wear. With `only`, those filed in that
/// triangle: the rest of the region is what stands round them. The near layer has what the streets there have too
/// (`street_details`).
pub fn mesh(region: &OsmRegion, ground: &MeshGround, style: &Style, which: Which, only: Option<PatchId>, anchor: DVec3) -> Layer {
    let mut out = Layer::default();
    let to_dir = |p: &(f32, f32)| {
        let (lat, lon) = region_meters_to_latlon(region.origin_lat, region.origin_lon, p.0 as f64, p.1 as f64);
        latlon_to_dir_f64(lat, lon)
    };
    let round = Round::of(region, which != Which::Far);
    // Of the triangle's middle, the region's own: how far its corners lie, and a little more.
    let reach = only.map_or(f32::MAX, |id| (0.62 * patch_edge_arc_m(id.depth, anchor.length())) as f32);
    let filed = |b: &OsmBuilding| only.is_none() || only == only.and_then(|id| filed_in(region, b, id.depth));
    // The houses next door are built too, for their drives: a curb is low before them.
    let close_by = |b: &OsmBuilding| which == Which::Near && b.ring.first().is_some_and(|p| Vec2::from(*p).length() < reach + 60.0);
    let mut drives: Vec<[Vec2; 4]> = Vec::new();
    for b in region.buildings.iter().filter(|b| is_house(b)) {
        let own = filed(b);
        if !own && !close_by(b) {
            continue;
        }
        let dirs: Vec<DVec3> = b.ring.iter().map(to_dir).collect();
        let Some((bottom, floor, _)) = building_levels(ground, &dirs, 0.0) else { continue };
        let (streets, others) = round.near(&b.ring);
        let around = Around { others: &others, streets: &streets, bare: false };
        let foot_m = (floor - bottom + INTO_GROUND_M) as f32;
        let outline = Outline { id: b.house, ring: &b.ring, height_m: b.height_m, levels: b.levels, foot_m, around, far_only: which == Which::Far };
        let Some(house) = build(&outline, style) else { continue };
        if which == Which::Near {
            let at = |c: glam::Vec3| c.truncate() + house.corner;
            drives.extend(house.near.iter().filter(|f| f.laid && matches!(f.wears, Wears::Part(Part::Drive, _))).map(|f| f.corners.map(at)));
        }
        if own {
            stand(&mut out.meshes, region, ground, &house, which, floor, anchor);
        }
    }
    if let Some(id) = only.filter(|_| which == Which::Near) {
        let here = |p: Vec2| p.length() < reach && tile_containing_dir(to_dir(&(p.x, p.y)), id.depth) == id;
        let made = street_details::made(region, &round, style, &drives, &here);
        for p in &made.pieces {
            let floor = (ground.elev)(to_dir(&(p.corner.x, p.corner.y)));
            stand(&mut out.meshes, region, ground, p, which, floor, anchor);
        }
        out.lamps = made.lamps.iter().map(|(p, high)| (to_dir(&(p.x, p.y)), f64::from(*high))).map(|(d, high)| (d * ((ground.elev)(d) + high) - anchor).as_vec3()).collect();
    }
    out
}

/// The faces of a layer of `house`, whose floor lies `floor` metres from the planet's centre, in `out`.
fn stand(out: &mut BTreeMap<Wears, HouseMesh>, region: &OsmRegion, ground: &MeshGround, house: &House, which: Which, floor: f64, anchor: DVec3) {
    let to_dir = |p: &(f32, f32)| {
        let (lat, lon) = region_meters_to_latlon(region.origin_lat, region.origin_lon, p.0 as f64, p.1 as f64);
        latlon_to_dir_f64(lat, lon)
    };
    let up = to_dir(&(house.corner.x, house.corner.y));
    let east = DVec3::Y.cross(up).normalize_or(DVec3::X);
    let north = up.cross(east);
    let turned = |p: glam::Vec3| east * p.x as f64 + north * p.y as f64 + up * p.z as f64;
    let from = up * floor - anchor;
    // How far the ground at a spot of the house lies over its floor. Many corners share a spot.
    let mut lies: HashMap<(i32, i32), f64> = HashMap::new();
    let mut ground_at = |p: glam::Vec3| {
        let spot = ((p.x * 100.0).round() as i32, (p.y * 100.0).round() as i32);
        *lies.entry(spot).or_insert_with(|| (ground.elev)(to_dir(&(house.corner.x + p.x, house.corner.y + p.y))) - floor)
    };
    let layer = match which {
        Which::Far => &house.far,
        Which::Near => &house.near,
        Which::Close => &house.close,
    };
    for f in layer {
        let normal = |p: glam::Vec3| turned(f.about.map_or_else(|| f.normal(), |m| (p - m).normalize_or(glam::Vec3::Z))).as_vec3();
        put(out.entry(f.wears).or_default(), f, |p| {
            let on = if f.laid { up * ground_at(p) } else { DVec3::ZERO };
            ((from + turned(p) + on).as_vec3(), normal(p))
        });
    }
}

/// `f` in `m`: `at` says where a corner of it goes and which way it looks there.
fn put(m: &mut HouseMesh, f: &Face, mut at: impl FnMut(glam::Vec3) -> (glam::Vec3, glam::Vec3)) {
    let n = m.vertices.len() as u32;
    let corners = if f.is_triangle() { 3 } else { 4 };
    for i in 0..corners {
        let (position, normal) = at(f.corners[i]);
        m.vertices.push(Vertex { position: position.to_array(), normal: normal.to_array(), uv: f.uv[i].to_array() });
    }
    m.indices.extend([n, n + 1, n + 2]);
    if corners == 4 {
        m.indices.extend([n, n + 2, n + 3]);
    }
}
