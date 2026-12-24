//! `EngineState`, everything the native app keeps between frames (renderer, camera, ECS world,
//! GUI state, audio, planets, home meshes), plus the build editor's grab, hover and undo types.
//! Also the borrowed `SceneDrawLists` of one frame.
use glam::{Quat, Vec3};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;
use winit::window::Window;
use crate::assets::AssetManager;
use humanity_core::ecs::GameWorld;
use humanity_core::ecs::systems::SystemRunner;
use crate::gui::{GuiState};
use crate::gui::theme::Theme;
use humanity_core::hot_reload::HotReloadCoordinator;
use humanity_core::hot_reload::data_store::DataStore;
use crate::renderer::camera::{Camera, CameraController};
use crate::renderer::RenderObject;
use humanity_ship::ship_structure::ShipStructure;
use humanity_terrain::planet::PlanetDef;

/// One placed machine's world anchor for the plant pass (v0.863).
#[derive(Clone)]
pub(crate) struct GrowSpot {
    pub(crate) ty: String,
    pub(crate) id: String,
    pub(crate) pos: Vec3,
    pub(crate) yaw: f32,
    pub(crate) top_y: f32,
    pub(crate) size: (f32, f32, f32),
    /// Where its cups are, for a grow tower.
    pub(crate) helix: Option<crate::engine::grow_tower::Helix>,
}

/// Construction 3D drag state (v0.466): which editor room is grabbed + the world floor
/// plane and the offset from the room's min-corner to the grab hit point, so the room
/// tracks the cursor without jumping.
#[derive(Clone, Copy)]
pub(crate) struct ConstructionGrab {
    pub(crate) room_index: usize,
    pub(crate) floor_y: f32,
    pub(crate) offset_x: f32,
    pub(crate) offset_z: f32,
}

/// Which part of an opening gizmo is grabbed. (v0.469)
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum GizmoRole {
    Move,
    ResizeLeft,
    ResizeRight,
    ResizeBottom,
    ResizeTop,
}

/// Which build-mode gizmo the cursor is hovering (v0.569), so a gizmo reads idle -> hover ->
/// active (grabbed) by colour, like the menu header buttons. Computed each frame by
/// `compute_construction_hover` and consumed by the gizmo render.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum HoverGizmo {
    None,
    Corner(f32, f32),
    Opening(usize, usize),
    Char,
}

/// A draggable build-mode object (v0.593): a placed light (by index), a machine (by id), or a
/// structural piece (by index). Dragging its gizmo moves its X/Z on the floor, keeping its height.
#[derive(Clone, Debug)]
pub(crate) enum ObjectGrab {
    Light(usize),
    Machine(String),
    Structure(usize),
    RoadNode(u32),
    ConduitNode(String),
    Zone(String),
    /// A corridor DOOR-MOUTH handle (v0.790): index into `ship_structure.corridors`. Dragging
    /// slides the corridor's world `lat` along the wall (the axis ACROSS the run) -- the same
    /// field the Corridors panel's Lat DragValue edits.
    CorridorMouth(usize),
    /// A STRIP control-point handle (v0.790): `point` 0 is the strip's start (`pos`);
    /// 1.. index `path[point - 1]`. Dragging moves that point across the floor (y preserved).
    StripPoint { light: usize, point: usize },
    /// A light ROTATION ring (v0.790; any light kind + viewport-fixed rings v0.792): `axis`
    /// 0/1/2 = the X/Y/Z ring. Sweeping the cursor around the ring rotates the aim about
    /// that axis by the frame-to-frame angle delta. `prev_angle` carries last frame's cursor
    /// angle in the ring's plane (None until the first drag frame) -- state rides in the
    /// variant, like the opening grab's wall plane.
    LightAim { light: usize, axis: u8, prev_angle: Option<f32> },
    /// An in-world screen's handle (2026-11-06, docs/design/in-world-screens.md): an edge or a
    /// corner resizes its picture, the middle moves it along its own plane. The drag works in the
    /// screen's plane fixed at the grab, not on the floor (`engine::screens::edit`).
    Screen(Box<crate::engine::screens::edit::ScreenGrab>),
}

/// Construction opening-gizmo drag (v0.468, rebuilt v0.469): which room+opening is grabbed,
/// the captured wall-face plane (so the cursor projects onto the VERTICAL wall, giving u along
/// + v up), and the grab role. `room_index` indexes `gui_state.construction_rooms` (the editor
/// mirror). `opening_index` Some(i) drives `rooms[ri].openings[i]` (move + resize); None is a
/// legacy `WallSet.offsets` slide (back-compat, Move only).
#[derive(Clone, Copy)]
pub(crate) struct ConstructionGizmoGrab {
    pub(crate) room_index: usize,
    pub(crate) opening_index: Option<usize>,
    pub(crate) wall_index: usize,
    pub(crate) role: GizmoRole,
    pub(crate) snap_floor: bool,
    pub(crate) wall_start: Vec3,
    /// Unit vector along the wall (start -> end).
    pub(crate) u_hat: Vec3,
    /// Wall-face plane normal (horizontal) the pick ray intersects.
    pub(crate) n: Vec3,
    pub(crate) wall_len: f32,
    pub(crate) wall_height: f32,
    /// Legacy slide base (offset = u - base_t); only used when `opening_index` is None.
    pub(crate) base_t: f32,
    /// Opening extents captured at grab time (for resize anchoring).
    pub(crate) grab_u: f32,
    pub(crate) grab_v: f32,
    pub(crate) grab_w: f32,
    pub(crate) grab_h: f32,
}

/// The view's GPU (the headless sim runner, increment 4, 2026-11-15): what only a window and a
/// graphics device give. The windowed app makes it in `resumed` and hands it to
/// `EngineState::boot`; a headless run passes None and the simulation runs the same without it.
pub(crate) struct Gpu {
    pub(crate) window: Arc<Window>,
    /// The pages' GPU, and the 3D world's renderer once something needs it (engine/renderer_slot.rs).
    pub(crate) renderer: crate::engine::renderer_slot::RendererSlot,
    pub(crate) egui_state: egui_winit::State,
    pub(crate) egui_renderer: egui_wgpu::Renderer,
}

pub(crate) struct EngineState {
    /// Game audio (v0.960, first CC0 sounds): None when the machine has no
    /// audio device (headless rig, some VMs) - play sites skip gracefully.
    pub(crate) audio: Option<humanity_core::audio::AudioManager>,
    /// Data-driven sound catalog (data/sounds.toml, ids like
    /// "sfx.button_click" -> assets/audio paths).
    pub(crate) sound_catalog: humanity_core::audio::sounds::SoundCatalog,
    /// The last volumes pushed into the audio engine (master, music, sound effects, interface,
    /// notifications, ambience: `engine::sfx::wanted_volumes`), so the per-frame sync only touches
    /// kira when a slider actually moved.
    pub(crate) audio_volumes_applied: [f32; 6],
    /// The live music and the ship's hum (engine/music.rs, docs/design/music.md).
    pub(crate) music: crate::engine::music::MusicRuntime,
    /// The characters: the body library, each figure's state machine, the dev crowd
    /// (engine/animation.rs, docs/design/character-animation.md).
    pub(crate) animation: crate::engine::animation::AnimationRuntime,
    /// The interactions (character animation rung 2b, engine/interact.rs): the player's granted
    /// seat or bed, the red twins' switches, the interaction probe.
    pub(crate) interact: crate::engine::interact::InteractRuntime,
    /// One-shot guard for the tree-card atlas bake (v0.961): a FAILED bake
    /// must log once and stop, not re-parse 12 GLTFs every frame.
    pub(crate) tree_atlas_attempted: bool,
    /// When the failed near-tree models were last tried again, seconds since start (the reuse
    /// switch off retries them every few seconds: `near_tree_models::failed_model_retry_due`).
    pub(crate) near_tree_retry_s: f32,
    /// Ambient particle simulation (v0.966): drifting leaves near trees,
    /// space dust for motion reference in the void. CPU-ticked each frame,
    /// drawn by the renderer's particle post-pass.
    pub(crate) particle_system: crate::renderer::particles::ParticleSystem,
    /// The effect files, what starts each, and what is being played (engine/effects.rs).
    pub(crate) effects: crate::engine::effects::Effects,
    /// Every effect on a stand along the first street, in Developer mode (engine/effects_row.rs).
    pub(crate) effects_row: crate::engine::effects_row::EffectsRow,
    /// Last frame's ship_world_pos, for riding particles through
    /// floating-origin rebases (render space moves opposite the ship).
    pub(crate) prev_ship_world_pos: glam::DVec3,
    /// The aggregate PowerConsumer entity carrying every switched-on placed
    /// light's wattage (v0.967, homestead increment 5) - spawned lazily,
    /// draw updated each frame so flipping a light changes the power bill.
    pub(crate) house_light_consumer: Option<hecs::Entity>,
    /// Footstep stride meter (v0.968, audio increment 2): distance walked
    /// since the last step sound. Planet walking moves the frame-lock
    /// anchor (not the camera), home walking moves the camera - both
    /// deltas are measured against the prev_* twins below.
    pub(crate) stride_accum: f32,
    pub(crate) prev_stride_anchor: glam::DVec3,
    pub(crate) prev_stride_cam: glam::Vec3,
    /// Dev test-light COUNT from the showcase lights:N hook (clustering
    /// dev-aid). The grid REGENERATES around the camera every frame - render
    /// space rebases with the floating origin, so stored positions go stale
    /// within seconds (the lit-then-dark capture mystery). 0 in play.
    pub(crate) debug_test_light_count: usize,
    /// Test-light intensity (lights_intensity IPC field; default 3.0). The
    /// outdoor-attenuation suspect: interiors lit at 3.0, open ground may not.
    pub(crate) debug_test_light_intensity: f32,
    /// The window, the renderer and egui's window and painter: the view's GPU. None when the
    /// engine runs with no GPU (the headless sim runner, increment 4: `EngineState::boot(opts,
    /// None)`), where nothing GPU is created; the view reaches it through `gpu!(state)` /
    /// `gpu_ref!(state)` (lib.rs), and the step never does (tests/frame_split_lint.rs).
    pub(crate) gpu: Option<Gpu>,
    /// The world load's drawing skipped for want of a GPU (`world_load::drawing`), by name: what a
    /// headless run did not draw. Always empty in the windowed app.
    // reuse: not a reuse: a record of the drawing a world load skipped with no GPU, written once per
    // load and read by the headless report; nothing is served from it.
    pub(crate) gpu_dirty: Vec<&'static str>,
    pub(crate) camera: Camera,
    pub(crate) controller: CameraController,
    pub(crate) asset_manager: AssetManager,
    pub(crate) hot_reload: HotReloadCoordinator,
    /// The registries' files and their marks, for reading them again when one is saved
    /// (engine/registry_reload.rs, hot reload rung 1, 2026-12-11).
    pub(crate) registry_reload: crate::engine::registry_reload::RegistryReload,
    /// The home's saved files waiting to be read, and the last rebuild from them
    /// (engine/home_reload.rs, hot reload rung 3, 2026-12-12).
    pub(crate) home_reload: crate::engine::home_reload::HomeReload,
    pub(crate) game_world: GameWorld,
    pub(crate) system_runner: SystemRunner,
    pub(crate) data_store: DataStore,
    pub(crate) star_renderer: Option<crate::renderer::stars::StarRenderer>,
    /// Background star-sky prebuild (v0.865 boot speed): a thread spawned
    /// at startup loads the catalog + Milky Way glow and builds the whole
    /// StarRenderer while the user reads the chat screen; world entry then
    /// just receives it (or blocks briefly if they beat the thread).
    /// None once consumed - a later world entry (tier change) rebuilds
    /// synchronously as before.
    pub(crate) star_preload_rx: Option<std::sync::mpsc::Receiver<Option<crate::renderer::stars::StarRenderer>>>,
    /// Background planet-surface prebuild (2026-10-18 boot speed, the same
    /// arrangement as `star_preload_rx`): a thread spawned at startup reads
    /// every data/planets/<id>.ron, loads or synthesizes its elevation grid,
    /// loads its colour grid and bakes its surface texture
    /// (`net_route::bake_planet_defs`), with how long that took. The first
    /// world entry receives it and only installs and uploads
    /// (`net_route::install_planet_defs`). None once consumed, and set to
    /// None by any `reload_planet_defs` (a hot reload before world entry
    /// makes the prebuild stale), so a later entry bakes on the main thread
    /// as before.
    pub(crate) planet_defs_preload_rx: Option<
        std::sync::mpsc::Receiver<(Vec<crate::engine::net_route::PlanetDefBake>, std::time::Duration)>,
    >,
    /// When the 3D world is prepared and how far along it is: beside the pages after the first
    /// page frame, on Play, or before the pages (engine/world_prep.rs, 2026-11-20).
    pub(crate) world_prep: crate::engine::world_prep::WorldPrep,
    /// Streamed high-detail terrain tiles for EARTH (the downloadable
    /// terrain tier, ~460 m cells): region residency follows the camera,
    /// deep patches + the ground clamp sample it via tile_or_base. An
    /// empty/absent tile dir simply leaves the base grid in charge.
    pub(crate) terrain_tiles: humanity_terrain::terrain_tiles::TerrainTiles,
    /// The whole-Earth map packs in the world (rung 2): the published ground,
    /// tile residency, and the OSM districts standing on it.
    pub(crate) map_meshes: crate::engine::map_meshes::MapMeshState,
    /// Connected-ocean mask for EARTH (v0.876 real-water Stage 1):
    /// flips the chunked terrain to true bathymetry and gates the
    /// water-shell patches. None = the pre-v0.876 clamped sea sphere.
    pub(crate) ocean_mask: Option<humanity_terrain::ocean_mask::OceanMask>,
    /// Live Earth weather (v0.874): the background NASA GIBS fetcher
    /// delivers RG8 cloud-fraction grids here (cache first, then fresh
    /// every 30 min). None when the setting is off. Polled per frame;
    /// each grid is one queue.write_texture into the weather map.
    pub(crate) weather_rx: Option<std::sync::mpsc::Receiver<Vec<u8>>>,
    /// Latest uploaded live-weather grid (RG8, WEATHER_MAP_W x H), kept
    /// CPU-side so the god-ray pass can sample the overhead cloud cover
    /// (v0.897): thick real cloud masses BLOCK the sun, so the shafts
    /// fade out under an overcast instead of blasting through the deck.
    pub(crate) weather_grid: Option<Vec<u8>>,
    /// Orbital home station (v0.881, put on the game clock v0.1225): the
    /// homestead's Earth-centered position, propagated each frame from
    /// `data/stations/home.ron` against GameTime::elapsed_seconds.
    ///
    /// It used to be a hardcoded 400 km circle phased off wall-clock UTC,
    /// which meant the in-game clock could not move it: the operator's
    /// "it's turning the planet but I can't get it to affect the homestead".
    /// DVec3::ZERO until the first frame propagates it.
    pub(crate) station_world_pos: glam::DVec3,
    /// The station's ATTITUDE: body-to-world rotation, nadir-pointing by
    /// default. This is the field whose absence caused the frozen lighting.
    ///
    /// A station has no radial that turns on its own, so with no attitude the
    /// hull kept a fixed heading while it swept its orbit, and the sun sat at
    /// exactly the same angle on the deck forever. Orbital POSITION cannot
    /// help: the sun is 1 AU away, so a full geosynchronous circle moves the
    /// sun direction by 0.03 degrees. Under LVLH this quaternion turns once
    /// per orbit, which is what sweeps sunlight across the deck.
    ///
    /// The renderer consumes it by rotating the WORLD into the hull frame
    /// (see `station_to_hull` in lib.rs) rather than by rotating the hull's
    /// geometry, so home-local coordinates are untouched.
    pub(crate) station_world_rot: glam::DQuat,
    /// The station definition in force, from data. Held so the F11 panel can
    /// show and change it without re-reading the file every frame.
    pub(crate) station_def: humanity_ship::station::StationDef,
    /// True while the player frame RIDES the station: in its hull, or out
    /// beside it within the reach of the ship's own frame (2026-12-18,
    /// humanity_ship::station::ride). ship_world_pos is set to the station's
    /// position by absolute pose each frame and render space is the hull
    /// frame, so the camera's numbers are ship metres.
    pub(crate) station_ride: bool,
    /// One-shot: set at world load; the next frame snaps the player
    /// frame onto the station (the spawn room is aboard by definition).
    pub(crate) station_spawn_snap: bool,
    /// (station - ship frame) this frame, f32: the scene pass renders
    /// the whole home at this offset; ~zero while riding aboard.
    pub(crate) station_off: Vec3,
    /// The home's turn in render space this frame (`station::home_render_rot`): the identity
    /// riding, the ship's attitude off its frame. With `station_off` it is [`HomeFrame`].
    pub(crate) home_rot: Quat,
    /// Aboard flag for gating home-local physics (walls, floors,
    /// elevators): inside the ship's hull. False when the home is far away
    /// in orbit, and false out beside the ship too, where you still ride
    /// (`station_ride`) but the hull's walls, floors and gravity do not reach.
    pub(crate) aboard_station: bool,
    /// Where the celestial loop placed the locked body this frame (its
    /// render-space centre and orientation), for drawing the pieces built on
    /// it (2026-09-27, BUG-102; engine::planet_build). Set by `note_body`,
    /// taken by the structure draw later in the same frame.
    pub(crate) planet_body_frame: Option<crate::engine::planet_build::BodyFrame>,
    /// Drives, dampener rating and g-tolerance rows from `data/ship/flight.ron`.
    /// Loaded once at boot; degrades to empty (and therefore harmless) when the
    /// file is missing or malformed, so a typo cannot silently start hurting
    /// people.
    pub(crate) flight_data: humanity_systems::flight::FlightData,
    /// What the drive and the rotating sections are doing RIGHT NOW. The single
    /// source of the felt-gravity number every consequence reads.
    pub(crate) flight: humanity_systems::flight::FlightState,
    /// THIS frame's planet spin angle (v0.878.2): computed ONCE per
    /// frame at the top of RedrawRequested and read by every consumer
    /// (surface lock, frame-lock captures, render, camera requests).
    /// v0.878.0 computed it at each site; sites straddle the TimeSystem
    /// tick, so physics used the pre-tick hour and the render the
    /// post-tick hour - a one-tick ground offset (~0.7 m per frame,
    /// dt-jittered) that read as constant world flicker + swimming
    /// shorelines (operator report). One cached value, zero straddle.
    /// EARTH's turn: every other body turns by its own catalog rotation
    /// (`planet_build::body_world_rot`, 2026-10-21).
    pub(crate) current_spin: f64,
    /// THIS frame's clock (the headless sim runner's increment 3, 2026-11-15): the step the sim
    /// runs on (`dt`), the uncapped real step, the counters' true step, and the real clock every
    /// body but Earth is placed and turned by (`sim_epoch_s`, seconds since J2000, read once beside
    /// `current_spin` so a frame-lock capture and its ride agree to the bit). Advanced once a frame
    /// by engine/frame_clock.rs; the soak advances its own (engine/sim_home.rs).
    pub(crate) clock: crate::engine::frame_sim::FrameClock,
    /// True while the player is in the surface WALK band (< 10 km): edge-
    /// detects touchdown for the gear reset (v0.872 band split).
    pub(crate) surface_walk_band: bool,
    /// True while the co-rotate band OWNS translation (walk + atmospheric
    /// flight, < 100 km): gates the world-scale FTL integration. One frame
    /// stale by design (the frame-lock section runs after the fly
    /// integration each frame).
    pub(crate) surface_owns_translation: bool,
    /// Procedural surface parameters per sky body, loaded from
    /// `data/planets/<body_id>.ron` at world load (v0.763). Bodies
    /// without a def render as smooth LOD spheres with the coarse
    /// `solar_body_materials` below.
    pub(crate) planet_defs: std::collections::HashMap<String, PlanetDef>,
    /// Loaded real-elevation grids for defs whose `heightmap` field
    /// points at a data file (Earth ships one: NOAA ETOPO 2022 box-averaged
    /// to 0.05 degrees, 7200x3600 u16 samples, ~52 MB resident). Keyed by body id; a body
    /// absent here falls back to procedural noise, so a missing or
    /// corrupt grid degrades gracefully instead of blanking the planet.
    // Arc-wrapped (v0.930): background sky-sphere builds share these
    // grids with worker threads at zero copy cost.
    pub(crate) planet_heightmaps: std::collections::HashMap<String, std::sync::Arc<humanity_terrain::planet_heightmap::PlanetHeightmap>>,
    /// Loaded real surface-color grids for defs whose `albedo` field
    /// points at a data file (Earth ships one: NASA Blue Marble
    /// downsampled to 4096x2048, ~25 MB resident). Keyed by body id; a
    /// body absent here falls back to the elevation-band classifier,
    /// so a missing or corrupt grid degrades gracefully.
    pub(crate) planet_albedos: std::collections::HashMap<String, std::sync::Arc<humanity_terrain::planet_albedo::PlanetAlbedo>>,
    /// Cached sky-body meshes keyed by (body id, subdivision level).
    /// Bodies WITHOUT a procedural def share plain icosphere meshes
    /// under the reserved id "_flat". LOD switches therefore never
    /// regenerate a mesh that was already built this session; only a
    /// first visit to a (body, level) pair pays the build cost.
    // reuse: not a reuse that can go stale: a unit icosphere per subdivision level, a pure
    // function of its key.
    pub(crate) planet_mesh_cache: std::collections::HashMap<(String, u32), usize>,
    /// Background sky-sphere builds in flight (v0.930): key = (body, level),
    /// worker delivers the CPU mesh via the channel; frame thread uploads.
    pub(crate) sky_mesh_pending: std::collections::HashMap<(String, u32), std::sync::mpsc::Receiver<humanity_terrain::planet_surface::SurfaceMeshData>>,
    /// Chunked-LOD state per heightmap-bearing body (2026-07-11): the
    /// quadtree patch cache + detail noise that takes over from the
    /// uniform sphere when the planet's disc overflows the screen (the
    /// old ladder's level-8 rung). See terrain::planet_chunks for the
    /// full architecture (depth-cap math, culling, streaming, skirts).
    pub(crate) planet_chunk_states: std::collections::HashMap<String, humanity_terrain::planet_chunks::ChunkState>,
    /// Renderer mesh slots freed by patch LRU eviction, recycled via
    /// replace_mesh so the renderer's append-only mesh Vec stays
    /// bounded no matter how long a flight streams patches in and out.
    pub(crate) planet_patch_free_slots: Vec<usize>,
    /// Shared vertex-color material (shader type 12) for every
    /// procedural planet surface; per-face colors ride in the mesh.
    pub(crate) planet_surface_material: usize,
    /// Per-body TEXTURED surface materials (v0.811): planets shipping
    /// BOTH real grids (elevation + albedo -- Earth today) get their
    /// imagery baked (orbital-look grading applied per texel, see
    /// terrain::planet_surface::bake_albedo_rgba) and uploaded as a
    /// group-3 texture on a dedicated type-12 material whose params.w
    /// flags the shader's per-pixel path. base_color.xyz of these
    /// materials is REPURPOSED as the planet center in render space,
    /// rewritten every frame by the sky loop (the floating origin moves
    /// it); the shader needs the center because chunk-patch meshes are
    /// anchored at patch centers, not the planet center. Bodies absent
    /// here draw through `planet_surface_material` (per-face colors).
    pub(crate) planet_textured_materials: std::collections::HashMap<String, usize>,
    /// Per-body atmosphere-shell materials, created lazily from the
    /// def's atmosphere color. Keyed by (body id, scattering-mode flag)
    /// so flipping Settings > Graphics > "Scattering atmosphere" swaps
    /// between the analytic-scattering material (shader type 14) and the
    /// fresnel fallback (type 13) without touching the other variant --
    /// stale entries are ~100-byte uniform buffers, not worth evicting.
    pub(crate) planet_atmo_materials: std::collections::HashMap<(String, bool), usize>,
    /// Per-body cloud-deck materials (clouds increment 1, shader type
    /// 15), created lazily from the def's cloud_coverage. Keyed by
    /// (body id, quality tier 0/1/2) since increment 3: flipping
    /// Settings > Graphics > "Cloud quality" swaps materials without
    /// touching the other tiers (same pattern as the atmosphere map
    /// above); reload_planet_defs clears this map so RON tuning
    /// hot-reloads.
    pub(crate) planet_cloud_materials: std::collections::HashMap<(String, u8), usize>,
    /// Water-shell material per planet (v0.876, material type 16): its
    /// base_color.xyz is the planet center in render space, rewritten
    /// every frame like the textured-planet material above.
    pub(crate) planet_water_materials: std::collections::HashMap<String, usize>,
    /// World-space position of the Sun (Earth-centred coordinates).
    pub(crate) sun_world_pos: glam::DVec3,
    /// The Sun's material (type 17: its disc and corona, renderer/sun_disc.rs).
    pub(crate) sun_material: usize,
    /// Materials for the real solar-system bodies rendered around the
    /// home (v0.262.9, map sync increment B): [0]=rocky, [1]=gas
    /// giant, [2]=icy/dwarf, [3]=default grey. Picked by SolBody
    /// `body_type`. The Sun reuses `sun_material`.
    pub(crate) solar_body_materials: [usize; 8],
    /// Orbit paths for the FPS world (v0.262.20 — thin world-space
    /// lines, replacing the old too-thick tube meshes). Each entry
    /// is (PARENT-frame ellipse points in metres, parent_id);
    /// per frame they're offset to the parent's Earth-relative
    /// position and drawn as a single-edge LineList that is
    /// depth-occluded behind planets.
    /// (ellipse points in parent-frame metres as f64 -- f32 at this
    /// magnitude cancels against the offset, v0.791; parent body id, kind
    /// "planet"|"moon", body id) -- the Sky settings filter by kind at
    /// draw time; the body id anchors the direction-of-motion trail fade
    /// (v0.790) to the body's live position on its ring.
    /// reuse: site: the orbit rings, worked out again from the clock every second with the switch
    /// off (`world_load::orbit_paths_due`).
    pub(crate) solar_orbit_paths: Vec<(Vec<glam::DVec3>, String, String, String)>,
    /// When the orbit rings were last worked out (world entry, and the reuse switch's schedule:
    /// `world_load::refresh_orbit_paths`).
    pub(crate) solar_orbit_paths_at: Option<std::time::Instant>,
    /// Homestead floor meshes (mesh_idx, material_idx) per room.
    pub(crate) homestead_floors: Vec<(usize, usize)>,
    /// Placeholder world objects (mesh_idx, material_idx, world position) drawn
    /// alongside the homestead. Used for simple-shape stand-ins like the
    /// aeroponic tower cylinders + plant-marker spheres (v0.383).
    pub(crate) placeholder_objects: Vec<(usize, usize, Vec3)>,
    /// Home machine meshes, kept SEPARATE from `placeholder_objects` so the construction editor
    /// can rebuild JUST the machines on an edit (a move/add/remove) without touching towers,
    /// pipes, or the avatar. Built by load_world on entry + rebuild_machine_objects on edit;
    /// positions come from the tested `MachineHome::placements`. Drawn when not in the showroom.
    /// (v0.525, the live-edit preview that makes the build mode feel real.)
    pub(crate) machine_objects: Vec<(usize, usize, Vec3, f32)>,
    /// Photoscanned decoration plants (v0.909): (mesh, material, world
    /// pos, yaw deg, uniform scale, anchor) scattered from
    /// data/entities/decorations.ron at home build. The anchor is the world
    /// position of the machine it was scattered around, so a home moved to
    /// its plot carries its plants with it (engine/home_plot.rs).
    pub(crate) decoration_objects: Vec<(usize, usize, Vec3, f32, f32, Vec3)>,
    /// Crop model names that failed to load once - skipped on later rebuilds
    /// so ~114 modelless species never re-attempt a parse per growth tick.
    /// reuse: site: the garden's models found missing, forgotten on each full rebuild of the
    /// garden, which runs every 2 s with the switch off (`home_reuse::garden_full_rebuild_due`).
    pub(crate) hero_plant_missing: std::collections::HashSet<String>,
    /// True while the surface-locked player actually stands ON the ground
    /// (v0.996: radial height within a boot's reach of the rest height).
    /// Footsteps gate on this - jumping/thrusting through the air must be
    /// silent (operator: "as I'm jumping through the air it's still making
    /// the footstep noise").
    pub(crate) on_ground_planet: bool,
    /// Radial (vertical) velocity in the walk band, m/s, + = up (v0.1005
    /// real ballistics: gravity builds it during falls, thrust ramps it,
    /// landing zeroes it). Only meaningful while the surface branch owns
    /// translation inside the walk band; every other regime zeroes it.
    pub(crate) surface_vr: f64,
    /// Ground-reference pop filter memory (v0.1008): the previous frame's
    /// sampled ground direction + radius. When the player is essentially
    /// stationary, a multi-metre jump in the sample is detail-tile
    /// residency churn, not terrain - the clamp eases instead of popping.
    pub(crate) last_ground_dir: glam::DVec3,
    pub(crate) last_ground_r: f64,
    /// Eased LOD clearance (v0.1108.2). `walk_ground_radius` returns one of two
    /// clearances - 0.05 m standing on the DRAWN face, 2.5 m on the field-sample
    /// fallback - and it switches whenever the drawn depth briefly reads 0, the
    /// camera crosses the altitude gate, or the ocean mask is still loading.
    /// Applied raw that is a 2.45 m TELEPORT, which is the operator's "I kind of
    /// teleport up then fall", reported happening while standing perfectly
    /// still. A reference switch is never terrain, so unlike the ground-radius
    /// pop filter beside it this one eases ALWAYS, moving or not.
    pub(crate) last_clearance: f64,
    /// Parallel to `near_trees` (v0.995): true = this tree was NOT in the
    /// previous set - it dissolves in over ~a third of a second instead of
    /// blinking into existence (the operator's "trees blink into existence
    /// in front of me" report).
    pub(crate) near_tree_new: Vec<bool>,
    /// Session-seconds when the current near-tree set was computed - the
    /// shared clock for the new-tree fade-in.
    pub(crate) near_tree_born_s: f32,
    /// Textured MACHINE model materials, cached per model path (v0.993):
    /// shared across every instance of the same model and never mutated by
    /// the machine rebuild's slot-reuse path (update_material_typed on a
    /// shared textured material would repaint every sibling). Each with the Furniture detail
    /// divisor its picture was last drawn at (gui/furniture_detail.rs: 1 Full, 2 Simple, 0
    /// Boxes, which shrinks it to one pixel): a level change replaces the picture in place.
    /// reuse: site: a machine model's picture, uploaded again on every home rebuild with the switch
    /// off (`home_reuse::model_material_kept`).
    pub(crate) machine_model_materials: std::collections::HashMap<String, crate::engine::machine_models::ModelMaterial>,
    /// Mesh/material cache for decoration models so world reloads reuse
    /// GPU resources instead of re-appending them.
    /// reuse: world decorations' models, read once per run from files that do not change while it
    /// runs (the near-tree models and photoscans the same way, `engine::near_tree_models`): not a
    /// reuse that can go stale, so it stays (part A, 2026-11-13).
    pub(crate) decoration_mesh_cache: std::collections::HashMap<String, (usize, usize)>,
    /// Near-field REAL tree models on planet surfaces (v0.911): the
    /// planet-fixed vegetation stream re-enumerated around the camera
    /// so photoscanned conifers stand where the silhouette cards are.
    pub(crate) near_trees: Vec<humanity_terrain::planet_chunks::NearTree>,
    /// Planet-local camera position at the last near-tree recompute
    /// (recompute when the camera moves far enough).
    pub(crate) near_trees_center: glam::DVec3,
    /// Near-field GRASS strands (v0.1091): the planet-fixed strand stream
    /// harvested around the camera on a worker. This is a SUPERSET - which
    /// of these actually draw, and how tall, is re-derived from the live
    /// camera distance every frame by `chunks::grass_live_emerge`, which is
    /// what keeps the density ramp anchored on the player instead of on the
    /// last harvest (and therefore ringless).
    pub(crate) near_grass: Vec<humanity_terrain::planet_chunks::NearGrass>,
    /// Planet-local camera position at the last grass harvest.
    pub(crate) near_grass_center: glam::DVec3,
    /// Patch depth the last grass harvest placed its bases against - the
    /// drawn ground's own LOD. Re-harvest when the LOD under the camera
    /// changes, or the bases sit on the wrong mesh.
    pub(crate) near_grass_depth: u8,
    /// What the near-TREE harvest last ran from, for its gate
    /// (`humanity_terrain::near_tree_gate`): the drawn-terrain LOD it anchored
    /// to (v0.1097, the floating-trees fix: a depth change while standing
    /// still must re-harvest or bases stay on the previous mesh), the forest
    /// density (v0.1111: without it the models lag the cards by up to a walk),
    /// and its reach and cap from the two Settings sliders (2026-11-13: without
    /// them a slider move showed nothing until the player walked 12 m).
    pub(crate) near_tree_inputs: humanity_terrain::near_tree_gate::HarvestInputs,
    /// Session-seconds of the last grass harvest (the re-harvest rate limit).
    pub(crate) near_grass_at_s: f32,
    /// Scratch instance buffer for the per-frame grass upload, kept between
    /// frames so a 20k-element Vec is not reallocated 60 times a second.
    pub(crate) grass_instances: Vec<crate::renderer::mesh::GrassInstance>,
    /// Pick volumes for viewport machine SELECTION (v0.553): (id, world center, bounding radius)
    /// per placed machine. Rebuilt alongside machine_objects; the build-mode click ray-tests this
    /// to select a machine (its detail then shows on the right panel).
    pub(crate) machine_pick: Vec<(String, Vec3, f32)>,
    /// Machine world anchors for procedural PLANTS (v0.862/0.863), recorded by
    /// rebuild_machine_objects: catalog type + instance id + placement, so the
    /// plant pass can dress towers (helix) and beds/fields (footprint grid).
    pub(crate) grow_positions: Vec<GrowSpot>,
    /// Garden plant meshes (v0.862): merged world-space meshes, one draw each:
    /// (mesh_idx, mat_idx, the foot of the machine it grows on). A procedural
    /// mesh per planted tower or grow machine, plus one per machine and hero
    /// stage model (2026-09-26). The foot is what the build editor's cut-away
    /// hides it by (home_meshes `push_home_plants`, 2026-10-21). See
    /// rebuild_plant_meshes.
    pub(crate) plant_objects: Vec<(usize, usize, Vec3)>,
    /// Change signature of the last plant build; 0 forces a rebuild (hot reload).
    /// reuse: site: the garden's signature, zeroed for each full rebuild of the garden, which runs
    /// every 2 s with the switch off (`home_reuse::garden_full_rebuild_due`).
    pub(crate) plant_mesh_sig: u64,
    /// The garden's drawing between frames (2026-09-27): the plant pass's
    /// meshes, its worker thread and upload queue, and the grow enclosures
    /// (each mushroom rack's fruiting tent). See home_meshes.
    pub(crate) garden_draw: crate::engine::home_meshes::GardenDraw,
    /// The home's drawing between rebuilds (ship homes increment 7 review, 2026-10-21): the shell's
    /// spare mesh slots, the machine bodies' slots, the editor's cut-away as last drawn, and which
    /// doors are elevator landings. See home_meshes `HomeDraw`.
    pub(crate) home_draw: crate::engine::home_meshes::HomeDraw,
    /// Port pick volumes for viewport DRAG-TO-CONNECT (v0.625): (machine id, port index, the Port,
    /// world gizmo position) for every machine's derived ports. Only the SELECTED machine's ports
    /// render + are grab-able, but building all is cheap. Drag a port onto another machine to wire
    /// them. Rebuilt with `machine_pick`.
    pub(crate) port_pick: Vec<(String, usize, humanity_core::utilities::Port, Vec3)>,
    /// Static wall/perimeter collision segments for the home (v0.556): the player (= the camera)
    /// is pushed out of these in first person so you can no longer walk through walls. Rebuilt
    /// from the home_structure on every structural edit + on world load. Doors collide live.
    pub(crate) wall_colliders: Vec<humanity_ship::wall_collision::WallSegment>,
    /// The home's doors shut THIS FRAME, each from its sill to its head (the increment 7 follow-ups,
    /// 2026-10-21): refilled once a frame before the walk (`built_uses::refresh_shut_doors`), and
    /// read by the walk's sweep and by the hand's reach (`built_uses::reach_blockers`: E at a built
    /// piece, F's take-down), so a shut door stops both.
    pub(crate) shut_doors: Vec<humanity_ship::wall_collision::WallSegment>,
    /// One-shot SFX queue (v0.983): gameplay sites push (catalog id, fallback
    /// path) pairs; the audio stage plays each on its catalogue bus (`engine::sfx`, BUG-265: they
    /// all played on the sound-effects bus). Keeps action code free of audio borrows and gives
    /// every sound one catalog-driven play path.
    pub(crate) pending_sfx: Vec<(&'static str, &'static str)>,
    /// A notice's sound (engine/notify.rs), the same pairs: played on the notifications bus
    /// whatever file the person picked for it (`engine::sfx::NOTICE_BUS`).
    pub(crate) pending_notice_sfx: Vec<(&'static str, &'static str)>,
    /// Static SIGHT-blocking segments (v0.975): the collision spans with window apertures cut
    /// open, so nameplates/machine cards hide behind solid walls but stay visible through glass
    /// and doorways. Rebuilt alongside `wall_colliders`; live closed doors are appended per
    /// frame when the HUD blocker list is assembled.
    pub(crate) sight_colliders: Vec<humanity_ship::wall_collision::WallSegment>,
    /// Home machine CONNECTIONS as live colored cylinders (v0.530): (mesh, material, position,
    /// rotation, scale). Replaces the static routed pipes so connections appear immediately +
    /// follow rooms in the editor. Rebuilt with the machines; uses one cached unit cylinder mesh
    /// (`connection_cyl`) transformed per link + a material cached per kind (`connection_mats`),
    /// so a per-frame drag does not leak meshes.
    pub(crate) connection_objects: Vec<(usize, usize, Vec3, Quat, Vec3)>,
    pub(crate) connection_cyl: Option<usize>,
    pub(crate) connection_mats: std::collections::HashMap<String, usize>,
    /// The pipes' marker bands (2026-10-04): the merged band meshes, the mode they were built
    /// in, and the showcase pin. See engine::pipe_markers.
    pub(crate) pipe_markers: crate::engine::pipe_markers::PipeMarkerState,
    /// Conduit FLOW paths (v0.622, declutter v0.623): the routed polyline + the from/to machine ids
    /// for every connection. Only the connection(s) touching the SELECTED machine animate (RGB flow
    /// markers); the rest are just their static pipe -- so a busy home is not a sphere-soup. Rebuilt
    /// with `connection_objects`.
    pub(crate) connection_flow_paths: Vec<(Vec<Vec3>, String, String)>,
    /// Cached small sphere mesh for the flow markers.
    pub(crate) connection_flow_sphere: Option<usize>,
    /// Cached small sphere mesh (~0.05 r) for the central node of a machine PORT gizmo (v0.627) --
    /// the solid "node" the 4 in/out arrows radiate from. Created on first build-mode render.
    pub(crate) port_node_mesh: Option<usize>,
    /// Cached rail-car mesh + material (v0.637, M2b): a small box that animates along each rail edge
    /// in build mode so the rail line reads as ALIVE. Created on first render.
    pub(crate) rail_car_mesh: Option<usize>,
    pub(crate) rail_car_mat: Option<usize>,
    /// Cached mining-drone meshes + materials (v0.639): a small multi-part placeholder (body,
    /// nose, 4 rotor pods) shown DOCKED at the home's drone hangar whenever no drone is currently
    /// in flight (`gui_state.drone_active == false`), and hidden the instant one launches --
    /// undocking on Outbound, docking again on delivery. Built once on first render; each part's
    /// mesh/material index is reused every frame (see `render_drone_dock`). Real geometry, not a
    /// borrowed machine primitive, so it visually reads as "a drone", not "a box".
    pub(crate) drone_dock_meshes: Option<[usize; 3]>, // [body, nose, rotor_pod]
    pub(crate) drone_dock_mats: Option<[usize; 2]>, // [body/nose, rotor]
    /// Docking sequence state (v0.681.x): 1 = drone settled on the pad, 0 = away.
    /// Eases toward drone_active each frame so launch/return animate, never pop.
    pub(crate) drone_dock_anim: f32,
    /// Deployed-vehicle primitives (economy Phase 2 Stage 1, v0.677): one unit box +
    /// one unit wheel cylinder, scaled per vehicle from the kit registry's body
    /// proportions each frame — same build-once pattern as the drone dock above.
    pub(crate) vehicle_meshes: Option<[usize; 2]>, // [unit_box, wheel_cylinder]
    /// Blueprint structures render (v0.746, ladder rung 2): one unit box,
    /// scaled per Construction/Structure Transform each frame.
    pub(crate) structure_mesh: Option<usize>,
    /// [scaffold amber, wood, stone, metal] — picked by blueprint category.
    pub(crate) structure_mats: Option<[usize; 6]>,
    /// Stage 3 take-over (v0.690): the vehicle the player is DRIVING (camera
    /// glued to the cab, WASD steers the vehicle). Deliberately NOT the
    /// Controllable-transfer path -- moving Controllable off the player would
    /// make extract_world_save find no player and wipe the periodic save.
    pub(crate) driving_vehicle: Option<hecs::Entity>,
    /// Chase-cam target while a vehicle self-drives (Stage 3 follow mode).
    pub(crate) follow_vehicle: Option<hecs::Entity>,
    /// The vehicle the crosshair currently targets (within reach + look cone).
    pub(crate) targeted_vehicle: Option<hecs::Entity>,
    pub(crate) vehicle_mats: Option<[usize; 3]>, // [body paint, cabin glass, wheel rubber]
    /// Visible storage (src/engine/stock_piles.rs): the unit crate mesh, its
    /// [crate, gauge back, water] materials, and the crate layout cached
    /// against the stored volume it was built for.
    pub(crate) stock_pile_mesh: Option<[usize; 2]>, // [unit box, unit barrel]
    pub(crate) stock_pile_mats: Option<[usize; 6]>, // [crate, gauge back, water, burlap, cask, vessel gauge]
    /// reuse: site: the stock piles' layout, laid out every frame with the switch off
    /// (`home_reuse::stock_layout_kept`), and with it on kept only while the stored volume AND the
    /// home's edits match (an edit that moved a storage zone and kept the volume left the piles
    /// where it used to be).
    pub(crate) stock_pile_cache: (crate::engine::home_reuse::StockKey, Vec<(glam::Vec3, bool, usize)>),
    /// Animal in reach + look cone (v0.751): drives the "[E] collect" prompt.
    pub(crate) targeted_livestock: Option<hecs::Entity>,
    /// Another person a swing or an ability goes for before it (combat::faced_person).
    pub(crate) targeted_person: Option<hecs::Entity>,
    /// E pressed on a targeted animal; the frame bridge settles the collect.
    pub(crate) pending_livestock_harvest: Option<hecs::Entity>,
    /// Placeholder animal bodies: one lazy unit box + a material per tint.
    pub(crate) livestock_mesh: Option<usize>,
    pub(crate) livestock_mats: std::collections::HashMap<u64, usize>,
    /// The bodies of creatures made from parts (engine/creature_bodies.rs).
    pub(crate) creature_bodies: crate::engine::creature_bodies::CreatureBodies,
    /// What each of them did last, for what it calls (engine/creature_voices.rs).
    pub(crate) creature_voices: crate::engine::creature_voices::Voices,
    /// Rainbow emissive materials (v0.623) cycled along the SELECTED connection's flow markers, so
    /// the active line reads as highlighted/animated. Created once on the first rebuild.
    pub(crate) flow_rgb_mats: Vec<usize>,
    /// Door + window panels (v0.537): each opening's world placement + its current open fraction
    /// (0 closed, 1 open). Doors animate open on the player's approach by their data-driven style
    /// (systems::door_anim); windows are fixed glass. One cached unit-box mesh + a slab + a glass
    /// material, reused (scaled/rotated/animated per frame), so it never leaks.
    pub(crate) door_panels: Vec<(humanity_ship::door_panels::PanelPlacement, f32)>,
    /// Runtime "opened via its control panel" flag per door (v0.567), parallel to door_panels. A
    /// MANUAL door with this set opens; the player toggles it at the panel. Reset on rebuild.
    pub(crate) door_manual_open: Vec<bool>,
    /// Live LOCK STATE per door (v0.570): door_locks[i][j] is the runtime state of door i's lock j,
    /// parallel to door_panels[i].0.locks. The player unlocks/breaks locks at runtime; reset to the
    /// authored states on a structural rebuild (mirrors door_manual_open). A door is passable only
    /// when all of its locks are open.
    pub(crate) door_locks: Vec<Vec<humanity_ship::lock_types::LockState>>,
    /// Which way each door's panel swings and whether a hand opened it this time (character
    /// animation rung 2b's follow-up, `door_anim::Swing`), parallel to door_panels: a door a hand
    /// opens swings away from whoever opened it, at the push's pace.
    pub(crate) door_swing: Vec<humanity_systems::door_anim::Swing>,
    pub(crate) door_panel_mesh: Option<usize>,
    pub(crate) door_slab_mat: Option<usize>,
    pub(crate) door_glass_mat: Option<usize>,
    /// The panes of greenhouse doors, a material a glass (its wall material's id).
    pub(crate) door_pane_mats: std::collections::BTreeMap<u32, usize>,
    /// Energy/nanowall door materials (v0.554): glowing green (open) / red (locked) energy field
    /// + a metallic semi-transparent nanowall. All render in the transparent pass.
    pub(crate) door_energy_open_mat: Option<usize>,
    pub(crate) door_energy_locked_mat: Option<usize>,
    pub(crate) door_nanowall_mat: Option<usize>,
    /// The strip on the floor along the way you are guided: its box and its material (engine/guide.rs).
    pub(crate) guide_strip: Option<(usize, usize)>,
    /// The lamps over a door under attack: their box and material (engine/attacks.rs), and how much
    /// longer the ship's klaxon sounds, seconds.
    pub(crate) attack_lamp: Option<(usize, usize)>,
    /// The braces across a door and the plate on a broken one: their box and material (engine/attack_jobs.rs).
    pub(crate) attack_steel: Option<(usize, usize)>,
    /// How a guard gun looks (engine/attack_guns.rs).
    pub(crate) gun_look: Option<crate::engine::attack_guns::GunLook>,
    /// What drives attackers off, as this game shows it (engine/attack_scares.rs).
    pub(crate) scares_seen: crate::engine::attack_scares::Seen,
    /// How what is put out for attackers looks (engine/attack_gifts.rs).
    pub(crate) gifts_look: crate::engine::attack_gifts::Look,
    /// How their nests look (engine/attack_held.rs).
    pub(crate) nests_look: crate::engine::attack_held::Look,
    /// How what grows looks (engine/attack_growth.rs).
    pub(crate) growth_look: crate::engine::attack_growth::Look,
    /// The guard gun the person is at the controls of, and their own eye while the picture is its camera's.
    pub(crate) at_gun: Option<crate::engine::attack_guns::AtGun>,
    pub(crate) own_eye: Option<Box<crate::renderer::camera::Camera>>,
    /// What a server's attack has been told of this person (engine/attack_events.rs).
    pub(crate) attack_said: crate::engine::attack_events::Said,
    pub(crate) klaxon_s: f32,
    /// How the hits of this moment feel (engine/hit_feel.rs), and their sounds, each with how near it is.
    pub(crate) hit_feel: humanity_systems::hit_feel::Feel,
    pub(crate) pending_hit_sfx: Vec<humanity_systems::hit_feel::Heard>,
    /// Did the player swing this frame, and with something in their hand?
    pub(crate) swung: bool,
    pub(crate) swings_a_thing: bool,
    /// Accumulated time (s) driving the nanowall's shifting "water" shimmer. (v0.554)
    pub(crate) door_anim_time: f32,
    /// Index in `placeholder_objects` where the player avatar's parts begin (the avatar
    /// is added last in load_world). Lets the showroom render only the avatar + rebuild
    /// it on appearance change by truncating to this index. (v0.441)
    pub(crate) avatar_obj_start: usize,
    /// Podium floor position the avatar stands on (respawner center). (v0.441)
    pub(crate) avatar_base: Vec3,
    /// First-person spawn position to drop the player at when leaving the showroom.
    pub(crate) fps_spawn: Vec3,
    /// Loaded character-select showroom backdrops. (v0.441)
    pub(crate) showroom_backdrops: Vec<humanity_core::showroom::Backdrop>,
    /// The showroom ground disc (mesh, material), material rebuilt on backdrop change.
    pub(crate) showroom_ground: Option<(usize, usize)>,
    /// The showroom planet-body sphere mesh (v0.449): used instead of the flat disc when
    /// the backdrop is a body (Earth/Mars/Moon), so the avatar stands on a planet.
    pub(crate) showroom_body: Option<usize>,
    /// Last backdrop index the ground material was built for (usize::MAX = none yet).
    pub(crate) showroom_last_backdrop: usize,
    /// Cosmetic outfit catalog (data/cosmetics/cosmetics.csv). (v0.442)
    pub(crate) cosmetics: Vec<humanity_core::cosmetics::Cosmetic>,
    /// First-person position to return to when leaving the showroom (the spawn for the
    /// initial character-select, or where you were standing when you opened the mirror /
    /// wardrobe from the wetroom / bedroom). (v0.442)
    pub(crate) showroom_return_pos: Vec3,
    /// Tracks whether the OS cursor is currently freed (visible + ungrabbed), so the
    /// per-frame reconciliation only toggles grab on a real change. (v0.443)
    pub(crate) cursor_free: bool,
    /// Homestead walls mesh + material (legacy fibonacci ship path).
    pub(crate) homestead_walls: Option<(usize, usize)>,
    /// Per-material home walls (v0.552): (mesh, material, is_transparent) for each picked wall
    /// material, so each wall renders in its own color (the home-structure path).
    pub(crate) homestead_material_walls: Vec<(usize, usize, bool)>,
    /// The home's trim, one mesh + material per trim look (room finishes rung 1,
    /// docs/design/room-finishes.md: the skirting and crown in each room's material). (v0.453)
    pub(crate) homestead_trim: Vec<(usize, usize)>,
    /// Homestead window-glass mesh + material. (v0.453)
    pub(crate) homestead_windows: Option<(usize, usize)>,
    /// Homestead mirror / portal panel mesh + material. (v0.453)
    pub(crate) homestead_mirrors: Option<(usize, usize)>,
    /// Homestead ceiling mesh + material — drawn only when `gui_state.show_roof`. (v0.453)
    /// On the ship path (v0.754) this slot holds only the GLASS-roof zones' ceilings.
    pub(crate) homestead_ceiling: Option<(usize, usize)>,
    /// OPAQUE-roof zones' ceilings (v0.754, per-zone glass-or-steel roofs): their own slot,
    /// rendered with the opaque ceiling material and gated by `show_roof` exactly like the old
    /// single opaque roof. None when every zone's roof is glass (the shipped default).
    pub(crate) homestead_ceiling_opaque: Option<(usize, usize)>,
    /// True when the ceiling is a CLEAR/GLASS roof (v0.539): the renderer draws it in the
    /// transparent pass (you see the stars through it) instead of as an opaque ceiling. Set by
    /// apply_homestead_meshes from the HomeStructure's roof_material.
    pub(crate) homestead_ceiling_glass: bool,
    /// The glass roofs' GLAZING BARS (2026-11-14, `home_structure::glass_roof_frame`): opaque,
    /// drawn exactly when the glass roof is (first person, not build mode) and left out of the map's
    /// cut like every lid. None under opaque roofs.
    pub(crate) homestead_roof_frame: Option<(usize, usize)>,

    /// The live homestead layout (v0.455). Held so the construction editor can mutate it
    /// (per-wall kinds, heights) and regenerate the meshes without a restart.
    pub(crate) homestead_layout: Option<humanity_ship::fibonacci::HomesteadLayout>,
    /// Astral-projection construction camera (v0.464): true while the orbit cam is engaged
    /// for the editor, so we switch in/out exactly once (works for B AND the panel Close).
    pub(crate) construction_cam_active: bool,
    /// First-person position to return to when leaving the construction editor. (v0.464)
    pub(crate) construction_return_pos: Vec3,
    /// The structure rebuild the editor asks for as it opens is not an edit: it must not arm the
    /// autosave (engine/editor.rs `arms_autosave`). Set by `toggle_build_editor`, taken once a
    /// frame at the dirty-flag choke point (lib.rs).
    pub(crate) construction_entry_rebuild: bool,
    /// Last cursor position in physical pixels (top-left origin), for 3D picking. (v0.466)
    pub(crate) cursor_pos: (f32, f32),
    /// The room currently grabbed (left-drag) in the 3D astral editor. (v0.466)
    pub(crate) construction_grab: Option<ConstructionGrab>,
    /// Cached placement-ghost mesh for the held palette item (v0.529): (machine type, mesh idx,
    /// material idx). Rebuilt only when the held type changes, so the cursor-following ghost
    /// does not leak a fresh mesh every frame.
    pub(crate) construction_ghost: Option<(String, usize, usize)>,
    /// Held-STRUCTURE placement ghost (v0.583): (type_id ‖ yaw key, mesh idx, material idx).
    /// Rebuilt when the held type OR the placement yaw changes (the key encodes both), so the
    /// cursor-following structure preview is correct without leaking a mesh per frame.
    pub(crate) construction_structure_ghost: Option<(String, usize, usize)>,
    /// Teleporter re-fire cooldown in seconds (v0.584): set when the player jumps through a
    /// teleport pad; counts down each frame so standing on the destination pad doesn't ping-pong.
    pub(crate) teleport_cooldown: f32,
    /// ELEVATOR runtime state (v0.590), keyed by the zone's id and the elevator's own
    /// (`ship::lifts::LiftKey`, since the increment 7 follow-ups of 2026-10-21; list indexes before,
    /// which an edit shifted) (v0.754 -- every zone's elevators run): (the car's height over the shaft's base in
    /// metres, the target stop's height in metres, someone riding). Pure runtime -- not saved
    /// with the home; resynced each frame during play. Since ship homes increment 7 the stops
    /// are the storey floors the shaft spans (`ship::lifts::lifts`): anyone at any landing calls the
    /// car, and while riding Space goes up a stop and Shift down (`footing::elevator_tick`).
    pub(crate) elevator_state: crate::engine::footing::ElevatorCars,
    /// The trams' clock and what they are drawn with (engine/trams.rs).
    pub(crate) trams: crate::engine::trams::Trams,
    /// A rig draws what a closed room hides (engine/closed_rooms.rs).
    pub(crate) closed_rooms_off: bool,
    /// Cached unit-box mesh + material for the moving elevator CAR slab (v0.590), scaled + posed
    /// per elevator per frame so the moving floor never leaks a mesh.
    pub(crate) elevator_car_mesh: Option<usize>,
    pub(crate) elevator_car_mat: Option<usize>,
    /// Cached unit-box mesh + translucent material for the wall-drawing tool (v0.534): the corner
    /// node marker under the cursor and the preview wall from the pending start to the cursor.
    /// Lazy-created once and reused (scaled/rotated per frame) so the preview never leaks a mesh.
    pub(crate) wall_tool_mesh: Option<usize>,
    pub(crate) wall_tool_mat: Option<usize>,
    /// Corner-node editing (v0.541): the position of the wall corner currently grabbed by its
    /// gizmo (None = not dragging). Dragging moves EVERY wall endpoint at this position (shared
    /// corners move together), snapped to the grid / box edges / other corners. Plus the cached
    /// gizmo sphere mesh + its normal + highlighted materials.
    pub(crate) construction_node_grab: Option<(f32, f32)>,
    pub(crate) construction_node_mesh: Option<usize>,
    pub(crate) construction_node_mat: Option<usize>,
    pub(crate) construction_node_mat_hot: Option<usize>,
    /// A grabbed OBJECT (light / machine / structure) being dragged across the floor (v0.593):
    /// drag moves its X/Z, keeping its Y (height). Armed by the pick fns, moved per frame by
    /// apply_object_drag past the tap-vs-drag threshold, cleared on release. Walls keep their own
    /// corner-orb drag; this is for the other object types the operator wanted movable.
    pub(crate) construction_object_grab: Option<ObjectGrab>,
    /// Viewport DRAG-TO-CONNECT (v0.625): the machine port currently being dragged to make a wire --
    /// (source machine id, utility, port direction, world start point). While Some, a rubber-band
    /// line follows the cursor; releasing over a machine that has a compatible (same-utility) port
    /// creates the connection. None when no port drag is in flight.
    pub(crate) construction_port_drag: Option<(String, humanity_core::utilities::Utility, humanity_core::utilities::PortDir, Vec3)>,
    /// Alignment-snap guides (v0.613): while dragging an object, if its X (or Z) lines up with
    /// another object's, the drag snaps to it and we stash the snapped coord here so the overlay can
    /// draw a guide line along that axis. None = no snap this frame. Cleared when no drag is active.
    pub(crate) construction_snap_x: Option<f32>,
    pub(crate) construction_snap_z: Option<f32>,
    /// Placed-LIGHT gizmo (v0.572): a cached DIAMOND (octahedron) centre-marker mesh + an emissive
    /// material, drawn at each placed light in build mode (the range "sphere" is RGB line circles).
    pub(crate) construction_light_mesh: Option<usize>,
    pub(crate) construction_light_mat: Option<usize>,
    /// Corridor DOOR-MOUTH handle material (v0.790): accent-toned emissive, cached once (the
    /// mesh is the shared light-gizmo octahedron). Materials are append-only in the renderer,
    /// so a theme accent edit re-tints on the next launch, like the other cached gizmo mats.
    pub(crate) construction_corridor_mouth_mat: Option<usize>,
    /// PHYSICAL light fixtures (v0.780, operator: "none of the lights have
    /// physical bulbs, they're all just empty points"). Cached UNIT meshes
    /// scaled per light every frame: a sphere (bulb), a thin panel box, and
    /// a unit tube along X (spot snout + straight strip bar). Play mode AND
    /// build mode -- the fixture is the real in-world look.
    pub(crate) light_fixture_sphere: Option<usize>,
    pub(crate) light_fixture_panel: Option<usize>,
    pub(crate) light_fixture_tube: Option<usize>,
    /// Emissive fixture materials keyed by quantized light color (ON), plus
    /// one shared dark material for OFF fixtures. Materials are append-only
    /// in the renderer, so cache per color instead of re-adding per frame.
    pub(crate) light_fixture_mats: std::collections::HashMap<[u8; 3], usize>,
    pub(crate) light_fixture_mat_off: Option<usize>,
    /// STRIP tube meshes (v0.781), keyed by (zone index, light index) ->
    /// (renderer mesh index, path hash). A strip's tube is world-space
    /// geometry built from its control path; rebuilt via replace_mesh only
    /// when the quantized path/subdivision hash changes (never per frame).
    pub(crate) light_strip_meshes: std::collections::HashMap<(usize, usize), (usize, u64)>,
    /// Wall-SELECT gizmo material (v0.573): a RED sphere at each wall's bottom-middle so you can
    /// click the wall (surface or orb) to select it; the SELECTED wall's orb uses the RGB hot mat.
    pub(crate) construction_wall_mat: Option<usize>,
    /// Build-mode gizmo HOVER material (v0.569): a brightened idle colour shown on the gizmo the
    /// cursor is over (idle -> hover -> active, like the header buttons).
    pub(crate) construction_node_mat_hover: Option<usize>,
    /// Build-mode player avatar (v0.557): whether its pyramid gizmo is grabbed, plus its cached
    /// body box / pyramid-gizmo meshes + material.
    pub(crate) construction_char_grab: bool,
    pub(crate) construction_char_mesh: Option<usize>,
    pub(crate) construction_char_pyramid_mesh: Option<usize>,
    pub(crate) construction_char_mat: Option<usize>,
    /// Door/window OPENING editing (v0.546): the (wall index, opening index) of the opening whose
    /// gizmo is grabbed -- dragging slides it ALONG its wall (updates `at`). A visually distinct
    /// cube gizmo (vs the corner spheres) + its cached mesh/material.
    pub(crate) construction_opening_grab: Option<(usize, usize)>,
    /// Opening RESIZE-handle grab (v0.578): (wall, opening, edge) where edge 0=left 1=right 2=top
    /// 3=bottom. Dragging a left/right handle changes width+at; top/bottom changes height+sill.
    pub(crate) construction_opening_resize: Option<(usize, usize, u8)>,
    pub(crate) construction_opening_mesh: Option<usize>,
    pub(crate) construction_opening_mat: Option<usize>,
    /// Cursor pixel position when a corner/opening gizmo was first pressed (v0.549). While this is
    /// Some, the press has NOT moved past the drag threshold yet -- so a release here is a CLICK
    /// (select + show on the right panel), not a move. It clears to None once the cursor moves past
    /// the threshold, which is what arms the actual drag (so click-and-HOLD moves, a tap selects).
    pub(crate) construction_grab_press: Option<(f32, f32)>,
    /// The door/window slide-gizmo handle currently grabbed in the 3D editor. (v0.468)
    pub(crate) construction_gizmo_grab: Option<ConstructionGizmoGrab>,
    /// Cached (mesh, material) for the gizmo MOVE handle marker, built once. (v0.468)
    pub(crate) construction_gizmo_handle: Option<(usize, usize)>,
    /// Cached (mesh, material) for the gizmo RESIZE handle markers (warning-tinted). (v0.469)
    pub(crate) construction_gizmo_resize_handle: Option<(usize, usize)>,
    /// Cached (mesh, material) for the selected-room highlight quad, built once. (v0.466)
    pub(crate) construction_hilite: Option<(usize, usize)>,
    // ── Multiplayer co-presence (v0.472) ──
    /// Processes inbound game messages + interpolates remote players. Reuses the authenticated
    /// chat WebSocket (`gui_state.ws_client`) -- no second socket, no second auth.
    pub(crate) net_sync: crate::net::sync::NetSyncSystem,
    /// True once we have sent `game_join` for this world session (cleared on leave/disconnect).
    pub(crate) game_joined: bool,
    /// True once this join's `game_welcome` has been applied (engine/home_plot.rs): our home
    /// stands on the plot the relay gave us. Positions are only sent after it, so nobody sees us
    /// at the default plot's door for the moment before the welcome arrives (increment 1b).
    pub(crate) game_welcomed: bool,
    /// The server (`GuiState::active_server_key`) we refused to join: its ship is not ours, it
    /// has none, or our home does not fit the plot it gave us (engine/home_plot.rs). The join
    /// gate skips it until a fresh connection to it, a switch to another server and back, or a
    /// fresh world load (`home_plot::follow_server`, world_load).
    pub(crate) copresence_refused: Option<String>,
    /// The server whose welcome last put us where it holds us (engine/home_plot.rs). A welcome
    /// from any other server, or the first one since the world loaded (world_load clears it),
    /// is an ARRIVAL: the player stands where that relay holds them. A later welcome from the
    /// same server is a reconnect: the player keeps walking where they are.
    pub(crate) home_arrived_on: Option<String>,
    /// The server the co-presence block talked to last frame (`home_plot::follow_server`): a
    /// change while joined is a switch, and the game leaves the shared world on the old one.
    pub(crate) copresence_server: String,
    /// The plot the last world load or change of save built the home on (ship homes increment 2;
    /// since increment 6 the live save's own, `save_slot::home_for`, else the ship's default plot
    /// of its kind), and
    /// what the last applied welcome did with the home ("stay", "move" or "guest"), for the rig's
    /// probe (engine/ipc.rs): a returning player's welcome should only confirm the plot.
    pub(crate) boot_plot: Option<String>,
    pub(crate) last_welcome: Option<&'static str>,
    /// The last applied welcome's own word on whether the relay found the player still in the
    /// world (`rejoin`: a reconnect inside its grace), for the probe: verify-copresence's guest
    /// leg proves its dropped connection came back inside the grace (the increment 2 review).
    pub(crate) last_welcome_rejoin: Option<bool>,
    /// Throttle for outbound position updates (send ~15/sec).
    pub(crate) game_pos_timer: f32,
    /// Cached (body_mesh, head_mesh, material) for the remote-player avatar marker, built once.
    pub(crate) remote_avatar: Option<(usize, usize, usize)>,
    /// Other players' head and hair materials, by look colours
    /// (`net_route::look_material_key`), made once each (2026-09-29).
    pub(crate) remote_look_materials: std::collections::HashMap<[u8; 6], (usize, usize)>,
    /// Cached (body_mesh, head_mesh, material) for crew NPC markers (chore AI, v0.663), built once.
    pub(crate) remote_npc_avatar: Option<(usize, usize, usize)>,
    /// Solar system hologram bodies (mesh_idx, material_idx, local_position, name).
    pub(crate) hologram_objects: Vec<(usize, usize, Vec3, String)>,
    /// Hologram orbit rings (mesh_idx, material_idx).
    pub(crate) hologram_orbits: Vec<(usize, usize)>,
    /// Hologram pin markers (mesh_idx, material_idx, local_position, name).
    pub(crate) hologram_pins: Vec<(usize, usize, Vec3, String)>,
    /// Currently targeted hologram planet (name, if crosshair is on a pin).
    pub(crate) targeted_planet: Option<String>,
    /// Hologram room center (from data-driven layout).
    pub(crate) hologram_room_center: Vec3,
    /// Room lights currently lit (point or spot, see `RoomLight`).
    pub(crate) room_lights: Vec<crate::renderer::light::RoomLight>,
    /// Sealed homestead volume AABB (min, max), encompassing all rooms — the
    /// survival environment context: inside = good air, heated, outside =
    /// vacuum/cold. None until the homestead generates.
    pub(crate) homestead_bounds: Option<(Vec3, Vec3)>,
    /// Whose air each place breathes (ship homes increment 4, crates/humanity-ship/src/ship_space.rs): this
    /// player's own home box and the ship's shared spaces, refreshed with the meshes. The survival
    /// context reads it; `homestead_bounds` stays the box around every room (the hull top).
    pub(crate) ship_air: humanity_ship::ship_space::AirSpaces,
    /// The ship's box, where "aboard" ends (increment 4, `ShipStructure::aboard_bounds`),
    /// refreshed with the meshes. None until the ship assembles.
    pub(crate) aboard_bounds: Option<humanity_ship::ship_space::Aabb>,
    /// The ship generator's zone view: its loaded shell, its built patches and what the last frame
    /// did (engine/zone_view.rs).
    pub(crate) zone_view: crate::engine::zone_view::ZoneViewState,
    /// The game's half of the relay's speed check (engine/move_check.rs).
    pub(crate) moves: crate::engine::move_check::ClientMoves,
    /// The Maps page's world layer: its textures and when it last rendered (engine/map_view.rs).
    pub(crate) map_view: crate::engine::map_view::MapViewGpu,
    /// The pieces the server keeps: ranks, each frame's seq, builds waiting for an answer (engine/shared_build.rs).
    pub(crate) shared_build: crate::engine::shared_build::SharedBuild,
    /// The packs left where the player fell: this frame's body frames, the mesh and the
    /// materials they are drawn with (engine/death_pack.rs, 2026-10-04).
    pub(crate) death_packs: crate::engine::death_pack::PackEngine,
    /// The key that puts a thing down, and what was put down last (engine/giving.rs, 2026-12-23).
    pub(crate) giving: crate::engine::giving::Giving,
    /// Live screenshot command counter (v0.639): monotonic per session, names
    /// `debug/screenshot_N.png` so repeated requests never collide.
    pub(crate) screenshot_counter: u32,
    /// Ship world position (GEO orbit coordinates).
    pub(crate) ship_world_pos: glam::DVec3,
    /// Dev travel home stash (v0.791.x): (ship_world_pos, camera position,
    /// yaw, pitch) captured on the FIRST teleport / FTL departure, so the
    /// Dev page's "Return home" restores the exact pre-travel viewpoint.
    /// None = at home (never traveled, or already returned).
    pub(crate) cheat_travel_home: Option<(glam::DVec3, Vec3, f32, f32)>,
    /// Travel STEPPED OUT of the shared world (v0.801): set when engaging
    /// travel flipped copresence_solo (admin moderation path); Return home
    /// clears solo again so the avatar rejoins. Launcher-chosen solo is
    /// deliberately NOT cleared by returning home.
    pub(crate) cheat_travel_stepped_out: bool,
    /// Frame-lock (v0.819): while Some(body_id), each frame moves the local
    /// scene to ride that body's rotating + orbiting frame, so its surface
    /// holds still relative to the viewer instead of the planet's ~64 km/s
    /// surface spin (and any orbital drift) sweeping it past. Set by the
    /// dev Travel teleport + `camera_request`; cleared by Return home.
    /// `frame_lock_anchor` is the camera's position in the body's UNROTATED
    /// local frame; `frame_lock_last_rot` tracks the body's turn for the view
    /// co-rotation. See `dev_travel::frame_lock_*`.
    pub(crate) frame_lock_body: Option<String>,
    /// PROBE HOLD (environment program increment 2, operator suggestion:
    /// "set yourself up to be at a static altitude over a static point").
    /// A scripted camera_request park pins (camera.position, yaw, pitch)
    /// here; the main loop re-asserts them every frame and halts the
    /// controller, so gravity/buoyancy cannot drag a parked probe off
    /// its altitude during a long capture settle (the wedge artifact of
    /// 2026-08-18 and every "high eye fell to the sea" incident were
    /// this drift). The frame-lock ride still moves the FRAME - the pin
    /// is the local offset inside it, so the ground does not slide.
    /// Cleared by any real movement input or the next camera_request.
    /// (pinned position, when it was parked: `clock.elapsed_s`, the step's clock, since the
    /// headless sim runner's increment 5, 2026-11-20). POSITION ONLY, with a grace
    /// period: for the first PROBE_HOLD_GRACE seconds after a park the
    /// pin TRACKS the camera instead of restoring it, because the park
    /// triggers surface-mode/basis transitions that legitimately rebase
    /// camera.position and yaw/pitch a few frames later - restoring
    /// pre-rebase values into the post-rebase frame aimed ocean probes
    /// at the sky (2026-08-21). Aim is never pinned. After the grace
    /// the position freezes; gravity drift during the grace is
    /// centimetres, the drift the pin stops is metres per settle.
    pub(crate) probe_hold: Option<(glam::Vec3, f64)>,
    /// The movement keys a rig holds and when, on the step's clock, they are let go
    /// (engine/rig_walk.rs, the `hold` verb). A field, not a process-wide static, since the
    /// headless sim runner's increment 5 (2026-11-20): several engines run in one process (the lib
    /// tests, a soak's threads), and one engine's frame must never let go of another's keys.
    pub(crate) rig_hold: Option<crate::engine::rig_walk::RigHold>,
    /// A `{"station":"home"}` camera park waiting to write its camera_done
    /// (BUG-132, 2026-10-03). The verb places the camera at once; this holds
    /// the report until the station block has ridden the camera through the
    /// clock change the request asked for, then `engine::ipc::
    /// advance_station_park` reads where the camera actually is and writes
    /// that. A new camera request drops a pending one.
    pub(crate) station_park: Option<crate::engine::ipc::StationPark>,
    /// The frame's draw lists' memory, kept between frames (`DrawBufs`).
    pub(crate) draw_bufs: DrawBufs,
    /// Rig descent rate (m/s) applied to the probe hold's pinned position
    /// each frame, straight down the local radial (v0.1245). Reproduces
    /// SUSTAINED flight on a parked rig - the state that paints the map's
    /// radial EMA smear (teleports spike the delta for one frame, which the
    /// teleport guard eats; flight is a continuous epipolar displacement no
    /// prior vantage could produce). Set via camera_request {"descend_mps":N},
    /// cleared by movement input along with the hold itself.
    pub(crate) probe_descend_mps: f32,
    /// The cloud shell's uniform state this frame, pre-serialized as JSON
    /// (environment program increment 10): everything the CPU reference
    /// march (renderer::cloud_reference) needs to re-march the EXACT scene
    /// a screenshot captured - seed, coverage, pins, slab bounds, shell
    /// transform. Refreshed at the cloud material fill site each frame; the
    /// screenshot rig appends camera + sun + clock and writes
    /// debug/cloud_ref_dump.json beside every capture.
    pub(crate) cloud_ref_frame: Option<String>,
    /// The temporal cloud map's frozen params with HYSTERESIS (Wave D
    /// fix 2 + 12c): the anchor direction in the planet's local frame
    /// plus theta_max (the map extent's angular radius, radians).
    /// Re-anchored only when the ideal anchor drifts > ~0.02 rad or the
    /// ideal extent drifts > 2 deg - never oscillating at a boundary the
    /// way the first cut's stateless in-shader snap did. Every re-anchor
    /// orders a one-frame history resample through the old mapping.
    pub(crate) cloud_map_anchor: Option<(glam::Vec3, f32)>,
    /// How many times the cloud map has re-anchored this session. A high
    /// RATE is the re-anchor thrash that makes the sky regenerate while
    /// flying; see the re-anchor test in lib.rs.
    pub(crate) cloud_map_reanchors: u32,
    /// Where the current weather system SITS, as a planet-local unit direction,
    /// plus the condition it was placed for (v0.1329). Re-anchored only when the
    /// condition CHANGES, so a storm stays where it appeared instead of following
    /// the player. Before this the weather had no position at all, which is the
    /// root of BUG-080.
    pub(crate) weather_anchor: Option<(glam::Vec3, humanity_systems::weather::WeatherCondition)>,
    /// Which extent regime the frozen params came from (12c): 0 = unset,
    /// 1 = above the deck (nadir anchor, shell-disc extent), 2 = inside
    /// the slab (zenith, full sphere), 3 = under the deck (zenith,
    /// 115 deg). Carries the slab-boundary hysteresis band.
    pub(crate) cloud_map_regime: u8,
    /// Previous frame's camera position in the cloud planet's LOCAL frame
    /// (slice B translation reprojection). The cloud field lives in the
    /// planet-local frame (position AND spin), so this is the only
    /// baseline whose delta equals the content-relative camera motion -
    /// the world-frame relative position slides at orbital speed even for
    /// a parked camera (measured 1.3-2.1 km/frame) and smears the map.
    /// f64 (v0.1238): after a real flight the camera sits at ~3.6e7 m in the
    /// ship-local frame (no floating-origin rebase), where one f32 ulp is 4 m.
    /// The per-frame DELTA of this baseline is centimeters, so an f32 chain
    /// quantized it to an axis-aligned 4 m lattice - the operator's cardinal
    /// starburst at the feet. The subtraction and rotation stay f64; only the
    /// final small delta is cast down.
    pub(crate) cloud_prev_cam_local: Option<glam::DVec3>,
    /// Previous frame's planet rotation into render space (the spin, and
    /// aboard the hull frame: lib.rs `rot_d`) - pairs with
    /// cloud_prev_cam_local so the resolve's spin-aware reprojection
    /// (v0.1251) can split content rotation from camera translation
    /// exactly, both in f64. It was the spin angle alone until 2026-10-21,
    /// so aboard the synchronous station, where the hull's turn cancels the
    /// spin in the render frame, the clouds were reprojected as if turning.
    pub(crate) cloud_prev_rot: Option<glam::DQuat>,
    /// Dev/showcase pin for the ocean sea state (None = follow the game
    /// weather's wind). Set via showcase_request {"sea":"0.8"|"auto"}.
    pub(crate) sea_state_override: Option<f32>,
    /// Dev/showcase pin for the wind speed the VEGETATION sees, m/s (None =
    /// follow the game weather). Set via showcase_request {"wind":"0"|"auto"}.
    /// Applied at the single publish site in lib.rs through
    /// `ipc::published_foliage_wind`, so the near-tree sway and the grass sway
    /// are pinned by the same value. The ocean, clouds and HUD keep reading the
    /// simulated wind - this is the rig's sway input, not a weather override.
    pub(crate) foliage_wind_override: Option<f32>,
    /// Dev/showcase lens, vertical degrees (None = the Settings fov). Set via
    /// showcase_request {"fov":"45"|"auto"} (the clip maker's lens). Held
    /// here, not just written to the camera, because applying the Settings
    /// (lib.rs, settings_dirty) rewrites the camera's fov, and a config save
    /// one frame after the pin reset a clip to 90 degrees (2026-10-04).
    /// Both read it through `ipc::effective_fov`.
    pub(crate) fov_pin: Option<f32>,
    /// Dev/showcase pin for the CELESTIAL-pass animation clock in seconds
    /// (None = live, app-start-relative). Set via showcase_request
    /// {"anim_clock":"300"|"auto"}; consumed at the single
    /// `render_celestial_onto` call in lib.rs, which stamps it into both the
    /// colour and the shadow camera buffers at `sun_color.w`.
    ///
    /// Exists because the foliage sway is a sine of that clock with a
    /// wind-independent amplitude floor, so two boots of one exe could never
    /// produce comparable forest pixels no matter what the wind did: 42 to 44
    /// percent of the frame differed, all of it foliage and its shadows
    /// (docs/design/frame-cost-arc.md, "V1 outcome"). Freezes the ocean wave
    /// phase and cloud advection with it, so it is an identity-proof knob, not
    /// a sweep default - a frozen clock makes every "does it move" gate
    /// unfalsifiable.
    pub(crate) anim_clock_pin: Option<f32>,
    /// Dev/showcase pin for the sky's date, in seconds since J2000.0 (None = the real date now). Set by
    /// showcase_request {"sky_date":"2026-12-08"|"auto"}, read by `frame_clock` alone, into the frame's
    /// clock. So a view of the Moon's ground is lit the same on every day it is taken (BUG-666).
    pub(crate) sky_date_pin: Option<f64>,
    /// Dev/showcase request for an ocean disaster event pin (ABYSSAL rung 2):
    /// showcase_request {"ocean_event":"tsunami"|"rogue"|"maelstrom"|
    /// "hurricane"|"off"}, optional "ocean_event_bearing" in radians in the
    /// place_event_core east/north basis (default pi = west of the player,
    /// facing the west-looking ocean vantages). Consumed by lib.rs's weather
    /// block next frame (which has the planet-frame anchor the placement
    /// needs) and cleared.
    pub(crate) ocean_event_pin_request: Option<(String, f64, f64)>,
    /// The live pinned ocean disaster events, in planet-model coordinates
    /// (spin-fixed, like the water vertex frame). None = dead calm. Today
    /// this is dev tooling; the rung-3 lifecycle will drive the same slot
    /// from data/weather/events.ron.
    pub(crate) ocean_event_pin: Option<humanity_terrain::ocean_events::PinnedOceanEvents>,
    /// Dev/showcase pin for the cloud deck's effective coverage (None =
    /// live MODIS weather + event boost). Set via showcase_request
    /// {"cloud_cover":"0.75"|"auto"}. Exists because a cloud-verification
    /// vantage cannot depend on the real sky over Silverdale being cloudy
    /// on capture day (clouds depth increment).
    pub(crate) cloud_cover_override: Option<f32>,
    /// Dev/showcase pin for the cloud TYPE coordinate (None = the natural
    /// two-octave type field). Set via showcase_request
    /// {"cloud_type":"0.4"|"auto"}; 0 = cirrus .. 0.34 = cumulus .. 1 =
    /// stratocumulus (the seven family centers). Only meaningful together
    /// with cloud_cover_override - the from-below gates need a KNOWN
    /// family, not whatever faint hand the noise deals the capture site.
    pub(crate) cloud_type_override: Option<f32>,
    /// F6 pressed (v0.890): save a location bookmark next frame, where
    /// current_spin and the frame-lock state are fresh.
    pub(crate) bookmark_save_requested: bool,
    pub(crate) frame_lock_anchor: glam::DVec3,
    /// The locked body's turn when the anchor was last captured or ridden
    /// (`planet_build::frame_body_rot`): the frame's turn since is what the
    /// camera rides and its look co-rotates by. It was Earth's spin angle
    /// until every body got its own turn (2026-10-21).
    pub(crate) frame_lock_last_rot: glam::DQuat,
    pub(crate) start_time: Instant,
    pub(crate) last_frame: Instant,
    /// Whether the OS window currently has focus (v0.1016): drives the
    /// foreground-vs-background FPS cap in the redraw loop. Starts true
    /// (a freshly created window is foregrounded unless HUMANITY_NO_FOCUS).
    pub(crate) window_focused: bool,
    /// The window hidden with its sockets still read (a phone's time in the background and its
    /// connection-only start, engine/event_loop.rs).
    pub(crate) hidden: crate::engine::event_loop::Hidden,
    /// When the next frame is drawn on a phone (engine/redraw.rs), and the frame count.
    pub(crate) redraw: crate::engine::redraw::Redraw,
    /// HUMANITY_NO_FOCUS instance that has not yet been clicked into
    /// (v0.1020): cursor management stays hands-off so a rig can never own
    /// the system cursor clip - but the FIRST genuine focus gain clears
    /// this and the window becomes fully interactive (the operator's "when
    /// I go to it the mouse doesn't work" was the old permanent guard).
    pub(crate) background_no_cursor: bool,
    /// Far-tree card sheet (v0.1022): renderer mesh slot, its planet-local
    /// anchor, the camera point it was built around, and the in-flight
    /// worker receiver. One sheet, Earth only for now.
    pub(crate) far_tree_mesh: Option<usize>,
    pub(crate) far_tree_anchor: glam::DVec3,
    pub(crate) far_tree_built_cam: glam::DVec3,
    pub(crate) far_tree_pending: Option<
        std::sync::mpsc::Receiver<
            Option<(humanity_terrain::planet_surface::SurfaceMeshData, glam::DVec3)>,
        >,
    >,
    /// FFT-ocean spectrum + per-frame height realization (v0.1029,
    /// water-fft.md increment 1). Built lazily when the Settings toggle
    /// turns on near an ocean body; the SAME height array feeds the GPU
    /// displacement tile and the buoyancy twin (drawn == sampled).
    pub(crate) ocean_fft: Option<humanity_terrain::ocean_fft::OceanCascades>,
    /// Smoothed wind (m/s) driving the FFT ocean spectrum (v0.1050). Tracks
    /// the live weather (or the showcase sea pin) on a ~30 s constant.
    pub(crate) ocean_fft_wind: f32,
    /// The wind the resident cascades were actually built for; a ~1 m/s drift
    /// from the smoothed wind triggers a rebuild.
    pub(crate) ocean_fft_built_wind: f32,
    /// Seconds until another spectrum rebuild is allowed (~1 Hz ceiling).
    pub(crate) ocean_fft_rebuild_cooldown: f32,
    /// Cloud wind-advection (v0.1032): the zonal angle the shader's
    /// weather-map lookup is rotated by. `cloud_advect` integrates the
    /// live wind; `cloud_advect_decaying` holds the offset orphaned by
    /// the last MODIS refresh while it eases back to zero (geography
    /// re-wins without a visible deck snap). Shader consumes the sum.
    pub(crate) cloud_advect: f32,
    pub(crate) cloud_advect_decaying: f32,
    /// Weather-event cloud override (v0.1037), eased per frame in the
    /// weather bridge: extra deck coverage and rgb tint from the active
    /// event's `cloud:` block (thunderstorm darkens, blizzard whitens).
    /// The celestial pass only READS these (it holds planet borrows).
    pub(crate) cloud_event_boost: f32,
    pub(crate) cloud_event_tint: [f32; 3],
    /// Active Vortex event's core, PLANET-FRAME metres (v0.1038); None
    /// when no vortex event runs. Placed 200-600 m from the player when
    /// the event fires; the HUD warns inside 3x the hazard radius.
    pub(crate) event_core: Option<glam::DVec3>,
    /// Edge-detect flag for the enter/leave hazard-zone logs.
    pub(crate) event_hazard_near: bool,
    // egui integration
    pub(crate) egui_ctx: egui::Context,
    /// In-world screens (rungs 1 and 2, docs/design/in-world-screens.md):
    /// one egui surface per placed machine with a `screen` def, their world
    /// quads, and the hover / focus / click-consumed state the input
    /// handlers read. Built by `screens::sync_screens` from the machine
    /// placements (world load + editor rebuilds); driven per frame by
    /// `screens::update` + `screens::frame_surfaces` before the scene pass.
    pub(crate) screens: crate::engine::screens::Screens,
    /// Mirrors (2026-11-21, engine/mirrors.rs): every placed mirror's glass and the one reflecting
    /// this frame. Built by `mirrors::sync` beside the screens; chosen each frame by `mirrors::choose`.
    pub(crate) mirrors: crate::engine::mirrors::Mirrors,
    /// A main-UI dev IPC request in flight (`debug/ui_request.json`,
    /// 2026-09-18): parsed and advanced in the update phase by
    /// `ipc::poll_ui_request`, answered after the egui frame by
    /// `ipc::complete_ui_request`. One at a time, like the screen IPC.
    pub(crate) ui_ipc: Option<crate::engine::ipc::UiIpc>,
    pub(crate) gui_state: GuiState,
    pub(crate) theme: Theme,
    /// Whether the 3D world has been fully initialized.
    pub(crate) world_loaded: bool,
    /// Boot-phase timer (dev tooling): accumulates named spans from
    /// `resumed()` + `load_world()` and emits a summary + debug/boot_timing.json.
    pub(crate) boot_timer: humanity_core::boot_timing::BootTimer,
    /// Data directory path (resolved once at startup, used for deferred loading).
    pub(crate) data_dir: PathBuf,
    /// The saves folder this engine booted with (`BootOptions::saves_dir`): the game's
    /// (`persistence::saves_dir()`) in the windowed app, a scratch folder in a headless run. The
    /// recorder's home session reads the save files here, so a headless run never reads the
    /// person's own saves (the headless sim runner, increment 5, 2026-11-20: it read
    /// %APPDATA%'s offline_home.json at every recording until this).
    pub(crate) saves_dir: PathBuf,
    /// Whether a Ctrl/Cmd modifier key is currently held. Tracked from
    /// raw winit KeyboardInput because egui-winit swallows Ctrl+V at
    /// the winit layer (translates it to Event::Paste(text) and returns
    /// early WITHOUT pushing the V key event) — so egui's input never
    /// sees Ctrl+V for an image clipboard. We detect it here instead
    /// and set gui_state.pending_clipboard_paste. v0.234.
    pub(crate) ctrl_held: bool,
    /// Shift modifier state (v0.575), for Ctrl+Shift+Z redo in the construction editor.
    pub(crate) shift_held: bool,
    /// Alt modifier state: is Alt down, for the keymap's chords (Alt+C, Alt+arrows).
    pub(crate) alt_held: bool,
    /// The keymap's free_cursor is held (Alt as shipped; v0.735, operator directive): HOLDING it
    /// in first-person frees the OS cursor so the pinned machine card's buttons/dropdowns are
    /// clickable without leaving FPS; letting go re-grabs. Mouse look is suppressed while held
    /// (reaching for a button must not spin the camera). Its own flag since 2026-12-08, so the key
    /// can be moved off Alt.
    pub(crate) free_cursor_held: bool,
    /// Left-mouse-button held state (v0.575): true while dragging a gizmo or a slider, so the undo
    /// history coalesces a continuous drag into one step (checkpoint on release).
    pub(crate) lmb_held: bool,
    /// Construction-editor undo/redo history (v0.575): bounded snapshot stacks of the editable
    /// home (structure + machines), captured at the dirty-flag choke point.
    pub(crate) construction_history: ConstructionHistory,
    /// Live broadcast (v0.853). Present only while actually streaming; dropping it
    /// stops the stream. Lives here rather than in GuiState because it needs the
    /// renderer's swapchain texture, which the GUI never sees.
    pub(crate) live_publisher: Option<crate::net::live::LivePublisher>,
    /// A recording in progress (`engine::movie`, the clip maker, 2026-09-30).
    pub(crate) movie: Option<crate::engine::movie::Recorder>,
    /// Reusable async readback slot for the broadcast. Cheap when idle (it holds no
    /// buffer until the first capture).
    pub(crate) stream_capture: crate::renderer::stream_capture::StreamCapture,
}

/// One captured editor state for undo/redo (v0.575): a clone of the editable SHIP (all zones,
/// v0.754 -- so zone add/delete/origin edits undo too) + machines. Selection is intentionally
/// NOT captured -- restoring it would yank the right panel to a stale wall; the current
/// selection is kept (and self-clamps if it falls out of range).
#[derive(Clone, Default)]
pub(crate) struct EditorSnapshot {
    pub(crate) structure: Option<ShipStructure>,
    pub(crate) machines: Option<humanity_ship::machines::MachineHome>,
}

/// Bounded undo/redo history for the construction editor (v0.575). Snapshot model: cheap (the home
/// is tens of KB) and robust (no per-action inverse). A continuous DRAG -- a gizmo OR a slider --
/// is coalesced into ONE step by only checkpointing while the left mouse button is NOT held, plus
/// once on release if an edit happened during the hold.
#[derive(Default)]
pub(crate) struct ConstructionHistory {
    pub(crate) undo: std::collections::VecDeque<EditorSnapshot>,
    pub(crate) redo: Vec<EditorSnapshot>,
    /// The committed state as of the last checkpoint -- pushed onto `undo` when the next edit lands.
    pub(crate) baseline: EditorSnapshot,
    /// Whether an edit happened during the current LMB hold (so a click/drag that changed nothing
    /// won't checkpoint).
    pub(crate) edited_during_hold: bool,
    /// Whether the LMB was held last frame (to detect release).
    pub(crate) prev_held: bool,
    /// Whether the editor was open last frame (to reset history on open).
    pub(crate) prev_active: bool,
}

/// The memory of the frame's seven draw lists, kept between frames (S3 of
/// docs/design/sim-frame-cost.md, 2026-10-30). Each list was a new `Vec` every
/// frame, grown again by doubling (a dozen reallocations and copies for a list
/// of thousands) and freed at the end. lib.rs now takes each one from here,
/// empty but with last frame's capacity (`DrawBufs::take`), and hands all seven
/// back right after the present. A frame that ends early drops
/// them, and the next frame simply grows them again.
#[derive(Default)]
/// reuse: site: the draw lists' allocations; with the switch off they start empty every frame
/// instead of reusing last frame's capacity.
pub(crate) struct DrawBufs {
    pub(crate) opaque: Vec<crate::renderer::RenderObject>,
    pub(crate) transparent: Vec<crate::renderer::RenderObject>,
    pub(crate) overlay: Vec<crate::renderer::RenderObject>,
    pub(crate) celestial: Vec<crate::renderer::RenderObject>,
    pub(crate) celestial_transparent: Vec<crate::renderer::RenderObject>,
    pub(crate) orbit_lines: Vec<crate::renderer::line::LineVertex>,
    pub(crate) ring_lines: Vec<crate::renderer::line::LineVertex>,
}

impl DrawBufs {
    /// One list, emptied, keeping its capacity; a new empty one while the Dev page's "turn off all
    /// reuse" switch is off (humanity_core::reuse).
    pub(crate) fn take<T>(v: &mut Vec<T>) -> Vec<T> {
        let mut v = std::mem::take(v);
        if !humanity_core::reuse::enabled() {
            return Vec::new();
        }
        v.clear();
        v
    }
}

/// Borrowed views of THIS frame's already-built scene draw lists (v0.810).
/// The hi-res offscreen capture re-runs the exact same passes the live frame
/// just ran -- sky (galaxy glow, stars, halos, constellations), celestial
/// bodies + atmospheres, orbit lines, world geometry, glass, gizmos, door
/// rings -- so the PNG shows precisely what the player sees, only at the
/// requested resolution. Zero cost when no capture is pending.
pub(crate) struct SceneDrawLists<'a> {
    pub(crate) celestial: &'a [RenderObject],
    pub(crate) celestial_transparent: &'a [RenderObject],
    pub(crate) orbit_lines: &'a [crate::renderer::line::LineVertex],
    pub(crate) opaque: &'a [RenderObject],
    pub(crate) transparent: &'a [RenderObject],
    pub(crate) overlay: &'a [RenderObject],
    pub(crate) ring_lines: &'a [crate::renderer::line::LineVertex],
}

/// Where the home's frame stands in render space this frame: everything the home holds (its draw
/// lists, its lights, its labels, the generated ship's patches) is in home metres, hull axes, and
/// is drawn at `rot * p + off` (`EngineState::home_frame`). Riding the station `rot` is the
/// identity and `off` about zero; off the ship's frame `off` is where the ship is and `rot` its
/// attitude (world-frames-and-coordinates.md section 2.2a, rung 6).
///
/// Every site that DRAWS or PROJECTS the home's contents uses both halves: the scene pass's lists,
/// the lights, the shadow casters (the lists are moved before the atlas), temporal anti-aliasing's
/// home motion, the labels and markers, and the zone view's patch selection; and every site that
/// puts the camera into home metres uses `to_home`. The interactions within metres of the home
/// (sight lines, the walk-up target, the death pack's reach, screen aiming and editing, the room
/// light probes' boxes) use the translation alone: the turn differs from the identity only while
/// the ship's frame has let go, which is past its reach (733 km for the world ship), where none
/// of them applies, and the probes' boxes must stay square to the axes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct HomeFrame {
    pub(crate) rot: Quat,
    pub(crate) off: Vec3,
}

impl HomeFrame {
    /// A frame moved and not turned, as the home is riding (the tests' shorthand).
    #[cfg(test)]
    pub(crate) fn at(off: Vec3) -> Self {
        Self { rot: Quat::IDENTITY, off }
    }
    /// A home point in render space.
    pub(crate) fn to_render(&self, p: Vec3) -> Vec3 {
        self.rot * p + self.off
    }
    /// A render point in home metres.
    pub(crate) fn to_home(&self, p: Vec3) -> Vec3 {
        self.rot.inverse() * (p - self.off)
    }
    /// The same as one matrix, home to render.
    pub(crate) fn matrix(&self) -> glam::Mat4 {
        glam::Mat4::from_rotation_translation(self.rot, self.off)
    }
    /// True when drawing the home needs no change to its lists (riding, at the origin).
    pub(crate) fn is_identity(&self) -> bool {
        self.rot == Quat::IDENTITY && self.off.length_squared() <= 1.0e-6
    }
}

impl EngineState {
    /// This frame's [`HomeFrame`]: `home_rot` and `station_off`.
    pub(crate) fn home_frame(&self) -> HomeFrame {
        HomeFrame { rot: self.home_rot, off: self.station_off }
    }
}

#[cfg(test)]
mod home_frame_tests {
    use super::HomeFrame;
    use glam::{Quat, Vec3};

    /// THE HOME'S FRAME (world frames 2.2a, rung 6): a home point goes out to render space and
    /// back to where it was; the matrix puts it where `to_render` does; a frame with a turn or an
    /// offset is not the identity, and the one riding at the origin is.
    #[test]
    fn the_home_frame_turns_and_moves_home_points_and_undoes_both() {
        let f = HomeFrame { rot: Quat::from_rotation_y(0.8) * Quat::from_rotation_x(-0.4), off: Vec3::new(1200.0, -35.0, 80.0) };
        let p = Vec3::new(3.0, 1.5, -7.0);
        let r = f.to_render(p);
        assert!((r - (f.rot * p + f.off)).length() < 1e-4);
        assert!((f.to_home(r) - p).length() < 1e-3, "{} against {p}", f.to_home(r));
        assert!((f.matrix().transform_point3(p) - r).length() < 1e-3);
        assert!(!f.is_identity() && !HomeFrame { rot: f.rot, off: Vec3::ZERO }.is_identity() && !HomeFrame::at(f.off).is_identity());
        assert!(HomeFrame::at(Vec3::ZERO).is_identity());
    }
}
