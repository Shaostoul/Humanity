//! TOWN HALLS ON EARTH (2026-12-26, docs/design/towns-on-earth.md): the hall of the nearest town stands on the planet's own
//! ground, with its walls, its floor and the town's map in it. Where it stands is `data/towns/<town>.ron`, what it looks like
//! `data/towns/halls/<design>.ron`, written as the homes are.
//!
//! One hall is up at a time, the nearest within `STANDS_M`. It is made ready on a thread of its own: the building's meshes, and
//! the map from the installed packs. Its lot is already level, the terrain holds it so (`map_beds`), and the floor lies
//! `FLOOR_UP_M` over it: a step onto the deck.
//!
//! In the hall's own metres (x along the house, z from its back to its front, y up from its floor) nothing knows of a planet;
//! `Place` is the one way between them and the planet's, in f64 to the last step.
//!
//! The map in the floor is flat colour a few millimetres over the boards, each layer over the one it lies on. North on it is
//! north. The triangle that glows is the one the hall stands in, which is where you are when you look at it.

use std::path::Path;
use std::sync::{mpsc, Arc};
use std::time::Instant;

use glam::{DQuat, DVec3, Quat, Vec3};
use humanity_core::vertex::Vertex;
use humanity_ship::door_panels::panel_placements;
use humanity_ship::fibonacci::HomesteadMeshes;
use humanity_ship::home_structure::{HomeStructure, OpenSpan, ShellCut};
use humanity_ship::ship_looks::ShipLooks;
use humanity_ship::wall_collision::{resolve, wall_segments_with_shell_cuts, WallSegment, PLAYER_RADIUS};
use humanity_systems::construction::site::PlanetSite;
use humanity_terrain::grounds::Grounds;
use humanity_terrain::house_mesh::HouseMesh;
use humanity_terrain::houses::Paint;
use humanity_terrain::map_ground::MapSet;
use humanity_terrain::town_map::{small_triangle, Layer, Shape, TownMap};
use humanity_terrain::towns::{HallPlace, Town, TOWNS_DIR};

use crate::engine::hall_lamps;
use crate::engine::hall_rooms::{self, HallRooms};
use crate::engine::home_meshes::{make_parts, put_shell, shell_parts, MadeShell, ShellPart, HALL};
use crate::engine::room_gi::{self, Hall};
use crate::engine::state::EngineState;
use crate::renderer::light::RoomLight;
use crate::renderer::room_stands::Stands;
use crate::renderer::RenderObject;

/// The world the towns are on.
const BODY: &str = "earth";
/// How near you are to a hall for it to stand, metres. From there its roof is a fifth of a degree wide.
const STANDS_M: f64 = 8_000.0;
/// How far the floor lies over the level ground of its lot, metres: a low step.
const FLOOR_UP_M: f64 = 0.12;
/// How deep the concrete under the floor goes, metres.
const PLINTH_M: f32 = 1.0;
/// With the reuse switch off, how often the hall is made again, seconds (as the home, `home_reuse`).
const AGAIN_S: f32 = 5.0;

/// Where a hall stands on the planet.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Place {
    site: PlanetSite,
    /// Takes the building's axes to the site's.
    turn: Quat,
    /// The lot's middle in the building's metres, over the site's origin.
    middle: Vec3,
    /// The building, metres wide and deep.
    size: (f32, f32),
}

impl Place {
    /// `hall` with its floor `floor_r` metres from the planet's centre.
    pub(crate) fn of(hall: &HallPlace, floor_r: f64) -> Self {
        let (mx, mz) = hall.middle_m();
        Place {
            site: PlanetSite { body: BODY.into(), origin: hall.middle() * floor_r },
            turn: Quat::from_rotation_y(hall.yaw() as f32),
            middle: Vec3::new(mx as f32, 0.0, mz as f32),
            size: (hall.house_m.0 as f32, hall.house_m.1 as f32),
        }
    }

    /// A spot of the building from the planet's centre.
    pub(crate) fn to_body(&self, p: Vec3) -> DVec3 {
        self.site.to_body(self.turn * (p - self.middle))
    }

    /// A spot of the planet in the building's metres.
    pub(crate) fn to_house(&self, p: DVec3) -> Vec3 {
        self.turn.inverse() * self.site.to_local(p) + self.middle
    }

    /// Where the building's own corner is drawn this frame, and how it is turned (`PlanetSite::render_pose`).
    fn render_pose(&self, render_off: DVec3, rot: DQuat) -> (Vec3, Quat) {
        let turn = (rot * self.site.basis()).as_quat() * self.turn;
        ((render_off + rot * self.to_body(Vec3::ZERO)).as_vec3(), turn.normalize())
    }

    /// A step of the walk from `before` to `after`, eyes from the planet's centre, held by the building's `walls`.
    pub(crate) fn hold(&self, walls: &[WallSegment], before: DVec3, after: DVec3) -> DVec3 {
        let (from, to) = (self.to_house(before), self.to_house(after));
        let (w, d) = self.size;
        if to.x < -2.0 || to.z < -2.0 || to.x > w + 2.0 || to.z > d + 2.0 {
            return after;
        }
        let held = resolve(from, to, PLAYER_RADIUS, walls, &[]);
        if (held - to).length_squared() < 1.0e-10 { after } else { self.to_body(held) }
    }

    /// How far from the planet's centre the building's floor lies along `dir`, for feet at `feet_r`. None beside the building,
    /// and for feet too far under it to step up.
    pub(crate) fn floor_radius(&self, dir: DVec3, feet_r: f64) -> Option<f64> {
        let (dir, up) = (dir.normalize_or_zero(), self.site.origin.normalize_or_zero());
        let lean = dir.dot(up);
        if lean < 0.99 {
            return None;
        }
        let r = self.site.origin.length() / lean;
        let p = self.to_house(dir * r);
        let on = (0.0..=self.size.0).contains(&p.x) && (0.0..=self.size.1).contains(&p.z);
        (on && r <= feet_r + f64::from(crate::engine::footing::STEP_UP_M)).then_some(r)
    }
}

/// The hall that stands now.
struct Standing {
    town: String,
    /// None: it could not be made, and is not tried again until you come from another town.
    built: Option<(Place, Vec<WallSegment>)>,
    /// The light of its lamps, in its own metres.
    lamps: Vec<RoomLight>,
    /// Its rooms for the room light, in its own metres.
    rooms: HallRooms,
    at: Instant,
}

/// What lights a hall from within: its lamps, and its rooms.
type Inside = (Vec<RoomLight>, HallRooms);

/// What the thread hands over.
struct Made {
    town: String,
    built: Option<(Place, Vec<WallSegment>, Inside, MadeShell)>,
}

/// The towns, and the hall that stands (`EngineState::town_halls`).
#[derive(Default)]
pub(crate) struct TownHalls {
    /// reuse: site: the towns' files, read when you first come to the planet; with the switch off, each time a hall is made.
    towns: Option<Arc<Vec<Town>>>,
    /// reuse: site: the hall that stands, made when you come near it; with the switch off it is made again every `AGAIN_S`.
    standing: Option<Standing>,
    making: Option<mpsc::Receiver<Made>>,
}

impl TownHalls {
    /// Whether a hall is being made ready: a picture taken now would miss it.
    pub(crate) fn on_their_way(&self) -> bool {
        self.making.is_some()
    }

    /// A town's file or a hall's changed: everything is read and made again.
    pub(crate) fn reread(&mut self) {
        *self = Self::default();
    }

    fn built(&self, body: &str) -> Option<&(Place, Vec<WallSegment>)> {
        self.standing.as_ref().filter(|_| body == BODY)?.built.as_ref()
    }

    /// `Place::hold` of the hall that stands; `after` as it is where none does.
    pub(crate) fn hold(&self, body: &str, before: DVec3, after: DVec3) -> DVec3 {
        self.built(body).map_or(after, |(place, walls)| place.hold(walls, before, after))
    }

    /// `Place::floor_radius` of the hall that stands.
    pub(crate) fn floor_radius(&self, body: &str, dir: DVec3, feet_r: f64) -> Option<f64> {
        self.built(body)?.0.floor_radius(dir, feet_r)
    }
}

/// The town whose hall is the nearest to `dir`, no farther than `within_m`.
fn nearest(towns: &[Town], dir: DVec3, within_m: f64) -> Option<&Town> {
    let far = |t: &Town| t.hall.as_ref().map(|h| (h.middle() - dir).length() * 6_371_000.0);
    towns.iter().filter_map(|t| Some((t, far(t)?))).filter(|t| t.1 <= within_m).min_by(|a, b| a.1.total_cmp(&b.1)).map(|t| t.0)
}

/// Once a frame, before the built pieces are drawn: see to it that the nearest hall stands, and draw it.
pub(crate) fn frame(state: &mut EngineState, celestial: &mut Vec<RenderObject>, celestial_glass: &mut Vec<RenderObject>) {
    if let Some(done) = state.town_halls.making.as_ref().map(|rx| rx.try_recv()) {
        match done {
            Err(mpsc::TryRecvError::Empty) => {}
            Ok(made) => {
                state.town_halls.making = None;
                put(state, made);
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                state.town_halls.making = None;
                log::warn!("[Towns] the thread that makes a town hall ready stopped without an answer");
            }
        }
    }
    let Some((render_off, rot)) = state.planet_body_frame.as_ref().filter(|f| f.body == BODY).map(|f| (f.render_off, f.rot)) else { return };
    let here = (rot.inverse() * (state.camera.position.as_dvec3() - render_off)).normalize_or_zero();
    ask(state, here);
    let Some((place, _)) = state.town_halls.built(BODY) else { return };
    let (position, rotation) = place.render_pose(render_off, rot);
    for piece in &state.shells[HALL] {
        let to = if piece.clear { &mut *celestial_glass } else { &mut *celestial };
        to.push(RenderObject { position, rotation, ..piece.at_origin() });
    }
}

/// The light of the lamps of the hall that stands, where it is drawn this frame.
pub(crate) fn lamps(state: &EngineState) -> Vec<RoomLight> {
    let Some((render_off, rot)) = state.planet_body_frame.as_ref().filter(|f| f.body == BODY).map(|f| (f.render_off, f.rot)) else { return Vec::new() };
    let (Some((place, _)), Some(standing)) = (state.town_halls.built(BODY), state.town_halls.standing.as_ref()) else { return Vec::new() };
    let (at, turn) = place.render_pose(render_off, rot);
    hall_lamps::drawn(&standing.lamps, at, turn).collect()
}

/// The rooms of the hall that stands, when you are within `hall_rooms::NEAR_M` of it: there the room light takes them instead of
/// the ship's. They stand where its lamps do, by the same pose.
fn rooms_near(state: &EngineState) -> Option<Hall> {
    let (render_off, rot) = state.planet_body_frame.as_ref().filter(|f| f.body == BODY).map(|f| (f.render_off, f.rot))?;
    let (place, _) = state.town_halls.built(BODY)?;
    let within = &state.town_halls.standing.as_ref()?.rooms;
    let eye = place.to_house(rot.inverse() * (state.camera.position.as_dvec3() - render_off));
    let high = within.rooms.iter().map(|b| b.max.y).reduce(f32::max)?;
    if hall_rooms::away(eye, Vec3::new(place.size.0, high, place.size.1)) > hall_rooms::NEAR_M {
        return None;
    }
    let (at, turn) = place.render_pose(render_off, rot);
    Some(Hall { rooms: within.rooms.clone(), openings: within.openings.clone(), stands: Stands { turn, at } })
}

/// Say to the room light which hall you are at. On every frame, at none too, or the ship's rooms never come back.
pub(crate) fn before_scene(state: &mut EngineState) {
    let hall = rooms_near(state);
    room_gi::stand_in(state, hall);
}

/// Have the hall nearest to `here` made, if it is not the one that stands.
fn ask(state: &mut EngineState, here: DVec3) {
    if state.town_halls.making.is_some() {
        return;
    }
    let reuse = humanity_core::reuse::enabled();
    let data_dir = humanity_core::storage::data_dir();
    let towns = state.town_halls.towns.get_or_insert_with(|| Arc::new(humanity_terrain::towns::load(&data_dir))).clone();
    let Some(town) = nearest(&towns, here, STANDS_M) else {
        // Its slots stay for the next one; its walls do not.
        state.town_halls.standing = None;
        return;
    };
    let again = |s: &Standing| s.town != town.id || (!reuse && s.at.elapsed().as_secs_f32() >= AGAIN_S);
    if !state.town_halls.standing.as_ref().map_or(true, again) {
        return;
    }
    // The packs are published a few seconds after the world: until then there is no level ground to stand on.
    let (Some(set), Some(def), Some(gpu)) = (humanity_terrain::map_ground::snapshot(), state.planet_defs.get(BODY), state.gpu.as_ref()) else { return };
    let sea_r = def.radius * humanity_terrain::planet_surface::displaced_radius_f64_true(def, def.sea_level.clamp(0.0, 1.0) as f64);
    let device = gpu.renderer.device.clone();
    let (tx, rx) = mpsc::channel();
    let id = town.id.clone();
    if !reuse {
        state.town_halls.towns = None;
    }
    let spawned = std::thread::Builder::new().name("town-hall".into()).spawn(move || {
        let start = Instant::now();
        let built = towns.iter().find(|t| t.id == id).ok_or_else(|| "no such town".to_string()).and_then(|t| make(&data_dir, &set, t, sea_r));
        let built = match built {
            Ok((place, walls, meshes, more, inside)) => {
                let parts = shell_parts(&meshes, false).into_iter().chain(more);
                let shell = make_parts(&device, None, parts);
                log::info!("[Towns] the hall of {id} made ready in {:.0} ms", start.elapsed().as_secs_f64() * 1000.0);
                Some((place, walls, inside, shell))
            }
            Err(e) => {
                log::warn!("[Towns] the hall of {id} does not stand: {e}");
                None
            }
        };
        let _ = tx.send(Made { town: id, built });
    });
    match spawned {
        Ok(_) => state.town_halls.making = Some(rx),
        Err(e) => log::warn!("[Towns] no thread to make a town hall on ({e})"),
    }
}

fn put(state: &mut EngineState, made: Made) {
    let mut within = Inside::default();
    let built = made.built.map(|(place, walls, inside, shell)| {
        put_shell(state, HALL, shell);
        within = inside;
        (place, walls)
    });
    let (lamps, rooms) = within;
    state.town_halls.standing = Some(Standing { town: made.town, built, lamps, rooms, at: Instant::now() });
}

/// A hall made ready but for the graphics card: where it stands, what stops a body, its meshes, its floor's map with its lamps
/// and its green, and what lights it from within.
type Ready = (Place, Vec<WallSegment>, HomesteadMeshes, Vec<ShellPart<'static>>, Inside);

/// The hall of `town` on the ground of `set`, on a planet whose sea lies `sea_r` metres from its centre.
fn make(data_dir: &Path, set: &MapSet, town: &Town, sea_r: f64) -> Result<Ready, String> {
    let hall = town.hall.as_ref().ok_or("it has none")?;
    let ground = set.pad_near(hall.middle()).and_then(|p| p.floor_m).ok_or("no installed map pack has its ground")?;
    let house = design(data_dir, hall)?;
    let mut meshes = match humanity_ship::home_variety::Finishing::of_picks(data_dir, Default::default()) {
        Some(finishing) => house.generate_meshes_open(&[], &[], Some((&finishing, &[]))),
        None => house.generate_meshes(),
    };
    let rooms = HallRooms::of(&house, &meshes.room_info);
    meshes.floors.push(plinth(house.width, house.depth));
    meshes.windows = panes(&house);
    let mut more = TownMap::of(set, town).map_or_else(Vec::new, |map| map_parts(&map, hall));
    more.extend(hall_lamps::bodies(&house));
    more.extend(grounds(data_dir, hall));
    Ok((Place::of(hall, sea_r + ground + FLOOR_UP_M), walls_of(&house), meshes, more, (hall_lamps::lights(&house), rooms)))
}

/// The paths, the beds and what grows on the green of `hall`, where its design has a file of them.
fn grounds(data_dir: &Path, hall: &HallPlace) -> Vec<ShellPart<'static>> {
    let (made, looks) = match (Grounds::load(data_dir, &hall.design), ShipLooks::load(data_dir)) {
        (None, _) => return Vec::new(),
        (Some(Ok(g)), Ok(looks)) => (g.meshes(-FLOOR_UP_M as f32), looks),
        (Some(Err(e)), _) | (_, Err(e)) => {
            log::warn!("[Towns] the green of {} stays bare: {e}", hall.design);
            return Vec::new();
        }
    };
    let part = |(paint, m): (Paint, HouseMesh)| {
        let l = looks.of(&paint.look).painted([paint.colour.0, paint.colour.1, paint.colour.2]).as_group();
        ShellPart::in_look(m.vertices, m.indices, &l)
    };
    made.into_iter().map(part).collect()
}

/// The glass of a hall's windows. A home's walls only have the holes: on the ship each pane is drawn with the doors
/// (`home_meshes`), which open and close. A hall's stay shut, so they are one mesh, each a face to either side.
fn panes(house: &HomeStructure) -> (Vec<Vertex>, Vec<u32>) {
    let (mut verts, mut indices) = (Vec::new(), Vec::new());
    for p in panel_placements(house).iter().filter(|p| p.is_window) {
        let (w, h, out) = (p.size.x * 0.5, p.size.y, p.size.z * 0.5);
        for side in [1.0f32, -1.0] {
            let n = verts.len() as u32;
            for (x, y) in [(-w, 0.0), (w, 0.0), (w, h), (-w, h)] {
                let at = p.center + p.rotation * Vec3::new(x * side, y, out * side);
                verts.push(Vertex { position: at.to_array(), normal: (p.rotation * Vec3::Z * side).to_array(), uv: [x + w, y] });
            }
            indices.extend([n, n + 1, n + 2, n, n + 2, n + 3]);
        }
    }
    (verts, indices)
}

/// What stops a body at a hall. On the ship the edge of a home's plot stops a walk where nothing is drawn on it too
/// (`OpenSpan`), for a neighbour's plot begins there. A hall stands free: where its edge is open you walk on, onto its deck.
fn walls_of(house: &HomeStructure) -> Vec<WallSegment> {
    let open = |s: &OpenSpan| {
        let (edge, from, to) = s.on_edge(house.width, house.depth).filter(|_| s.height <= 0.0)?;
        Some(ShellCut { edge, at: from, width: to - from, base: 0.0, height: house.height })
    };
    wall_segments_with_shell_cuts(house, &house.open_shell.iter().filter_map(open).collect::<Vec<_>>())
}

/// The building of `hall`, which must be as large as its town says: the ground is level no farther.
fn design(data_dir: &Path, hall: &HallPlace) -> Result<HomeStructure, String> {
    let file = data_dir.join(TOWNS_DIR).join("halls").join(format!("{}.ron", hall.design));
    let house = HomeStructure::load(&file).ok_or_else(|| format!("{} does not read", file.display()))?;
    let same = (f64::from(house.width) - hall.house_m.0).abs() < 0.01 && (f64::from(house.depth) - hall.house_m.1).abs() < 0.01;
    same.then_some(house).ok_or_else(|| format!("{} is not the size its town's file says (house_m)", hall.design))
}

/// The concrete the floor lies on, to be seen round its edge: the four sides, down into the ground.
fn plinth(w: f32, d: f32) -> (Vec<Vertex>, Vec<u32>, [f32; 4], u32) {
    const CONCRETE: u32 = 2;
    let (mut verts, mut indices) = (Vec::new(), Vec::new());
    // Each side from its left to its right as you look at it from outside.
    for (a, b, out) in [((0.0, d), (w, d), Vec3::Z), ((w, d), (w, 0.0), Vec3::X), ((w, 0.0), (0.0, 0.0), Vec3::NEG_Z), ((0.0, 0.0), (0.0, d), Vec3::NEG_X)] {
        let (n, long) = (verts.len() as u32, (f32::abs(b.0 - a.0) + f32::abs(b.1 - a.1)));
        for (p, y, u) in [(a, -PLINTH_M, 0.0), (b, -PLINTH_M, long), (b, 0.0, long), (a, 0.0, 0.0)] {
            verts.push(Vertex { position: [p.0, y, p.1], normal: out.to_array(), uv: [u, -y] });
        }
        indices.extend([n, n + 1, n + 2, n, n + 2, n + 3]);
    }
    (verts, indices, HomeStructure::material_color(CONCRETE), CONCRETE)
}

/// The town's map in the floor: each layer in its colour, the lowest first, and the triangle the hall stands in glowing.
fn map_parts(map: &TownMap, hall: &HallPlace) -> Vec<ShellPart<'static>> {
    // theme-exempt: world material, not UI
    let look = |layer: Layer| match layer {
        Layer::Land => ([0.36, 0.42, 0.27, 1.0], 0.003, 0.0),
        Layer::Water => ([0.07, 0.22, 0.34, 1.0], 0.005, 0.0),
        Layer::Island => ([0.36, 0.42, 0.27, 1.0], 0.007, 0.0),
        Layer::Street => ([0.62, 0.58, 0.48, 1.0], 0.009, 0.0),
        Layer::Main => ([0.86, 0.74, 0.46, 1.0], 0.011, 0.0),
        Layer::Line => ([0.80, 0.84, 0.86, 1.0], 0.013, 0.0),
        Layer::Border => ([0.86, 0.66, 0.24, 1.0], 0.015, 0.0),
    };
    let laid = |shape: &Shape, (rgba, up, glow): ([f32; 4], f32, f32)| {
        let (verts, indices) = lay(shape, map.reach_m, hall, up);
        ShellPart::plain(verts, indices, (rgba, 0.0, 0.55, 0.0, glow))
    };
    let mut parts: Vec<_> = map.layers.iter().filter(|l| !l.1.triangles.is_empty()).map(|(layer, shape)| laid(shape, look(*layer))).collect();
    // theme-exempt: world material, not UI
    parts.push(laid(&map.lit(&small_triangle(hall.middle())), ([1.0, 0.72, 0.30, 1.0], 0.017, 0.9)));
    parts
}

/// A shape of the map laid in the floor, `up` metres over the boards, in the building's metres: the map's farthest corner lies
/// `map_m / 2` from `map_at`, and its north points north.
fn lay(shape: &Shape, reach_m: f32, hall: &HallPlace, up: f32) -> (Vec<Vertex>, Vec<u32>) {
    let scale = hall.map_m * 0.5 / reach_m.max(1.0);
    // The site's axes are x east and z south; the building's are turned from them by its yaw.
    let turn = Quat::from_rotation_y(-hall.yaw() as f32);
    let corner = |p: &(f32, f32)| {
        let at = turn * Vec3::new(p.0 * scale, 0.0, -p.1 * scale);
        Vertex { position: [hall.map_at.0 + at.x, up, hall.map_at.1 + at.z], normal: [0.0, 1.0, 0.0], uv: [p.0 * scale, p.1 * scale] }
    };
    (shape.points.iter().map(corner).collect(), shape.triangles.clone())
}

#[cfg(test)]
#[path = "town_halls_tests.rs"]
mod tests;
