//! Building where you stand, on the ship or on a planet (2026-09-27, the real
//! fix for BUG-102).
//!
//! Built pieces used to live only in the HOME frame and be drawn at the
//! station's offset. Aboard that is right; on a planet the camera stays put
//! while the ship frame moves under it, so a piece placed from the surface
//! was drawn at the station, hundreds of km up, and the shelter test
//! followed the player through the rain. v0.1390.0 gated both to the ship.
//! This module is what lets a player build a shelter on a planet's ground,
//! where the weather is:
//!
//! - WHICH FRAME the player is in this frame ([`ghost`] for placing,
//!   [`player_frame`] for the shelter, the stations and the bed and chest
//!   look ray): the home frame aboard, or on a planet's ground the build
//!   site they stand in (`construction::site`), with their eye and look
//!   direction converted into that site's flat Y-up frame from the frame
//!   lock's anchor (the eye in the body's frame, f64) and the camera's look.
//!   Everything the frame reads from the engine is read in ONE place,
//!   [`PlayerView::of`], so the rules are tested without a window.
//! - THE GROUND in that frame ([`Ground`]): the drawn terrain the player
//!   stands on (`surface_walk::walk_ground_radius`, the same floor the walk
//!   clamp, the grass and the near trees use), so a piece is set on the
//!   ground you can see and the aim meets the ground under the crosshair.
//! - THE DRAW ([`push_render_objects`], moved here from lib.rs): home pieces
//!   into the home-frame list as before; site pieces at `render_off + rot *
//!   p` in the CELESTIAL list with the terrain, the near trees and the OSM
//!   buildings, at every distance, so the ground hides them behind a hill,
//!   they cast the sun's shadow, and anything else in front of them (a
//!   chest inside a hut, the grass on a slope) stays in front.
//!
//! THE NEAR COPY IS GONE (2026-09-27, the review of this module). Site pieces
//! within 2 m of the eye used to be drawn a second time in the scene pass,
//! because the celestial pass's near plane was 1 m and its corner reached
//! 2.27 m at the widest view, so a wall beside you was cut open. But the
//! scene pass CLEARS depth, so the copy was painted over everything drawn
//! only in the celestial pass: a chest inside the hut vanished behind its own
//! wall, and a wall's buried base painted over the grass on a slope. The
//! celestial near plane is now 5 cm (`terrain::celestial_projection::CELESTIAL_NEAR_M`),
//! which costs no depth precision anywhere (the tests there prove it), and
//! every site piece is drawn once, in the celestial pass.
//!
//! `render_off` and `rot` are the body's centre and orientation in render
//! space THIS frame, handed to [`note_body`] by the celestial loop: the very
//! values it places that body's terrain with (lib.rs `rot_d`, computed by
//! [`body_render_rot`]), so a piece stands exactly on the ground it was set
//! on.

use humanity_core::ecs::components::Transform;
use humanity_core::i18n;
use crate::engine::state::EngineState;
use crate::renderer::camera::CameraMode;
use crate::renderer::RenderObject;
use humanity_systems::construction::site::{self, PlanetSite};
use humanity_systems::construction::{placement, BlueprintRegistry, Construction, Structure};
use humanity_terrain::planet::PlanetDef;
use glam::{DQuat, DVec3, Vec3};

/// How high the eye may be over the ground and still place a piece, metres:
/// standing (1.7 m plus the walk clamp's clearance, up to 2.5 m on the
/// elevation field) with a little air for a hop. Higher is flying.
const MAX_EYE_OVER_GROUND_M: f64 = 4.5;
/// Site pieces farther than this from the eye are not drawn (sub-pixel).
const DRAW_RANGE_M: f32 = 30_000.0;
/// Ground over connected ocean deeper than this under the sea's surface is
/// sea floor (the same 60 m backstop the walk clamp uses for Earth).
const SEA_FLOOR_M: f64 = 60.0;

/// This frame's render placement of the body the player is locked to: its
/// centre in render space and its orientation, exactly as the celestial
/// loop placed its terrain.
pub(crate) struct BodyFrame {
    pub body: String,
    pub render_off: DVec3,
    pub rot: DQuat,
}

/// Called from inside the celestial loop for every body it places, with the
/// SAME render offset and rotation that loop places the body's terrain with
/// (its `rot_d`: one binding, never a recomputation here). Keeps the
/// placement of the one the player is locked to, for [`push_render_objects`]
/// later in the same frame (which takes it, so it is never a frame stale).
pub(crate) fn note_body(state: &mut EngineState, body: &str, render_off: DVec3, rot: DQuat) {
    if state.frame_lock_body.as_deref() == Some(body) {
        state.planet_body_frame = Some(BodyFrame { body: body.to_string(), render_off, rot });
        // The rain, the leaves and the campfires go with this ground (engine/effects.rs).
        crate::engine::effects::note_ground(state, body, render_off, rot);
        // The floating origin for temporal anti-aliasing (renderer/taa.rs): this frame's placement
        // of the world the player stands in, so last frame's matrices can be re-expressed in it.
        #[cfg(feature = "native")]
        gpu!(state).renderer.taa_note_body(render_off, rot);
    }
    // A pack left on this body's ground is drawn and marked in the same frame (2026-10-04).
    crate::engine::death_pack::note_body(state, body, render_off, rot);
}

/// THE rotation taking a direction in a body's unrotated frame to render
/// space: the body's own turn ([`body_world_rot`]), composed with the hull
/// frame when riding the station. The celestial loop places the terrain with
/// this (lib.rs `rot_d`), and the look conversions below use it, so there is
/// one formula.
pub(crate) fn body_render_rot(station_ride: bool, station_world_rot: DQuat, body_rot: DQuat) -> DQuat {
    humanity_ship::station::hull_frame_rot(station_ride, station_world_rot) * body_rot
}

/// The f32 rotation every draw of a body carries (its uniform sphere, its
/// terrain patches, its cloud deck and atmosphere dome, the trees, OSM
/// buildings and water on it): [`body_render_rot`] narrowed at the end.
///
/// Until 2026-10-21 the draws carried the spin alone
/// (`Quat::from_rotation_y(spin)`) while their positions went through the
/// hull frame (`rot_d`, v0.1225). Off the station the two agree; aboard, the
/// hull frame was missing from the ORIENTATION, so the type-12 shader (which
/// reads a fragment's lat/lon through the inverse model matrix) drew world +Y,
/// Earth's north pole, along the hull's up: straight at the ship, where the
/// equator at -122.3 belongs (`body_rot_tests`).
#[cfg(test)]
pub(crate) fn body_model_rot(station_ride: bool, station_world_rot: DQuat, body_rot: DQuat) -> glam::Quat {
    body_render_rot(station_ride, station_world_rot, body_rot).as_quat()
}

/// A body's own turn this frame, its unrotated frame to the WORLD: Earth's is
/// the game clock's spin (`EngineState::current_spin`, so the day the player
/// sets is the day they see), every other body's is its catalog's
/// (`cosmos::body_orientation`, on the same real clock that places it, so the
/// Moon keeps one face to Earth whatever hour the slider shows).
///
/// Until 2026-10-21 every body was turned by Earth's spin, so the Moon showed
/// a face that went round once a day (BUG-212's list, `orientation_tests` in
/// cosmos.rs and `body_rot_tests` here).
pub(crate) fn body_world_rot(body_id: &str, earth_spin: f64, sim_t: f64) -> DQuat {
    if body_id == "earth" {
        return DQuat::from_rotation_y(earth_spin);
    }
    humanity_core::cosmos::find_body(body_id)
        .map(|b| humanity_core::cosmos::body_orientation(b, sim_t))
        .unwrap_or(DQuat::IDENTITY)
}

/// The turn of the body the frame lock holds this frame ([`body_world_rot`];
/// Earth's when none is held): what every frame-lock capture, ride and up
/// vector reads, so the camera rides the same turn its ground is drawn with.
pub(crate) fn frame_body_rot(state: &EngineState) -> DQuat {
    body_world_rot(state.frame_lock_body.as_deref().unwrap_or("earth"), state.current_spin, state.clock.sim_epoch_s)
}

/// The angle of a rotation, radians in 0..pi, robust near zero (one frame of
/// a planet's turn is a microradian, where `acos(w)` has lost its digits).
pub(crate) fn turn_angle(q: DQuat) -> f64 {
    2.0 * DVec3::new(q.x, q.y, q.z).length().atan2(q.w.abs())
}

/// `q` scaled to `k` of its angle about the same axis (k in 0..1): the share
/// of a frame's turn the camera keeps through the co-rotation fade.
pub(crate) fn turn_part(q: DQuat, k: f64) -> DQuat {
    DQuat::IDENTITY.slerp(q, k)
}

/// What the frame needs to know about the player, read from the engine in
/// this ONE place so everything that follows is pure (and tested without a
/// window). On a planet the camera stays parked while the ship frame moves
/// under it, so the player's place there is the frame lock's ANCHOR (the eye
/// in the body's unrotated frame, f64) and never the camera's position,
/// which is only the player's place aboard.
#[derive(Debug, Clone)]
pub(crate) struct PlayerView {
    pub aboard: bool,
    /// The camera in the home frame, and its look in render space.
    pub camera_pos: Vec3,
    pub forward: Vec3,
    pub eye_height: f32,
    /// The body the frame lock holds, and the eye in its frame.
    pub body: Option<String>,
    pub anchor: DVec3,
    /// That body's rotation into render space this frame ([`body_render_rot`]).
    pub rot: DQuat,
}

impl PlayerView {
    pub(crate) fn of(state: &EngineState) -> Self {
        PlayerView {
            aboard: state.aboard_station,
            camera_pos: state.camera.position,
            forward: state.camera.view_dir(),
            eye_height: state.controller.eye_height(),
            body: state.frame_lock_body.clone(),
            anchor: state.frame_lock_anchor,
            rot: body_render_rot(state.station_ride, state.station_world_rot, frame_body_rot(state)),
        }
    }

    /// The look direction in the locked body's unrotated frame.
    fn look_body(&self) -> DVec3 {
        self.rot.inverse() * self.forward.as_dvec3()
    }
}

/// The ground of one body, as the player stands on it this frame.
pub(crate) struct Ground<'a> {
    def: &'a PlanetDef,
    hm: Option<&'a humanity_terrain::planet_heightmap::PlanetHeightmap>,
    detail: humanity_terrain::planet_chunks::DetailNoise,
    tiles: Option<&'a humanity_terrain::terrain_tiles::TerrainTiles>,
    ocean: Option<&'a humanity_terrain::ocean_mask::OceanMask>,
    drawn_depth: u8,
    earth: bool,
}

impl<'a> Ground<'a> {
    /// The ground of `body`, or None when it has no planet definition (no
    /// known surface to stand a piece on).
    pub(crate) fn for_body(state: &'a EngineState, body: &str) -> Option<Self> {
        GroundSources::of(state).ground(body)
    }
}

/// What a [`Ground`] is made from: the planets' definitions, heightmaps, Earth's tiles and ocean
/// mask and the drawn patches, borrowed field by field, so a caller can hold them beside a
/// mutable borrow of the sim's own parts (the systems slice's death spot, engine/death_pack.rs,
/// the headless sim runner's increment 2).
#[derive(Clone, Copy)]
pub(crate) struct GroundSources<'a> {
    pub defs: &'a std::collections::HashMap<String, PlanetDef>,
    pub heightmaps: &'a std::collections::HashMap<String, std::sync::Arc<humanity_terrain::planet_heightmap::PlanetHeightmap>>,
    pub tiles: &'a humanity_terrain::terrain_tiles::TerrainTiles,
    pub ocean: Option<&'a humanity_terrain::ocean_mask::OceanMask>,
    pub chunk_states: &'a std::collections::HashMap<String, humanity_terrain::planet_chunks::ChunkState>,
}

impl<'a> GroundSources<'a> {
    /// The running game's.
    pub(crate) fn of(state: &'a EngineState) -> Self {
        GroundSources {
            defs: &state.planet_defs,
            heightmaps: &state.planet_heightmaps,
            tiles: &state.terrain_tiles,
            ocean: state.ocean_mask.as_ref(),
            chunk_states: &state.planet_chunk_states,
        }
    }

    /// The ground of `body`, or None when it has no planet definition.
    pub(crate) fn ground(self, body: &str) -> Option<Ground<'a>> {
        let def = self.defs.get(body)?;
        let earth = body == "earth";
        Some(Ground {
            def,
            hm: self.heightmaps.get(body).map(|a| a.as_ref()),
            detail: humanity_terrain::planet_chunks::DetailNoise::new(def.terrain_seed),
            tiles: earth.then_some(self.tiles),
            ocean: if earth { self.ocean } else { None },
            drawn_depth: self
                .chunk_states
                .get(body)
                .and_then(|cs| cs.last_drawn.iter().map(|p| p.depth).max())
                .unwrap_or(0),
            earth,
        })
    }
}

impl<'a> Ground<'a> {

    /// The ground's radius under a unit direction of the body's frame: the
    /// drawn patch surface when the renderer has drawn one here, else the
    /// elevation field (`surface_walk::walk_ground_radius`, the floor the
    /// player's own feet are clamped to). f64 end to end.
    pub(crate) fn radius(&self, dir: DVec3) -> f64 {
        let field = crate::engine::frame_lock::ground_radius_m(Some(self.def), self.hm, Some(&self.detail), self.tiles, dir);
        humanity_systems::surface_walk::walk_ground_radius(
            field,
            Some(self.def),
            self.hm,
            Some(&self.detail),
            self.tiles,
            self.ocean,
            self.drawn_depth,
            0.0,
            dir,
        )
        .0
    }

    /// The ground's height at the site-local point (x, z), in site-local
    /// metres.
    pub(crate) fn height(&self, site: &PlanetSite, x: f32, z: f32) -> f32 {
        let dir = site.to_body(Vec3::new(x, 0.0, z)).normalize();
        site.to_local(dir * self.radius(dir)).y
    }

    /// Is the ground under `dir` (radius `r`) the floor of a sea? Earth's
    /// connected-ocean mask, or any water world's ground far under its sea.
    pub(crate) fn under_water(&self, dir: DVec3, r: f64) -> bool {
        (self.earth && self.ocean.is_some_and(|m| m.is_ocean(dir.as_vec3())))
            || (self.def.has_water && r < self.def.radius - SEA_FLOOR_M)
    }
}

/// Why a piece in hand cannot be placed from where the player is. Each has
/// its own line under the crosshair ([`cannot_build_hint`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CannotBuild {
    NotFirstPerson,
    Driving,
    /// Neither aboard nor on a body: open space.
    OpenSpace,
    /// Over a body but flying, not standing on its ground.
    NotOnGround,
    /// On the sea, or aiming at it.
    OnWater,
}

/// What to do, or why nothing can be built, from where the player is: the
/// words after "Placing X: " in the hint, and after a building ability's name
/// when its cast finds nowhere to build (BUG-153, `build_place::publish_cast_spot`).
pub(crate) fn cannot_build_reason(why: CannotBuild) -> &'static str {
    i18n::t(match why {
        CannotBuild::NotFirstPerson => "building.why_not_first_person",
        CannotBuild::Driving => "building.why_driving",
        CannotBuild::OpenSpace => "building.why_open_space",
        CannotBuild::NotOnGround => "building.why_not_on_ground",
        CannotBuild::OnWater => "building.why_on_water",
    })
}

/// The line under the crosshair when a piece in hand cannot be placed.
pub(crate) fn cannot_build_hint(name: &str, why: CannotBuild) -> String {
    i18n::tf("building.refused_here", &[("name", &name), ("why", &cannot_build_reason(why))])
}

/// Where the piece in hand would be built this frame.
pub(crate) struct Ghost {
    pub pose: Transform,
    /// The frame `pose` is in: None aboard, the build site on a planet.
    pub site: Option<PlanetSite>,
    /// How high it rests over the floor it was aimed at (a roof on walls).
    pub above_floor: f32,
    /// The same box already stands there: E would be a double spend.
    pub occupied: bool,
}

/// The ghost of `blueprint_id`, turned `quarter_turns`, where the crosshair
/// is: aboard on the deck (the home frame, as before), on a planet on the
/// ground under the crosshair in the build site the player stands in.
pub(crate) fn ghost(state: &EngineState, blueprint_id: &str, quarter_turns: u8) -> Result<Ghost, CannotBuild> {
    if state.camera.mode != CameraMode::FirstPerson {
        return Err(CannotBuild::NotFirstPerson);
    }
    if state.driving_vehicle.is_some() {
        return Err(CannotBuild::Driving);
    }
    let Some(reg) = state.data_store.get::<BlueprintRegistry>("blueprint_registry") else {
        return Err(CannotBuild::OpenSpace);
    };
    let Some(bp) = reg.get(blueprint_id) else { return Err(CannotBuild::OpenSpace) };
    let world = &state.game_world.world;
    let v = PlayerView::of(state);
    let (at, site) = if v.aboard {
        let floor = state.controller.ground_floor();
        (placement::aim_point(v.camera_pos, v.forward, floor), None)
    } else {
        let body = v.body.as_deref().ok_or(CannotBuild::OpenSpace)?;
        if !state.surface_walk_band {
            return Err(CannotBuild::NotOnGround);
        }
        let ground = Ground::for_body(state, body).ok_or(CannotBuild::NotOnGround)?;
        let up = v.anchor.normalize_or_zero();
        let under = ground.radius(up);
        if v.anchor.length() - under > MAX_EYE_OVER_GROUND_M {
            return Err(CannotBuild::NotOnGround);
        }
        if ground.under_water(up, under) {
            return Err(CannotBuild::OnWater);
        }
        let site = site::site_for(world, body, up * under);
        let eye = site.to_local(v.anchor);
        let look = site.dir_to_local(v.look_body());
        let at = placement::aim_point_on_ground(eye, look, |x, z| ground.height(&site, x, z));
        let dir = site.to_body(at).normalize();
        if ground.under_water(dir, ground.radius(dir)) {
            return Err(CannotBuild::OnWater);
        }
        (at, Some(site))
    };
    let pose = if site.is_none() {
        aboard_pose(state, bp, at, quarter_turns)
    } else {
        placement::placement_pose(bp, at, quarter_turns, world, reg, site.as_ref())
    };
    let occupied = placement::occupied(world, &pose, site.as_ref());
    Ok(Ghost { above_floor: pose.position.y - at.y, pose, site, occupied })
}

/// Where the metre grid is laid from at the ship point `at`: the corner of the plot or shared space it is in, which a home
/// and its rooms stand in whole metres from, as the server asks of a piece it keeps (`shared::pose_in_frame`).
/// Anywhere else, the ship's own whole metres. Pure.
pub(crate) fn grid_corner(ship: Option<&humanity_ship::ship_structure::ShipStructure>, at: Vec3) -> Vec3 {
    ship.and_then(|s| humanity_ship::build_frames::frame_at(s, at).map(|f| f.origin)).unwrap_or(Vec3::ZERO)
}

/// Where `bp` is built aboard when aimed at the floor point `at` (ship metres) with
/// `quarter_turns` turns: the placement's pose on the grid of the place aimed into ([`grid_corner`]), except for a piece
/// that will be kept by the server (ship homes increment 5, `shared_build::will_be_shared`), which
/// rests on and levels to only pieces the server keeps (`placement::shared_pieces`). Everyone near
/// sees a shared piece, and never this player's own foundation under it, so on a private one it
/// would hang in the air for them. Which it is depends only on x and z (the frame the piece stands
/// in, and the whole footprint inside it), which resting does not move, so the plain pose decides.
pub(crate) fn aboard_pose(state: &EngineState, bp: &humanity_systems::construction::Blueprint, at: Vec3, quarter_turns: u8) -> Transform {
    let world = &state.game_world.world;
    let corner = grid_corner(state.gui_state.build.ship_structure.as_ref(), at);
    // A wall laid along the builder's own plot line lands on it (`onto_plot_line`).
    let line = |pose: Transform| match state.gui_state.build.ship_structure.as_ref().and_then(|s| s.home_plot()) {
        Some(p) => onto_plot_line(bp, pose, (p.origin.0, p.origin.2), (p.origin.0 + p.size.0, p.origin.2 + p.size.2)),
        None => pose,
    };
    let Some(reg) = state.data_store.get::<BlueprintRegistry>("blueprint_registry") else {
        return line(placement::placement_pose_where(bp, at, corner, quarter_turns, world, &BlueprintRegistry::new(), None, placement::any_piece));
    };
    let pose = line(placement::placement_pose_where(bp, at, corner, quarter_turns, world, reg, None, placement::any_piece));
    if crate::engine::shared_build::will_be_shared(&state.gui_state, &state.data_store, state.shared_build.ranks, bp, &pose) {
        return line(placement::placement_pose_where(bp, at, corner, quarter_turns, world, reg, None, placement::shared_pieces));
    }
    pose
}

/// A WALL laid along the builder's own plot line lands ON it (2026-11-13, the row houses' open
/// green, docs/design/home-grid.md section 17.6; the operator: "players that want a
/// wall/fence can add one"). Placement keeps x and z on the ship's metre grid, and a terrace's plot
/// lines fall between its points (Row Street's 5.5 and 6.5 m frontages put every other line on a
/// half metre, its front and back lines at x 93.25 and 111.25, until the draft homes and their
/// street were deleted on 2026-12-11), so a fence aimed at the line between two yards landed half a
/// metre inside it, or past it, where the plot rule refuses it. A piece of
/// the wall kind (the walls and the fences, data/blueprints/basic.ron) whose long side runs along an
/// edge of the plot (`lo` and `hi`, its corners in ship x and z), its centre within half a grid step
/// of that line, is moved onto the line; the plot rule lets a wall lie there
/// (`humanity_ship::build_frames::EDGE_SLACK_M`). Any other piece, or a wall elsewhere, stays put.
pub(crate) fn onto_plot_line(bp: &humanity_systems::construction::Blueprint, mut pose: Transform, lo: (f32, f32), hi: (f32, f32)) -> Transform {
    if bp.category != "wall" {
        return pose;
    }
    let reach = placement::GRID_M * 0.5 + 1e-3;
    let along = pose.rotation * Vec3::X;
    if along.x.abs() > along.z.abs() {
        // It runs east-west: onto the plot's north or south line.
        if let Some(z) = [lo.1, hi.1].into_iter().find(|z| (pose.position.z - z).abs() <= reach) {
            pose.position.z = z;
        }
    } else if let Some(x) = [lo.0, hi.0].into_iter().find(|x| (pose.position.x - x).abs() <= reach) {
        pose.position.x = x;
    }
    pose
}

/// The player in one frame: where the shelter test and the look ray run.
#[derive(Debug, Clone)]
pub(crate) struct PlayerFrame {
    /// None = the home frame; else the build site on a planet.
    pub site: Option<PlanetSite>,
    pub eye: Vec3,
    pub forward: Vec3,
    pub feet: Vec3,
}

/// The frame the player's built surroundings are in: the home frame aboard;
/// on a planet, the site of the nearest piece within reach
/// (`site::SITE_JOIN_M`); None anywhere else (open space, or a planet with
/// nothing built near).
pub(crate) fn player_frame(state: &EngineState) -> Option<PlayerFrame> {
    frame_of_place(&state.game_world.world, &PlayerView::of(state), Some(GroundSources::of(state)))
}

/// [`player_frame`] from the plain values a driver reads before the step (the headless sim
/// runner's increment 3, 2026-11-15): the player's view and the planets' ground, None in a run
/// with no planet loaded. The survival context's shelter test (`survival_env::publish`).
pub(crate) fn frame_of_place(world: &hecs::World, v: &PlayerView, ground: Option<GroundSources<'_>>) -> Option<PlayerFrame> {
    let ground_r = || {
        let g = ground?.ground(v.body.as_deref()?)?;
        Some(g.radius(v.anchor.normalize_or_zero()))
    };
    frame_of(world, v, ground_r)
}

/// [`player_frame`] over a [`PlayerView`]: aboard, the camera in the home
/// frame; on a planet, the anchor and the look in the nearest site
/// ([`player_at_site`]); the camera's position is never read there.
pub(crate) fn frame_of(world: &hecs::World, v: &PlayerView, ground_r: impl FnOnce() -> Option<f64>) -> Option<PlayerFrame> {
    if v.aboard {
        let feet = v.camera_pos - Vec3::Y * v.eye_height;
        return Some(PlayerFrame { site: None, eye: v.camera_pos, forward: v.forward, feet });
    }
    let body = v.body.as_deref()?;
    player_at_site(world, body, v.anchor, v.look_body(), ground_r)
}

/// The player in the site of the nearest piece on `body`, from their eye and
/// look direction in the body's frame and the ground radius under them
/// (`ground_r`, asked only when there is a site; None when unknown). Their
/// feet are on that ground while they stand on it, else a standing height
/// under the eye (flying over a roof is not being under it). Pure, so the
/// planet shelter chain is tested without a window.
pub(crate) fn player_at_site(
    world: &hecs::World,
    body: &str,
    eye_body: DVec3,
    look_body: DVec3,
    ground_r: impl FnOnce() -> Option<f64>,
) -> Option<PlayerFrame> {
    let site = site::nearest_site(world, body, eye_body, site::SITE_JOIN_M)?;
    let up = eye_body.normalize_or_zero();
    let eye_h = humanity_core::ecs::components::EYE_HEIGHT_M;
    let feet_body = match ground_r() {
        Some(g) if eye_body.length() - g <= MAX_EYE_OVER_GROUND_M => up * g,
        _ => eye_body - up * eye_h,
    };
    Some(PlayerFrame {
        eye: site.to_local(eye_body),
        forward: site.dir_to_local(look_body),
        feet: site.to_local(feet_body),
        site: Some(site),
    })
}

/// One piece to draw this frame: its transform in its frame, its drawn scale
/// (a scaffold is shorter), the frame, and how it looks.
struct Piece<'a> {
    tf: Transform,
    scale: Vec3,
    site: Option<&'a PlanetSite>,
    mesh: usize,
    material: usize,
    fade: f32,
    ghost: bool,
    /// A window's pane: drawn in the transparent pass (2026-09-28).
    glass: bool,
}

/// The lists a frame's pieces are drawn in.
#[derive(Default)]
struct Drawn {
    /// The home frame's scene list (shifted to the station with the home).
    home: Vec<RenderObject>,
    /// The celestial list, in render space: EVERY site piece, at every
    /// distance, so what is in front of it stays in front.
    celestial: Vec<RenderObject>,
    /// The scene list after the station shift, in render space: only the
    /// planet ghost.
    ghost: Vec<RenderObject>,
    /// Window glass in the home frame (the scene's transparent list).
    home_glass: Vec<RenderObject>,
    /// Window glass at a site, in render space (the celestial transparent
    /// list, sorted after everything else: `celestial_order::key_for`).
    celestial_glass: Vec<RenderObject>,
}

/// Route the frame's pieces into their lists. Home pieces go to the home
/// list. A site piece is placed with the body's frame at `render_off + rot *
/// p` and goes to the CELESTIAL list only, however close to the eye `cam`
/// it is. The planet ghost goes to the ghost list, drawn in the scene pass:
/// a preview is meant to be seen where it would stand even when something is
/// in front of it, and it must cast no shadow, which the celestial list
/// would give it. A site piece with no body frame this frame (the loop did
/// not place its body) or past [`DRAW_RANGE_M`] is not drawn.
fn route<'a>(pieces: impl Iterator<Item = Piece<'a>>, body_frame: Option<&BodyFrame>, cam: Vec3) -> Drawn {
    let mut out = Drawn::default();
    for p in pieces {
        let obj = |position, rotation| RenderObject { fade: p.fade, position, rotation, scale: p.scale, mesh: p.mesh, material: p.material };
        let Some(site) = p.site else {
            if p.glass {
                out.home_glass.push(obj(p.tf.position, p.tf.rotation));
            } else {
                out.home.push(obj(p.tf.position, p.tf.rotation));
            }
            continue;
        };
        let Some(bf) = body_frame.filter(|f| f.body == site.body) else { continue };
        let (position, rotation) = site.render_pose(&p.tf, bf.render_off, bf.rot);
        let centre = position + rotation * Vec3::new(0.0, p.scale.y * 0.5, 0.0);
        if (centre - cam).length() - p.scale.length() * 0.5 > DRAW_RANGE_M {
            continue;
        }
        if p.ghost {
            out.ghost.push(obj(position, rotation));
        } else if p.glass {
            out.celestial_glass.push(obj(position, rotation));
        } else {
            out.celestial.push(obj(position, rotation));
        }
    }
    out
}

/// Push this frame's built pieces and the ghost (moved from lib.rs's
/// "Blueprint structures render" block, v0.746). A scaffold shows as an
/// amber box that rises with build progress; a finished piece is a solid box
/// tinted by its blueprint category. Home pieces go to `home` (shifted to
/// the station with the rest of the home frame); site pieces go to
/// `celestial` in render space ([`route`]); a planet ghost goes to
/// `ghost_out`, drawn in the scene pass AFTER the home frame's station
/// shift, because it is already in render space.
pub(crate) fn push_render_objects(
    state: &mut EngineState,
    home: &mut Vec<RenderObject>,
    celestial: &mut Vec<RenderObject>,
    ghost_out: &mut Vec<RenderObject>,
    home_transparent: &mut Vec<RenderObject>,
    celestial_transparent: &mut Vec<RenderObject>,
) {
    if state.structure_mesh.is_none() {
        let mesh = crate::renderer::mesh::Mesh::box_xyz(&gpu!(state).renderer.device, 1.0, 1.0, 1.0);
        let campfire = [crate::renderer::campfire::stones(), crate::renderer::campfire::logs()].map(|(corners, faces)| {
            let mesh = crate::renderer::mesh::Mesh::from_vertices(&gpu!(state).renderer.device, &corners, &faces);
            gpu!(state).renderer.add_mesh(mesh)
        });
        state.structure_mesh = Some([gpu!(state).renderer.add_mesh(mesh), campfire[0], campfire[1]]);
    }
    if state.structure_mats.is_none() {
        // World-object placeholder palette (scaffold amber, wood, stone, metal).
        let scaffold = gpu!(state).renderer.add_material_typed([0.85, 0.62, 0.25, 1.0], 0.0, 0.85, 0.0);
        let wood = gpu!(state).renderer.add_material_typed([0.48, 0.33, 0.20, 1.0], 0.0, 0.8, 0.0);
        let stone = gpu!(state).renderer.add_material_typed([0.55, 0.55, 0.58, 1.0], 0.05, 0.9, 0.0);
        let metal = gpu!(state).renderer.add_material_typed([0.45, 0.30, 0.25, 1.0], 0.6, 0.45, 0.0);
        // A door leaf is darker wood, so a shut door reads against its wall (2026-09-28).
        let door = gpu!(state).renderer.add_material_typed([0.30, 0.19, 0.11, 1.0], 0.0, 0.75, 0.0); // theme-exempt: world material, not UI
        // Window glass: the home's own window glass (door panels), transparent pass. Gives off no light.
        let glass = gpu!(state).renderer.add_material_full([0.55, 0.78, 0.92, 0.34], 0.0, 0.08, 1.0, 0.0); // theme-exempt: world material, not UI
        // The logs of a campfire, burnt black outside.
        let burnt = gpu!(state).renderer.add_material_typed([0.075, 0.06, 0.05, 1.0], 0.0, 0.95, 0.0); // theme-exempt: world material, not UI
        state.structure_mats = Some([scaffold, wood, stone, metal, door, glass, burnt]);
    }
    let (Some([unit_box, stones, logs]), Some([scaffold_mat, wood_mat, stone_mat, metal_mat, door_mat, glass_mat, burnt_mat])) = (state.structure_mesh, state.structure_mats) else {
        return;
    };
    let body_frame = state.planet_body_frame.take();
    let registry = state.data_store.get::<BlueprintRegistry>("blueprint_registry");
    let kind = |bp_id: &str| registry.and_then(|r| r.get(bp_id)).map(|bp| bp.category.as_str()).unwrap_or("");
    let mat_for = |bp_id: &str| -> usize {
        match kind(bp_id) {
            "foundation" | "fire" => stone_mat,
            "wall" | "roof" | "door" | "window" | "furniture" => wood_mat,
            _ => metal_mat,
        }
    };
    let world = &state.game_world.world;
    let mut scaffolds = world.query::<(hecs::Entity, (&Construction, &Transform, Option<&PlanetSite>))>();
    let mut finished = world.query::<(hecs::Entity, (&Structure, &Transform, Option<&PlanetSite>, Option<&humanity_systems::construction::DoorOpen>))>();
    // A scaffold rises from 15% to full height with progress.
    let rising = scaffolds.iter().map(|(_e, (c, tf, site))| {
        let frac = (c.progress / c.build_time.max(0.01)).clamp(0.0, 1.0) * 0.85 + 0.15;
        Piece { tf: tf.clone(), scale: Vec3::new(tf.scale.x, tf.scale.y * frac, tf.scale.z), site, mesh: unit_box, material: scaffold_mat, fade: 0.0, ghost: false, glass: false }
    });
    // A wall with a door in it is drawn as its parts (`doorway::parts`), the
    // same boxes that block the walk.
    let standing = finished.iter().flat_map(|(_e, (s, tf, site, open))| {
        let material = mat_for(&s.blueprint_id);
        use humanity_systems::construction::doorway::{piece_parts, Part};
        let campfire = kind(&s.blueprint_id) == "fire";
        let parts: Vec<(Transform, usize, bool)> = match registry.and_then(|r| r.get(&s.blueprint_id)).and_then(|bp| piece_parts(bp, tf, open.is_some())) {
            Some(parts) => parts
                .into_iter()
                .map(|(p, kind)| match kind {
                    Part::Leaf => (p, door_mat, false),
                    Part::Glass => (p, glass_mat, true),
                    Part::Wall => (p, material, false),
                })
                .collect(),
            // A campfire is a ring of stones (BUG-153) round its logs (engine/campfire.rs, in metres already).
            None if campfire => [stone_mat, burnt_mat].map(|m| (Transform { scale: Vec3::ONE, ..tf.clone() }, m, false)).into(),
            None => vec![(tf.clone(), material, false)],
        };
        parts.into_iter().map(move |(p, material, glass)| {
            let mesh = if !campfire {
                unit_box
            } else if material == burnt_mat {
                logs
            } else {
                stones
            };
            Piece { scale: p.scale, tf: p, site, mesh, material, fade: 0.0, ghost: false, glass }
        })
    });
    // The piece in hand (engine/build_place.rs): a half-dithered scaffold where it would go.
    let in_hand = state.gui_state.build.build_placing.as_ref().and_then(|p| {
        let g = p.ghost.as_ref()?;
        Some(Piece { tf: g.clone(), scale: g.scale, site: p.site.as_ref(), mesh: unit_box, material: scaffold_mat, fade: 0.5, ghost: true, glass: false })
    });
    let drawn = route(rising.chain(standing).chain(in_hand), body_frame.as_ref(), state.camera.seen_from());
    home.extend(drawn.home);
    celestial.extend(drawn.celestial);
    ghost_out.extend(drawn.ghost);
    home_transparent.extend(drawn.home_glass);
    celestial_transparent.extend(drawn.celestial_glass);
}

/// Dev verb for the probe rig (showcase_request `{"build":"...",
/// "build_at":"lat,lon"}`): stand built pieces up FINISHED around a ground
/// point, the way a player's builds would end up, so a capture can see them.
/// `spec` is `id@dx,dz,turns` items joined by `;` (offsets in metres in the
/// site's frame, east and south; turns 0 to 3). The point is `build_at`
/// (latitude, longitude on the body the player is locked to) or, without
/// it, the ground under the crosshair. Placement is the real one
/// (`placement_pose`, so a roof lands on the walls built just before it,
/// in the build site that point belongs to); what is skipped is the
/// materials, the build time and the stand-on-the-ground rule, which is
/// what a dev verb is for. A piece whose box already stands is skipped, so
/// running the same request twice builds nothing new. Aboard it builds in
/// the home frame around the aimed deck point. Returns a line for the log.
///
/// NO DEV GATE, on purpose: like every other showcase verb, it is reached
/// only by dropping `debug/showcase_request.json` next to the running exe,
/// which is the dev channel itself; none of the showcase verbs (time,
/// weather, the camera, the sea) checks a dev flag, and this one would be
/// the odd one out if it did (the planet-build review, 2026-09-27).
pub(crate) fn dev_build(state: &mut EngineState, spec: &str, at: Option<&str>) -> String {
    let items: Vec<(String, f32, f32, u8)> = spec
        .split(';')
        .filter_map(|item| {
            let item = item.trim();
            let (id, rest) = item.split_once('@').unwrap_or((item, ""));
            let n: Vec<f32> = rest.split(',').filter_map(|v| v.trim().parse().ok()).collect();
            (!id.is_empty()).then(|| (id.to_string(), n.first().copied().unwrap_or(0.0), n.get(1).copied().unwrap_or(0.0), n.get(2).map_or(0, |t| (*t as i32).rem_euclid(4) as u8)))
        })
        .collect();
    // The ground point and the frame, then each piece's aimed point on the
    // ground (all read while the terrain is borrowed).
    let (site, targets): (Option<PlanetSite>, Vec<Vec3>) = if state.aboard_station {
        let base = placement::aim_point(state.camera.position, state.camera.forward(), state.controller.ground_floor());
        (None, items.iter().map(|(_, dx, dz, _)| base + Vec3::new(*dx, 0.0, *dz)).collect())
    } else {
        let Some((site, base, ground)) = dev_ground_point(state, at) else {
            return "not aboard, and no ground point on a body: nothing built".into();
        };
        let targets = items
            .iter()
            .map(|(_, dx, dz, _)| {
                let (x, z) = (base.x + dx, base.z + dz);
                Vec3::new(x, ground.height(&site, x, z), z)
            })
            .collect();
        (Some(site), targets)
    };
    let Some(reg) = state.data_store.get::<BlueprintRegistry>("blueprint_registry") else { return "no blueprint registry".into() };
    let world = &mut state.game_world.world;
    let mut built = 0;
    for ((id, _, _, turns), at) in items.iter().zip(targets) {
        let Some(bp) = reg.get(id) else { continue };
        let pose = placement::placement_pose(bp, at, *turns, world, reg, site.as_ref());
        if placement::occupied(world, &pose, site.as_ref()) {
            continue;
        }
        let piece = world.spawn((
            pose,
            Structure { blueprint_id: bp.id.clone(), health: bp.health, max_health: bp.health, provides: bp.provides.clone(), uid: 0 },
        ));
        if let Some(s) = site.clone() {
            let _ = world.insert_one(piece, s);
        }
        // A fire is lit when it is finished, with the fuel it is built with, as one a person builds is.
        if let Some(fuel) = humanity_systems::construction::fires::lit_when_finished(bp) {
            let _ = world.insert_one(piece, fuel);
        }
        built += 1;
    }
    match &site {
        Some(s) => {
            let (lat, lon) = humanity_terrain::osm_region::dir_to_latlon_f64(s.origin.normalize());
            format!("{built} of {} pieces stood up at the {} site at {lat:.6}, {lon:.6}", items.len(), s.body)
        }
        None => format!("{built} of {} pieces stood up in the home", items.len()),
    }
}

/// The dev verbs' ground point on the locked body: `at` ("lat,lon") or the
/// ground under the crosshair (marched up to 3 km), with the build site it
/// belongs to (`site_for`: the site of the nearest piece, or a new one) and
/// the point in that site's frame. None off a body or when the crosshair
/// meets no ground.
fn dev_ground_point<'a>(state: &'a EngineState, at: Option<&str>) -> Option<(PlanetSite, Vec3, Ground<'a>)> {
    let v = PlayerView::of(state);
    let body = v.body.clone()?;
    let ground = Ground::for_body(state, &body)?;
    let base_dir = match at.map(|a| a.split(',').filter_map(|v| v.trim().parse::<f64>().ok()).collect::<Vec<_>>()) {
        Some(ll) if ll.len() == 2 => humanity_terrain::osm_region::latlon_to_dir_f64(ll[0], ll[1]),
        _ => {
            let up = v.anchor.normalize_or_zero();
            let probe = PlanetSite { body: body.clone(), origin: up * ground.radius(up) };
            let look = probe.dir_to_local(v.look_body());
            let hit = placement::ray_ground_hit(probe.to_local(v.anchor), look, &|x, z| ground.height(&probe, x, z), 3_000.0)?;
            probe.to_body(hit).normalize()
        }
    };
    let base_ground = base_dir * ground.radius(base_dir);
    let site = site::site_for(&state.game_world.world, &body, base_ground);
    let base = site.to_local(base_ground);
    Some((site, base, ground))
}

/// Dev verb for the probe rig (showcase_request `{"stand":"dx,h,dz,heading,
/// pitch","stand_at":"lat,lon"}`, 2026-09-27): put the player's eye `h`
/// metres over the ground, or the sea where that is higher, at `dx`, `dz`
/// (east and south, metres) from the ground point (`stand_at`, or the crosshair's), in the build site that
/// point belongs to, looking toward `heading` (degrees from north, east
/// positive) and `pitch` (degrees, up positive). This is how a capture
/// stands INSIDE a hut the `build` verb stood up (the planet-built-inside
/// vantage), which the camera park cannot do: it parks tens of metres over
/// the ground. The eye moves through the frame lock's anchor, exactly where
/// walking would have put it. Send it after the park (probe-sweep.js
/// `final_showcase`). No dev gate, like every showcase verb (see
/// [`dev_build`]). Returns a line for the log.
pub(crate) fn dev_stand(state: &mut EngineState, spec: &str, at: Option<&str>) -> String {
    let n: Vec<f32> = spec.split(',').filter_map(|v| v.trim().parse().ok()).collect();
    let [dx, h, dz, heading, pitch] = [0, 1, 2, 3, 4].map(|i| n.get(i).copied().unwrap_or(if i == 1 { 1.7 } else { 0.0 }));
    if state.aboard_station {
        return "aboard: stand is for a planet's ground".into();
    }
    let Some((site, base, ground)) = dev_ground_point(state, at) else {
        return "no ground point on a body: nobody moved".into();
    };
    let (x, z) = (base.x + dx, base.z + dz);
    // Over the sea it counts from the water: its floor lies tens of metres down since the maps know its depth (2026-12-27).
    let on = Vec3::new(x, ground.height(&site, x, z), z);
    let sea_r = state.planet_defs.get(&site.body).map_or(0.0, |d| d.radius * humanity_terrain::planet_surface::displaced_radius_f64_true(d, d.sea_level.clamp(0.0, 1.0) as f64));
    let water = (sea_r - site.to_body(on).length()).max(0.0) as f32;
    let eye_local = on + Vec3::Y * (water + h);
    let (hr, pr) = (heading.to_radians(), pitch.to_radians());
    // Site axes: +X east, -Z north, +Y up.
    let look_local = Vec3::new(hr.sin() * pr.cos(), pr.sin(), -hr.cos() * pr.cos());
    let v = PlayerView::of(state);
    let look_render = v.rot * (site.basis() * look_local.as_dvec3());
    let eye = site.to_body(eye_local);
    drop(ground);
    // Move the eye the way walking would: the anchor, and the ship frame by
    // the same step in render space, so the camera's world position agrees
    // with the anchor whichever way the frame lock reads it next frame (it
    // re-captures the anchor from the camera on the frame surface mode
    // engages, and keeps the stored one after).
    let step = frame_body_rot(state) * (eye - state.frame_lock_anchor);
    state.ship_world_pos += step;
    state.frame_lock_anchor = eye;
    // The look in the camera's CURRENT basis, the surface one when engaged
    // (clearing it would make the frame lock re-capture the anchor).
    let look = look_render.as_vec3();
    let (cam_yaw, cam_pitch) = if state.camera.surface_mode {
        humanity_core::camera_angles::surface_look_angles(state.camera.up, look)
    } else {
        humanity_core::camera_angles::world_look_angles(look)
    };
    state.camera.yaw = cam_yaw;
    state.camera.pitch = cam_pitch;
    format!("eye at {eye_local:?} in the {} site (heading {heading} deg, pitch {pitch} deg)", site.body)
}

/// Built pieces are solid on a planet's ground too (2026-09-28). On a planet
/// the player moves by the frame lock's anchor (the eye's point in the body's
/// unrotated frame), not by the camera, so the walk's step, from the anchor
/// before it to the anchor after, is resolved in the frame of the build site
/// the player stands in, against that site's finished pieces, with the same
/// resolver and segments the home uses aboard
/// (`build_place::built_piece_segments`). Site-local metres are small numbers
/// (a site reaches 1 km), so the round trip through f32 costs well under a
/// millimetre, and it is only taken when a piece actually moved the step.
/// Outside any site, or with nothing in the way, the anchor is returned as is.
pub(crate) fn collide_on_site(
    world: &hecs::World,
    registry: Option<&BlueprintRegistry>,
    body: &str,
    before: DVec3,
    after: DVec3,
    eye_height: f32,
) -> DVec3 {
    let Some(site) = site::nearest_site(world, body, after, site::SITE_JOIN_M) else {
        return after;
    };
    let (from, to) = (site.to_local(before), site.to_local(after));
    let segments = crate::engine::build_place::built_piece_segments(world, registry, Some(&site), to, eye_height);
    if segments.is_empty() {
        return after;
    }
    let resolved = humanity_ship::wall_collision::resolve(from, to, humanity_ship::wall_collision::PLAYER_RADIUS, &[], &segments);
    if (resolved - to).length_squared() < 1.0e-10 {
        return after;
    }
    site.to_body(resolved)
}

/// The floor a built piece gives the planet walk under the unit direction `dir` of `body`'s
/// frame (2026-10-20): the radius, metres from the body's centre, of the highest top surface of
/// a finished piece the radial line through `dir` crosses, among those no higher than
/// [`footing::STEP_UP_M`](crate::engine::footing::STEP_UP_M) over the feet (`feet_r`, the
/// radius of the body's feet). None when no such piece is under the body: the walk's floor is
/// then the terrain alone, exactly as before.
///
/// Before this the planet walk stood on the terrain only (lib.rs fed `radial_step` the drawn
/// ground's radius), and built pieces only stopped a step sideways ([`collide_on_site`]), so the
/// eye put at standing height over a Wood Roof on Sahara sand came to rest 0.03 m below standing
/// height on the ground: straight through the roof (`just verify-falls`, 2026-10-20). Now the
/// walk's floor is the higher of the two (`surface_move::walk_rest`), and every finished piece's
/// top is a floor: a roof, a wall's top, a foundation, a chest. A wall with a door or a window
/// counts as its parts (`doorway::piece_parts`, the same boxes that block the walk), so a
/// doorway has no floor in it and its lintel does.
///
/// THE REACH IS MEASURED FROM THE FEET AS THEY ARE, not from the floor last stood on as aboard
/// (`CameraController::step_up_from`). Aboard Space is a jump, so the rest floor keeps a jump
/// from lifting a body up the side of a tall box. On a planet Space is a held climb at walking
/// speed with no top, so a body climbed above a roof and over it must land on it; measured from
/// the floor it left, the roof would be out of reach and the body would fall through it again.
/// What the reach still does is keep a body inside a piece's footprint from being lifted up its
/// side: standing in a hut, the roof 3.2 m over the feet is not a floor, and a box built around
/// a standing body is not stood on. Walking onto anything taller than the walk's step over
/// (0.4 m, `build_place::built_piece_segments`) is stopped sideways first, so in practice the
/// walk steps up only onto foundations and the like.
///
/// THE FRAME. The pieces stand in the build site the body is at (the site of the nearest piece
/// within reach, [`site::nearest_site`], the same frame [`collide_on_site`] resolves the step
/// in), each a box in the site's flat Y-up metres. A box's top is the plane y = top there, and
/// the radial line meets it at `r = (|origin| + top) / (dir . up)` (up = the site's local up,
/// the radial at its origin): f64 from the body's centre to the answer, so nothing at planet
/// scale passes through f32 (CLAUDE.md, "f32 at planet scale"). Only the point where the line
/// meets the plane is taken into site-local metres (small numbers, good to a tenth of a
/// millimetre across a site) to test whether it lies inside the box's footprint, the same
/// narrowing the site's own pieces already live in. The body is a point there, as aboard
/// (`structure::walk_surface`): walking off a roof's edge leaves it when the body's centre does.
pub(crate) fn built_floor_radius(
    world: &hecs::World,
    registry: Option<&BlueprintRegistry>,
    body: &str,
    dir: DVec3,
    feet_r: f64,
) -> Option<f64> {
    let dir = dir.normalize_or_zero();
    if dir.length_squared() < 0.5 {
        return None;
    }
    let site = site::nearest_site(world, body, dir * feet_r, site::SITE_JOIN_M)?;
    let up = site.origin.normalize_or_zero();
    // Within a site's reach the radial line leans from the site's up by under 0.01 degrees on
    // Earth; a line nearly in the site's plane (a body on another side of a tiny moon) meets
    // no top worth standing on.
    let cos = dir.dot(up);
    if cos < 0.5 {
        return None;
    }
    let base = site.origin.length();
    let reach = feet_r + f64::from(crate::engine::footing::STEP_UP_M);
    let mut best: Option<f64> = None;
    let mut q = world.query::<(hecs::Entity, (&Structure, &Transform, &PlanetSite, Option<&humanity_systems::construction::DoorOpen>))>();
    for (_e, (s, tf, piece_site, open)) in q.iter() {
        if piece_site != &site {
            continue;
        }
        let parts = registry.and_then(|r| r.get(&s.blueprint_id)).and_then(|bp| humanity_systems::construction::doorway::piece_parts(bp, tf, open.is_some()));
        let boxes: Vec<(Vec3, Vec3)> = match parts {
            Some(parts) => parts.iter().map(|(p, _)| humanity_core::ecs::components::world_aabb(p)).collect(),
            None => vec![humanity_core::ecs::components::world_aabb(tf)],
        };
        for (lo, hi) in boxes {
            let top_r = (base + f64::from(hi.y)) / cos;
            if top_r > reach || best.is_some_and(|b| top_r <= b) {
                continue;
            }
            let at = site.to_local(dir * top_r);
            if at.x >= lo.x && at.x <= hi.x && at.z >= lo.z && at.z <= hi.z {
                best = Some(top_r);
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_systems::construction::uses;

    const EARTH_R: f64 = 6_371_000.0;

    fn shipped() -> BlueprintRegistry {
        BlueprintRegistry::from_ron(include_bytes!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/blueprints/basic.ron"))).unwrap()
    }

    /// A site on flat ground (a sphere of Earth's radius) at a latitude and
    /// longitude.
    fn site_at(lat: f64, lon: f64) -> PlanetSite {
        PlanetSite { body: "earth".into(), origin: humanity_terrain::osm_region::latlon_to_dir_f64(lat, lon) * EARTH_R }
    }

    /// Build `pieces` in `site` the way the ghost places them.
    fn build_in(world: &mut hecs::World, reg: &BlueprintRegistry, site: &PlanetSite, pieces: &[(&str, f32, f32, u8)]) {
        for (id, x, z, t) in pieces {
            let bp = reg.get(id).unwrap();
            let pose = placement::placement_pose(bp, Vec3::new(*x, 0.0, *z), *t, world, reg, Some(site));
            world.spawn((pose, Structure { blueprint_id: (*id).into(), health: 1.0, max_health: 1.0, provides: bp.provides.clone(), uid: 0 }, site.clone()));
        }
    }

    /// THE BUG-102 PROPERTY. On a planet the camera stays put while the ship
    /// frame moves under it: walking moves `ship_world_pos`, not the camera,
    /// and the planet spins. Simulated here frame by frame exactly as the
    /// frame lock does it (`dev_travel::frame_lock_ship_pos` with the camera
    /// parked at a fixed local offset), a wall built in a site near Silverdale
    /// is drawn each frame at a render position whose WORLD position,
    /// taken back into the planet's frame, is the same planet-fixed point to
    /// under a millimetre, standing upright on the local up, and at the true
    /// distance from the walking player. Red check, run: dropping the spin
    /// from the draw (`render_off + self.to_body(..)` in `render_pose`, the
    /// planet's orientation ignored) moves the wall with the planet's turn
    /// and the first assertion fails by kilometres.
    #[test]
    fn a_planet_piece_keeps_its_planet_fixed_place_while_the_ship_frame_moves() {
        let site = site_at(47.645, -122.6925);
        let wall = Transform {
            position: Vec3::new(2.0, 0.31, -2.0),
            rotation: placement::quarter_turn(1),
            scale: Vec3::new(4.0, 3.0, 0.2),
        };
        let fixed = site.to_body(wall.position);
        let cam_local = DVec3::new(0.0, 50.0, 0.0); // the camera never moves
        let body_center = DVec3::ZERO; // Earth is the frame origin
        for k in 0..6 {
            let spin = 0.4 + 0.35 * k as f64;
            // The player walks 3 m east and 2 m north each frame.
            let eye = site.to_body(Vec3::new(3.0 * k as f32, 1.7, -2.0 * k as f32));
            let ship = humanity_core::dev_travel::frame_lock_ship_pos(body_center, DQuat::from_rotation_y(spin), eye, cam_local);
            let rot = body_render_rot(false, DQuat::IDENTITY, DQuat::from_rotation_y(spin));
            let (p, r) = site.render_pose(&wall, body_center - ship, rot);
            let world = ship + p.as_dvec3();
            let back = rot.inverse() * (world - body_center);
            assert!((back - fixed).length() < 1e-3, "frame {k}: drawn {:.4} m from its planet-fixed place", (back - fixed).length());
            let up_render = (r * Vec3::Y).as_dvec3();
            let radial = (rot * site.origin).normalize();
            assert!((up_render - radial).length() < 1e-5, "frame {k}: upright on the local up");
            let seen = (p.as_dvec3() - cam_local).length();
            assert!((seen - (fixed - eye).length()).abs() < 1e-3, "frame {k}: at the true distance from the player");
        }
    }

    /// THE SHELTER ON A PLANET uses the planet frame. Three walls and a roof
    /// built in a site: a player standing inside, given by their eye in the
    /// planet's frame (the frame lock's anchor) and the ground under them,
    /// is sheltered; walked 40 m away, they are not; and the room shelters
    /// nobody in the home frame. Red check, run: making `player_at_site`
    /// ignore the eye and put the feet at the site origin (a fixed spot,
    /// what testing the parked camera's position amounted to) keeps the
    /// walked-away player sheltered and the second assertion fails.
    #[test]
    fn the_shelter_on_a_planet_follows_the_player_in_the_planet_frame() {
        let reg = shipped();
        let site = site_at(23.0, 13.0);
        let mut world = hecs::World::new();
        build_in(&mut world, &reg, &site, &[("wood_wall", 0.0, -2.0, 0), ("wood_wall", -2.0, 0.0, 1), ("wood_wall", 2.0, 0.0, 1), ("roof", 0.0, 0.0, 0)]);
        let stand = |x: f32, z: f32| {
            let ground = site.to_body(Vec3::new(x, 0.0, z));
            let up = ground.normalize();
            let eye = up * (ground.length() + 1.75);
            let f = player_at_site(&world, "earth", eye, DVec3::X, || Some(ground.length())).expect("a site within reach");
            uses::shelter_at(&world, f.feet, f.site.as_ref())
        };
        assert!(stand(0.0, 0.5).sheltered(), "inside: {:?}", stand(0.0, 0.5));
        assert_eq!(stand(40.0, 0.0), uses::ShelterCheck::default(), "walked away");
        assert_eq!(uses::shelter_at(&world, Vec3::new(0.0, 0.0, 0.5), None), uses::ShelterCheck::default(), "no roof in the home frame");
        // Beyond the site's reach there is no build frame at all.
        let far = site.to_body(Vec3::new(5_000.0, 1.7, 0.0));
        assert!(player_at_site(&world, "earth", far, DVec3::X, || None).is_none());
    }

    /// A view of a player on a planet whose eye (the anchor) stands at `local`
    /// in `site`, looking along the site's -Z (north), with the parked camera
    /// at `camera_pos` in the home frame.
    fn on_planet(site: &PlanetSite, local: Vec3, camera_pos: Vec3, spin: f64) -> PlayerView {
        let rot = body_render_rot(false, DQuat::IDENTITY, DQuat::from_rotation_y(spin));
        PlayerView {
            aboard: false,
            camera_pos,
            forward: (rot * (site.basis() * DVec3::NEG_Z)).as_vec3(),
            eye_height: 1.7,
            body: Some(site.body.clone()),
            anchor: site.to_body(local),
            rot,
        }
    }

    /// THE PLAYER'S FRAME IS WIRED TO THE ANCHOR, NOT THE CAMERA (the review's
    /// missing test). A hut stands in the home frame around (0, 0, 0) and
    /// another in a site on Earth. On the planet the parked camera's LOCAL
    /// position sits inside the home hut by coincidence (it is where the
    /// park leaves it) while the anchor is 60 m from the Earth hut: the
    /// player is in the Earth site, not sheltered, and the look is the
    /// site's north. With the anchor moved inside the Earth hut they are
    /// sheltered, whatever the camera says. Aboard, the camera is the place
    /// and the home hut shelters. Red check, run: making `frame_of` place a
    /// planet player at `camera_pos` in the site (what reading the raw
    /// camera amounted to) shelters the player 60 m out, and the first
    /// shelter assertion fails.
    #[test]
    fn the_players_frame_follows_the_anchor_not_the_parked_camera() {
        let reg = shipped();
        let site = site_at(23.5, 13.0);
        let hut = [("wood_wall", 0.0, -2.0, 0), ("wood_wall", -2.0, 0.0, 1), ("wood_wall", 2.0, 0.0, 1), ("roof", 0.0, 0.0, 0)];
        let mut world = hecs::World::new();
        build_in(&mut world, &reg, &site, &hut);
        for (id, x, z, t) in hut {
            let bp = reg.get(id).unwrap();
            let pose = placement::placement_pose(bp, Vec3::new(x, 0.0, z), t, &world, &reg, None);
            world.spawn((pose, Structure { blueprint_id: id.into(), health: 1.0, max_health: 1.0, provides: bp.provides.clone(), uid: 0 }));
        }
        let parked = Vec3::new(0.0, 1.7, 0.5); // inside the HOME hut
        let ground = |v: &PlayerView| {
            let g = site.to_body(site.to_local(v.anchor) * Vec3::new(1.0, 0.0, 1.0)).length();
            move || Some(g)
        };
        let out = on_planet(&site, Vec3::new(60.0, 1.7, 0.0), parked, 0.8);
        let f = frame_of(&world, &out, ground(&out)).expect("within the site's reach");
        assert_eq!(f.site.as_ref(), Some(&site), "in the Earth site");
        assert!(!uses::shelter_at(&world, f.feet, f.site.as_ref()).sheltered(), "60 m from the hut: out in the weather");
        assert!((f.forward - Vec3::NEG_Z).length() < 1e-5, "the look is the site's north: {}", f.forward);
        assert!((f.eye - Vec3::new(60.0, 1.7, 0.0)).length() < 1e-3, "the eye is the anchor's: {}", f.eye);
        let inside = on_planet(&site, Vec3::new(0.0, 1.7, 0.5), Vec3::new(500.0, 40.0, 0.0), 2.1);
        let f = frame_of(&world, &inside, ground(&inside)).unwrap();
        assert!(uses::shelter_at(&world, f.feet, f.site.as_ref()).sheltered(), "inside the Earth hut, wherever the camera is");
        let aboard = PlayerView { aboard: true, ..on_planet(&site, Vec3::new(60.0, 1.7, 0.0), parked, 0.8) };
        let f = frame_of(&world, &aboard, || None).unwrap();
        assert_eq!(f.site, None, "aboard: the home frame");
        assert!(uses::shelter_at(&world, f.feet, None).sheltered(), "aboard, the home hut shelters the camera's place");
    }

    /// NOTE_BODY RECORDS THE TERRAIN'S OWN ROTATION, never a recomputation
    /// (the review's missing test). The frame loop has exactly one `rot_d`
    /// binding, made by [`body_render_rot`], with which it places the
    /// terrain patches, the near trees and the OSM buildings, and it hands
    /// that same binding to `note_body`; note_body stores what it is given.
    /// A piece is then drawn with the numbers its ground was: the drawn
    /// piece's base and the terrain's own placement of the same planet point
    /// (`render_off + rot_d * p`, map_meshes' form) agree to the bit.
    /// Red check, run: note_body computing its own rotation from the spin
    /// again (the old `body_rot(state)`) fails the source assertions.
    #[test]
    fn note_body_is_handed_the_terrains_own_rot_d() {
        let src = humanity_terrain::planet_chunks::frame_loop_source();
        let bindings = src.matches("let rot_d =").count();
        assert_eq!(bindings, 1, "one rot_d binding in the frame loop, got {bindings}");
        let at = src.find("let rot_d =").unwrap();
        assert!(src[at..].starts_with("let rot_d = crate::engine::planet_build::body_render_rot("), "rot_d comes from body_render_rot");
        let call = src.find("planet_build::note_body(state, &b.id, render_off, rot_d)").expect("note_body is handed rot_d");
        assert!(call > at, "after the binding it is handed");
        let this = include_str!("planet_build.rs");
        let body = &this[this.find("pub(crate) fn note_body").unwrap()..this.find("/// THE rotation taking").unwrap()];
        assert!(!body.contains("spin") && !body.contains("body_render_rot"), "note_body recomputes nothing: {body}");
        // What it stores draws a piece exactly where the terrain puts the point.
        let site = site_at(47.645, -122.6925);
        let rot_d = body_render_rot(true, DQuat::from_rotation_z(0.3), DQuat::from_rotation_y(1.234));
        let render_off = DVec3::new(-120.0, -6_371_010.0, 35.0);
        let base = Transform { position: Vec3::new(3.0, 0.2, -1.0), ..Transform::default() };
        let (p, _) = site.render_pose(&base, render_off, rot_d);
        let terrain = (render_off + rot_d * site.to_body(base.position)).as_vec3();
        assert_eq!(p, terrain);
    }

    /// THE DRAW'S REAL FAILURE MODE (the review's missing test). An open hut
    /// (three walls and a roof) with a chest 0.6 m in front of its north
    /// wall, and the eye standing in its open south side looking north: the
    /// geometry the old near copy got wrong, because the north wall (1.0 m
    /// by the copy's measure, centre distance less half its diagonal) was
    /// copied into the scene pass, which clears depth, while the chest (2.1
    /// m) was not, so the wall was painted over the chest. Now every site
    /// piece is routed to the CELESTIAL list only, and the ghost alone to
    /// the ghost list. In that one depth-tested pass, along a look ray
    /// through the chest into the wall, the chest is met first and writes
    /// the greater reverse-Z depth, both inside the near plane (depth at
    /// most 1), so the chest stays in front of its wall. Red check, run:
    /// putting back the near copy (`gap < 2.0` also pushed to the scene
    /// list) sends the walls there and the ghost-list assertion fails.
    #[test]
    fn a_chest_in_front_of_its_wall_stays_in_front() {
        let reg = shipped();
        let site = site_at(23.5, 13.02);
        let mut world = hecs::World::new();
        build_in(
            &mut world,
            &reg,
            &site,
            &[("wood_wall", 0.0, -2.0, 0), ("wood_wall", -2.0, 0.0, 1), ("wood_wall", 2.0, 0.0, 1), ("roof", 0.0, 0.0, 0), ("storage_chest", 0.0, -1.0, 0)],
        );
        let spin = 0.9;
        let rot = body_render_rot(false, DQuat::IDENTITY, DQuat::from_rotation_y(spin));
        let eye = site.to_body(Vec3::new(0.0, 1.7, 1.5));
        let render_off = -(rot * eye); // the eye at the render origin
        let bf = BodyFrame { body: "earth".into(), render_off, rot };
        let ghost_tf = Transform { position: Vec3::new(1.0, 0.0, 1.0), ..Transform::default() };
        let mut q = world.query::<(hecs::Entity, (&Structure, &Transform, &PlanetSite))>();
        let pieces: Vec<(String, Transform)> = q.iter().map(|(_e, (s, tf, _))| (s.blueprint_id.clone(), tf.clone())).collect();
        let items = pieces
            .iter()
            .map(|(_, tf)| Piece { tf: tf.clone(), scale: tf.scale, site: Some(&site), mesh: 0, material: 1, fade: 0.0, ghost: false, glass: false })
            .chain(std::iter::once(Piece { tf: ghost_tf.clone(), scale: Vec3::ONE, site: Some(&site), mesh: 0, material: 0, fade: 0.5, ghost: true, glass: false }));
        let drawn = route(items, Some(&bf), Vec3::ZERO);
        assert_eq!(drawn.celestial.len(), pieces.len(), "every site piece is in the celestial pass");
        assert!(drawn.home.is_empty());
        assert_eq!(drawn.ghost.len(), 1, "only the ghost goes to the scene pass");
        // A look ray from the eye through the chest's front face, near its
        // top, on into the north wall 0.2 m over the floor.
        let from = Vec3::new(0.0, 1.7, 1.5);
        let dir = Vec3::new(0.0, -1.0, -2.25).normalize();
        let hit = |id: &str| pieces.iter().filter(|(b, _)| b == id).filter_map(|(_, tf)| uses::ray_hits_box(from, dir, tf)).fold(f32::MAX, f32::min);
        let (chest, wall) = (hit("storage_chest"), hit("wood_wall"));
        assert!(chest < wall && wall < 10.0, "the chest ({chest} m) is in front of the wall ({wall} m)");
        let depth = |d: f32| humanity_terrain::celestial_projection::celestial_depth_at(d);
        assert!(depth(chest) > depth(wall) && depth(chest) <= 1.0, "one pass, nearer wins: {} vs {}", depth(chest), depth(wall));
    }
}

/// The planet walk stands on what was built (`built_floor_radius`, 2026-10-20).
#[cfg(test)]
#[path = "planet_floor_tests.rs"]
mod floor_tests;

#[cfg(test)]
mod body_rot_tests {
    use super::*;
    use humanity_ship::station::orbit;

    /// FROM THE SHIP, EARTH FACES IT WITH ITS EQUATOR (2026-10-21). Aboard the
    /// UHS Kintsugi (data/stations/home.ron: synchronous, equatorial, over
    /// -122.3) the point of Earth nearest the ship must be drawn at latitude 0,
    /// longitude -122.3, and Earth's north pole must point where the world's
    /// north does, turned into the hull's axes. Driven through the engine's
    /// own chain: the orbit (re-phased by the sun's azimuth, BUG-090), the
    /// LVLH attitude, the planet's spin from the clock, Earth's centre placed
    /// by `station::to_hull` (lib.rs "HULL FRAME, site 1"), the rotation the
    /// draws carry ([`body_model_rot`]), and the type-12 shader's own read of
    /// a fragment (`inv(model) * (fragment - centre)`, then
    /// `dir_to_latlon_deg`, the shader's lat/lon). Four dates (the sun's
    /// azimuth creeps a turn a year) and five hours. Off the station the
    /// rotation stays the plain spin.
    ///
    /// Seen red 2026-10-21 with the draws turned by the spin alone
    /// (`Quat::from_rotation_y(spin)`, lib.rs since v0.1225): "sun azimuth 0,
    /// hour 0: the point under the ship is drawn at latitude 90.000, longitude
    /// -18.435, not on the equator at -122.3": the north pole faced the ship
    /// (a longitude at the pole means nothing).
    #[test]
    fn from_the_ship_earth_shows_its_equator_under_the_ship_and_its_pole_to_the_north() {
        let def = humanity_ship::station::default_home();
        let day = humanity_systems::time::EARTH_DAY_S;
        let wrap = |d: f64| (d + 180.0).rem_euclid(360.0) - 180.0;
        for sun_az_deg in [0.0_f64, 93.0, 183.0, 271.0] {
            let sun_az = sun_az_deg.to_radians();
            let o = orbit::over_its_longitude(&def.orbit, sun_az);
            for hour in [0.0_f64, 6.0, 12.0, 20.15, 23.5] {
                let t = orbit::sim_seconds(hour * 3600.0, day);
                let (ship, vel) = orbit::propagate(&o, orbit::MU_EARTH, orbit::REAL_SECONDS_PER_DAY, t, day);
                let ship_rot = orbit::attitude(&def.attitude, ship, vel);
                let spin = humanity_core::dev_travel::planet_spin_from_time(hour, sun_az);
                // Earth's centre in the render frame, exactly as site 1 places it.
                let centre = humanity_ship::station::to_hull(true, ship_rot, DVec3::ZERO - ship);
                let m = body_model_rot(true, ship_rot, body_world_rot("earth", spin, t));
                // The fragment nearest the ship, read the way the type-12 shader reads it.
                let toward_ship = (-centre).normalize().as_vec3();
                let local = m.inverse() * toward_ship;
                let (lat, lon) = humanity_terrain::planet_heightmap::dir_to_latlon_deg(local);
                assert!(
                    lat.abs() < 0.01 && wrap(lon as f64 - -122.3).abs() < 0.01,
                    "sun azimuth {sun_az_deg}, hour {hour}: the point under the ship is drawn at latitude {lat:.3}, longitude {lon:.3}, not on the equator at -122.3"
                );
                let pole = m * Vec3::Y;
                let north = humanity_ship::station::to_hull(true, ship_rot, DVec3::Y).as_vec3();
                assert!(
                    (pole - north).length() < 1.0e-4,
                    "sun azimuth {sun_az_deg}, hour {hour}: Earth's north pole is drawn toward {pole:?}, the world's north is {north:?} in the hull's axes"
                );
                // Off the station the draws keep the world's axes: the plain spin.
                let off = body_model_rot(false, ship_rot, body_world_rot("earth", spin, t));
                let plain = glam::Quat::from_rotation_y(spin as f32);
                for v in [Vec3::X, Vec3::Y, Vec3::Z] {
                    assert!((off * v - plain * v).length() < 1.0e-5, "off the station the rotation is the spin");
                }
            }
        }
    }
    /// THE MOON KEEPS ONE FACE TO EARTH (2026-10-21, BUG-212's list). Every
    /// body used to be turned by Earth's spin, so the Moon showed a face that
    /// went round once a game day. Now it turns by its IAU rotation on the real
    /// clock that also places it (`body_world_rot`), whatever the game clock
    /// does to Earth. Every 6 hours for a lunar month from 2026-10-21, with the
    /// game hour set to something unrelated each time, the point of the Moon
    /// under Earth (its sub-Earth point, read through the Moon's draw rotation)
    /// stays within its optical libration of longitude 0, latitude 0: about 8
    /// degrees in longitude from its eccentric orbit and 7 in latitude from its
    /// tilted pole, both real, both coming out of the model unasked; its mean
    /// over the month sits on the prime meridian. Earth's own turn is the spin,
    /// unchanged (the BUG-211 test above drives it through the same function).
    ///
    /// Seen red 2026-10-21 with `body_world_rot` turning every body by Earth's
    /// spin (the old rule): "0 h in, game hour 0.0: the Moon turns latitude
    /// 0.3, longitude -99.7 toward Earth, not its near side: its face turns
    /// with Earth's day".
    #[test]
    fn the_moon_keeps_one_face_to_earth_whatever_the_hour() {
        let moon = humanity_core::cosmos::find_body("moon").expect("moon in sol.json");
        let earth = humanity_core::cosmos::find_body("earth").expect("earth in sol.json");
        let t0 = crate::engine::ipc::parse_sky_date("2026-10-21").flatten().expect("a date");
        let wrap = |d: f64| (d + 180.0).rem_euclid(360.0) - 180.0;
        let mut lon_sum = 0.0;
        let mut n = 0.0;
        for k in 0..=120 {
            let t = t0 + k as f64 * 6.0 * 3600.0;
            // A game hour that has nothing to do with the real clock.
            let hour = (k as f64 * 7.3).rem_euclid(24.0);
            let spin = humanity_core::dev_travel::planet_spin_from_time(hour, 1.1 + 0.017 * k as f64);
            let to_earth = ((humanity_core::cosmos::body_world_position_3d_au(earth, t)
                - humanity_core::cosmos::body_world_position_3d_au(moon, t))
                * humanity_core::cosmos::M_PER_AU)
                .normalize();
            let local = body_world_rot("moon", spin, t).inverse() * to_earth;
            let (lat, lon) = humanity_terrain::planet_heightmap::dir_to_latlon_deg_f64(local);
            let lon = wrap(lon);
            assert!(
                lon.abs() < 8.5 && lat.abs() < 7.5,
                "{} h in, game hour {hour:.1}: the Moon turns latitude {lat:.1}, longitude {lon:.1} toward Earth, not its near side: its face turns with Earth's day",
                k * 6
            );
            lon_sum += lon;
            n += 1.0;
        }
        let mean = lon_sum / n;
        assert!(mean.abs() < 1.5, "over the month the sub-Earth longitude averages {mean:.2}, not the prime meridian");
        // Earth's own turn is its spin, whatever the sim time.
        for spin in [0.0_f64, 1.0, 4.0] {
            let r = body_world_rot("earth", spin, t0 + 12_345.0);
            assert!((r * DVec3::X - DQuat::from_rotation_y(spin) * DVec3::X).length() < 1e-12, "Earth turns by its spin");
        }
    }
}

#[cfg(test)]
mod view_day_tests {
    use super::*;

    /// A sweep's view of the ground on another world names the day it is taken on, and the Sun is up
    /// there on that day (BUG-666): by the real date alone the Moon's view was black for half of each
    /// month. The date is read by the pin's own reader, and the place turned as `camera_request` does.
    ///
    /// Seen red 2026-12-22 with the view's date taken out ("names no day (showcase sky_date), so it is dark
    /// for half of each month") and with that day's own date ("the Sun stands -83 degrees up").
    #[test]
    fn a_view_of_another_worlds_ground_is_taken_by_day() {
        let text = std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/tests/visual/vantages.json")).unwrap();
        let all: serde_json::Value = serde_json::from_str(&text).unwrap();
        let mut seen = 0;
        for v in all["vantages"].as_array().unwrap() {
            let cam = &v["camera"];
            let (Some(body), Some(lat), Some(lon)) = (cam["body"].as_str(), cam["lat"].as_f64(), cam["lon"].as_f64()) else { continue };
            if body == "earth" {
                continue; // Earth's day is the game clock's, the view's own "time"
            }
            seen += 1;
            let id = &v["id"];
            let day = v["showcase"]["sky_date"].as_str().and_then(crate::engine::ipc::parse_sky_date).flatten();
            let t = day.unwrap_or_else(|| panic!("{id} names no day (showcase sky_date), so it is dark for half of each month"));
            let to_sun = -humanity_core::cosmos::body_world_position_3d_au(humanity_core::cosmos::find_body(body).unwrap(), t).normalize();
            let up = body_world_rot(body, 0.0, t) * humanity_terrain::planet_heightmap::latlon_to_dir(lat as f32, lon as f32).as_dvec3();
            let high = up.normalize().dot(to_sun).asin().to_degrees();
            assert!((15.0..75.0).contains(&high), "{id}: the Sun stands {high:.0} degrees up, too low to light the ground or too high to shade a crater");
        }
        assert!(seen > 0, "the Moon's view is still in the list");
    }

    /// The pin's words: a date is midnight UTC of that day, "auto" lets go, and anything else changes nothing.
    ///
    /// Seen red 2026-12-22 with days counted from J2000's midnight: "J2000 is that day's noon".
    #[test]
    fn a_sky_date_is_read_as_midnight_utc() {
        use crate::engine::ipc::parse_sky_date;
        assert_eq!(parse_sky_date("2000-01-01"), Some(Some(-43_200.0)), "J2000 is that day's noon");
        assert_eq!(parse_sky_date(" 2026-10-21 "), Some(Some(1_792_540_800.0 - 946_728_000.0)));
        assert_eq!(parse_sky_date("auto"), Some(None));
        for wrong in ["", "today", "2026-02-30", "2026-12", "10.2"] {
            assert_eq!(parse_sky_date(wrong), None, "{wrong:?}");
        }
    }
}

#[cfg(test)]
mod site_collision_tests {
    use super::*;
    use humanity_systems::construction::{placement, BlueprintRegistry, Structure};

    /// A BUILT WALL IS SOLID ON THE GROUND (2026-09-28). A site on Earth's
    /// equator with one wall standing north-south: a step east into it from
    /// the west is stopped short of the wall, in the site's own metres; a step
    /// that misses the wall, or a step taken far from any site, comes back
    /// exactly as it went in. Red check, run: returning `after` at the top of
    /// `collide_on_site` walks through the wall and fails the first assertion.
    #[test]
    fn a_wall_on_a_planet_site_stops_the_walk() {
        let reg = BlueprintRegistry::from_ron(include_bytes!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/blueprints/basic.ron"))).unwrap();
        let site = PlanetSite { body: "earth".into(), origin: DVec3::new(6.371e6, 0.0, 0.0) };
        let mut world = hecs::World::new();
        let bp = reg.get("wood_wall").unwrap();
        let tf = placement::placement_pose(bp, Vec3::ZERO, 1, &world, &reg, Some(&site));
        world.spawn((
            tf,
            Structure { blueprint_id: "wood_wall".into(), health: bp.health, max_health: bp.health, provides: bp.provides.clone(), uid: 0 },
            site.clone(),
        ));
        let eye_h = 1.7;
        let body = |x: f32, z: f32| site.to_body(Vec3::new(x, eye_h, z));

        let out = collide_on_site(&world, None, "earth", body(-2.0, 0.0), body(2.0, 0.0), eye_h);
        let local = site.to_local(out);
        assert!(local.x < -0.25, "stopped west of the wall, at {local}");
        assert!(local.z.abs() < 1e-3, "no sideways slide on a square hit: {local}");

        // Past the wall's end: nothing in the way, the anchor is untouched.
        let clear = body(2.0, 5.0);
        assert_eq!(collide_on_site(&world, None, "earth", body(-2.0, 5.0), clear, eye_h), clear);
        // Far from any site (3 km away): untouched.
        let far = body(3_000.0, 0.0);
        assert_eq!(collide_on_site(&world, None, "earth", body(2_990.0, 0.0), far, eye_h), far);
        // Another body's site is not this one.
        assert_eq!(collide_on_site(&world, None, "moon", body(-2.0, 0.0), body(2.0, 0.0), eye_h), body(2.0, 0.0));
    }
}

#[cfg(test)]
mod plot_line_tests {
    use super::*;
    use humanity_systems::construction::{placement, BlueprintRegistry};

    /// A FENCE ON YOUR OWN PLOT LINE (2026-11-13, the row houses' open green). A plot x 93.25..111.25,
    /// z 307.5..313 (a 5.5 m frontage: Row Street's r2, until it was deleted on 2026-12-11), so its
    /// north line is on a half metre and its back line on a quarter. A low fence aimed just past the north line, running east-west, is put
    /// on the metre grid at z 308, past the line, where the plot rule refuses it; it lands on 307.5.
    /// Turned north-south at x 111.4, it lands on the back line, 111.25. A fence 2.5 m inside, a
    /// foundation, and a wall on a plot whose lines are on whole metres stay where they are.
    ///
    /// Seen red (2026-11-13) with `onto_plot_line` returning the pose unchanged: "the fence aimed at
    /// the north line lands on it, not 308".
    #[test]
    fn a_wall_laid_along_your_own_plot_line_lands_on_it() {
        let reg = BlueprintRegistry::from_ron(include_bytes!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/blueprints/basic.ron"))).unwrap();
        let world = hecs::World::new();
        let (lo, hi) = ((93.25, 307.5), (111.25, 313.0));
        let fence = reg.get("low_fence").expect("the low fence is a blueprint");
        let pose = |id: &str, x: f32, z: f32, turns: u8| placement::placement_pose(reg.get(id).unwrap(), Vec3::new(x, 0.0, z), turns, &world, &reg, None);
        let p = pose("low_fence", 106.0, 307.6, 0);
        assert_eq!(p.position.z, 308.0, "the grid puts it past the line");
        assert_eq!(onto_plot_line(fence, p, lo, hi).position.z, 307.5, "the fence aimed at the north line lands on it, not 308");
        let q = onto_plot_line(fence, pose("low_fence", 111.4, 310.0, 1), lo, hi);
        assert_eq!((q.position.x, q.position.z), (111.25, 310.0), "turned north-south, it lands on the back line");
        assert_eq!(onto_plot_line(fence, pose("low_fence", 106.0, 309.9, 0), lo, hi).position.z, 310.0, "a fence 2.5 m inside stays");
        let f = pose("wood_foundation", 106.0, 307.6, 0);
        assert_eq!(onto_plot_line(reg.get("wood_foundation").unwrap(), f.clone(), lo, hi).position, f.position, "a foundation is no wall");
        let w = pose("privacy_fence", 30.0, 1.0, 0);
        assert_eq!(onto_plot_line(reg.get("privacy_fence").unwrap(), w.clone(), (0.0, 0.0), (55.0, 89.0)).position, w.position, "a whole-metre plot's wall a metre in stays");
    }
}
