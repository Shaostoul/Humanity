//! THE MAP'S HOUSES, DRAWN (2026-12-26, docs/design/whole-earth-maps.md, "Rung 8 in detail"). The generator is
//! `humanity_terrain::houses`; here its three layers go on the graphics card.
//!
//! The FAR layer (walls, roofs, a few lit windows) is part of its district and stands as long as that does (`map_meshes`). The
//! NEAR one (windows, doors, porches, drives, fences) and the CLOSE one (window bars, sills, vents, shrubs) stand on the small
//! triangles round you (`RINGS`), each made on a worker, one at a time.
//!
//! A colour is one material, shared by every house. Each light a window may show has one of its own, which comes on as the sun
//! goes down where you are (`dusk`).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::Arc;

use glam::{DQuat, DVec3};
use humanity_ship::ship_looks::ShipLooks;
use humanity_terrain::house_mesh::{self, HouseMesh, Layer, Which};
use humanity_terrain::houses::{Light, Part, Style, Wears, STYLES_DIR};
use humanity_terrain::map_tiles::{ancestor_at, tile_containing_dir};
use humanity_terrain::osm_region::{self, MeshGround};
use humanity_terrain::planet::PlanetDef;
use humanity_terrain::planet_chunks::PatchId;
use humanity_terrain::planet_heightmap::PlanetHeightmap;

use crate::engine::map_meshes::{centre, district_distance_m, DistrictGround};
use crate::renderer::light::{light_type, RoomLight};
use crate::renderer::mesh::Mesh;
use crate::renderer::{RenderObject, Renderer};
use humanity_terrain::map_ground::MapSet;

/// A layer that stands only round you.
struct Ring {
    which: Which,
    /// How far down the planet's triangles are split that it stands on.
    level: u8,
    /// How near a triangle's middle is to you for its houses to have it, and how far you go before it is given back, metres.
    near_m: f64,
    keep_m: f64,
}

/// The near layer on triangles with sides of about 430 m, the close one on sides of about 110.
const RINGS: [Ring; 2] =
    [Ring { which: Which::Near, level: 14, near_m: 600.0, keep_m: 900.0 }, Ring { which: Which::Close, level: 16, near_m: 170.0, keep_m: 260.0 }];

fn ring_of(id: &PatchId) -> &'static Ring {
    RINGS.iter().find(|r| r.level == id.depth).unwrap_or(&RINGS[0])
}
/// A window by day and by night with no light behind it.
const PANE: ([f32; 4], f32, f32, f32) = ([0.055, 0.075, 0.095, 1.0], 0.0, 0.12, 0.0); // theme-exempt: world material, not UI
/// How near you a street lamp lights its street, and how many of them do, the nearest: past that you see it burn, no more.
const LAMPS_M: f32 = 260.0;
const LAMPS_MOST: usize = 48;
/// SEEN FROM HIGHER UP THE GROUND IS DRAWN IN LARGER TRIANGLES, none with a street's bed in it, and they came through the streets in
/// tatters. So what lies on the ground is drawn a share nearer to you, shrunk as much about your eye: on the screen it stays
/// where it is to the pixel, and it wins over ground that stands up through it by that share of your height. The share at most,
/// from how high you are over the ground, how high it is whole, and by how much ground it may win at most, metres.
const NEARER: (f64, f64, f64, f64) = (0.01, 3.0, 23.0, 1.2);
/// How high the sun stands (as the sine of its height) when the windows begin to be lit, and when all are.
const DUSK: (f32, f32) = (0.04, -0.06);

/// The houses' meshes by what they wear, and the point they are offsets from.
pub(crate) type Meshes = BTreeMap<Wears, HouseMesh>;

struct Tile {
    id: PatchId,
    anchor: DVec3,
    /// (mesh, material, whether it lies on the streets).
    meshes: Vec<(usize, usize, bool)>,
    /// Where its street lamps shine from, offsets from the anchor.
    lamps: Vec<glam::Vec3>,
}

/// A triangle whose layer is being made: its anchor and its meshes, when they come.
struct Coming {
    id: PatchId,
    from: Receiver<(DVec3, Layer)>,
}

/// The houses' state (`MapMeshState::houses`).
#[derive(Default)]
pub(crate) struct Houses {
    /// reuse: site: the region's style and the looks its colours are of, read when the first district is made and again when
    /// one of the files is saved. None inside: it does not read, and the map's buildings are boxes.
    style: Option<Option<(Arc<Style>, ShipLooks)>>,
    /// A material a colour. They stay: the renderer only appends.
    materials: BTreeMap<Wears, usize>,
    /// reuse: site: the near and close layers that stand; with the switch off each triangle's is made again when it has stood a round.
    tiles: Vec<Tile>,
    coming: Option<Coming>,
    /// How strongly the lit windows were last told to shine, and how many lights were told.
    shining: Option<(f32, usize)>,
    /// What stands is to be made again.
    stale: bool,
    /// The street lamps round you that light it now, in render space.
    lamps: Vec<RoomLight>,
}

/// How strongly windows shine with the sun `mu` up (the sine of its height): 0 by day, 1 by night.
fn dusk(mu: f32) -> f32 {
    ((DUSK.0 - mu) / (DUSK.0 - DUSK.1)).clamp(0.0, 1.0)
}

impl Houses {
    /// How houses look here. None: no file, and the buildings are boxes.
    pub(crate) fn style(&mut self) -> Option<Arc<Style>> {
        let read = || {
            let data = humanity_core::storage::data_dir();
            match Style::load(&data).and_then(|s| Ok((Arc::new(s), ShipLooks::load(&data)?))) {
                Ok(s) => Some(s),
                Err(e) => {
                    log::warn!("[Map] {e}: the map's buildings are boxes");
                    None
                }
            }
        };
        self.style.get_or_insert_with(read).as_ref().map(|s| s.0.clone())
    }

    /// A file of `data/buildings` changed: it is read again, its colours become materials again, and the houses are made again.
    pub(crate) fn reread(&mut self) {
        *self = Houses { tiles: std::mem::take(&mut self.tiles), stale: true, ..Default::default() };
    }

    /// Whether `file`, a changed data file, is one of theirs.
    pub(crate) fn reads(file: &str) -> bool {
        file.replace('\\', "/").contains(&format!("{STYLES_DIR}/"))
    }

    /// The material of what `wears`, made on first use.
    pub(crate) fn material(&mut self, r: &mut Renderer, wears: Wears) -> usize {
        if let Some(m) = self.materials.get(&wears) {
            return *m;
        }
        let paint = self.style.as_ref().and_then(|s| s.as_ref()).and_then(|(s, looks)| Some((s.paint(wears)?, looks)));
        let m = match paint {
            Some((p, looks)) => painted(r, looks, &p.look, p.colour),
            None => r.add_material_full(PANE.0, PANE.1, PANE.2, PANE.3, 0.0),
        };
        self.materials.insert(wears, m);
        m
    }

    /// Tell the lit windows how dark it is where the sun stands `mu` up.
    fn light(&mut self, r: &mut Renderer, mu: f32) {
        let Some(style) = self.style() else { return };
        let on = (dusk(mu) * 32.0).round() / 32.0;
        // A light whose material is new has not been told yet, however little the sun moved.
        let of = |wears: Wears, l: &Light| Some((l.clone(), *self.materials.get(&wears)?));
        let windows = style.lights.iter().enumerate().filter_map(|(i, l)| of(Wears::Lit(i as u8), l));
        let lights: Vec<(Light, usize)> = windows.chain(of(Wears::StreetLamp, &style.streets.lamp_glow)).collect();
        if self.shining == Some((on, lights.len())) {
            return;
        }
        self.shining = Some((on, lights.len()));
        for (light, m) in lights {
            let c = light.colour;
            let lit = [c.0, c.1, c.2].map(|v| humanity_core::run_materials::srgb_to_linear(v));
            let mix = |i: usize| PANE.0[i] + (lit[i] - PANE.0[i]) * on;
            r.update_material_full(m, [mix(0), mix(1), mix(2), 1.0], PANE.1, PANE.2, PANE.3, light.strength * on);
        }
    }
}

impl Houses {
    /// The nearest street lamps, lit as the windows are: with the sun `sun_up`.
    fn street_lamps(&mut self, v: &View, sun_up: f32) {
        self.lamps.clear();
        let on = dusk(sun_up);
        let Some(t) = self.style().filter(|_| on > 0.0).and_then(|s| light_type(&s.streets.lamp_light)) else { return };
        let eye = (v.render_off + v.rot * v.cam_local).as_vec3();
        let at = |t: &Tile, p: glam::Vec3| (v.render_off + v.rot * (t.anchor + p.as_dvec3())).as_vec3();
        let all = self.tiles.iter().flat_map(|t| t.lamps.iter().map(move |p| at(t, *p)));
        let mut near: Vec<(f32, glam::Vec3)> = all.map(|p| ((p - eye).length(), p)).filter(|l| l.0 < LAMPS_M).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.truncate(LAMPS_MOST);
        let color = [t.color.0, t.color.1, t.color.2];
        self.lamps = near.iter().map(|l| RoomLight::point(l.1, color, t.intensity(t.lumens, color) * on, t.range)).collect();
    }

    /// Those lamps, once a frame: none where no map is drawn.
    pub(crate) fn take_lamps(&mut self) -> Vec<RoomLight> {
        std::mem::take(&mut self.lamps)
    }
}

/// A new material: the ship's look `look` in `colour`.
pub(crate) fn painted(r: &mut Renderer, looks: &ShipLooks, look: &str, colour: (u8, u8, u8)) -> usize {
    let g = looks.of(look).painted([colour.0, colour.1, colour.2]).as_group();
    let m = r.add_material_full(g.rgba, g.metallic, g.roughness, g.material_type, 0.0);
    r.update_material_params2(m, g.params2);
    r.set_relief(m, g.relief);
    m
}

/// The buildings of `region` that become houses, taken out of it, in their far layer. `anchor` is where the region's other
/// meshes are offsets from (`osm_region::RegionMeshes`).
pub(crate) fn far(region: &mut osm_region::OsmRegion, g: &MeshGround, style: Option<&Style>) -> Meshes {
    let Some(style) = style else { return Meshes::new() };
    let made = house_mesh::mesh(region, g, style, Which::Far, None, anchor_of(region, g)).meshes;
    region.buildings.retain(|b| !house_mesh::is_house(b));
    made
}

/// `osm_region::build_region_meshes`'s anchor: the ground at the region's middle.
fn anchor_of(region: &osm_region::OsmRegion, g: &MeshGround) -> DVec3 {
    let d = osm_region::latlon_to_dir_f64(region.origin_lat, region.origin_lon);
    d * (g.elev)(d)
}

/// The layer of the houses filed in the triangle `id` that stands on triangles of its size (a worker's job).
fn near(def: &PlanetDef, hm: &PlanetHeightmap, set: &MapSet, style: &Style, id: PatchId) -> (DVec3, Layer) {
    let ground = DistrictGround::new(def, hm, set);
    let (elev, natural) = (|d: DVec3| ground.elev(d), |d: DVec3| ground.natural(d));
    let g = MeshGround { elev: &elev, natural: &natural, beds: humanity_terrain::map_ground::beds_enabled() };
    let (lat, lon) = osm_region::dir_to_latlon_f64(centre(&id));
    let mut region = osm_region::OsmRegion { name: String::new(), origin_lat: lat, origin_lon: lon, half_east_m: 1_000.0, half_north_m: 1_000.0, roads: Vec::new(), buildings: Vec::new(), water: Vec::new() };
    for tile in tiles_round(&id, set.levels.finest(), def.radius) {
        let Some(pack) = set.pack_with(&tile) else { continue };
        let part = osm_region::region_from_pack(pack, &[tile], "", lat, lon, 1_000.0, 1_000.0, &|_| None);
        region.roads.extend(part.roads);
        region.buildings.extend(part.buildings);
    }
    let anchor = anchor_of(&region, &g);
    (anchor, house_mesh::mesh(&region, &g, style, ring_of(&id).which, Some(id), anchor))
}

/// The map's tiles that hold what stands in the triangle `id` and round it: a house looks at its street and keeps clear of its
/// neighbours, which may be filed next door.
fn tiles_round(id: &PatchId, level: u8, radius: f64) -> BTreeSet<PatchId> {
    let up = centre(id);
    let east = DVec3::Y.cross(up).normalize_or(DVec3::X);
    let north = up.cross(east);
    // From its middle to a corner, and past that as far as a street is looked for.
    let far = (0.62 * humanity_terrain::planet_chunks::patch_edge_arc_m(id.depth, radius) + f64::from(house_mesh::STREETS_M)) / radius;
    let ways = (0..8).map(|k| f64::from(k) * std::f64::consts::FRAC_PI_4).map(|a| east * a.cos() + north * a.sin());
    let round = ways.map(|w| (up + w * far).normalize());
    std::iter::once(up).chain(round).map(|d| tile_containing_dir(d, level)).chain(ancestor_at(*id, level)).collect()
}

/// Where the camera is and how the planet is drawn this frame.
pub(crate) struct View {
    pub cam_local: DVec3,
    pub render_off: DVec3,
    pub rot: DQuat,
    pub rotation: glam::Quat,
    /// How high you are over the ground, metres.
    pub over_m: f64,
}

impl View {
    /// The share by which streets are drawn nearer this frame.
    fn nearer(&self) -> f64 {
        let (most, from, whole, win) = NEARER;
        (most * ((self.over_m - from) / (whole - from)).clamp(0.0, 1.0)).min(win / self.over_m.max(1.0))
    }

    /// Where a mesh of a street is drawn whose anchor lies at `at` in render space, and how large.
    pub(crate) fn street(&self, at: DVec3) -> (glam::Vec3, glam::Vec3) {
        let (eye, keep) = (self.render_off + self.rot * self.cam_local, 1.0 - self.nearer());
        ((eye + (at - eye) * keep).as_vec3(), glam::Vec3::splat(keep as f32))
    }
}

/// Once a frame: the near and close layers follow you, and the windows the sun.
pub(crate) fn tick(
    h: &mut Houses,
    free: &mut Vec<usize>,
    (def, hm, set): (&PlanetDef, &Arc<PlanetHeightmap>, &Arc<MapSet>),
    r: &mut Renderer,
    out: &mut Vec<RenderObject>,
    v: &View,
) {
    let up = v.cam_local.normalize_or_zero();
    let sun_up = (v.rot * up).as_vec3().dot(r.true_sun);
    h.light(r, sun_up);
    h.street_lamps(v, sun_up);
    // What is ready stands.
    match h.coming.as_ref().map(|c| c.from.try_recv()) {
        Some(Ok((anchor, made))) => {
            let id = h.coming.take().map(|c| c.id).unwrap_or(PatchId { face: 0, depth: 0, path: 0 });
            let on_street = |w: &Wears| matches!(w, Wears::Part(Part::Curb | Part::Path | Part::White | Part::Yellow | Part::Drive, _));
            let meshes = made.meshes.iter().map(|(wears, m)| (stand(r, free, m), h.material(r, *wears), on_street(wears))).collect();
            // One that stood already is made again (the reuse switch).
            take_down(h, r, free, |t| t.id == id);
            h.tiles.push(Tile { id, anchor, meshes, lamps: made.lamps });
        }
        Some(Err(TryRecvError::Disconnected)) => h.coming = None,
        _ => {}
    }
    let stale = std::mem::take(&mut h.stale);
    take_down(h, r, free, |t| stale || district_distance_m(&t.id, v.cam_local, def.radius) > ring_of(&t.id).keep_m);
    if h.coming.is_none() && up != DVec3::ZERO {
        if let Some((style, id)) = h.style().zip(next(h, up, v.cam_local, def.radius)) {
            let (tx, rx) = std::sync::mpsc::channel();
            let (def, hm, set) = (def.clone(), hm.clone(), set.clone());
            std::thread::spawn(move || {
                let start = std::time::Instant::now();
                let made = near(&def, &hm, &set, &style, id);
                // What it holds and what it took, for whoever measures.
                let bytes: usize = made.1.meshes.values().map(|m| std::mem::size_of_val(&m.vertices[..]) + std::mem::size_of_val(&m.indices[..])).sum();
                let (which, ms) = (ring_of(&id).which, start.elapsed().as_secs_f64() * 1000.0);
                log::info!("[Houses] the {which:?} layer of {}/{}: {:.2} MB, {} street lamps, {ms:.0} ms", id.depth, id.path, bytes as f64 / 1e6, made.1.lamps.len());
                let _ = tx.send(made);
            });
            h.coming = Some(Coming { id, from: rx });
        }
    }
    for t in &h.tiles {
        let at = v.render_off + v.rot * t.anchor;
        let object = |&(mesh, material, on_street): &(usize, usize, bool)| {
            let (position, scale) = if on_street { v.street(at) } else { (at.as_vec3(), glam::Vec3::ONE) };
            RenderObject { position, rotation: v.rotation, scale, mesh, material, fade: 0.0 }
        };
        out.extend(t.meshes.iter().map(object));
    }
}

/// The nearest triangle in reach whose layer does not stand yet, the near layer's before the close one's; with the reuse switch
/// off, the one that has stood the longest.
fn next(h: &Houses, up: DVec3, cam: DVec3, radius: f64) -> Option<PatchId> {
    let east = DVec3::Y.cross(up).normalize_or_zero();
    let north = up.cross(east);
    let off = |t: &PatchId| district_distance_m(t, cam, radius);
    let bare = |ring: &Ring| {
        let mut found = BTreeSet::new();
        for i in -6..=6 {
            for k in -6..=6 {
                let d = up + (east * f64::from(i) + north * f64::from(k)) * (ring.near_m / 6.0 / radius);
                found.insert(tile_containing_dir(d.normalize(), ring.level));
            }
        }
        let bare = found.into_iter().filter(|t| off(t) <= ring.near_m && !h.tiles.iter().any(|s| s.id == *t));
        bare.min_by(|a, b| off(a).total_cmp(&off(b)))
    };
    let nearest = RINGS.iter().find_map(bare);
    let again = || h.tiles.first().filter(|_| !humanity_core::reuse::enabled()).map(|t| t.id);
    nearest.or_else(again)
}

/// A mesh on the card, in a place another gave back if there is one.
pub(crate) fn stand(r: &mut Renderer, free: &mut Vec<usize>, m: &HouseMesh) -> usize {
    let mesh = Mesh::from_vertices(&r.device, &m.vertices, &m.indices);
    match free.pop() {
        Some(i) => {
            r.replace_mesh(i, mesh);
            i
        }
        None => r.add_mesh(mesh),
    }
}

fn take_down(h: &mut Houses, r: &mut Renderer, free: &mut Vec<usize>, which: impl Fn(&Tile) -> bool) {
    let (gone, stay) = std::mem::take(&mut h.tiles).into_iter().partition(|t| which(t));
    h.tiles = stay;
    let gone: Vec<Tile> = gone;
    for (mesh, ..) in gone.into_iter().flat_map(|t| t.meshes) {
        r.replace_mesh(mesh, Mesh::placeholder(&r.device));
        free.push(mesh);
    }
}

#[cfg(test)]
#[path = "map_houses_tests.rs"]
mod tests;
