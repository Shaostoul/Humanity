//! Three-mode camera system: FirstPerson, ThirdPerson, Orbit.
//!
//! All modes share a single `Camera` struct and produce the same
//! view/projection matrices consumed by the renderer. Mode switching
//! uses smooth interpolation (slerp + lerp) to avoid jarring cuts.
//!
//! Platform-agnostic: pure math, no winit/web-sys imports.
//! Input flows through `CameraController` which accepts both
//! winit key codes (native) and string key names (WASM).

use bytemuck::{Pod, Zeroable};
use glam::{DVec3, Mat4, Quat, Vec3};

// The celestial pass's projection (`celestial_projection` below wraps it): terrain's since the
// crate split's rung 0, beside the patch selector's frustum that is built from it.
use humanity_terrain::celestial_projection::celestial_projection;

/// Fallback first-person gravity (m/s^2) if the data knob is missing.
/// The LIVE value is `CameraController::interior_gravity`, wired from
/// data/game.csv's `gravity_m_s2` row (9.81: the homestead runs true 1 g
/// artificial gravity per the realistic-first rule). The old hardcoded
/// 12.0 was a jump-feel tuning artifact from before per-body gravity
/// existed; at 9.81 the jump peak rises ~1.0 m -> ~1.27 m
/// (v^2 / 2g with jump_speed 5.0), which reads as slightly floatier.
const GRAVITY_FALLBACK: f32 = 9.81;

/// The walking speed on foot, metres a second (the controller's `speed`, lib.rs). The relay's
/// on-foot limit (data/ship/shared_world.ron) is checked against it and the sprint below by a
/// test (ship/moves.rs), so a faster walk cannot leave the shared world correcting honest players.
pub const WALK_SPEED_MPS: f32 = 5.0;
/// How much faster Shift runs than walking (`update_first_person`).
pub const SPRINT_FACTOR: f32 = 1.9;
/// How fast a jump leaves the floor, metres a second (`CameraController::jump_speed`): at the
/// homestead's 1 g it rises about 1.27 m (v^2 / 2g). A home's air reaches high enough over the
/// highest thing in it for a person to jump there (crates/humanity-ship/src/ship_space.rs `HEADROOM_M`, held to
/// this number by a test in engine/survival_env.rs).
pub const JUMP_SPEED_MPS: f32 = 5.0;

/// The longest single step of the aboard walk, metres (BUG-207, 2026-10-20). A frame that would
/// carry the body further is walked as several steps no longer than this, with the floor under the
/// body asked again between them (`CameraController::update_camera_with_floor`), so a slow frame
/// stands on every stair tread a fast one does.
///
/// WHY 0.20 m. Shorter than the shallowest tread any structure type has: the "stairs" climb 3.6 m
/// in 14 steps, so 0.257 m treads (data/blueprints/structure_types.ron; the ramp is a smooth slope
/// and the ladder is climbed, not walked). A stride no longer than a tread cannot pass over one, so
/// every tread a walk crosses gets a floor sample, the top one included; a longer stride could land
/// beyond a tread and never stand on it, which is how a walk off the top of the 3.0 m stairs at a
/// low frame rate fell from the tread below the top (2.79 m) instead of 3.00 m. And as long as that
/// allows, because a frame that moves the body no further is one step, exactly as before: at 60
/// frames a second a walk moves 0.083 m a frame and a sprint 0.158 m, so neither is split; a walk
/// is split only below 25 frames a second (40 ms), a sprint below 47.5 (21 ms).
/// `engine::footing::tests::every_stair_tread_is_deeper_than_a_walk_substep` holds the data to it.
pub const WALK_SUBSTEP_M: f32 = 0.2;

/// The most steps one frame of the aboard walk is cut into (`WALK_SUBSTEP_M`): 3.2 m of stride.
/// The main loop clamps a frame to 0.1 s, where a sprint moves 0.95 m (5 steps); a longer stride
/// than this lengthens the steps instead of multiplying them.
const MAX_WALK_SUBSTEPS: u32 = 16;

/// The deepest drop the aboard walk steps down without leaving the floor, metres (BUG-208,
/// 2026-10-20). When the floor under a body standing on it drops by no more than this (onto the
/// next stair tread down, off a deck, with an elevator car going down), the body follows it down
/// and stays on its feet. A deeper drop is an edge: the body is in the air until it lands, so
/// Space does nothing there.
///
/// WHY 0.30 m. Deeper than the tallest stair riser any structure type has (the "stairs": 3.0 m in
/// 14 steps, 0.214 m), so walking down stairs is walking: nothing used to follow the floor down,
/// and at the walk's 5 m/s a body leaving the top tread flew clear of the whole 3.6 m flight and
/// landed at the bottom from 3.0 m (7.67 m/s, a sprained ankle in Realistic). Shallower than the
/// half-metre drop the falls rules count as a landing (3.1 m/s, harmless; systems/wounds_tests.rs
/// `a_half_metre_step_and_a_jump_hurt_nobody`). The walk's substeps (`WALK_SUBSTEP_M`, shorter
/// than any tread) cross at most one riser each, so this holds at any frame rate.
/// `engine::footing::tests::every_stair_riser_is_a_step_down` holds the data to it.
pub const STEP_DOWN_M: f32 = 0.3;

/// A head's crown over the eye, metres (ship homes increment 7): a jump or a climb under a floor
/// slab stops with the eye this far under the slab's underside (`CameraController::set_ceiling`),
/// so the head touches it and goes no further. An adult's eye is 11 to 12 cm under the top of the
/// head.
pub const HEAD_ABOVE_EYE_M: f32 = 0.12;

/// What is under and over a point of the aboard walk (BUG-207; ship homes increment 7): the floor
/// there, or None for none (the walk keeps the floor it has), and the underside of a floor slab
/// over the body's head, or None for none (`CameraController::set_ceiling`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Underfoot {
    pub floor: Option<f32>,
    pub ceiling: Option<f32>,
}

/// The floor and the ceiling at a point, for the aboard walk's substeps (BUG-207): given the point
/// the walk has reached and the height a step up is measured from
/// (`CameraController::step_up_from`), what is under and over it there. The main loop's is
/// `engine::footing::Footing::along`.
pub type FloorAt<'a> = &'a mut dyn FnMut(Vec3, f32) -> Underfoot;

/// Flight roll rate (rad/s) for the Q/E bank keys in dev fly mode (v0.890).
/// ~80 deg/s: a full barrel roll in ~4.5 s, fast enough to frame a shot,
/// slow enough to stop level by eye.
const FLY_ROLL_RATE: f32 = 1.4;

/// Dev fly mode (v0.791.x): the largest FTL speed multiplier the controller
/// applies to the LOCAL f32 camera position. Above this, one frame of travel
/// reaches km-to-planetary scale, far past what f32 local coordinates can hold
/// without jitter -- so lib.rs moves `ship_world_pos` (f64, Earth-centred
/// metres) instead and the camera stays put in the local frame (the mothership
/// flies, carrying the player). At the cap itself (5 m/s * 1000 = 5 km/s) a
/// long local flight tops out around a few thousand km of local coordinates,
/// which f32 still resolves to sub-metre.
pub const LOCAL_FLY_MULT_MAX: f32 = 1_000.0;

// ── GPU uniform ──────────────────────────────────────────────

/// GPU-side camera uniform data (matches shader CameraUniforms).
/// Includes up to 8 point lights packed into the uniform buffer.
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct CameraUniforms {
    pub view_proj: [[f32; 4]; 4],
    pub view_pos: [f32; 4],
    /// Point light positions: xyz = position, w = intensity. Up to 8 lights.
    pub light_positions: [[f32; 4]; 8],
    /// Point light colors: xyz = color, w = radius.
    pub light_colors: [[f32; 4]; 8],
    /// Spot cone aim (v0.639): xyz = normalized aim direction in the light-to-fragment sense
    /// (the direction the fixture points), w = cos(outer cone half-angle). A Point/Bar light
    /// (no cone) uses the sentinel w = -1.0, which the shader's `spot.w > -1.0` guard skips
    /// entirely -- zero extra cost, zero behavior change for every pre-existing light.
    pub light_spot: [[f32; 4]; 8],
    /// Spot cone inner angle (v0.639): x = cos(inner cone half-angle), yzw = unused padding.
    /// Only meaningful when the matching `light_spot[i].w > -1.0`.
    pub light_cone_inner: [[f32; 4]; 8],
    /// x = number of active point lights, yzw = unused.
    pub light_count: [f32; 4],
    /// The leading light, the Sun or by night the Moon: xyz = direction (toward it), w = intensity.
    pub sun_direction: [f32; 4],
    /// Its color through the air: rgb, w = the clouds' clock.
    pub sun_color: [f32; 4],
    /// The Sun itself: xyz = direction (toward it), w = 1 while the Moon leads.
    pub true_sun: [f32; 4],
    /// The Moon's light above the air while it leads: rgb, w = the sea's state.
    pub moonlight: [f32; 4],
    /// Ocean disaster events (ABYSSAL adoption rung 2, v0.1239): the analytic
    /// tsunami/rogue/maelstrom/hurricane field uniforms. Rows 0..10 =
    /// ocean_events::OceanEvents::to_uniform_vec4s (4 vortices, 2x2 solitons,
    /// rogue a/b, hurricane); row 11 = event tangent-frame anchor in
    /// planet-model meters, w = active flag; rows 12/13 = east/north basis
    /// (12.w reserved for the swirl clock). Appended at the struct TAIL
    /// (offset 672) so every earlier byte-offset pad poke in renderer/mod.rs
    /// stays valid; the renderer pokes this block wholesale from
    /// `Renderer::ocean_event_rows` after the full uniform write. CPU twin +
    /// layout doc: crates/humanity-terrain/src/ocean_events.rs (PinnedOceanEvents).
    pub ocean_event: [[f32; 4]; 14],
    /// Last frame's UNJITTERED view-projection in this frame's render space, for the motion
    /// target (renderer/taa.rs, 2026-11-13). The camera fills it with `view_proj` (no motion); the
    /// renderer stamps the real one for the main view's colour passes (`Renderer::taa_camera`).
    pub prev_view_proj: [[f32; 4]; 4],
    /// xy = the jitter in NDC, z = 2 while temporal anti-aliasing runs and 1 while motion is written only for
    /// motion blur (0: nobody reads it), w = last frame's animation clock.
    pub taa: [f32; 4],
    /// Hashed alpha (renderer roadmap rung 1b, renderer/hashed_alpha.rs): x = the jitter phase (0 to
    /// 7), y = 1 while hashed alpha replaces the hard cutouts and the hair's blended fringe (the main
    /// view's colour passes under Temporal), zw = 0. The camera fills zeros; `Renderer::taa_camera`
    /// stamps it.
    pub taa_hash: [f32; 4],
    /// THE SUNLINE (ship generator rung 3, 2026-12-19): row 0 = the point of a ring's axis nearest
    /// the camera, the render frame, w = 1 while the camera is inside a ring of the world ship; row 1 =
    /// the axis's direction, w = 1 while the shadow views look along the ring's light. The shader points the key
    /// light at each fragment's own up from it (80-fragment-shared.wgsl `ring_up`). The camera
    /// fills zeros; `Renderer::lit_uniform` stamps `Renderer::ring_light`.
    pub ring_light: [[f32; 4]; 2],
    /// THE LAMPS' REACH (2026-12-22): one box round every scene light's range (`light::reach_rows`):
    /// row 0 = its centre, w = 1 while it holds; row 1 = its half size. A fragment outside it leaves
    /// the light loop out (80-fragment-shared.wgsl `frag_tail`). The camera fills zeros (never
    /// skip); the renderer stamps `Renderer::lamp_reach` wherever it stamps the light count.
    pub lamp_reach: [[f32; 4]; 2],
    /// THE LIGHT IN THE SHADE on a ring's open deck (ship generator rung 3f, 2026-12-22;
    /// renderer/ring_shade.rs `RingShade::rows`): row 0 = from overhead, w = the deck's radius from
    /// the axis (0 while there is none); row 1 = from the ground, w = the panes' part of row 0, packed; row 2 = the ring's two ends along
    /// the axis from `ring_light`'s point; row 3 = the even light of the halls under the deck, w = how far from the axis they begin. The
    /// camera fills zeros; `Renderer::lit_uniform` stamps it.
    pub ring_shade: [[f32; 4]; 4],
    /// THE STREETS' LAMPS on a ring (ship generator rung 3g, 2026-12-23; `StreetLamps::rows` and
    /// engine/zone_view.rs `lamp_rows`): row 0 = colour times strength, w = the reach (0 by day and off
    /// the ring); row 1 = straight down at the camera, w = the lamps' height; rows 2 to 5 = the lines of
    /// lamps; rows 6 and 7 = how the wider avenues lie among them, with what the
    /// ground sends back of the lamps' light (row 6 w) and half a side of one lamp's light (row 7 z). The camera fills zeros; `Renderer::lit_uniform` stamps `Renderer::street_lamps`.
    pub street_lamps: [[f32; 4]; 8],
    /// THE ROOF'S FRAME FROM AFAR (ship generator rung 3h, 2026-12-22): what the glass needs to paint the
    /// world ship's bars where they are too far off to be drawn: engine/zone_view.rs `ship_lines` says
    /// what each row holds. The camera fills zeros; `Renderer::lit_uniform` stamps `Renderer::ship_lines`.
    pub ship_lines: [[f32; 4]; 5],
    /// THE EXPOSURE (2026-12-22, renderer/exposure.rs), from `Camera::exposure`: x = what this frame's
    /// light is multiplied by before it is written, y = one over it (a colour chosen for the screen
    /// times this lands as it was chosen), z = the light a glowing material of strength 1 gives, w = the
    /// most a white surface in full sun is shown at (0: no such limit).
    pub exposure: [f32; 4],
    /// WET GROUND AND SNOW on a planet (2026-12-22, engine/frame_ground_cover.rs), from `Camera::cover`:
    /// row 0 = how wet, how full the hollows, the snow's depth in metres, how hard it rains; row 1 = the eye
    /// in the planet's frame, every 64 m the same, w = 1 where there is any of it; row 2 = the turn from
    /// the render frame into that one, a quaternion.
    pub cover: [[f32; 4]; 3],
    /// RAISED SURFACES (2026-12-23, renderer/surface_relief.rs), from `Camera::relief`: the steps down into a
    /// surface, the least of them, the reach in metres, the steps of its shade; then how deep each ground
    /// material goes, metres.
    pub relief: [[f32; 4]; 3],
    /// CLEAR WATER (2026-12-23, renderer/clear_water.rs `SeaHere::rows`): straight up at the camera and how high
    /// the eye is over the calm sea, metres; then the strength of the net of light on the bottom, the steps of the
    /// mirrored ray, 1 while there is a sea.
    pub sea: [[f32; 4]; 2],
    /// THE SEA'S WAVES (2026-12-23, `humanity_terrain::sea_waves::SeaWaves::rows`): the eye's place in each of the four
    /// squares of water, the sheet they lie on (row 4's w: 1 while there are waves to read; row 5's: which half of the
    /// movement layers is this frame's), and how much of the sea's steepness is in waves of each length.
    pub waves: [[f32; 4]; 8],
    /// WHOSE LIGHT A PLACE HAS near the world ship (2026-12-23, `ring_shade::RingLights`): row 0 = the key light on
    /// the other side of a ring's glass from the camera, rgb and how strong; row 1 = the deck's radius (0: no ring
    /// near), from where to where along the axis its own light is, the hull's radius. The camera fills zeros;
    /// `Renderer::lit_uniform` stamps it.
    pub ring_key: [[f32; 4]; 2],
    /// LEAVES AND GRASS (2026-12-25, renderer/leaves.rs `LeafLight::camera_rows`), from `Camera::leaves`: what a green leaf
    /// passes on of the light behind it, by colour, w = which of the three parts of their light are on; then the roughness of
    /// a leaf's skin and of a blade's, and what a petal passes on. Appended; read only by 81-leaves.wgsl.
    pub leaves: [[f32; 4]; 2],
    /// THE LIGHT OF THE PLANET beside the ship (2026-12-25, renderer/planet_light.rs `PlanetLight::rows`), for what
    /// stands outside its rings: row 0 = the way to it, w = the sine of half its width (0: none); row 1 = its light
    /// over pi. The camera fills zeros; `Renderer::lit_uniform` stamps it.
    pub planet_light: [[f32; 4]; 2],
}

/// `CameraUniforms::exposure` for an exposure of `x`, with a white surface in full sun held to `sunlit`.
pub fn exposure_row(x: f32, sunlit: f32) -> [f32; 4] {
    let x = if x.is_finite() && x > 0.0 { x } else { 1.0 };
    [x, 1.0 / x, super::light::GLOW_UNITS, sunlit.max(0.0)]
}

// ── Camera mode enum ─────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CameraMode {
    FirstPerson,
    ThirdPerson,
    Orbit,
}

impl CameraMode {
    /// Does this mode walk the body (its position, its floor, its walls, its ladders)? First person
    /// and, since character animation rung 1 (2026-11-08), third person, which is a camera behind
    /// the same walking body the others see; the orbit camera only circles a point.
    pub fn walks_body(self) -> bool {
        matches!(self, CameraMode::FirstPerson | CameraMode::ThirdPerson)
    }

    /// Cycle to the next mode: FP → TP → Orbit → FP.
    pub fn next(self) -> Self {
        match self {
            CameraMode::FirstPerson => CameraMode::ThirdPerson,
            CameraMode::ThirdPerson => CameraMode::Orbit,
            CameraMode::Orbit => CameraMode::FirstPerson,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Projection {
    Perspective,
    Orthographic,
}

// ── Camera snapshot (for transitions) ────────────────────────

#[derive(Debug, Clone, Copy)]
struct CameraSnapshot {
    position: Vec3,
    yaw: f32,
    pitch: f32,
    fov_degrees: f32,
}

#[derive(Debug, Clone, Copy)]
struct CameraTransition {
    from: CameraSnapshot,
    elapsed: f32,
    duration: f32,
}

/// A VIEW AWAY FROM THE BODY: a photograph's (2026-12-23, engine/photo_mode.rs) or a ghost's (2026-12-26, engine/astral.rs): where
/// it is seen from and which way it looks, while the body stays where it stands and looks where it looked (`Camera::position`,
/// `yaw`, `pitch`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PhotoView {
    /// From `position` to the lens, metres, on render space's axes.
    pub offset: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    /// The lean to one side, radians.
    pub roll: f32,
}

/// The keys and the mouse while photo mode or a ghost has them: the body gets none of them.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PhotoKeys {
    pub forward: bool,
    pub back: bool,
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub fast: bool,
    /// How far the mouse turned the view since it was last read, radians: yaw, pitch.
    pub turn: (f32, f32),
    /// Notches of the wheel since then.
    pub wheel: f32,
    /// The mouse turns the view by itself, as it turns your head; else only while its right button is held.
    pub free: bool,
}

impl PhotoKeys {
    #[cfg(feature = "native")]
    fn take(&mut self, action: humanity_core::input::bindings::GameAction, pressed: bool) {
        use humanity_core::input::bindings::GameAction as A;
        let key = match action {
            A::MoveForward => &mut self.forward,
            A::MoveBack => &mut self.back,
            A::MoveLeft => &mut self.left,
            A::MoveRight => &mut self.right,
            A::Jump => &mut self.up,
            A::Crouch => &mut self.down,
            A::Sprint => &mut self.fast,
            _ => return,
        };
        *key = pressed;
    }

    /// 1 with only `plus` held, -1 with only `minus`.
    pub fn along(&self, plus: bool, minus: bool) -> f32 {
        f32::from(i8::from(plus) - i8::from(minus))
    }
}

/// A view given by its matrices rather than by angles (2026-11-21): a mirror's reflection camera,
/// whose frustum is off-axis (renderer/mirror.rs `reflected_view`). `eye` is where it looks from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OffAxis {
    pub view: Mat4,
    pub proj: Mat4,
    pub eye: Vec3,
}

impl OffAxis {
    /// The same view of the same things once they are turned and moved: `turn` and `step` say where from there.
    pub fn moved(&self, (turn, step): (Quat, Vec3)) -> Self {
        Self { view: self.view * Mat4::from_rotation_translation(turn, step).inverse(), eye: turn * self.eye + step, ..*self }
    }

    /// The way it looks, straight through its opening.
    pub fn look(&self) -> Vec3 {
        -self.view.row(2).truncate()
    }

    /// Right and up of a flat thing (a puff of smoke) that is to face its eye, looking at `at`, the middle of its opening:
    /// one that faced the opening instead would be seen from the side by whoever looks through at a slant.
    pub fn facing(&self, at: Vec3) -> (Vec3, Vec3) {
        let look = (at - self.eye).normalize_or(self.look());
        let right = look.cross(self.view.row(1).truncate()).normalize_or(self.view.row(0).truncate());
        (right, right.cross(look))
    }
}

// ── Camera ───────────────────────────────────────────────────

/// Unified camera supporting three modes.
///
/// `Clone` so an offscreen render (the hi-res screenshot, a camera screen)
/// can take a copy with its own aspect ratio and leave the live camera
/// untouched; every field is plain data, the transition included.
#[derive(Clone)]
pub struct Camera {
    // Shared state
    pub position: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub up: Vec3,
    /// Surface FPS mode (task #76 increment 1): when true, `up` is the local
    /// RADIAL (from the planet centre to the camera) and `forward()`/`right()`
    /// are built in that radial's tangent basis, so "down" points at the body
    /// centre and the horizon is level. Off (default) keeps the world-Y basis
    /// used in the ship and in space. Set each frame by the main loop's planet
    /// frame-lock via `set_surface_up`/`clear_surface`.
    pub surface_mode: bool,
    /// The local radial `up` used while `surface_mode` is on (kept alongside
    /// `up` so the tangent-basis math has an unambiguous source).
    pub surface_up: Vec3,
    /// Flight roll (v0.890): bank angle in radians around the look axis,
    /// driven by Q/E in dev fly mode. Purely a VIEW rotation (the up vector
    /// fed to look_at is rotated); yaw/pitch and the movement basis are
    /// untouched, and the controller eases it back to 0 on foot.
    pub roll: f32,
    pub fov_degrees: f32,
    pub aspect: f32,
    pub near: f32,
    pub far: f32,
    pub projection: Projection,
    /// A sideways shift of the picture, in NDC (a share of half the screen's width, + to the
    /// right): what the camera looks at is drawn this far off the middle, and nothing else about
    /// the view changes (a lens shift: the projection is moved after it is made, so depth, the
    /// view direction and every pick ray stay consistent). 0 except in the character showroom,
    /// where lib.rs sets it each frame so the character stands in the middle of the stage between
    /// the picker's columns rather than of the window (2026-11-02,
    /// docs/design/top-menu-and-game-pages.md section 5; gui/pages/showroom.rs `stage_shift`).
    pub lens_shift_x: f32,
    /// What this view's light is multiplied by before it is written (renderer/exposure.rs): 1 is a
    /// noon scene. The engine sets it each frame from the renderer's eye; a view that shares the
    /// window's picture (a mirror) takes the window's, a page's picture (a map tile, the showroom)
    /// keeps 1.
    pub exposure: f32,
    /// The most a white surface in full sun is shown at (`data/lighting/exposure.ron` `sunlit`); 0 for
    /// no limit, as a page's picture has.
    pub sunlit: f32,
    /// Straight up where this view stands under a planet's sky, for what the scene pass draws beside the
    /// eye there (your own body, the piece in hand); zero indoors, aboard and in space, where no sky lights
    /// anything. The celestial pass has its own (`aerial_up`).
    pub sky_up: Vec3,
    /// What rain and snow left on the ground here (`CameraUniforms::cover`); zeros off a planet.
    pub cover: [[f32; 4]; 3],
    /// How raised surfaces are drawn (`CameraUniforms::relief`); zeros: flat.
    pub relief: [[f32; 4]; 3],
    /// The sea the eye is at (`CameraUniforms::sea`); None away from one.
    pub sea: Option<super::clear_water::SeaHere>,
    /// How leaves and grass take the light (`CameraUniforms::leaves`); zeros: as before.
    pub leaves: [[f32; 4]; 2],
    /// The waves that are drawn (`CameraUniforms::waves`); zeros: the simple ones, or none.
    pub waves: [[f32; 4]; 8],
    /// How far under `position` the first-person eye is drawn from, metres (character animation
    /// rung 2a, 2026-11-09: a crouch lowers the view, eased by the controller). A VIEW offset only:
    /// `position` stays the standing body's eye, which the walk, the footing, the walls and reach
    /// all read, so crouching changes what you see and not where the game holds you.
    pub view_drop: f32,
    /// Where the first-person eye is drawn from relative to `position`, metres (character animation
    /// rung 2b, 2026-11-10: the camera rides the drawn body's head, the offset low-passed so a step
    /// does not shake the picture; yaw and pitch stay the player's). A VIEW offset only, like
    /// `view_drop`: the walk, the footing, the walls and reach read `position`. Zero unless the
    /// player's body is drawn in first person and Reduce motion is off (engine::animation).
    pub view_offset: Vec3,
    /// How far off the eye the picture is drawn from while a hit is felt, metres (2026-12-23,
    /// engine/hit_feel.rs). Read by the view matrix and the shaders' eye alone: `position`,
    /// `effective_position` and every way of looking stay as they are, so nothing that aims, reaches or
    /// walks ever hears of it.
    pub hit_shift: Vec3,
    /// How much farther round the ship's ring the picture is drawn from than `position` says, metres: under the homes, near a joint of the
    /// floor (`humanity_ship::floor::Floor::over_a_joint`, engine/eye_plate.rs). As `hit_shift`, nothing that aims or walks hears of it.
    pub joint_shift: f32,
    /// How the picture still leans from the last change of the floor's slope under the eye (2026-12-23,
    /// engine/eye_plate.rs): the ring's floor is flat plates, and stepping onto the next one turns the view by
    /// a degree over half a second, not in one frame. The look goes with it (`forward`), so what you aim at is
    /// what you see. The identity but for that half second.
    pub tilt: Quat,
    /// An OFF-AXIS view (2026-11-21, a mirror's reflection camera, renderer/mirror.rs): when set,
    /// the view and projection matrices and the eye are these, whatever the angles and the field
    /// of view say. None for every other camera.
    pub off_axis: Option<OffAxis>,
    /// The view away from the body, while photo mode is open or somebody is out of their body: what is drawn is seen from there.
    pub photo: Option<PhotoView>,

    /// Absolute world position in meters (f64 precision).
    /// Updated each frame by accumulating the f32 `position` delta.
    /// The camera controller moves `position` (f32), which gets
    /// accumulated into `world_position` (f64) and reset to zero.
    pub world_position: DVec3,

    // Mode
    pub mode: CameraMode,

    // Third-person state
    /// Follow distance behind the player character.
    pub tp_distance: f32,
    /// Minimum follow distance.
    pub tp_distance_min: f32,
    /// Maximum follow distance.
    pub tp_distance_max: f32,
    /// Shoulder offset: positive = right, negative = left.
    pub tp_shoulder_offset: f32,
    /// The character position the camera follows (set by the game each frame).
    pub tp_target: Vec3,

    // Orbit state
    /// Focal point the camera orbits around.
    pub orbit_target: Vec3,
    /// Distance from focal point.
    pub orbit_distance: f32,
    pub orbit_distance_min: f32,
    pub orbit_distance_max: f32,
    /// How much higher the Characters screen's camera looks than by itself, metres: the right mouse button dragged up
    /// and down (engine/showroom_stage.rs).
    pub showroom_raise: f32,
    /// Orthographic half-extent (used when projection == Orthographic).
    pub ortho_size: f32,

    // Transition
    transition: Option<CameraTransition>,
}

/// What a person's own view was while the picture of them was taken ([`Camera::lend`]).
pub(crate) struct OwnView {
    mode: CameraMode,
    transition: Option<CameraTransition>,
    angles: [f32; 4],
    projection: Projection,
    lens_shift_x: f32,
    off_axis: Option<OffAxis>,
    orbit: (Vec3, f32),
}

impl Camera {
    /// For one frame the camera looks at `at` from `away` metres in `front` of it, through a lens of `lens_deg` degrees
    /// (engine/portrait.rs). Where the body is (`position`) is left alone. What is given back restores the person's own
    /// view ([`Camera::take_back`]).
    pub(crate) fn lend(&mut self, at: Vec3, front: Vec3, away: f32, lens_deg: f32) -> OwnView {
        let own = OwnView {
            mode: self.mode,
            transition: self.transition.take(),
            angles: [self.yaw, self.pitch, self.roll, self.fov_degrees],
            projection: self.projection,
            lens_shift_x: std::mem::take(&mut self.lens_shift_x),
            off_axis: self.off_axis.take(),
            orbit: (self.orbit_target, self.orbit_distance),
        };
        (self.yaw, self.pitch) = self.angles_along(-front);
        (self.roll, self.fov_degrees, self.projection) = (0.0, lens_deg, Projection::Perspective);
        (self.mode, self.orbit_target, self.orbit_distance) = (CameraMode::Orbit, at, away);
        own
    }

    /// The person's own view again, after [`Camera::lend`].
    pub(crate) fn take_back(&mut self, own: OwnView) {
        (self.mode, self.transition, self.projection) = (own.mode, own.transition, own.projection);
        [self.yaw, self.pitch, self.roll, self.fov_degrees] = own.angles;
        (self.lens_shift_x, self.off_axis) = (own.lens_shift_x, own.off_axis);
        (self.orbit_target, self.orbit_distance) = own.orbit;
    }

    pub fn new() -> Self {
        Self {
            position: Vec3::new(0.0, 1.7, 0.0),
            yaw: 0.0,
            pitch: 0.0,
            up: Vec3::Y,
            surface_mode: false,
            surface_up: Vec3::Y,
            roll: 0.0,
            fov_degrees: 90.0,
            aspect: 16.0 / 9.0,
            near: 0.1,
            // Far plane pushed well past Sun distance (~1.496e11 m) so the
            // Sun and other inner-system bodies can be rendered from GEO
            // without being clipped. The previous 1e9 m value clipped at
            // about 1 million km, hiding everything beyond the Moon's
            // orbit. 1e12 m = 1 trillion metres, comfortably past Jupiter.
            far: 1_000_000_000_000.0,
            projection: Projection::Perspective,
            lens_shift_x: 0.0,
            exposure: 1.0,
            sunlit: 0.0,
            cover: [[0.0; 4]; 3], relief: [[0.0; 4]; 3], leaves: [[0.0; 4]; 2], sea: None, waves: [[0.0; 4]; 8],
            sky_up: Vec3::ZERO,
            view_drop: 0.0,
            view_offset: Vec3::ZERO,
            hit_shift: Vec3::ZERO,
            joint_shift: 0.0,
            tilt: Quat::IDENTITY,
            off_axis: None,
            photo: None,

            mode: CameraMode::FirstPerson,

            tp_distance: 3.0,
            tp_distance_min: 1.5,
            tp_distance_max: 8.0,
            tp_shoulder_offset: 0.5,
            tp_target: Vec3::new(0.0, 1.0, 0.0),

            orbit_target: Vec3::ZERO,
            orbit_distance: 10.0,
            orbit_distance_min: 1.0,
            orbit_distance_max: 1000.0,
            showroom_raise: 0.0,
            ortho_size: 10.0,

            world_position: DVec3::ZERO,

            transition: None,
        }
    }

    /// Direction the camera is looking (forward vector from yaw/pitch).
    ///
    /// In surface mode (`surface_mode`) the forward is built in the tangent
    /// basis of the local radial `surface_up` (yaw spins around the radial,
    /// pitch tilts toward/away from the ground); otherwise it uses the default
    /// world-Y basis (yaw about world Y, pitch about world X).
    pub fn forward(&self) -> Vec3 {
        self.toward(self.yaw, self.pitch)
    }

    /// Which way the picture looks: `forward`, or the photograph's own way while one is being made.
    pub fn view_dir(&self) -> Vec3 {
        self.photo.map_or_else(|| self.forward(), |p| self.toward(p.yaw, p.pitch))
    }

    /// The direction of these angles in the active basis.
    fn toward(&self, yaw: f32, pitch: f32) -> Vec3 {
        if self.surface_mode {
            return humanity_core::camera_angles::surface_forward(self.surface_up, yaw, pitch);
        }
        self.tilt * Vec3::new(yaw.sin() * pitch.cos(), pitch.sin(), -yaw.cos() * pitch.cos()).normalize()
    }

    /// Give the photograph's view the angles that look along `dir` in the active basis: called with where it
    /// looked before, whenever the basis changed under it.
    pub(crate) fn photo_looks(&mut self, dir: Option<Vec3>) {
        let Some(angles) = dir.filter(|d| d.dot(self.up).abs() < 0.999).map(|d| self.angles_along(d)) else { return };
        if let Some(view) = &mut self.photo {
            (view.yaw, view.pitch) = angles;
        }
    }

    /// The yaw and pitch that look along `dir` in the active basis (`toward` the other way round).
    pub(crate) fn angles_along(&self, dir: Vec3) -> (f32, f32) {
        if self.surface_mode {
            humanity_core::camera_angles::surface_look_angles(self.up, dir)
        } else {
            humanity_core::camera_angles::world_look_angles(self.tilt.inverse() * dir)
        }
    }

    /// Lean the picture by `tilt` (`Camera::tilt`). A planet's ground has its own up.
    pub fn set_tilt(&mut self, tilt: Quat) {
        self.tilt = tilt;
        if !self.surface_mode {
            self.up = tilt * Vec3::Y;
        }
    }

    /// Engage (or update) surface FPS mode with the given local radial `up`.
    /// On the transition INTO surface mode the current look direction is
    /// preserved (yaw/pitch are recomputed in the new tangent basis), so the
    /// view does not pop when the basis flips from world-Y to radial. Once
    /// engaged, subsequent calls just refresh the radial as the camera moves.
    pub fn set_surface_up(&mut self, up: Vec3) {
        let up = up.normalize_or_zero();
        if up.length_squared() < 0.5 {
            return;
        }
        let seen = self.photo.map(|_| self.view_dir());
        if self.surface_mode {
            // v0.909 (operator: "the transitions between the cameras keep
            // making me lose track of where I was aiming"): an up-vector
            // change used to keep yaw/pitch fixed, so the LOOK DIRECTION
            // rotated with the basis - across the radial->world-Y blend
            // band that swung the aim by up to 90 degrees. Preserve the
            // world-space forward instead: capture it in the OLD basis and
            // re-derive yaw/pitch in the new one. Skipped when looking
            // nearly straight along the new up (yaw degenerates there).
            let fwd = self.forward();
            self.surface_up = up;
            self.up = up;
            if fwd.dot(up).abs() < 0.999 {
                let (yaw, pitch) = humanity_core::camera_angles::surface_look_angles(up, fwd);
                self.yaw = yaw;
                self.pitch = pitch;
            }
        } else {
            let fwd = self.forward(); // world basis (surface_mode still false)
            self.surface_mode = true;
            self.surface_up = up;
            self.up = up;
            let (yaw, pitch) = humanity_core::camera_angles::surface_look_angles(up, fwd);
            self.yaw = yaw;
            self.pitch = pitch;
        }
        self.photo_looks(seen);
    }

    /// Rotate the current LOOK direction by `rot`, re-deriving yaw/pitch in
    /// the active basis (v0.994). While frame-locked on a spinning planet the
    /// aim must ride the GROUND, not the star field: `set_surface_up`
    /// preserves the world-space forward every frame, so without this
    /// per-frame spin nudge a standing player's view stayed pinned to the
    /// inertial frame - the terrain panned beneath them and the crosshair
    /// visibly tracked the sun (operator field report 2026-07-26). The
    /// frame-lock caller passes the spin DELTA for this frame.
    pub fn co_rotate_look(&mut self, rot: glam::Quat) {
        let fwd = rot * self.forward();
        let seen = self.photo.map(|_| rot * self.view_dir());
        if let Some(p) = &mut self.photo {
            p.offset = rot * p.offset;
        }
        self.photo_looks(seen);
        if self.surface_mode {
            if fwd.dot(self.up).abs() < 0.999 {
                let (yaw, pitch) = humanity_core::camera_angles::surface_look_angles(self.up, fwd);
                self.yaw = yaw;
                self.pitch = pitch;
            }
        } else {
            let (yaw, pitch) = humanity_core::camera_angles::world_look_angles(fwd);
            self.yaw = yaw;
            self.pitch = pitch;
        }
    }

    /// Leave surface FPS mode, restoring the default world-Y basis. The look
    /// direction is preserved across the change (yaw/pitch recomputed in the
    /// world basis), so returning to space / the ship does not pop the view.
    pub fn clear_surface(&mut self) {
        if !self.surface_mode {
            return;
        }
        let fwd = self.forward(); // surface basis
        let seen = self.photo.map(|_| self.view_dir());
        self.surface_mode = false;
        self.up = Vec3::Y;
        let (yaw, pitch) = humanity_core::camera_angles::world_look_angles(fwd);
        self.yaw = yaw;
        self.pitch = pitch;
        self.photo_looks(seen);
    }

    /// Right vector (perpendicular to forward and up).
    pub fn right(&self) -> Vec3 {
        self.forward().cross(self.up).normalize()
    }

    /// Horizontal forward (Y=0, for WASD movement).
    pub fn forward_xz(&self) -> Vec3 {
        Vec3::new(self.yaw.sin(), 0.0, -self.yaw.cos()).normalize()
    }

    /// WHERE THE WORLD IS SEEN FROM: the body's eye, or the photograph's or the ghost's while there is one. Whatever is drawn finer
    /// near you, or only near you, goes by this; whatever the game does with your body goes by `position`.
    pub fn seen_from(&self) -> Vec3 {
        self.position + self.photo.map_or(Vec3::ZERO, |p| p.offset)
    }

    /// Compute the effective camera position based on current mode.
    pub(crate) fn effective_position(&self) -> Vec3 {
        if let Some(o) = &self.off_axis {
            return o.eye;
        }
        if let Some(p) = &self.photo {
            return self.position + p.offset;
        }
        match self.mode {
            // A crouch lowers the eye we see from along the local up (rung 2a, `view_drop`).
            // Rung 2b: or from the drawn head (`view_offset`).
            CameraMode::FirstPerson => self.position - if self.surface_mode { self.surface_up } else { Vec3::Y } * self.view_drop + self.view_offset,
            CameraMode::ThirdPerson => {
                // Camera sits behind and above the character
                let back = -self.forward();
                let right = self.right();
                // The slight lift is along the local up: on a planet that is the radial, not +Y
                // (rung 2a, 2026-11-09).
                let up = if self.surface_mode { self.surface_up } else { Vec3::Y };
                self.tp_target
                    + back * self.tp_distance
                    + right * self.tp_shoulder_offset
                    + up * 0.5 // slight height offset
            }
            CameraMode::Orbit => {
                let back = -self.forward();
                self.orbit_target + back * self.orbit_distance
            }
        }
    }

    /// Where the picture is drawn from: the eye, the shift of a hit while one is felt, and a joint of the lowest floor's. Everything
    /// under src/renderer/ that draws asks this, so every pass agrees with [`Camera::view_matrix`]. The build
    /// camera, a mirror's and a change of view in progress have none.
    pub fn drawn_from(&self) -> Vec3 {
        let shifts = self.off_axis.is_none() && self.transition.is_none() && self.mode != CameraMode::Orbit;
        let round = if self.off_axis.is_none() && self.transition.is_none() { Vec3::Z * self.joint_shift } else { Vec3::ZERO };
        self.effective_position() + round + if shifts { self.hit_shift } else { Vec3::ZERO }
    }

    /// Compute the effective look-at target based on current mode.
    fn effective_target(&self) -> Vec3 {
        match self.mode {
            // From where the eye is drawn (a crouch's drop, the head's ride), so the view keeps its
            // pitch (it aimed from the standing eye before rung 2b, tilting a crouched view a little).
            CameraMode::FirstPerson => self.effective_position() + self.forward(),
            // Over the shoulder, looking the way the body's eyes look (character animation rung 1,
            // 2026-11-08): the aim is first person's, from behind and beside the body.
            CameraMode::ThirdPerson => self.effective_position() + self.forward(),
            CameraMode::Orbit => self.orbit_target,
        }
    }

    /// View matrix (world to camera space).
    pub fn view_matrix(&self) -> Mat4 {
        if let Some(o) = &self.off_axis {
            return o.view;
        }
        // During transition, interpolate between snapshot and current
        if let Some(ref t) = self.transition {
            let alpha = ease_in_out_cubic(t.elapsed / t.duration);
            let from_pos = t.from.position;
            let to_pos = self.effective_position();
            let pos = from_pos.lerp(to_pos, alpha);

            // Reconstruct "from" forward from snapshot yaw/pitch
            let from_fwd = Vec3::new(
                t.from.yaw.sin() * t.from.pitch.cos(),
                t.from.pitch.sin(),
                -t.from.yaw.cos() * t.from.pitch.cos(),
            ).normalize();
            let from_target = from_pos + from_fwd;
            let to_target = self.effective_target();
            let target = from_target.lerp(to_target, alpha);

            return glam::camera::rh::view::look_at_mat4(pos, target, self.rolled_up(target - pos));
        }

        let pos = self.effective_position();
        // The look as a direction, never rebuilt as `target - pos` (2026-12-18): out in the ship's
        // own frame the camera's numbers reach hundreds of kilometres, where one f32 step is
        // centimetres, and a direction recovered from a point one metre ahead is rounded to that
        // step (a review measured mouse-look moving in steps of up to 3.6 degrees at 750 km). Orbit
        // looks at its target, which is near.
        let dir = match self.mode {
            CameraMode::FirstPerson | CameraMode::ThirdPerson => self.view_dir(),
            CameraMode::Orbit => (self.orbit_target - pos).normalize(),
        };
        glam::camera::rh::view::look_to_mat4(self.drawn_from(), dir, self.rolled_up(dir))
    }

    /// The up vector with flight roll applied (v0.890): rotated around the
    /// look axis so the horizon banks. Identity when roll is 0 (the usual
    /// case) or the look axis is degenerate.
    fn rolled_up(&self, fwd: Vec3) -> Vec3 {
        let roll = self.photo.map_or(self.roll, |p| p.roll);
        if roll.abs() < 1e-4 || fwd.length_squared() < 1e-8 {
            return self.up;
        }
        Quat::from_axis_angle(fwd.normalize(), roll) * self.up
    }

    /// Projection matrix, moved sideways by `lens_shift_x` when it is set.
    pub fn projection_matrix(&self) -> Mat4 {
        if let Some(o) = &self.off_axis {
            return o.proj;
        }
        let proj = self.unshifted_projection();
        if self.lens_shift_x == 0.0 {
            proj
        } else {
            // clip.x += shift * clip.w, so NDC x moves by `shift` everywhere on screen.
            Mat4::from_translation(Vec3::new(self.lens_shift_x, 0.0, 0.0)) * proj
        }
    }

    /// The projection before any lens shift.
    fn unshifted_projection(&self) -> Mat4 {
        match self.projection {
            Projection::Perspective => {
                let fov = if let Some(ref t) = self.transition {
                    let alpha = ease_in_out_cubic(t.elapsed / t.duration);
                    let to_fov = self.fov_degrees;
                    lerp(t.from.fov_degrees, to_fov, alpha)
                } else {
                    self.fov_degrees
                };
                // Reverse-Z: swap near/far for better far-field depth precision
                glam::camera::rh::proj::directx::perspective(fov.to_radians(), self.aspect, self.far, self.near)
            }
            Projection::Orthographic => {
                let half_w = self.ortho_size * self.aspect;
                let half_h = self.ortho_size;
                glam::camera::rh::proj::directx::orthographic(-half_w, half_w, -half_h, half_h, self.near, self.far)
            }
        }
    }

    /// Combined view-projection matrix.
    pub fn view_projection_matrix(&self) -> Mat4 {
        self.projection_matrix() * self.view_matrix()
    }

    /// Build a world-space PICK RAY from a cursor pixel (for 3D selection). `cursor` is (x, y)
    /// in physical pixels (top-left origin); `viewport` is (width, height) in the same units.
    /// Returns (origin, direction-normalized). Unprojects the near + far clip points through
    /// the inverse view-projection; works in every camera mode (and for orthographic, the rays
    /// come out parallel). Reverse-Z aware: the near plane is clip z = 1.0, far is z = 0.0.
    /// (v0.466)
    pub fn pick_ray(&self, cursor: (f32, f32), viewport: (f32, f32)) -> (Vec3, Vec3) {
        let ndc_x = (cursor.0 / viewport.0.max(1.0)) * 2.0 - 1.0;
        let ndc_y = 1.0 - (cursor.1 / viewport.1.max(1.0)) * 2.0; // screen Y is flipped
        let inv = self.view_projection_matrix().inverse();
        let near = inv * glam::Vec4::new(ndc_x, ndc_y, 1.0, 1.0);
        let far = inv * glam::Vec4::new(ndc_x, ndc_y, 0.0, 1.0);
        let near = near.truncate() / near.w;
        let far = far.truncate() / far.w;
        (near, (far - near).normalize_or_zero())
    }

    /// Build GPU uniform data from current state (no point lights).
    /// Uses a default directional sun matching the former shader constants.
    pub fn uniforms(&self) -> CameraUniforms {
        let pos = self.drawn_from();
        let vp = self.view_projection_matrix().to_cols_array_2d();
        CameraUniforms {
            view_proj: vp,
            view_pos: [pos.x, pos.y, pos.z, 1.0],
            light_positions: [[0.0; 4]; 8],
            light_colors: [[0.0; 4]; 8],
            light_spot: [[0.0, -1.0, 0.0, -1.0]; 8],
            light_cone_inner: [[0.0; 4]; 8],
            light_count: [0.0, 0.0, 0.0, 0.0],
            // Default sun: warm sunlight from upper-right (same as former shader constants)
            sun_direction: [0.3, 1.0, 0.5, 2.5],
            sun_color: [1.0, 0.95, 0.9, 0.0],
            true_sun: [0.3, 1.0, 0.5, 0.0],
            moonlight: [0.0; 4],
            // Ocean disaster events: dead calm until the renderer pokes the
            // live rows (row 11 w = 0 means the shader skips the field).
            ocean_event: [[0.0; 4]; 14],
            prev_view_proj: vp,
            taa: [0.0; 4],
            taa_hash: [0.0; 4],
            ring_light: [[0.0; 4]; 2],
            lamp_reach: [[0.0; 4]; 2],
            ring_shade: [[0.0; 4]; 4],
            street_lamps: [[0.0; 4]; 8],
            ship_lines: [[0.0; 4]; 5],
            exposure: exposure_row(self.exposure, self.sunlit),
            cover: self.cover,
            relief: self.relief,
            sea: self.sea.map(|s| s.rows(self.drawn_from().as_dvec3())).unwrap_or_default(),
            waves: self.waves,
            ring_key: [[0.0; 4]; 2],
            leaves: self.leaves,
            planet_light: [[0.0; 4]; 2],
        }
    }

    /// Camera uniforms for the CELESTIAL pass (v0.450): same view + lighting as `uniforms`,
    /// but a HUGE far plane (1e13) so the solar system -- Earth (~42,000 km), the Sun + planets
    /// (AU scale), out to the outer system (tens of AU) -- is not clipped by the gameplay far
    /// (~500 m). Reverse-Z (near/far swapped) keeps far-field depth precision.
    pub fn celestial_uniforms(&self) -> CameraUniforms {
        let proj = self.celestial_projection();
        let mut u = self.uniforms();
        u.view_proj = (proj * self.view_matrix()).to_cols_array_2d();
        u.prev_view_proj = u.view_proj;
        u
    }

    /// The celestial pass's projection for this camera (see
    /// [`celestial_projection`]).
    pub fn celestial_projection(&self) -> Mat4 {
        celestial_projection(self.fov_degrees, self.aspect)
    }

    /// Start a smooth transition to a new camera mode.
    pub fn switch_mode(&mut self, new_mode: CameraMode) {
        if new_mode == self.mode {
            return;
        }

        // Snapshot current state
        let snapshot = CameraSnapshot {
            position: self.effective_position(),
            yaw: self.yaw,
            pitch: self.pitch,
            fov_degrees: self.fov_degrees,
        };

        // When switching from FP to TP, set tp_target to current position
        if self.mode == CameraMode::FirstPerson && new_mode == CameraMode::ThirdPerson {
            self.tp_target = self.position;
        }

        // When switching to orbit, set orbit_target to what we're looking at
        if new_mode == CameraMode::Orbit {
            self.orbit_target = match self.mode {
                CameraMode::FirstPerson => self.position + self.forward_xz() * 5.0,
                CameraMode::ThirdPerson => self.tp_target,
                CameraMode::Orbit => self.orbit_target,
            };
        }

        // Back to first person from third person or the orbit camera, the body is where it is:
        // third person walks `position` itself, as first person does (character animation rung 1,
        // 2026-11-08), and the orbit camera moves only the point it circles, so `position` is
        // left alone and the view eases back to it.
        // It used to be set to the other camera's eye (`effective_position`), which in the
        // shared world was a jump of any length: the relay corrected a 60 m third-person walk
        // and passed any orbit eye within its allowance, through walls (ship homes increment 4
        // review, M1). Every other caller that switches back stands the player somewhere itself
        // (the build editor's close, the showroom, Dev travel).

        self.transition = Some(CameraTransition {
            from: snapshot,
            elapsed: 0.0,
            duration: 0.4,
        });
        self.mode = new_mode;
    }

    /// Advance transition timer. Call once per frame with dt in seconds.
    pub fn update_transition(&mut self, dt: f32) {
        if let Some(ref mut t) = self.transition {
            t.elapsed += dt;
            if t.elapsed >= t.duration {
                self.transition = None;
            }
        }
    }
}

// ── Easing helpers ───────────────────────────────────────────

fn ease_in_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0_f32).powi(3) / 2.0
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

// ── Camera controller ────────────────────────────────────────

/// Handles input and updates the camera each frame.
/// Behavior changes based on the camera's current mode.
pub struct CameraController {
    pub speed: f32,
    /// How much faster Shift runs than walking: `SPRINT_FACTOR` until the walking pace is applied
    /// from data by `engine::walk_pace` (2026-11-09: a realistic 4 m/s run over a 1.4 m/s walk, or
    /// the simplified 9.5 over 5).
    pub sprint_factor: f32,
    /// Multiplier on movement speed from the player's active status effects
    /// (1.0 = normal). Set each frame by the main loop from the player's
    /// StatusEffects + the status-effect registry. Look/rotation is unaffected.
    pub speed_multiplier: f32,
    /// The jump's launch speed as a share of an unloaded one (BUG-136): 1.0
    /// normally, below 1 for a load in the Realistic carrying mode (more mass
    /// to launch), 0.0 when overloaded under gravity (no jump). Set each frame
    /// by `engine::carry_load` from `systems::encumbrance`.
    pub jump_scale: f32,
    /// WALKING speed as a share of normal for the carried load (BUG-136):
    /// 1.0 normally, below 1 when overloaded in the Realistic carrying mode.
    /// Kept apart from `speed_multiplier` on purpose: that one is the
    /// status-effect and gear fold and reaches every way of moving on a
    /// planet, while a load slows WALKING only (this walk, and the planet
    /// walk through `surface_move::carry_walk_factor`). Dev flight, the
    /// flight band, swimming and ladders never read it. Set each frame by
    /// `engine::carry_load`.
    pub carry_speed_factor: f32,
    /// How long a body aboard takes to gather its speed and to come to a stop, seconds; 0 is at once, as it was until
    /// 2026-12-28 (data/game.csv `walk_gathers_s` and `walk_stops_s`, set by engine/walk_pace.rs).
    pub walk_gathers_s: f32,
    pub walk_stops_s: f32,
    /// How fast the body goes over the floor now, metres a second (`gathered`).
    walk_velocity: Vec3,
    pub mouse_sensitivity: f32,
    /// Invert vertical mouse look (v0.909 - wired from Settings > Controls).
    pub invert_y: bool,
    // Movement keys held
    forward: bool,
    backward: bool,
    left: bool,
    right: bool,
    ascend: bool,
    descend: bool,
    // Mouse state
    mouse_left: bool,
    mouse_right: bool,
    mouse_middle: bool,
    mouse_delta: (f64, f64),
    scroll_delta: f32,
    // Mode switch requests (consumed by update_camera)
    switch_to_next: bool,
    switch_fp_tp: bool,
    switch_orbit: bool,
    toggle_ortho: bool,
    toggle_shoulder: bool,
    // Gravity / jump state (first-person mode)
    vertical_velocity: f32,
    is_grounded: bool,
    eye_height: f32,
    jump_speed: f32,
    /// Interior (ship / homestead) gravity in m/s^2. Data-driven from
    /// data/game.csv `gravity_m_s2` (set at startup + on hot-reload by
    /// lib.rs via `set_interior_gravity`); planet SURFACE gravity is a
    /// different path entirely (surface_move samples PlanetDef).
    interior_gravity: f32,
    /// World-Y the camera rests at when grounded (floor_y + eye_height). Set each frame
    /// by the main loop from the room the player is standing in; defaults to floor 0.
    ground_y: f32,
    /// Ladder CLIMB zone (v0.589): Some((base_floor, top_floor)) when the player stands at a ladder,
    /// set each frame by the main loop. While set AND an up/down input is held, the player moves
    /// vertically (gravity suspended) clamped to the ladder span -- so they climb to an upper deck.
    climb_zone: Option<(f32, f32)>,
    /// HELD BY AN INTERACTION (character animation rung 2b, 2026-11-10): Some(eye) while a granted
    /// interaction holds the body (seated, lying): the walk, gravity and falls stop, the eye stays
    /// where the interaction puts it (`engine::interact` eases it from where the player stood to
    /// the anchor and back), and only the mouse turns the view. The movement keys ask to get up
    /// (`wants_move`).
    pub held: Option<Vec3>,
    /// How far the view drops while held, metres (the seated or lying eye under the standing one),
    /// when the view does not ride the head (Reduce motion, or no body drawn).
    pub held_drop: f32,
    /// The first-person view rides the drawn head (rung 2b): the crouch's and the hold's own view
    /// drops are then none, the head carrying both (`Camera::view_offset`).
    pub view_from_head: bool,
    /// Character-showroom lock (v0.443): when true the orbit camera is FIXED on the avatar
    /// -- only a mouse drag spins it and the wheel zooms; WASD and panning are disabled.
    pub showroom_lock: bool,
    /// Dev fly mode (v0.791.x, Platform > Dev > Travel): free flight in first
    /// person -- full-3D movement along the look direction, Space up / Shift
    /// down, no gravity, no ground snap (lib.rs also skips wall collision +
    /// teleporter pads while this is on). Synced each frame from
    /// GuiState.cheat_fly_mode; cheats-gated there.
    pub fly_mode: bool,
    /// Dev fly speed multiplier (1.0..=1e9) on top of the base `speed`. Up to
    /// `LOCAL_FLY_MULT_MAX` the controller moves the local camera; above that,
    /// lib.rs moves `ship_world_pos` instead (see LOCAL_FLY_MULT_MAX).
    pub fly_speed_mult: f32,
    /// Q held (v0.890): bank left while flying. On foot Q keeps its old
    /// third-person shoulder-swap role.
    roll_left: bool,
    /// E held (v0.890): bank right while flying. On foot E stays the game's
    /// interact key (handled in lib.rs, not here).
    roll_right: bool,
    /// Synced from lib.rs's `surface_owns_translation` each frame (v0.962,
    /// the liftoff fix): in the CO-ROTATE band the frame-lock integrates all
    /// movement and this controller must not double-move; in the 100-1000 km
    /// BLEND band surface_mode stays true for the up-vector ease but nothing
    /// else owns translation, so the local fly path must run (below the FTL
    /// cap it used to freeze entirely there).
    pub surface_translation_owned: bool,
    /// The player's falls (2026-10-20, `systems::falls`): the landings both walks report,
    /// and whether each can hurt. lib.rs takes one a frame (`take_landing`).
    falls: humanity_core::physics::landing::FallWatch,
    /// Where this walk left the body's height last frame, to tell a fall from a placement:
    /// anything else that moves the body (a teleport, driving, the rig's camera hold) makes
    /// the landing after it hurt nobody.
    body_y: Option<f32>,
    /// The highest the body has been since it last stood, held on or was placed (falls): a
    /// landing's speed is v = sqrt(2 g h) from here. None while standing.
    fall_top: Option<f32>,
    /// The same for the planet walk: the radius `radial_step` left the body at last frame.
    surface_r: Option<f64>,
    /// How many landings `take_landing` has handed out since the game started, and the last
    /// one's speed, m/s (2026-10-20). Read only by the dev IPC's recorder (`falls`), so a rig
    /// can tell "the walk handed a landing to the body" from "nothing landed": both read the
    /// same on the body when the landing is too soft to hurt (scripts/verify-falls.js).
    landings_taken: u32,
    last_landing_m_s: Option<f32>,
    /// The underside of the floor slab over the body's head (world Y), or None (ship homes
    /// increment 7): a jump, or a climb, stops with the eye `HEAD_ABOVE_EYE_M` under it.
    /// Set each frame by the main loop and between a long frame's substeps (`Underfoot`).
    ceiling: Option<f32>,
    /// The body rides an elevator car (`engine::footing::elevator_tick`): Space and Shift choose
    /// its floor, so Space does not jump (plan decision 5). Set each frame by the main loop.
    on_lift: bool,
    /// The elevator's keys pressed since the main loop last took them (`take_lift_press`): +1 for
    /// Space, -1 for Shift, 0 for neither; the newer press wins.
    lift_press: i8,
    /// Crouching is on (character animation rung 2a, 2026-11-09; `crouching`): the key held, or,
    /// with `crouch_toggle`, the last press turned it on.
    crouch: bool,
    /// Crouch is a toggle (Settings > Controls > Crouch: Toggle, 2026-11-09): each press of the key
    /// turns it on or off, for someone who cannot hold a key. Hold by default.
    crouch_toggle: bool,
    /// The crouch key is down now (a toggle flips on the press, not on the key's repeats).
    crouch_key: bool,
    /// How fast crouching walks as a share of walking: the walking pace's crouch speed over its
    /// walk (`engine::walk_pace`, data/game.csv), `CROUCH_FACTOR` until applied.
    pub crouch_factor: f32,
    /// The planet walk moves the body this frame (the frame lock owns translation), and whether
    /// its last step stood on the ground (`surface_step`): `airborne` on a planet (rung 2a).
    on_planet_walk: bool,
    surface_grounded: bool,
    /// The keys of the photograph's view while photo mode is open (engine/photo_mode.rs), instead of the body's.
    pub photo: Option<PhotoKeys>,
}

/// How much slower crouching walks than walking until the walking pace applies data/game.csv's
/// crouch speeds (character animation rung 2a): the Realistic pace's 0.8 m/s over 1.4.
pub const CROUCH_FACTOR: f32 = 0.57;
/// How far the eye we see from lowers while crouching, metres (rung 2a): the view only; the body's
/// height in the world (its floor, its walls, what it can reach) stays the standing one. Measured
/// from the MakeHuman bodies in Quaternius's crouch idle, the head drops about this much.
pub const CROUCH_VIEW_DROP_M: f32 = 0.55;
/// How fast the view eases down and up, seconds (an exponential follow).
const CROUCH_VIEW_EASE_S: f32 = 0.12;

/// More than this between where the walk left the body and where it starts the next frame,
/// metres, and something else moved it (`CameraController::body_y`).
const PLACED_M: f32 = 0.01;
/// The same on a planet, metres of radius. The frame lock re-derives the anchor from the
/// camera each frame, and a step along the curved ground lifts it a hair; a teleport is km.
const SURFACE_PLACED_M: f64 = 0.5;
/// Hanging on a ladder (2026-10-20, falls): a body slower than this, m/s, holds on when the
/// climb keys are let go; one falling past faster than that does not catch it.
const LADDER_GRAB_M_S: f32 = 1.0;

impl CameraController {
    pub fn new(speed: f32, sensitivity: f32) -> Self {
        Self {
            speed,
            sprint_factor: SPRINT_FACTOR,
            speed_multiplier: 1.0,
            jump_scale: 1.0,
            carry_speed_factor: 1.0,
            walk_gathers_s: 0.0,
            walk_stops_s: 0.0,
            walk_velocity: Vec3::ZERO,
            mouse_sensitivity: sensitivity,
            invert_y: false,
            forward: false,
            backward: false,
            left: false,
            right: false,
            ascend: false,
            descend: false,
            mouse_left: false,
            mouse_right: false,
            mouse_middle: false,
            mouse_delta: (0.0, 0.0),
            scroll_delta: 0.0,
            switch_to_next: false,
            switch_fp_tp: false,
            switch_orbit: false,
            toggle_ortho: false,
            toggle_shoulder: false,
            vertical_velocity: 0.0,
            is_grounded: true,
            eye_height: 1.7,
            jump_speed: JUMP_SPEED_MPS,
            interior_gravity: GRAVITY_FALLBACK,
            ground_y: 1.7,
            climb_zone: None,
            held: None,
            held_drop: 0.0,
            view_from_head: false,
            showroom_lock: false,
            fly_mode: false,
            fly_speed_mult: 1.0,
            roll_left: false,
            roll_right: false,
            surface_translation_owned: true,
            falls: humanity_core::physics::landing::FallWatch::default(),
            body_y: None,
            fall_top: None,
            surface_r: None,
            landings_taken: 0,
            last_landing_m_s: None,
            ceiling: None,
            on_lift: false,
            lift_press: 0,
            crouch: false,
            crouch_toggle: false,
            crouch_key: false,
            crouch_factor: CROUCH_FACTOR,
            on_planet_walk: false,
            surface_grounded: true,
            photo: None,
        }
    }

    /// What the keys and the mouse asked of the photograph's view since this was last asked, while photo mode is
    /// open (`photo`): the held keys stay held.
    pub fn take_photo_keys(&mut self) -> Option<PhotoKeys> {
        let keys = self.photo.as_mut()?;
        let asked = *keys;
        (keys.turn, keys.wheel) = ((0.0, 0.0), 0.0);
        Some(asked)
    }

    /// The landing waiting to be given to the player's body (falls, 2026-10-20), m/s: lib.rs
    /// takes it once a frame and hands it to `systems::falls::player_landed`. None when nothing
    /// landed hard enough to count, or the landing could not hurt (flight, a placement, water).
    pub fn take_landing(&mut self) -> Option<f32> {
        let landing = self.falls.take();
        if let Some(v) = landing {
            self.landings_taken = self.landings_taken.saturating_add(1);
            self.last_landing_m_s = Some(v);
        }
        landing
    }

    /// The landings handed out so far (`take_landing`) and the last one's speed, m/s: the dev
    /// IPC's `falls` block (src/engine/body_probe.rs).
    pub fn landings_taken(&self) -> (u32, Option<f32>) {
        (self.landings_taken, self.last_landing_m_s)
    }

    /// The planet walk's half of the falls (2026-10-20): after `surface_move::radial_step`,
    /// lib.rs hands over the radius it started from (`r_before`), the radius the step ended at
    /// (`r_after`, `RadialStep::r`) and its landing (`RadialStep::landing`: the speed the ground
    /// stopped when it stopped a fall or the walker stands still on it, else None). Numbers, not
    /// the `RadialStep` itself, since the crate split's rung 0: the walk is the simulation's and
    /// the renderer may not reach up into it.
    /// `flying`: dev flight, the F9 hover, the flight band (10-100 km) or a rig's camera hold;
    /// a fall that began in any of them hurts nobody. `on_water`: the floor was the sea's
    /// surface (or the walker is in the water), which hurts nobody here either.
    pub fn surface_step(&mut self, r_before: f64, r_after: f64, landing: Option<f64>, flying: bool, on_water: bool) {
        // Moved by something other than the walk since last frame (dev travel, a teleport).
        let placed = self.surface_r.is_some_and(|r| (r_before - r).abs() > SURFACE_PLACED_M);
        self.surface_r = Some(r_after);
        // The planet walk's own "on the ground" (character animation rung 2a): a step the ground
        // stopped, or stood still on, has a landing.
        self.surface_grounded = landing.is_some() || flying;
        if flying || placed {
            self.falls.exempt();
        }
        if let Some(impact_m_s) = landing {
            self.falls.landed(impact_m_s, on_water);
        }
    }

    /// Apply a resolved game ACTION (2026-08-12, rebindable controls).
    /// lib.rs resolves the physical key against the user's keymap
    /// (`GuiState.prefs.keybinds`) and forwards the action, so rebinding
    /// forward from W to ArrowUp moves the camera without this file ever
    /// seeing a key code. Replaces the winit `process_keyboard` that
    /// hardcoded W/A/S/D/F/V/M/O/Q/E here.
    ///
    /// Context stays inside the controller: Jump doubles as fly-up, Sprint
    /// as fly-down, ShoulderSwap banks left while flying (v0.890), Interact
    /// banks right while flying. Non-camera actions are ignored. Desktop only: the keymap is
    /// native (the relay, which still compiles this module, reads no keys).
    #[cfg(feature = "native")]
    pub fn apply_action(&mut self, action: humanity_core::input::bindings::GameAction, pressed: bool) {
        use humanity_core::input::bindings::GameAction as A;
        if let Some(keys) = &mut self.photo {
            keys.take(action, pressed);
            return;
        }
        match action {
            A::MoveForward => self.forward = pressed,
            A::MoveBack => self.backward = pressed,
            A::MoveLeft => self.left = pressed,
            A::MoveRight => self.right = pressed,
            // A press (not a key repeat while held) is also an elevator key (`take_lift_press`).
            A::Jump => {
                if pressed && !self.ascend {
                    self.lift_press = 1;
                }
                self.ascend = pressed;
            }
            A::Sprint => {
                if pressed && !self.descend {
                    self.lift_press = -1;
                }
                self.descend = pressed;
            }
            // Mode switches (on press only)
            A::ToggleView if pressed => self.switch_fp_tp = true,
            A::OrbitCamera if pressed => self.switch_orbit = true,
            A::ToggleOrtho if pressed => self.toggle_ortho = true,
            // Q/E (v0.890): flight roll while flying; Q keeps its shoulder-swap
            // role on foot (press only). E on foot is the interact key, which
            // lives in lib.rs's game-input path, so only the fly arm is here.
            A::ShoulderSwap => {
                if self.fly_mode {
                    self.roll_left = pressed;
                } else if pressed {
                    self.toggle_shoulder = true;
                }
            }
            A::Interact if self.fly_mode => self.roll_right = pressed,
            // Held to crouch (character animation rung 2a, 2026-11-09), or with Crouch: Toggle
            // pressed once to crouch and again to stand (a held key's repeats change nothing).
            A::Crouch => {
                if self.crouch_toggle {
                    if pressed && !self.crouch_key {
                        self.crouch = !self.crouch;
                    }
                } else {
                    self.crouch = pressed;
                }
                self.crouch_key = pressed;
            }
            _ => {}
        }
    }

    /// Crouching: the crouch key held, on foot (not in dev flight). The walk then goes at the
    /// crouch pace, the view lowers, the body plays the crouch and the movement message says so
    /// (character animation rung 2a, 2026-11-09).
    pub fn crouching(&self) -> bool {
        self.crouch && !self.fly_mode
    }

    /// A movement key is held (WASD or jump): held by an interaction, it asks to get up
    /// (character animation rung 2b).
    pub fn wants_move(&self) -> bool {
        self.forward || self.backward || self.left || self.right || self.ascend
    }

    /// Crouch held (false, the default) or toggled (true). Leaving Toggle stands the person up
    /// unless the key is down now, so a switch never leaves them stuck crouching.
    pub fn set_crouch_toggle(&mut self, toggle: bool) {
        if self.crouch_toggle && !toggle {
            self.crouch = self.crouch_key;
        }
        self.crouch_toggle = toggle;
    }

    /// Off the ground: the walk has the body in the air (a jump, a fall), not on a ladder and not
    /// in dev flight. The body plays its jump and the movement message says so (rung 2a).
    pub fn airborne(&self) -> bool {
        if self.on_planet_walk {
            // On a planet the frame lock walks the body and `surface_step` says whether the
            // ground holds it; the aboard walk's flag is not kept there.
            return !self.surface_grounded && !self.fly_mode;
        }
        !self.is_grounded && !self.fly_mode && self.climb_zone.is_none()
    }

    /// Clear all held movement keys (v0.773). Called when a modal like the
    /// in-world chat panel opens: its early-return swallows the key-RELEASE
    /// events, so without this a key held at open-time (e.g. W while running)
    /// stays logically pressed and the player drifts after the panel closes.
    pub fn stop_movement(&mut self) {
        self.forward = false;
        self.backward = false;
        self.left = false;
        self.right = false;
        self.ascend = false;
        self.descend = false;
        self.roll_left = false;
        self.roll_right = false;
        self.lift_press = 0;
        self.crouch = false;
    }

    /// Process a mouse button event from winit.
    #[cfg(feature = "native")]
    pub fn process_mouse_button(
        &mut self,
        button: winit::event::MouseButton,
        state: winit::event::ElementState,
    ) {
        let pressed = state == winit::event::ElementState::Pressed;
        match button {
            winit::event::MouseButton::Left => self.mouse_left = pressed,
            winit::event::MouseButton::Right => self.mouse_right = pressed,
            winit::event::MouseButton::Middle => self.mouse_middle = pressed,
            _ => {}
        }
    }

    /// Process a keyboard event from string key names (WASM-friendly).
    pub fn process_key(&mut self, key_code: &str, pressed: bool) {
        match key_code {
            "KeyW" => self.forward = pressed,
            "KeyS" => self.backward = pressed,
            "KeyA" => self.left = pressed,
            "KeyD" => self.right = pressed,
            "Space" => self.ascend = pressed,
            "ShiftLeft" | "ShiftRight" => self.descend = pressed,
            "Tab" if pressed => self.switch_to_next = true,
            "KeyF" | "KeyV" if pressed => self.switch_fp_tp = true,
            "KeyM" if pressed => self.switch_orbit = true,
            "KeyO" if pressed => self.toggle_ortho = true,
            "KeyQ" => {
                if self.fly_mode {
                    self.roll_left = pressed;
                } else if pressed {
                    self.toggle_shoulder = true;
                }
            }
            "KeyE" if self.fly_mode => self.roll_right = pressed,
            _ => {}
        }
    }

    /// Set mouse button state (WASM-friendly). button: 0=left, 1=middle, 2=right.
    pub fn set_mouse_button(&mut self, button: i32, pressed: bool) {
        match button {
            0 => self.mouse_left = pressed,
            1 => self.mouse_middle = pressed,
            2 => self.mouse_right = pressed,
            _ => {}
        }
    }

    /// Accumulate mouse motion delta.
    pub fn process_mouse_motion(&mut self, dx: f64, dy: f64) {
        self.mouse_delta.0 += dx;
        self.mouse_delta.1 += dy;
    }

    /// Accumulate scroll wheel delta (positive = zoom in).
    pub fn process_scroll(&mut self, delta: f32) {
        self.scroll_delta += delta;
    }

    /// Apply accumulated input to the camera. Call once per frame with dt in seconds. The aboard
    /// walk stands on the floor last given to `set_ground_floor`, as one step however long the
    /// frame: the main loop uses `update_camera_with_floor` instead.
    pub fn update_camera(&mut self, camera: &mut Camera, dt: f32) {
        self.update_camera_with_floor(camera, dt, None);
    }

    /// `update_camera`, with the floor under the body for the aboard walk (BUG-207): `floor_at` is
    /// the floor under a point (`FloorAt`). The main loop gives the floor before the walk moves the
    /// body (`set_ground_floor`), as it always did; with `floor_at`, a frame that would carry the
    /// body further than [`WALK_SUBSTEP_M`] is walked as that many shorter steps, asking `floor_at`
    /// between them, so a slow frame walks over every stair tread a fast one does. Without it, or
    /// for a frame that moves the body no further, one step: the walk exactly as it was.
    pub fn update_camera_with_floor(&mut self, camera: &mut Camera, dt: f32, floor_at: Option<FloorAt<'_>>) {
        // Handle mode switch requests
        if self.switch_to_next {
            self.switch_to_next = false;
            let next = camera.mode.next();
            camera.switch_mode(next);
        }
        if self.switch_fp_tp {
            self.switch_fp_tp = false;
            let target = match camera.mode {
                CameraMode::FirstPerson => CameraMode::ThirdPerson,
                CameraMode::ThirdPerson => CameraMode::FirstPerson,
                CameraMode::Orbit => CameraMode::FirstPerson,
            };
            camera.switch_mode(target);
        }
        if self.switch_orbit {
            self.switch_orbit = false;
            let target = if camera.mode == CameraMode::Orbit {
                CameraMode::FirstPerson
            } else {
                CameraMode::Orbit
            };
            camera.switch_mode(target);
        }
        if self.toggle_ortho {
            self.toggle_ortho = false;
            if camera.mode == CameraMode::Orbit {
                camera.projection = match camera.projection {
                    Projection::Perspective => Projection::Orthographic,
                    Projection::Orthographic => Projection::Perspective,
                };
            }
        }
        if self.toggle_shoulder {
            self.toggle_shoulder = false;
            if camera.mode == CameraMode::ThirdPerson {
                camera.tp_shoulder_offset = -camera.tp_shoulder_offset;
            }
        }

        // Advance transition
        camera.update_transition(dt);

        // Consume deltas
        let (mut dx, mut dy) = std::mem::take(&mut self.mouse_delta);
        let mut scroll = std::mem::take(&mut self.scroll_delta);
        if let Some(keys) = &mut self.photo {
            // The mouse turns the photograph's view while the right button is held, and a ghost's always, never the body.
            if self.mouse_right || keys.free {
                let k = self.mouse_sensitivity * 0.01;
                keys.turn.0 += dx as f32 * k;
                keys.turn.1 += dy as f32 * if self.invert_y { k } else { -k };
            }
            keys.wheel += scroll;
            (dx, dy, scroll) = (0.0, 0.0, 0.0);
        }

        match camera.mode {
            // Third person walks the same body as first person (character animation rung 1,
            // 2026-11-08): the walk, the floor, gravity and falls are first person's, and the
            // camera then stands behind the body (`tp_target` follows it; the wheel sets how far).
            // Before, third person's WASD moved only the camera, with no collision and no figure,
            // so the body stood still while the camera roamed (the M1 review's arrangement).
            mode @ (CameraMode::FirstPerson | CameraMode::ThirdPerson) => {
                // Crouching lowers the eye we see from (character animation rung 2a): the view
                // only, eased, while the body's height in the world stays the standing one.
                // Held seated or lying (rung 2b), the hold's drop; riding the head, none (the head's
                // own height carries the crouch and the seat).
                let want = if self.view_from_head {
                    0.0
                } else if self.held.is_some() {
                    self.held_drop
                } else if self.crouching() {
                    CROUCH_VIEW_DROP_M
                } else {
                    0.0
                };
                let k = 1.0 - (-dt.max(0.0) / CROUCH_VIEW_EASE_S).exp();
                camera.view_drop += (want - camera.view_drop) * k;
                // Falls (2026-10-20): moved since this walk last left it (driving, a teleport,
                // the rig's hold) is a placement, not a fall. On a planet the frame lock moves
                // the body and `surface_step` keeps watch instead.
                let surface_owned = camera.surface_mode && self.surface_translation_owned;
                if !surface_owned && self.body_y.is_some_and(|y| (camera.position.y - y).abs() > PLACED_M) {
                    self.falls.exempt();
                    self.fall_top = None;
                }
                self.update_first_person(camera, dt, dx, dy, floor_at);
                self.body_y = Some(camera.position.y);
                if mode == CameraMode::ThirdPerson {
                    self.follow_body(camera, scroll);
                }
            }
            CameraMode::Orbit => {
                self.update_orbit(camera, dt, dx, dy, scroll);
            }
        }
    }

    /// Set the floor the player is standing on (world Y of the room floor). The grounded
    /// rest height becomes `floor_y + eye_height`. Called each frame by the main loop from
    /// the room the player is in, so walking between rooms keeps you on their floors.
    pub fn set_ground_floor(&mut self, floor_y: f32) {
        self.ground_y = floor_y + self.eye_height;
    }

    /// The floor the player currently rests on (world Y), i.e. the inverse of `set_ground_floor`.
    /// The structure footing sampler (v0.584) reads this to cap how high a single step-up may be.
    pub fn ground_floor(&self) -> f32 {
        self.ground_y - self.eye_height
    }

    /// Set (or clear) the ladder CLIMB zone (v0.589): Some((base_floor, top_floor)) when the player
    /// is at a ladder. Set each frame by the main loop from the structure pieces near the player.
    pub fn set_climb_zone(&mut self, zone: Option<(f32, f32)>) {
        self.climb_zone = zone;
    }

    /// Interior (ship / homestead) gravity in m/s^2, from data/game.csv's
    /// `gravity_m_s2` row. lib.rs calls this at startup and again when the
    /// file hot-reloads, so the knob is live-tunable like the file's header
    /// always promised. Clamped to the CSV's own declared 0..50 range; a
    /// zero would make jumps one-way trips, so the floor is a whisper above.
    pub fn set_interior_gravity(&mut self, g: f32) {
        if g.is_finite() {
            self.interior_gravity = g.clamp(0.01, 50.0);
        }
    }

    /// The gravity this controller's walk applies, m/s^2 (the carry limit
    /// follows it: `engine::carry_load`, BUG-136).
    pub fn interior_gravity(&self) -> f32 {
        self.interior_gravity
    }

    /// Eye height (camera Y above the feet). The footing sampler uses it to get the player's ACTUAL
    /// feet height (`camera.y - eye_height`) -- which, unlike `ground_floor()`, tracks the live
    /// climbed height, so a deck at a ladder top is reachable. (v0.589)
    pub fn eye_height(&self) -> f32 {
        self.eye_height
    }

    /// The height a step up is measured from (`engine::footing::STEP_UP_M`), for a body whose eye is
    /// at `eye_y`: the floor it rests on, so a JUMP cannot carry it onto a tall box (v0.584); but
    /// at a ladder its live feet, so the deck at the ladder's top is reachable as it climbs (the
    /// rest floor lags at the base, v0.589). `max` never lowers it. Stairs need neither: a body is
    /// grounded on each tread, so the rest floor already tracks them. The main loop asks it before
    /// the walk and the walk between its substeps (BUG-207).
    pub fn step_up_from(&self, eye_y: f32) -> f32 {
        if self.in_climb_zone() {
            (eye_y - self.eye_height).max(self.ground_floor())
        } else {
            self.ground_floor()
        }
    }

    /// Is the player currently at a ladder (climb zone set)? The footing sampler uses LIVE height for
    /// the step-up cap ONLY while climbing -- so a deck at the ladder top is reachable -- but the
    /// lagging rest floor otherwise, so a normal JUMP can't cheese you up a tall box. (v0.589)
    pub fn in_climb_zone(&self) -> bool {
        self.climb_zone.is_some()
    }

    /// Is the body ON the ladder (ship homes increment 7): at one (`in_climb_zone`) with its eye
    /// at `eye_y` off the floor it rests on, climbing or holding on. Standing at a ladder's foot
    /// or at its top on a floor is not. A ladder hatch's gate lets only such a body through
    /// (`engine::footing::ladder_gates`), and only such a body climbs DOWN with Shift: on a floor,
    /// Shift is a sprint.
    pub fn on_ladder(&self, eye_y: f32) -> bool {
        self.climb_zone.is_some() && eye_y > self.ground_y + PLACED_M
    }

    /// Set (or clear) the underside of the floor slab over the body's head (world Y; ship homes
    /// increment 7, `engine::footing::Footing::ceiling_over`): the walk keeps the eye
    /// `HEAD_ABOVE_EYE_M` under it, so a jump under a floor bumps its head and comes down.
    pub fn set_ceiling(&mut self, ceiling: Option<f32>) {
        self.ceiling = ceiling;
    }

    /// The body rides an elevator car (`engine::footing::elevator_tick`): Space and Shift choose
    /// its floor while it does, so Space does not jump.
    pub fn set_on_lift(&mut self, on: bool) {
        self.on_lift = on;
    }

    /// The underside of the floor slab over the body's head the walk keeps the eye under
    /// (`set_ceiling`), or None. Read by the dev IPC's storey probe (engine/storey_probe.rs).
    pub fn ceiling(&self) -> Option<f32> {
        self.ceiling
    }

    /// Whether the body rides an elevator car this frame (`set_on_lift`). Read by the dev IPC's
    /// storey probe (engine/storey_probe.rs).
    pub fn on_lift(&self) -> bool {
        self.on_lift
    }

    /// The elevator key pressed since the last call, and forgotten: +1 Space, -1 Shift, 0 none.
    /// The main loop takes it every frame and the elevators act on it only for a rider
    /// (`engine::footing::elevator_tick`), so a jump pressed elsewhere is never saved up for one.
    pub fn take_lift_press(&mut self) -> i8 {
        std::mem::take(&mut self.lift_press)
    }

    /// True when something other than this walk moved the body's height since the walk last left
    /// it (a welcome, a correction, Respawn, a teleporter, the rig): the test the falls use to tell
    /// a placement from a fall. The main loop then measures the step up from the feet where the
    /// body was put (`engine::footing::Footing::reseat`), not from the floor it stood on before.
    pub fn placed_since_walk(&self, eye_y: f32) -> bool {
        self.body_y.is_some_and(|y| (eye_y - y).abs() > PLACED_M)
    }

    /// The walking gait (2026-09-27): whether a walk key is held, and whether
    /// Shift (sprint on foot) is held with it. The body heat model bills a
    /// standing, walking or sprinting body by it (`engine::survival_env`).
    pub fn gait(&self) -> (bool, bool) {
        let moving = self.forward || self.backward || self.left || self.right;
        (moving, moving && self.descend)
    }

    /// Dev fly mode wish direction (v0.791.x): the normalized movement intent
    /// from the held keys, in full 3D -- forward/backward along the camera's
    /// real look direction (pitch included), left/right strafe, Space +Y,
    /// Shift -Y. Zero when nothing is held. Public so lib.rs can apply the
    /// world-scale (ship_world_pos) share of an FTL flight with the same
    /// intent the local share uses.
    pub fn fly_wish_dir(&self, camera: &Camera) -> Vec3 {
        self.fly_wish_dir_up(camera, Vec3::Y)
    }

    /// `fly_wish_dir` with a caller-supplied UP axis (v0.923, operator:
    /// "the moment I press space the planet and I seem to decouple"): in a
    /// planet's flight band Space/Shift must thrust along the LOCAL RADIAL
    /// up. World +Y is TANGENTIAL at the equator, so the old fixed axis
    /// slid you along the surface instead of lifting you - which read as
    /// instantly losing the planet's frame.
    pub fn fly_wish_dir_up(&self, camera: &Camera, up: Vec3) -> Vec3 {
        let forward = camera.forward();
        let right = camera.right();
        let mut wish = Vec3::ZERO;
        if self.forward { wish += forward; }
        if self.backward { wish -= forward; }
        if self.right { wish += right; }
        if self.left { wish -= right; }
        if self.ascend { wish += up; }
        if self.descend { wish -= up; }
        if wish.length_squared() > 0.0 {
            wish.normalize()
        } else {
            Vec3::ZERO
        }
    }

    /// Surface-walk wish direction (task #76 increment 1): the movement intent
    /// for standing on a planet. WASD moves in the TANGENT PLANE (the camera's
    /// forward/right with their radial component removed, so you walk along the
    /// ground rather than into or out of it); Space adds +up (radial) and Shift
    /// -up. Returned in WORLD space and DELIBERATELY not normalized: the main
    /// loop's frame-lock splits it into a tangential part (walk) and a radial
    /// part (thrust/gravity), so the up-component magnitude must survive. Zero
    /// when nothing is held.
    pub fn surface_wish_dir(&self, camera: &Camera) -> Vec3 {
        let up = camera.up;
        let strip = |v: Vec3| (v - up * v.dot(up)).normalize_or_zero();
        let f_t = strip(camera.forward());
        let r_t = strip(camera.right());
        let mut wish = Vec3::ZERO;
        if self.forward { wish += f_t; }
        if self.backward { wish -= f_t; }
        if self.right { wish += r_t; }
        if self.left { wish -= r_t; }
        if self.ascend { wish += up; }
        if self.descend { wish -= up; }
        wish
    }

    /// First-person: WASD walks (Shift = sprint), Space = jump, gravity pulls you to the
    /// floor. Mouse rotates the view. (Was free-fly noclip: Shift floated you down and
    /// Space up with no sprint, the operator's BUG-039.) `floor_at`: the floor under a point, for
    /// a long frame's substeps (`update_camera_with_floor`, BUG-207).
    fn update_first_person(
        &mut self,
        camera: &mut Camera,
        dt: f32,
        mouse_dx: f64,
        mouse_dy: f64,
        mut floor_at: Option<FloorAt<'_>>,
    ) {
        // Mouse look (always active in FP mode — cursor is grabbed)
        let dy_sign = if self.invert_y { 1.0 } else { -1.0 };
        camera.yaw += mouse_dx as f32 * self.mouse_sensitivity * 0.01;
        camera.pitch += dy_sign * mouse_dy as f32 * self.mouse_sensitivity * 0.01;
        let max_pitch = std::f32::consts::FRAC_PI_2 - 0.01;
        camera.pitch = camera.pitch.clamp(-max_pitch, max_pitch);

        // ── Flight roll (v0.890, operator: "add roll left/right to space
        // using the Q and E keys") ── Q banks left, E banks right, only while
        // flying. On foot (or when fly mode ends) the horizon eases back
        // level, so a rolled space approach never leaves a tilted walk view.
        if self.fly_mode && !camera.surface_mode {
            let dir = (self.roll_right as i32 - self.roll_left as i32) as f32;
            if dir != 0.0 {
                camera.roll = (camera.roll + dir * FLY_ROLL_RATE * dt)
                    .rem_euclid(std::f32::consts::TAU);
            }
        } else if camera.roll != 0.0 {
            // Ease level through the nearest way around the circle.
            let mut r = camera.roll;
            if r > std::f32::consts::PI {
                r -= std::f32::consts::TAU;
            }
            r *= (-(6.0 * dt)).exp();
            camera.roll = if r.abs() < 0.002 { 0.0 } else { r.rem_euclid(std::f32::consts::TAU) };
        }

        // ── Held by an interaction (character animation rung 2b) ── seated or lying: the eye
        // stays where the interaction puts it, nothing falls, and only the mouse look above applies.
        if let Some(eye) = self.held {
            camera.position = eye;
            self.vertical_velocity = 0.0;
            self.is_grounded = true;
            self.falls.supported();
            self.fall_top = None;
            return;
        }

        // ── Planetary surface FPS (task #76 increment 1) ── When the main
        // loop's frame-lock OWNS translation (co-rotate band: walk + gravity
        // move the anchor so the ground never slides), leave position alone;
        // only the mouse look above applies. v0.962: the ownership flag, not
        // surface_mode - surface_mode stays true through the 100-1000 km
        // blend band purely for the up-vector ease, and below the FTL cap
        // this early-return used to FREEZE all movement there.
        if camera.surface_mode && self.surface_translation_owned {
            self.vertical_velocity = 0.0;
            self.is_grounded = false;
            self.fall_top = None; // the planet walk keeps its own watch (surface_step)
            self.on_planet_walk = true;
            return;
        }
        self.on_planet_walk = false;

        // ── Dev fly mode (v0.791.x) ── free flight: W/S along the full look
        // direction (pitch included, so looking at a planet and holding W goes
        // there), A/D strafe, Space up, Shift down. No gravity, no ladder, no
        // ground snap. Status-effect / gear speed modifiers are deliberately
        // ignored -- this is a dev inspection tool, not gameplay movement.
        if self.fly_mode {
            // v0.962 (operator: "I can't seem to go straight up off the
            // planet"): in the blend band Space must thrust along the SAME
            // eased up the camera basis uses (radial at 100 km -> world Y at
            // 1000 km), not raw world +Y. At southern latitudes +Y points
            // mostly sideways-and-DOWN relative to the ground, which read as
            // zooming laterally at fixed altitude until the equator flipped
            // the sign. camera.up carries the eased axis while surface_mode
            // is on; elsewhere it is world Y by construction.
            let up_axis = if camera.surface_mode { camera.up } else { Vec3::Y };
            let wish = self.fly_wish_dir_up(camera, up_axis);
            // Only the LOCAL share of the multiplier is applied to the f32
            // camera position; the world-scale share (above the cap) moves
            // ship_world_pos in engine/frame_house_power.rs (see
            // LOCAL_FLY_MULT_MAX), or, riding the ship's own frame, the camera
            // within it (2026-12-18). Either way that step is taken there, so
            // the local camera intentionally stays still here.
            if wish.length_squared() > 0.0 && self.fly_speed_mult <= LOCAL_FLY_MULT_MAX {
                camera.position += wish * self.speed * self.fly_speed_mult.max(1.0) * dt;
            }
            // Land cleanly when fly mode turns off: no stale fall velocity.
            self.vertical_velocity = 0.0;
            self.is_grounded = false;
            // A fall that begins in dev flight (fly mode switched off in the air) hurts nobody.
            self.falls.exempt();
            self.fall_top = None;
            return;
        }

        // WASD movement relative to camera facing (horizontal only)
        let forward = camera.forward_xz();
        let right = forward.cross(Vec3::Y).normalize();

        let mut velocity = Vec3::ZERO;
        if self.forward { velocity += forward; }
        if self.backward { velocity -= forward; }
        if self.right { velocity += right; }
        if self.left { velocity -= right; }

        // Shift = SPRINT (hold to move faster). `speed_multiplier` carries status-effect
        // modifiers (well_nourished speeds up, thirsty/flu slow down), and
        // `carry_speed_factor` the carried load's (BUG-136, walking only).
        // Crouching walks at the crouch pace and never sprints (character animation rung 2a).
        let crouching = self.crouching();
        let sprint = if self.descend && !crouching { self.sprint_factor } else { 1.0 };
        let crouch = if crouching { self.crouch_factor } else { 1.0 };
        let move_speed = self.speed * sprint * crouch * self.speed_multiplier * self.carry_speed_factor;
        // The way the keys point, unit length; None when they point nowhere.
        let wish = if velocity.length_squared() > 0.0 { Some(velocity.normalize()) } else { None };
        let (wish, move_speed) = self.gathered(wish, move_speed, dt);

        // ── Substeps (BUG-207, 2026-10-20) ── A frame that would carry the body further than
        // WALK_SUBSTEP_M is walked as that many shorter steps, with the floor under the body asked
        // again between them (`floor_at`, the main loop's footing). The floor used to be asked
        // once a frame, before the move, so a stride longer than a stair tread could land past a
        // tread and never stand on it: a low frame rate skipped treads on the way up (and at
        // 100 ms frames a sprint, each stride rising past the 0.6 m step-up, could not climb the
        // stairs at all), and walking on off the top fell from the tread below it, landing slower
        // than at a high frame rate. Each step is what a frame used to be (move, ladder, jump,
        // gravity, land) on its share of `dt`, so a slow frame walks the way a fast machine's
        // frames do. The rules are untouched; only the step is shorter. A frame that moves the
        // body no further than one step, every frame at 60 a second walking or sprinting, is that
        // one step exactly as before (`dt / 1` is `dt`).
        let stride = if wish.is_some() { move_speed * dt } else { 0.0 };
        let steps = if floor_at.is_some() && stride > WALK_SUBSTEP_M {
            ((stride / WALK_SUBSTEP_M).ceil() as u32).clamp(1, MAX_WALK_SUBSTEPS)
        } else {
            1
        };
        let step_dt = dt / steps as f32;
        for i in 0..steps {
            if i > 0 {
                if let Some(f) = floor_at.as_deref_mut() {
                    let step_from = self.step_up_from(camera.position.y);
                    let under = f(camera.position, step_from);
                    if let Some(floor) = under.floor {
                        self.set_ground_floor(floor);
                    }
                    self.ceiling = under.ceiling;
                }
            }
            self.walk_step(camera, wish, move_speed, step_dt);
        }
    }

    /// A BODY GATHERS SPEED AND COMES TO A STOP (operator, 2026-12-28: "movement looks unnatural/sudden. No like windup or
    /// anything"). The keys say where to and how fast; the body's own speed follows them, quickly at first and then ever less,
    /// so that nineteen parts in twenty are there after `walk_gathers_s`, or gone after `walk_stops_s`. The way it goes and how
    /// fast, now. The stride is read from how the body really moves, so the first steps are slow ones by themselves.
    /// (The walk on a planet goes by it too: engine/frame_planet_walk.rs, `on_foot`.)
    pub(crate) fn gathered(&mut self, wish: Option<Vec3>, speed: f32, dt: f32) -> (Option<Vec3>, f32) {
        let want = wish.map_or(Vec3::ZERO, |w| w * speed);
        let takes = if want.length() >= self.walk_velocity.length() { self.walk_gathers_s } else { self.walk_stops_s };
        if takes <= 0.0 {
            self.walk_velocity = want;
            return (wish, speed);
        }
        self.walk_velocity = want + (self.walk_velocity - want) * (-3.0 * dt / takes).exp();
        let now = self.walk_velocity.length();
        if wish.is_none() && now < 0.05 {
            self.walk_velocity = Vec3::ZERO;
            return (None, 0.0);
        }
        (self.walk_velocity.try_normalize().or(wish), now)
    }

    /// One step of the aboard walk, `dt` seconds of it: a whole frame, or a share of a long one
    /// (`update_first_person`'s substeps, BUG-207). WASD moves the body along `wish` at
    /// `move_speed`; then a ladder holds it, or Space jumps and gravity brings it down onto the
    /// floor (`ground_y`); and whichever it was, the head stays under the slab over it
    /// (`keep_head_under_ceiling`, ship homes increment 7).
    fn walk_step(&mut self, camera: &mut Camera, wish: Option<Vec3>, move_speed: f32, dt: f32) {
        self.walk_step_moves(camera, wish, move_speed, dt);
        self.keep_head_under_ceiling(camera);
    }

    /// THE HEAD CLAMP (ship homes increment 7, plan section 3): with a floor slab over the body
    /// (`ceiling`), the eye goes no higher than `HEAD_ABOVE_EYE_M` under its underside, and a body
    /// rising into it stops rising, so a jump under the upper floor bumps its head and comes down
    /// instead of passing up through 0.25 m of floor (at 1 g a jump lifts the eye 1.27 m, the head
    /// to about 3.1 m, over the 2.75 m underside of a slab at 3.0). Never below the floor the body
    /// rests on: a body standing up into a slab (a placement under a low one) is not pushed down
    /// through its own floor. The highest a fall is measured from comes down with it, so a bumped
    /// jump lands from the height it really reached.
    fn keep_head_under_ceiling(&mut self, camera: &mut Camera) {
        let Some(ceiling) = self.ceiling else { return };
        let max_eye = (ceiling - HEAD_ABOVE_EYE_M).max(self.ground_y);
        if camera.position.y > max_eye {
            camera.position.y = max_eye;
            self.vertical_velocity = self.vertical_velocity.min(0.0);
            self.fall_top = self.fall_top.map(|t| t.min(max_eye));
        }
    }

    /// `walk_step` without the head clamp: the move, the ladder, the jump and gravity.
    fn walk_step_moves(&mut self, camera: &mut Camera, wish: Option<Vec3>, move_speed: f32, dt: f32) {
        if let Some(wish) = wish {
            let velocity = wish * move_speed * dt;
            // Horizontal only — gravity owns Y so a sprint can't cancel a jump.
            camera.position.x += velocity.x;
            camera.position.z += velocity.z;
        }

        // ── Ladder climb (v0.589) ──
        // At a ladder (climb_zone set) WITH an up/down input held, move vertically + suspend gravity,
        // clamped to the ladder span -- so you climb to an upper deck. Space = up, Shift = down. No
        // input at its foot is ordinary walking, so you can still walk past one; part way up, no
        // input holds on (HANGING ON, below, 2026-10-20).
        if let Some((base, top)) = self.climb_zone {
            let lo = base + self.eye_height;
            let hi = top + self.eye_height + 0.2; // eye can reach just over the top rung
            // Only ENGAGE the ladder when the camera is already near its span -- if you jumped in
            // from above or arrived from below, fall through to gravity and LAND first, so the clamp
            // never teleport-snaps you onto the ladder. (v0.589 review fix)
            let near = camera.position.y >= lo - 0.5 && camera.position.y <= hi + 0.5;
            // SHIFT CLIMBS DOWN ONLY ON THE LADDER (ship homes increment 7): standing on a floor
            // at a ladder's top (or its foot), Shift is a sprint like anywhere else, so walking
            // past the top of a ladder on the upper floor never takes you down it. To go down from
            // the top, press Space to step onto its top rungs first (`engine::footing::ladder_gates`).
            let descend = self.descend && self.on_ladder(camera.position.y);
            if near && (self.ascend || descend) {
                let climb = self.speed * 0.6 * dt;
                if self.ascend {
                    camera.position.y += climb;
                }
                if descend {
                    camera.position.y -= climb;
                }
                camera.position.y = camera.position.y.clamp(lo, hi);
                self.vertical_velocity = 0.0;
                self.is_grounded = false;
                self.falls.supported();
                self.fall_top = None;
                return; // skip gravity this step -- the ladder holds you
            }
            // HANGING ON (falls, 2026-10-20). Let go of the climb keys part way up and you hold
            // on where you are, as on a real ladder, instead of dropping to the floor: since
            // falls hurt, letting go of Space near the top of the homestead's 3 m ladder would
            // otherwise break an ankle. Only off the floor (standing at its foot, or walking
            // past at either deck, is ordinary walking) and only for a body not already
            // falling (one dropping past the ladder does not catch it). Step away from the
            // ladder and you fall from where you hung.
            let off_floor = camera.position.y > self.ground_y + PLACED_M;
            if near && off_floor && self.vertical_velocity.abs() < LADDER_GRAB_M_S {
                self.vertical_velocity = 0.0;
                self.is_grounded = false;
                self.falls.supported();
                self.fall_top = None;
                return;
            }
        }

        // ── Down a step, or off an edge (BUG-208, 2026-10-20) ── The floor under a body standing
        // on it has dropped: the walk carried it onto the next tread down, off a deck, or past an
        // edge (or an elevator car went down). A drop no deeper than STEP_DOWN_M is a step down:
        // the body follows the floor and stays on its feet. A deeper one is an edge: the body is
        // in the air, so Space does nothing until it lands. Before, nothing did either: walking
        // down the stairs flew off the top tread and landed at the bottom from 3.0 m, and walking
        // off an edge left `is_grounded` set all the way down, so Space mid-fall launched a jump.
        if self.is_grounded {
            let drop = camera.position.y - self.ground_y;
            if drop > STEP_DOWN_M {
                self.is_grounded = false;
            } else if drop > 0.0 {
                camera.position.y = self.ground_y;
            }
        }

        // ── Gravity + jump (grounded on the room floor) ──
        // Space launches a jump only when grounded, at the carried load's
        // share of the launch speed (BUG-136): none at all when overloaded in
        // the Realistic carrying mode, so the player stays on the floor. Not
        // while riding an elevator: there Space chooses the floor (`on_lift`).
        if self.ascend && self.is_grounded && self.jump_scale > 0.0 && !self.on_lift {
            self.vertical_velocity = self.jump_speed * self.jump_scale.min(1.0);
            self.is_grounded = false;
        }
        // Apply gravity and integrate height. `top`: the highest the body has been since it
        // last stood or held on (falls, 2026-10-20).
        let top = self.fall_top.map_or(camera.position.y, |t| t.max(camera.position.y));
        self.vertical_velocity -= self.interior_gravity * dt;
        camera.position.y += self.vertical_velocity * dt;
        let top = top.max(camera.position.y);
        // Land on the floor.
        if camera.position.y <= self.ground_y {
            // The speed the floor stopped (falls, 2026-10-20): v = sqrt(2 g h) from the top of
            // this time off the ground, where a body walking off an edge, letting go of a ladder
            // or at the peak of a jump has no vertical speed. That is the real speed for the
            // height fallen at any frame rate (the frame-by-frame velocity lags it by a few per
            // cent at 30 frames a second), and a body standing still lands at 0 however long a
            // frame lasts. Nothing aboard pushes a body up or down in the air but gravity: dev
            // flight is exempt, and a ladder starts the count again (`systems::falls`).
            let impact = humanity_core::physics::landing::landing_speed(
                0.0,
                f64::from(top - self.ground_y),
                f64::from(self.interior_gravity),
            );
            self.falls.landed(impact, false);
            camera.position.y = self.ground_y;
            self.vertical_velocity = 0.0;
            self.is_grounded = true;
            self.fall_top = None;
        } else {
            self.fall_top = Some(top);
        }
    }

    /// Third-person: WASD moves character, mouse orbits around character.
    /// Third person's camera after the body's walk: it follows the body's eye, and the wheel sets
    /// how far behind it stands (character animation rung 1, 2026-11-08).
    fn follow_body(&self, camera: &mut Camera, scroll: f32) {
        if scroll.abs() > 0.01 {
            camera.tp_distance -= scroll * 0.5;
            camera.tp_distance = camera.tp_distance.clamp(camera.tp_distance_min, camera.tp_distance_max);
        }
        camera.tp_target = camera.position;
    }

    /// Orbit: left-drag rotates, middle-drag pans, scroll zooms.
    fn update_orbit(
        &self,
        camera: &mut Camera,
        dt: f32,
        mouse_dx: f64,
        mouse_dy: f64,
        scroll: f32,
    ) {
        // Character showroom: the camera is FIXED on the avatar. A drag with the left or middle button spins it, with
        // the right one it looks higher or lower, and the wheel zooms. No WASD, no panning. (v0.443, 2026-12-28)
        if self.showroom_lock {
            if self.mouse_right {
                camera.showroom_raise += mouse_dy as f32 * camera.orbit_distance * 0.0015;
            } else if self.mouse_middle || self.mouse_left {
                camera.yaw += mouse_dx as f32 * self.mouse_sensitivity * 0.01;
                camera.pitch -= mouse_dy as f32 * self.mouse_sensitivity * 0.01;
                let max_pitch = std::f32::consts::FRAC_PI_2 - 0.01;
                camera.pitch = camera.pitch.clamp(-max_pitch, max_pitch);
            }
            if scroll.abs() > 0.01 {
                let zoom_factor = 1.0 - scroll * 0.1;
                camera.orbit_distance = (camera.orbit_distance * zoom_factor)
                    .clamp(camera.orbit_distance_min, camera.orbit_distance_max);
            }
            return;
        }

        // MIDDLE-drag to ORBIT (rotate). LEFT is reserved for interaction / 3D picking (grab a
        // room in the orbit view). (operator remap v0.465)
        if self.mouse_middle {
            camera.yaw += mouse_dx as f32 * self.mouse_sensitivity * 0.01;
            camera.pitch -= mouse_dy as f32 * self.mouse_sensitivity * 0.01;
            let max_pitch = std::f32::consts::FRAC_PI_2 - 0.01;
            camera.pitch = camera.pitch.clamp(-max_pitch, max_pitch);
        }

        // RIGHT-drag to PAN along the FLOOR plane (horizontal), so panning stays level with the
        // floor you're looking at instead of sliding up/down the screen. (operator remap v0.465)
        if self.mouse_right {
            let fwd = camera.forward_xz();
            let right_h = fwd.cross(Vec3::Y).normalize();
            let pan_speed = camera.orbit_distance * 0.0015;
            camera.orbit_target -= right_h * mouse_dx as f32 * pan_speed;
            camera.orbit_target += fwd * mouse_dy as f32 * pan_speed;
        }

        // Scroll to zoom
        if scroll.abs() > 0.01 {
            let zoom_factor = 1.0 - scroll * 0.1;
            camera.orbit_distance *= zoom_factor;
            camera.orbit_distance = camera.orbit_distance.clamp(
                camera.orbit_distance_min,
                camera.orbit_distance_max,
            );
            // Also adjust ortho size for orthographic zoom
            if camera.projection == Projection::Orthographic {
                camera.ortho_size *= zoom_factor;
                camera.ortho_size = camera.ortho_size.clamp(0.5, 500.0);
            }
        }

        // WASD pans the focal point (at the orbit plane)
        let forward = camera.forward_xz();
        let right = forward.cross(Vec3::Y).normalize();
        let pan_speed = camera.orbit_distance * 0.5;

        let mut pan = Vec3::ZERO;
        if self.forward { pan += forward; }
        if self.backward { pan -= forward; }
        if self.right { pan += right; }
        if self.left { pan -= right; }
        if self.ascend { pan += Vec3::Y; }
        if self.descend { pan -= Vec3::Y; }

        if pan.length_squared() > 0.0 {
            pan = pan.normalize() * pan_speed * dt;
            camera.orbit_target += pan;
        }
    }
}

#[cfg(test)]
mod uniform_layout_tests {
    use super::*;

    /// The renderer pokes pads by BYTE OFFSET (renderer/mod.rs
    /// render_celestial_onto), so the ocean_event block appended at the
    /// struct tail must start exactly where those pokes end (moonlight ends
    /// at 672) and the total size must grow by exactly 14 vec4s. If this
    /// fails, a field was inserted mid-struct and every poke offset after it
    /// is silently corrupt - fix the field order, never the offsets.
    #[test]
    fn ocean_event_block_sits_at_the_struct_tail() {
        assert_eq!(std::mem::offset_of!(CameraUniforms, ocean_event), 672);
        // + the TAA tail (2026-11-13): the previous view-projection (64), the jitter row (16) and
        // the hashed-alpha row (16, rung 1b); + the sunline's two rows (32, 2026-12-19); + the
        // lamps' reach (32, 2026-12-22); + the ring's shade (64, 2026-12-22, its last row 2026-12-31); + the streets' lamps
        // (128, 2026-12-23, their last two rows 2026-12-24); + the roof's far bars (64, 2026-12-23) and how far each ring has turned (16, 2026-12-26); + the exposure (16, 2026-12-22); + the wet ground
        // and the snow (48, 2026-12-22); + the raised surfaces (48, 2026-12-23); + the sea (32, 2026-12-23) and its waves
        // (128, 2026-12-23); + whose light a place has (32, 2026-12-23); + leaves
        // and grass (32, 2026-12-25); + the planet's light (32, 2026-12-25).
        assert_eq!(std::mem::size_of::<CameraUniforms>(), 672 + 14 * 16 + 64 + 16 + 16 + 32 + 32 + 64 + 128 + 80 + 16 + 48 + 48 + 32 + 128 + 32 + 32 + 32);
    }
}

#[cfg(test)]
mod liftoff_tests {
    use super::*;

    /// v0.962 liftoff fix: with ONLY ascend held, the fly wish must point
    /// along the SUPPLIED up axis - in the blend band that is the eased
    /// radial, so Space leaves the planet perpendicularly. The old world-Y
    /// axis at 35 degrees south had dot(radial, Y) = sin(-35) < 0: Space
    /// pushed toward the ground and slid you sideways at fixed altitude
    /// (the operator's "can't leave the planet perpendicularly").
    #[test]
    fn ascend_thrusts_along_supplied_up() {
        let mut cam = Camera::new();
        let lat: f32 = (-35.0_f32).to_radians();
        let radial = Vec3::new(lat.cos(), lat.sin(), 0.0).normalize();
        cam.set_surface_up(radial);
        let mut ctl = CameraController::new(5.0, 1.0);
        ctl.ascend = true;
        let wish = ctl.fly_wish_dir_up(&cam, cam.up);
        assert!(
            wish.dot(radial) > 0.999,
            "Space must thrust along the eased up (got dot {})",
            wish.dot(radial)
        );
        // The OLD behavior this guards against: world-Y ascend at southern
        // latitude has a NEGATIVE radial component (into the ground).
        let old = ctl.fly_wish_dir_up(&cam, Vec3::Y);
        assert!(old.dot(radial) < 0.0, "regression baseline sanity");
    }

    /// v0.962: the controller freezes translation only while the frame-lock
    /// actually OWNS it (co-rotate band), not for the whole surface_mode
    /// lifetime - below the FTL cap, blend-band flight used to be frozen.
    #[test]
    fn blend_band_local_fly_moves_when_unowned() {
        let mut cam = Camera::new();
        cam.set_surface_up(Vec3::Y);
        cam.mode = CameraMode::FirstPerson;
        let mut ctl = CameraController::new(5.0, 1.0);
        ctl.fly_mode = true;
        ctl.ascend = true;
        let start = cam.position;
        // Owned (co-rotate band): frozen.
        ctl.surface_translation_owned = true;
        ctl.update_camera(&mut cam, 0.1);
        assert_eq!(cam.position, start, "owned translation must not move here");
        // Unowned (blend band): the local fly path moves the camera.
        ctl.surface_translation_owned = false;
        ctl.update_camera(&mut cam, 0.1);
        assert!(
            (cam.position - start).length() > 0.01,
            "unowned blend-band flight must move"
        );
    }

    /// BUG-136, the homestead walk: the jump launches at `jump_scale` of its
    /// speed, and not at all at 0 (overloaded in the Realistic carrying mode).
    /// Holds Space from standing for a second and measures the peak above the
    /// floor. Seen red with the jump as it was (ignoring the scale): "an
    /// overloaded walker stays on the floor (rose 1.253 m)".
    #[test]
    fn the_carried_load_scales_the_jump_and_an_overload_stops_it() {
        let peak = |scale: f32| {
            let mut cam = Camera::new();
            cam.mode = CameraMode::FirstPerson;
            let mut ctl = CameraController::new(5.0, 1.0);
            ctl.set_ground_floor(0.0);
            cam.position = Vec3::new(0.0, ctl.ground_floor() + ctl.eye_height(), 0.0);
            let rest = cam.position.y;
            ctl.jump_scale = scale;
            ctl.ascend = true;
            let mut top = rest;
            for _ in 0..120 {
                ctl.update_camera(&mut cam, 1.0 / 120.0);
                top = top.max(cam.position.y);
            }
            top - rest
        };
        let full = peak(1.0);
        assert!(full > 1.0, "an unloaded jump rises about 1.27 m (rose {full:.3} m)");
        let none = peak(0.0);
        assert!(none == 0.0, "an overloaded walker stays on the floor (rose {none:.3} m)");
        // Launch speed scales the peak by its square (h = v^2 / 2g).
        let half = peak(0.5);
        assert!((half / full - 0.25).abs() < 0.03, "half the launch speed, a quarter the height: {half:.3} of {full:.3}");
    }

    /// A BODY GATHERS SPEED AND COMES TO A STOP (`gathered`; operator, 2026-12-28), and as far at 20 frames a second as at 100.
    /// Seen red 2026-12-28 with full speed at once: "the first twentieth of a second goes at 5.00 m/s of 5".
    #[test]
    fn a_walk_gathers_speed_and_comes_to_a_stop() {
        let walk = |dt: f32| {
            let mut cam = Camera::new();
            cam.mode = CameraMode::FirstPerson;
            let mut ctl = CameraController::new(5.0, 1.0);
            ctl.set_ground_floor(0.0);
            cam.position = Vec3::new(0.0, ctl.ground_floor() + ctl.eye_height(), 0.0);
            (ctl.walk_gathers_s, ctl.walk_stops_s) = (0.45, 0.25);
            ctl.forward = true;
            let mut far = |ctl: &mut CameraController, seconds: f32| {
                let from = cam.position;
                for _ in 0..(seconds / dt).round() as u32 {
                    ctl.update_camera(&mut cam, dt);
                }
                glam::Vec2::new(cam.position.x - from.x, cam.position.z - from.z).length()
            };
            let (first, rest) = (far(&mut ctl, 0.05) / 0.05, far(&mut ctl, 0.95));
            let full = far(&mut ctl, 0.1) / 0.1;
            ctl.forward = false;
            (first, first * 0.05 + rest, full, far(&mut ctl, 0.5), far(&mut ctl, 0.5))
        };
        let (first, second, full, slid, then) = walk(0.01);
        assert!(first < 1.5, "the first twentieth of a second goes at {first:.2} m/s of 5");
        assert!((full - 5.0).abs() < 0.05, "after a second it walks at {full:.2} m/s");
        assert!((0.1..0.6).contains(&slid) && then == 0.0, "let go, it comes to a stop: {slid:.2} m, then {then:.2} m");
        let slow = walk(0.05).1;
        assert!((slow - second).abs() < 0.05 * second, "a second's walk is {slow:.2} m at 20 frames a second and {second:.2} m at 100");
    }

    /// BUG-136, the homestead walk: the carried load's factor slows WALKING
    /// and nothing else. Dev flight moves exactly as far whatever is carried
    /// (the critic's case: an overloaded player in fly mode crawled), and
    /// the status-effect `speed_multiplier` still stacks with the load.
    /// Seen red with the field set but the walk not reading it: "an
    /// overloaded walk at 50% covers half the ground (5.000 m of 5.000 m)".
    #[test]
    fn the_carry_factor_slows_walking_but_not_dev_flight() {
        let travel = |factor: f32, fly: bool, mult: f32| {
            let mut cam = Camera::new();
            cam.mode = CameraMode::FirstPerson;
            let mut ctl = CameraController::new(5.0, 1.0);
            ctl.set_ground_floor(0.0);
            cam.position = Vec3::new(0.0, ctl.ground_floor() + ctl.eye_height(), 0.0);
            let start = cam.position;
            ctl.carry_speed_factor = factor;
            ctl.speed_multiplier = mult;
            ctl.fly_mode = fly;
            ctl.forward = true;
            for _ in 0..100 {
                ctl.update_camera(&mut cam, 0.01);
            }
            let d = cam.position - start;
            glam::Vec2::new(d.x, d.z).length()
        };
        let full = travel(1.0, false, 1.0);
        assert!((full - 5.0).abs() < 0.01, "a second's walk at 5 m/s covers 5 m ({full:.3} m)");
        let slowed = travel(0.5, false, 1.0);
        assert!(
            (slowed / full - 0.5).abs() < 0.01,
            "an overloaded walk at 50% covers half the ground ({slowed:.3} m of {full:.3} m)"
        );
        let stacked = travel(0.5, false, 1.2);
        assert!((stacked / full - 0.6).abs() < 0.01, "a status effect stacks with the load ({stacked:.3} m)");
        let (fly_free, fly_loaded) = (travel(1.0, true, 1.0), travel(0.15, true, 1.0));
        assert!(fly_free > 1.0, "dev flight moves ({fly_free:.3} m)");
        assert_eq!(fly_loaded, fly_free, "dev flight ignores the load");
    }
}

// Native only: so is `apply_action` (the relay, which compiles this module, reads no keys).
#[cfg(all(test, feature = "native"))]
mod crouch_mode_tests {
    use super::*;
    use humanity_core::input::bindings::GameAction as A;

    /// CROUCH, HELD OR TOGGLED (2026-11-09; Settings > Controls > Crouch): held, the key crouches
    /// while it is down; toggled, a press crouches and the next stands, the key's repeats while held
    /// change nothing; leaving Toggle while crouched stands the person up.
    /// Seen red 2026-11-09 with the toggle flipping on every `pressed` (no edge): a held key's
    /// repeats stood the person up again ("a repeat while held changes nothing").
    #[test]
    fn crouch_is_held_or_toggled() {
        let mut c = CameraController::new(5.0, 0.1);
        c.apply_action(A::Crouch, true);
        assert!(c.crouching(), "held: down crouches");
        c.apply_action(A::Crouch, false);
        assert!(!c.crouching(), "held: up stands");
        c.set_crouch_toggle(true);
        c.apply_action(A::Crouch, true);
        assert!(c.crouching(), "toggled: a press crouches");
        c.apply_action(A::Crouch, true);
        assert!(c.crouching(), "a repeat while held changes nothing");
        c.apply_action(A::Crouch, false);
        assert!(c.crouching(), "toggled: letting go stays crouched");
        c.apply_action(A::Crouch, true);
        c.apply_action(A::Crouch, false);
        assert!(!c.crouching(), "toggled: the next press stands");
        c.apply_action(A::Crouch, true);
        c.apply_action(A::Crouch, false);
        c.set_crouch_toggle(false);
        assert!(!c.crouching(), "leaving Toggle stands them up");
    }
}

// Native only, as above: these drive the camera through `apply_action`.
#[cfg(all(test, feature = "native"))]
mod camera_body_tests {
    use super::*;
    use humanity_core::input::bindings::GameAction as A;

    /// One frame of the controller, as lib.rs runs it.
    fn frame(ctl: &mut CameraController, cam: &mut Camera, dt: f32) {
        ctl.update_camera(cam, dt);
    }

    /// A HIT MOVES THE PICTURE AND NOTHING ELSE (how a hit feels, 2026-12-23): with the largest shift
    /// there is, where you stand, where you aim from and the way you look are the same to the last bit,
    /// so what is in reach is too; the picture is drawn from exactly that much to the side, facing the
    /// same way; and the build camera does not move.
    /// RED 2026-12-23 with half the shift drawn: "FirstPerson: the picture moved [0.015, -0.02, 0]".
    #[test]
    fn a_hit_moves_the_picture_and_nothing_else() {
        let mut cam = Camera::new();
        (cam.position, cam.yaw, cam.pitch) = (Vec3::new(12.0, 1.7, -3.0), 0.7, -0.2);
        for mode in [CameraMode::FirstPerson, CameraMode::ThirdPerson, CameraMode::Orbit] {
            cam.mode = mode;
            cam.hit_shift = Vec3::ZERO;
            let was = (cam.position, cam.effective_position(), cam.forward(), cam.right(), cam.view_matrix(), cam.uniforms().view_pos);
            cam.hit_shift = Vec3::new(0.03, -0.04, 0.0);
            assert_eq!((cam.position, cam.effective_position(), cam.forward(), cam.right()), (was.0, was.1, was.2, was.3), "{mode:?}");
            let moved = cam.view_matrix().inverse().w_axis.truncate() - was.4.inverse().w_axis.truncate();
            let want = if mode == CameraMode::Orbit { Vec3::ZERO } else { cam.hit_shift };
            assert!(moved.distance(want) < 1e-4, "{mode:?}: the picture moved {moved}");
            assert_eq!(glam::Mat3::from_mat4(cam.view_matrix()), glam::Mat3::from_mat4(was.4), "{mode:?}: and it does not turn");
            let eye = cam.uniforms().view_pos;
            let eye = Vec3::new(eye[0] - was.5[0], eye[1] - was.5[1], eye[2] - was.5[2]);
            assert!(eye.distance(want) < 1e-4, "{mode:?}: the shaders' eye moved {eye}");
        }
    }

    /// NO CAMERA MODE JUMPS THE BODY (ship homes increment 4 review, M1; third person changed by
    /// character animation rung 1, 2026-11-08). Third person now walks the BODY, as first person
    /// does (the walk, the floor, the walls the main loop sweeps it against), and its camera
    /// follows behind: so the body is where third person walked it, the camera's `tp_target` is
    /// the body's eye, and going back to first person moves nothing. The orbit camera still only
    /// circles a point and leaves the body where it stood. The fault M1 fixed stays fixed: coming
    /// back to first person never stands the body at a camera's own eye (in the shared world a
    /// jump of any length; the relay corrected a 60 m third-person walk and passed any orbit eye
    /// within 47.9 m, a jump through walls).
    ///
    /// Seen red 2026-10-04 on the code before the M1 fix: "returning from third person moved the
    /// body 57.0 m, to the camera's eye Vec3(54.0, 2.1974888, -16.499659)". Seen red 2026-11-08
    /// on the third-person walk before rung 1 ("third person left the body 0.0 m from the door").
    #[test]
    fn returning_to_first_person_leaves_the_body_where_it_stood() {
        let door = Vec3::new(53.5, 1.7, 40.5);
        // V, then 12 s of W in third person, then V again.
        let mut cam = Camera::new();
        cam.position = door;
        let mut ctl = CameraController::new(WALK_SPEED_MPS, 1.0);
        ctl.apply_action(A::ToggleView, true);
        frame(&mut ctl, &mut cam, 0.016);
        assert_eq!(cam.mode, CameraMode::ThirdPerson);
        ctl.apply_action(A::MoveForward, true);
        for _ in 0..1200 {
            frame(&mut ctl, &mut cam, 0.01);
        }
        ctl.apply_action(A::MoveForward, false);
        let walked = cam.position.distance(door);
        assert!(walked > 30.0, "third person left the body {walked:.1} m from the door");
        assert_eq!(cam.tp_target, cam.position, "the third-person camera follows the body's eye");
        assert!(cam.effective_position().distance(cam.position) > 1.0, "the camera stands behind the body");
        let walked_to = cam.position;
        ctl.apply_action(A::ToggleView, true);
        frame(&mut ctl, &mut cam, 0.016);
        assert_eq!(cam.mode, CameraMode::FirstPerson);
        let moved = cam.position.distance(walked_to);
        assert!(moved < 0.2, "returning from third person moved the body {moved:.2} m, to {:?}", cam.position);

        // M, the wheel out to the farthest the orbit goes and a second of W, then M again.
        let mut cam = Camera::new();
        cam.position = door;
        let mut ctl = CameraController::new(WALK_SPEED_MPS, 1.0);
        ctl.apply_action(A::OrbitCamera, true);
        frame(&mut ctl, &mut cam, 0.016);
        assert_eq!(cam.mode, CameraMode::Orbit);
        for _ in 0..20 {
            ctl.process_scroll(-10.0);
            frame(&mut ctl, &mut cam, 0.016);
        }
        ctl.apply_action(A::MoveForward, true);
        for _ in 0..100 {
            frame(&mut ctl, &mut cam, 0.01);
        }
        ctl.apply_action(A::MoveForward, false);
        assert_eq!(cam.position, door, "the orbit camera moved the body itself");
        ctl.apply_action(A::OrbitCamera, true);
        frame(&mut ctl, &mut cam, 0.016);
        assert_eq!(cam.mode, CameraMode::FirstPerson);
        let moved = cam.position.distance(door);
        assert!(moved < 1e-3, "returning from the orbit camera moved the body {moved:.1} m, to its eye {:?}", cam.position);
    }
}

#[cfg(test)]
mod lens_shift_tests {
    use super::*;

    /// A LENS SHIFT MOVES THE PICTURE SIDEWAYS AND NOTHING ELSE (2026-11-02, the showroom's
    /// stage): with `lens_shift_x` at -0.24 the point the orbit camera looks at is drawn at NDC x
    /// -0.24 instead of 0, its height and depth on screen are unchanged, a point beside it moves
    /// by the same amount, and the pick ray through the shifted point still hits it. At 0 the
    /// projection is exactly what it was.
    #[test]
    fn a_lens_shift_moves_the_picture_sideways_and_nothing_else() {
        let mut cam = Camera::new();
        cam.mode = CameraMode::Orbit;
        cam.aspect = 2000.0 / 1125.0;
        cam.orbit_target = Vec3::new(0.0, 0.9, 0.0);
        cam.orbit_distance = 3.2;
        // A near far plane, so the pick ray's unprojection keeps its precision in f32.
        cam.far = 100.0;
        let ndc = |cam: &Camera, p: Vec3| {
            let c = cam.view_projection_matrix() * p.extend(1.0);
            Vec3::new(c.x / c.w, c.y / c.w, c.z / c.w)
        };
        let unshifted = cam.projection_matrix();
        let target = ndc(&cam, cam.orbit_target);
        let beside = ndc(&cam, cam.orbit_target + cam.right() * 0.3);
        assert!(target.x.abs() < 1e-4, "unshifted, the look point is in the middle: {target:?}");

        cam.lens_shift_x = -0.24;
        let shifted = ndc(&cam, cam.orbit_target);
        assert!((shifted.x + 0.24).abs() < 1e-4, "the look point moves to the shift: {shifted:?}");
        assert!((shifted.y - target.y).abs() < 1e-5 && (shifted.z - target.z).abs() < 1e-6, "its height and depth stay: {shifted:?} {target:?}");
        let beside_shifted = ndc(&cam, cam.orbit_target + cam.right() * 0.3);
        assert!(((beside_shifted.x - beside.x) + 0.24).abs() < 1e-4, "everything moves by the same amount: {beside:?} {beside_shifted:?}");

        // The pick ray through the pixel where the look point is now drawn still passes through it.
        let (w, h) = (2000.0_f32, 1125.0_f32);
        let px = ((shifted.x + 1.0) * 0.5 * w, (1.0 - shifted.y) * 0.5 * h);
        let (origin, dir) = cam.pick_ray(px, (w, h));
        let to = cam.orbit_target - origin;
        let miss = (to - dir * to.dot(dir)).length();
        assert!(miss < 1e-3, "the pick ray misses the look point by {miss} m");

        cam.lens_shift_x = 0.0;
        assert_eq!(cam.projection_matrix(), unshifted, "at 0 the projection is the one it was");
    }
}

#[cfg(test)]
mod far_view_tests {
    use super::*;

    /// THE VIEW LOOKS WHERE THE CAMERA POINTS, HOWEVER FAR OUT (2026-12-18): in the ship's own
    /// frame the camera's f32 numbers reach hundreds of kilometres (the generated ship's frame lets
    /// go at 917 km), where one f32 step is 6 cm. Rebuilt as `target - pos` from a point a
    /// metre ahead, the view's direction was rounded to that step, so mouse-look moved in visible
    /// steps out there. Seen red with the old `look_at_mat4(pos, pos + forward)`: "750 km out, the
    /// view looks up to 1.66 degrees away from where the camera points".
    #[test]
    fn the_view_looks_where_the_camera_points_far_from_the_origin() {
        let mut cam = Camera::new();
        cam.mode = CameraMode::FirstPerson;
        cam.position = Vec3::new(750_000.0, 1_500.0, -2_000.0);
        cam.pitch = 0.1;
        let mut worst = 0.0_f32;
        for i in 0..200 {
            // A slow turn, about a tenth of a degree a step.
            cam.yaw = 0.3 + i as f32 * 0.002;
            let view = cam.view_matrix();
            // A right-handed view looks down its -Z: the world forward is minus the rotation's third row.
            let fwd = -Vec3::new(view.x_axis.z, view.y_axis.z, view.z_axis.z);
            worst = worst.max(fwd.angle_between(cam.forward()).to_degrees());
        }
        assert!(worst < 0.01, "750 km out, the view looks up to {worst:.2} degrees away from where the camera points");
    }
}
