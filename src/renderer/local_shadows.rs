//! SHADOWS FROM ROOM LIGHTS AND THE SUN NEAR YOU, RUNG 1 (2026-11-10;
//! docs/design/local-light-shadows.md, the plan of record).
//!
//! The operator, 2026-11-10: "I've also noticed player characters and furniture don't see to have
//! shadows." He was right twice over: the room lights (light.rs, the clustered light loop in
//! 80-fragment-shared.wgsl) had no shadow code at all, and the near world (the scene list: the
//! homes, the furniture, every person's body) was never drawn into the sun's shadow map, which only
//! the far world's celestial list fills (celestial.rs). Measured from the rendered pixels before
//! this rung: the design doc, section 1.
//!
//! WHAT THIS FILE DOES, once a frame before the celestial pass (`render_shadow_atlas`, called from
//! lib.rs):
//!
//! 1. Picks the room lights that matter most this frame (`select_lights`: brightness times how much
//!    of the view the light's reach covers, the ones whose reach the view cannot see left out), up to
//!    the level's budget (`ShadowLevel::lights`). The rest stay unshadowed, and the Settings words say
//!    so.
//! 2. Gives each a place in ONE depth atlas: a point light six cube faces (a face with nothing in it
//!    gets no tile and reads as lit), a spot light one perspective view, at a face size chosen by its
//!    rank and packed largest first in Morton order (`pack_tiles`). Line lights (strips) are not
//!    shadowed in rung 1 (their emitter is a segment; rung 3 of the plan).
//! 3. Adds the NEAR SUN view: an orthographic tile around the eye along the sun that lights the
//!    scene (`Renderer::near_light`, the hull-frame sun aboard), so the homes, furniture and bodies
//!    shade the sunlight that reaches them, which the 0.73 m far map never could. The shader
//!    multiplies it into every sun term (`sun_shadow_offset`), so the terrain under you, a shelf
//!    under a shelf and the floor under a chair all get it.
//! 4. Culls the casters per view by bounding sphere (`Mesh::bounds`) and draws them, depth only (the
//!    sun shadow PSOs: standard Z, `Less`, no culling), cutouts through `fs_shadow` (card hair, the
//!    cluster cards), skinned middle bodies and the first-person body's unfolded twin through the
//!    skinned shadow PSOs (renderer/skinning.rs). Since 2026-11-13 the plain casters are GPU-DRIVEN
//!    where the device allows (renderer/shadow_gpu.rs): their meshes in one arena, a compute pass
//!    culling them by the same rule (`face_keeps`, `sun_keeps`) and ONE indirect multi-draw per face;
//!    the rest keep the per-draw loop.
//! 5. Writes the table the shader reads (`pack_table`, group 0 binding 10) and submits, so the
//!    celestial pass (terrain) and the scene pass (everything in the home) sample this frame's maps.
//!
//! NOTHING IS KEPT ACROSS FRAMES AS WORKED-OUT DATA: every face is drawn again every frame, from this
//! frame's casters. The one thing read from the frame before is which lights were shadowed, so a light
//! at the edge of the budget does not flicker in and out (`HYSTERESIS`); that is a reuse, and it obeys
//! the one switch (`humanity_core::reuse::enabled()`, HUMANITY_NO_REUSE=1, the Dev page's "Turn off
//! all reuse"): with reuse off the ranking starts fresh every frame. The atlas texture itself is a
//! resource made once per level, not a result.

use super::hand_in::TakesWork;
use super::exposure::curve::LUX_PER_UNIT;
use super::light::{falloff, luminance, RoomLight};
use super::plainer_shapes::Shape;
use humanity_terrain::patches::Patch;
use super::*;
use glam::Vec4;

/// The middle tier skinned once a frame into a shadow pool and drawn by the GPU-driven sets (rung 4).
#[path = "shadow_pool.rs"]
mod shadow_pool;
/// The Sun's shadows between the near view and the far map.
#[path = "sun_steps.rs"]
mod sun_steps;
pub use sun_steps::Step;
/// The Sun's shadows on a face close by.
#[path = "head_shade.rs"]
pub mod head_shade;

/// Where the levels are read from (relative to the data folder's parent, as the other Settings data
/// files are). Settings > Graphics > Light and sky > Room light shadows.
pub const LEVELS_PATH: &str = "data/gui/shadow_levels.json";
/// The level a new install, or a saved id the file no longer lists, gets: the full design.
pub const DEFAULT_LEVEL: &str = "full";
/// Rows of `vec4<f32>` per view in the table: four for the view-projection matrix's columns, one for
/// the tile (u0, v0, side, filter radius, all in atlas uv), one for what the bias needs (the light's
/// position for a perspective view or the direction toward the light for an orthographic one, and
/// the world size of a texel: per metre of depth, or negated and flat for orthographic), and one for
/// the light's shadow reach (`shadow_reach`; 0 for orthographic), over whose last fifth the shadow
/// fades out. LOCKSTEP with `SHADOW_VIEW_ROWS` in 00-bindings-vertex.wgsl
/// (`table_constants_match_the_shader`).
pub const VIEW_ROWS: usize = 7;
/// Rows before the lookup. LOCKSTEP with `SHADOW_HEAD_ROWS` in the shader.
pub const HEAD_ROWS: usize = 3;
/// A shadowed light's lookup code is `kind * KIND_STRIDE + first view + 1` (0 = unshadowed), as an
/// f32 (exact well below 2^24). LOCKSTEP with `SHADOW_KIND_STRIDE` in the shader.
pub const KIND_STRIDE: u32 = 4096;
/// Six cube faces from the first view, picked by the major axis of the direction from the light.
pub const KIND_CUBE: u32 = 1;
/// One perspective view (a spot light whose cone fits one).
pub const KIND_SPOT: u32 = 2;
/// A light shadowed last frame ranks as if this much more important, so a light at the edge of the
/// budget keeps its shadow until another clearly outranks it. Obeys the reuse switch.
pub const HYSTERESIS: f32 = 1.3;
/// The nearest a caster may be to a light and still shadow it, metres (the cube faces' near plane).
/// The light fixtures themselves (a bulb, a panel) are emissive and never cast (`casts`).
pub const NEAR_M: f32 = 0.05;
/// How far toward the sun the near sun view reaches for casters above the box (a roof, a beam), m.
pub const SUN_REACH_M: f32 = 60.0;
/// The least a caster is across to be drawn in the wide view, metres: what is smaller hides next to
/// nothing of the 4 m of air and ground the shade's light is judged by (`ring_visibility`).
pub const WIDE_LEAST_M: f32 = 1.5;
/// How far under the deck the wide view reaches, metres: over the ring's rise beside you (3.6 m at
/// 128 m round), and the top of a way down.
pub const WIDE_BELOW_M: f32 = 8.0;
/// The smallest tile, texels: the packing unit.
pub const TILE_UNIT: u32 = 64;
/// The radius of a skinned body's bounding sphere, metres, around a point 0.9 m up its local up:
/// generous enough for a body lying down or reaching overhead (its vertices are written by the
/// skinning pass each frame, so there is no measured bound to use).
pub const BODY_RADIUS_M: f32 = 2.0;
/// The centre of that sphere in the body's own space.
pub const BODY_CENTRE: [f32; 3] = [0.0, 0.9, 0.0];

/// One level of Room light shadows (data/gui/shadow_levels.json).
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
pub struct ShadowLevel {
    pub id: String,
    /// The most room lights that cast shadows at once (the most important this frame). 0 = none.
    #[serde(default)]
    pub lights: u32,
    /// The atlas's side, texels (a power of two; 0 = no atlas at all: no room light shadows and no
    /// near sun view).
    #[serde(default)]
    pub atlas: u32,
    /// The largest face a light is given, texels.
    #[serde(default)]
    pub face: u32,
    /// The smallest face a light is given before it is left unshadowed, texels.
    #[serde(default)]
    pub face_min: u32,
    /// A lamp's shadows are drawn out to where its light has dropped to this many lux (`shadow_reach`).
    #[serde(default = "least_lux")]
    pub least_lux: f32,
    /// Nor in light an eye sees as less than this share of white, which by day is far more (renderer/least_light.rs, 2027-01-01;
    /// 0 = by the lux alone).
    #[serde(default = "least_seen")]
    pub least_seen: f32,
    /// A plant casts with its plainer shape where a map's points are this far apart, metres (renderer/plainer_shapes.rs, 2026-12-26;
    /// 0 = never).
    #[serde(default)]
    pub coarse_from_m: f32,
    /// How many of the lamps nearest you keep a small map each, in a second layer of the atlas (0 = none, and no
    /// second layer; renderer/kept_lamps.rs, 2026-12-23), how many of those may be drawn again each frame, and the
    /// lux their shadows are drawn down to.
    #[serde(default)]
    pub kept_lights: u32,
    #[serde(default)]
    pub kept_redraw: u32,
    #[serde(default = "least_lux")]
    pub kept_least_lux: f32,
    /// The near sun view's side, texels (0 = no near sun view).
    #[serde(default)]
    pub sun_tile: u32,
    /// Half the near sun view's width, metres.
    #[serde(default)]
    pub sun_extent_m: f32,
    /// Heads near you with a view of their own (renderer/head_shade.rs, 2026-12-26): how many, how near they are to have one, metres,
    /// each one's side, texels (0 = none), and half its width, metres.
    #[serde(default)]
    pub heads: u32,
    #[serde(default)]
    pub head_within_m: f32,
    #[serde(default)]
    pub head_tile: u32,
    #[serde(default)]
    pub head_extent_m: f32,
    /// The Sun's further steps (renderer/sun_steps.rs, 2026-12-23): the side of each one's view, texels, and half its
    /// width, metres (0 = none). The far one is drawn on a planet only.
    #[serde(default)]
    pub mid_tile: u32,
    #[serde(default)]
    pub mid_extent_m: f32,
    #[serde(default)]
    pub far_tile: u32,
    #[serde(default)]
    pub far_extent_m: f32,
    /// The wide view's side, texels, and half its width, metres (0 = none): the deck of a ring of the
    /// world ship from just under its roof, for the light in the shade there and the sunline's
    /// shadows past the near sun view (renderer/ring_shade.rs, 2026-12-22).
    #[serde(default)]
    pub wide_tile: u32,
    #[serde(default)]
    pub wide_extent_m: f32,
    /// On a planet, how many directions of the sky each place is asked about, the side of each one's
    /// view, texels, and half its width, metres (0 = none: every place has the whole sky;
    /// renderer/open_sky.rs, 2026-12-22).
    #[serde(default)]
    pub sky_views: u32,
    #[serde(default)]
    pub sky_tile: u32,
    #[serde(default)]
    pub sky_extent_m: f32,
    /// Depth comparisons per lookup: 4 (a 2x2 pattern) or 16 (a Poisson disk).
    #[serde(default)]
    pub taps: u32,
    /// Shadows blur with distance, by how large their lamp is (`AtlasView::light`, 2026-12-23). False: as sharp
    /// everywhere.
    #[serde(default)]
    pub soft: bool,
}

/// The design's: about a fifth of what a street lamp's pool has under foot between two posts.
fn least_lux() -> f32 {
    2.0
}

/// Three of a screen's 255 steps where it is black, a third of one where it is mid grey.
fn least_seen() -> f32 {
    0.001
}

impl ShadowLevel {
    /// The atlas's layers: one drawn anew each frame, and one for the kept lamps' maps.
    pub fn layers(&self) -> u32 {
        1 + u32::from(self.kept_lights > 0)
    }

    /// The atlas's video memory: one 32-bit depth per texel of each layer, the transmittance atlas beside it
    /// (`transmit_bytes`) and the sharp lamps' pictures of what stands still (renderer/still_faces.rs).
    pub fn atlas_bytes(&self) -> u64 {
        self.atlas as u64 * self.atlas as u64 * 4 * self.layers() as u64 + self.transmit_bytes() + still_faces::bytes(self)
    }

    /// The transmittance atlas's video memory (renderer/shadow_transmit.rs): half the side, eight
    /// bytes a texel, so half the depth atlas's.
    pub fn transmit_bytes(&self) -> u64 {
        shadow_transmit::transmit_bytes(self.atlas)
    }

    /// World size of one near-sun texel, centimetres (for the Settings words).
    pub fn sun_texel_cm(&self) -> f32 {
        if self.sun_tile == 0 {
            0.0
        } else {
            self.sun_extent_m * 2.0 / self.sun_tile as f32 * 100.0
        }
    }

    /// The filter's radius in texels: wider with more taps (soft at room scale), never under one.
    pub fn filter_texels(&self) -> f32 {
        if self.taps >= 16 {
            1.75
        } else {
            1.0
        }
    }
}

#[derive(serde::Deserialize)]
struct LevelsFile {
    #[serde(default)]
    levels: Vec<ShadowLevel>,
}

/// The design's level, for an install whose levels file is missing or empty.
fn built_in_level() -> ShadowLevel {
    ShadowLevel {
        id: DEFAULT_LEVEL.to_string(),
        lights: 8,
        atlas: 4096,
        face: 512,
        face_min: 128,
        least_lux: least_lux(),
        least_seen: least_seen(),
        coarse_from_m: 0.02,
        kept_lights: 152,
        kept_redraw: 4,
        kept_least_lux: 0.1,
        sun_tile: 2048,
        sun_extent_m: 16.0,
        heads: 3,
        head_within_m: 5.0,
        head_tile: 512,
        head_extent_m: 0.4,
        mid_tile: 1024,
        mid_extent_m: 64.0,
        far_tile: 1024,
        far_extent_m: 240.0,
        wide_tile: 1024,
        wide_extent_m: 128.0,
        sky_views: 16,
        sky_tile: 512,
        sky_extent_m: 64.0,
        taps: 16,
        soft: true,
    }
}

fn pow2_within(v: u32, lo: u32, hi: u32) -> u32 {
    if v == 0 {
        return 0;
    }
    v.next_power_of_two().clamp(lo, hi)
}

/// The levels in `text` (None when it could not be read), each held to what the renderer can do:
/// the atlas a power of two within `wgpu::Limits::default()`'s 8,192, the faces powers of two that
/// fit it, at most 64 lights, the near sun view at most half the atlas, 4 or 16 taps; a repeated id
/// dropped. Nothing usable gives the design's level alone, so the setting always has one.
pub fn parse_levels(text: Option<&str>) -> Vec<ShadowLevel> {
    let parsed = text.and_then(|t| match serde_json::from_str::<LevelsFile>(t) {
        Ok(f) => Some(f.levels),
        Err(e) => {
            log::warn!("[Shadows] {LEVELS_PATH} does not parse ({e}); Room light shadows offers Full only");
            None
        }
    });
    let max_side = wgpu::Limits::default().max_texture_dimension_2d.min(8192);
    let mut out: Vec<ShadowLevel> = Vec::new();
    for mut l in parsed.unwrap_or_default() {
        if l.id.is_empty() || out.iter().any(|k| k.id == l.id) {
            continue;
        }
        l.atlas = pow2_within(l.atlas, 256, max_side);
        let half = (l.atlas / 2).max(TILE_UNIT);
        l.face = pow2_within(l.face, TILE_UNIT, half);
        l.face_min = pow2_within(l.face_min.max(TILE_UNIT), TILE_UNIT, l.face.max(TILE_UNIT));
        l.sun_tile = pow2_within(l.sun_tile, TILE_UNIT, half);
        l.wide_tile = pow2_within(l.wide_tile, TILE_UNIT, half);
        l.mid_tile = pow2_within(l.mid_tile, TILE_UNIT, half);
        (l.head_tile, l.heads) = (pow2_within(l.head_tile, TILE_UNIT, half), l.heads.min(8));
        l.head_extent_m = if l.head_extent_m.is_finite() { l.head_extent_m.clamp(0.0, 4.0) } else { 0.0 };
        l.far_tile = pow2_within(l.far_tile, TILE_UNIT, half);
        l.sky_tile = pow2_within(l.sky_tile, TILE_UNIT, half);
        l.sky_views = l.sky_views.min(32);
        l.sky_extent_m = if l.sky_extent_m.is_finite() { l.sky_extent_m.clamp(8.0, 256.0) } else { 64.0 };
        l.lights = l.lights.min(64);
        let beside = if wide_kept::has_room(l.atlas, l.wide_tile) { kept_lamps::slots_beside_the_wide_view(l.atlas) } else { kept_lamps::slots_in(l.atlas) };
        l.kept_lights = l.kept_lights.min(beside);
        l.kept_redraw = l.kept_redraw.clamp(1, 32);
        l.least_seen = if l.least_seen.is_finite() { l.least_seen.clamp(0.0, 0.1) } else { least_seen() };
        l.kept_least_lux = if l.kept_least_lux.is_finite() { l.kept_least_lux.clamp(0.01, 100.0) } else { least_lux() };
        l.sun_extent_m = if l.sun_extent_m.is_finite() { l.sun_extent_m.clamp(2.0, 64.0) } else { 16.0 };
        l.wide_extent_m = if l.wide_extent_m.is_finite() { l.wide_extent_m.clamp(l.sun_extent_m, 512.0) } else { 128.0 };
        // Each step reaches past the one before it, or is not there.
        l.mid_extent_m = if l.mid_extent_m.is_finite() { l.mid_extent_m.clamp(0.0, 512.0) } else { 0.0 };
        l.far_extent_m = if l.far_extent_m.is_finite() { l.far_extent_m.clamp(0.0, 1024.0) } else { 0.0 };
        if l.far_extent_m <= l.mid_extent_m {
            l.far_tile = 0;
        }
        l.taps = if l.taps >= 16 { 16 } else { 4 };
        if l.atlas == 0 {
            l.lights = 0;
            l.kept_lights = 0;
            l.face = 0;
            l.face_min = 0;
            l.sun_tile = 0;
            l.mid_tile = 0;
            l.far_tile = 0;
            l.wide_tile = 0;
            l.sky_views = 0;
        }
        out.push(l);
    }
    if out.is_empty() {
        out.push(built_in_level());
    }
    out
}

/// Every level, read once from `LEVELS_PATH` (a change to the file takes effect at the next start).
pub fn levels() -> &'static [ShadowLevel] {
    static LEVELS: std::sync::OnceLock<Vec<ShadowLevel>> = std::sync::OnceLock::new();
    LEVELS.get_or_init(|| {
        let text = std::fs::read_to_string(LEVELS_PATH).ok();
        if text.is_none() {
            log::warn!("[Shadows] {LEVELS_PATH} not found; Room light shadows offers Full only");
        }
        parse_levels(text.as_deref())
    })
}

/// True when `id` names a level the file lists.
pub fn is_level(id: &str) -> bool {
    levels().iter().any(|l| l.id == id)
}

/// The level `id` names, or `DEFAULT_LEVEL`'s for an id the file does not list (the first level
/// when it does not list that either).
pub fn level(id: &str) -> &'static ShadowLevel {
    let all = levels();
    all.iter().find(|l| l.id == id).or_else(|| all.iter().find(|l| l.id == DEFAULT_LEVEL)).unwrap_or(&all[0])
}

// ── The pure parts (unit-tested below, no GPU) ──────────────────────────────────────────────────

/// A view's six clip planes (x, y, z normal, w distance), from a view-projection with 0..1 depth
/// (Gribb and Hartmann 2001). A point p is inside when `dot(n, p) + w >= 0` for all six.
pub fn frustum_planes(m: &Mat4) -> [Vec4; 6] {
    let (r0, r1, r2, r3) = (m.row(0), m.row(1), m.row(2), m.row(3));
    let norm = |p: Vec4| {
        let l = p.truncate().length();
        if l > 1e-12 {
            p / l
        } else {
            p
        }
    };
    [norm(r3 + r0), norm(r3 - r0), norm(r3 + r1), norm(r3 - r1), norm(r2), norm(r3 - r2)]
}

/// Whether a sphere touches the volume the planes bound (conservative: a sphere near a corner may
/// pass, which only costs a draw).
pub fn sphere_in(planes: &[Vec4; 6], c: Vec3, r: f32) -> bool {
    if !r.is_finite() {
        return true;
    }
    planes.iter().all(|p| p.truncate().dot(c) + p.w >= -r)
}

/// THE SHADOW-CASTER CULL (shadows rung 1b, 2026-11-12): whether the shadow a caster throws from a
/// point or spot light at `light` can fall on anything inside the camera's view (`view`, its six
/// planes). The shadow of a sphere `(c, r)` at distance d from the light lies inside the cone from
/// the sphere straight away from the light, widening to r x reach / d at the light's shadow reach
/// (past which the shader draws no shadow); that cone lies inside the convex hull of the sphere and
/// the sphere at the far end, and the hull is outside the view exactly when one plane has both
/// spheres wholly on its outer side (conservative: it keeps some casters it could leave out, never
/// the reverse). `pad` widens both for the filter's reach in world units. A caster the light sits
/// inside, or an unbounded one, is always kept. The standard per-light caster cull (Bittner, Mattausch,
/// Silvennoinen and Wimmer, "Shadow Caster Culling for Efficient Shadow Mapping", I3D 2011, does it
/// per pixel with occlusion queries; this is its bounding-volume form, no GPU round trip).
pub fn shadow_reaches_view(view: &[Vec4; 6], light: Vec3, c: Vec3, r: f32, reach: f32, pad: f32) -> bool {
    if !r.is_finite() {
        return true;
    }
    let to = c - light;
    let d = to.length();
    if d <= r + 1e-4 {
        return true;
    }
    let far_d = reach.max(d);
    let far = light + to * (far_d / d);
    let (near_r, far_r) = (r + pad, r * far_d / d + pad);
    !view.iter().any(|p| p.truncate().dot(c) + p.w < -near_r && p.truncate().dot(far) + p.w < -far_r)
}

/// THE CASTER RULE FOR A LIGHT'S FACE (rungs 1 and 1b): a caster (`c`, `r`; an infinite radius is
/// unbounded) is drawn into the face whose planes are `face` when it lies within the light's shadow
/// reach, touches the face's frustum, covers at least a texel at its distance (`texel_m` per metre)
/// and, unless the cull is pinned off, its shadow can fall inside the camera's view (`cam`, the
/// filter's `margin` texels as the pad). The GPU-driven cull applies the same rule
/// (`shadow_gpu::gpu_keeps`, assets/shaders/shadow_cull.wgsl); the tests hold the three equal.
#[allow(clippy::too_many_arguments)]
pub fn face_keeps(face: &[Vec4; 6], cam: &[Vec4; 6], light: Vec3, reach: f32, texel_m: f32, margin: f32, cull_off: bool, c: Vec3, r: f32) -> bool {
    face_test(face, cam, light, reach, texel_m, margin, cull_off, c, r) == FaceTest::Kept
}

/// What `face_keeps` decided, with the shadow-caster cull's share told apart (the log line counts it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaceTest {
    /// Out of the light's reach, outside the face, or under a texel.
    Out,
    /// In the face, but its shadow cannot reach the view (`shadow_reaches_view`).
    Culled,
    Kept,
}

/// `face_keeps`, saying which test left a caster out.
#[allow(clippy::too_many_arguments)]
pub fn face_test(face: &[Vec4; 6], cam: &[Vec4; 6], light: Vec3, reach: f32, texel_m: f32, margin: f32, cull_off: bool, c: Vec3, r: f32) -> FaceTest {
    if !((!r.is_finite() || c.distance(light) < reach + r) && sphere_in(face, c, r) && big_enough(c, r, light, texel_m, false)) {
        return FaceTest::Out;
    }
    if cull_off || shadow_reaches_view(cam, light, c, r, reach, texel_m * margin) {
        FaceTest::Kept
    } else {
        FaceTest::Culled
    }
}

/// The caster rule for the near sun tile: touches its frustum and covers a texel (`texel_m`, flat).
pub fn sun_keeps(planes: &[Vec4; 6], texel_m: f32, c: Vec3, r: f32) -> bool {
    sphere_in(planes, c, r) && big_enough(c, r, Vec3::ZERO, texel_m, true)
}

/// The cube face a direction from the light falls on: 0 +x, 1 -x, 2 +y, 3 -y, 4 +z, 5 -z, by its
/// major axis (ties to x, then y). LOCKSTEP with `shadow_cube_face` in 00-bindings-vertex.wgsl.
pub fn cube_face_of(d: Vec3) -> usize {
    let a = d.abs();
    if a.x >= a.y && a.x >= a.z {
        if d.x >= 0.0 {
            0
        } else {
            1
        }
    } else if a.y >= a.z {
        if d.y >= 0.0 {
            2
        } else {
            3
        }
    } else if d.z >= 0.0 {
        4
    } else {
        5
    }
}

/// The direction each cube face looks along, in face order.
pub const FACE_DIRS: [Vec3; 6] = [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::Z, Vec3::NEG_Z];

/// The tangent of half a cube face's field of view: a little over 45 degrees, so a lookup near a
/// face's edge still has `margin_texels` of the face around it for its filter.
pub fn face_tan_half(res: u32, margin_texels: f32) -> f32 {
    1.0 + 2.0 * margin_texels / res.max(1) as f32
}

/// One cube face's view-projection (standard 0..1 depth, `Less`), looking along `FACE_DIRS[face]`.
pub fn cube_face_view(pos: Vec3, face: usize, range: f32, res: u32, margin_texels: f32) -> Mat4 {
    let dir = FACE_DIRS[face];
    let up = if face == 2 || face == 3 { Vec3::Z } else { Vec3::Y };
    let fov = 2.0 * face_tan_half(res, margin_texels).atan();
    glam::camera::rh::proj::directx::perspective(fov, 1.0, NEAR_M, range.max(NEAR_M * 4.0)) * glam::camera::rh::view::look_at_mat4(pos, pos + dir, up)
}

/// A spot light's one view: its cone (the outer angle) and the filter margin, at most 160 degrees.
pub fn spot_view(pos: Vec3, dir: Vec3, cos_outer: f32, range: f32, res: u32, margin_texels: f32) -> Mat4 {
    let dir = if dir.length_squared() > 1e-8 { dir.normalize() } else { Vec3::NEG_Y };
    let up = if dir.y.abs() > 0.95 { Vec3::Z } else { Vec3::Y };
    let half = cos_outer.clamp(-1.0, 1.0).acos();
    let tan_half = (half.tan() * face_tan_half(res, margin_texels)).min(80f32.to_radians().tan());
    let fov = 2.0 * tan_half.atan();
    glam::camera::rh::proj::directx::perspective(fov, 1.0, NEAR_M, range.max(NEAR_M * 4.0)) * glam::camera::rh::view::look_at_mat4(pos, pos + dir, up)
}

/// Whether a spot's cone fits one perspective view (its outer half-angle at most 60 degrees);
/// wider spots are shadowed like points.
pub fn spot_fits_one_view(cos_outer: f32) -> bool {
    cos_outer > 0.5
}

/// A view along the sun: orthographic, `extent` metres either side of `center` across it, reaching
/// `above` toward the sun for casters over the box and `below` beyond the centre. Texel-snapped against the world origin, so a moving eye never swims the shadows (the far map's
/// own rule, celestial.rs).
pub fn view_from_above(center: Vec3, toward_sun: Vec3, extent: f32, res: u32, above: f32, below: f32) -> Mat4 {
    let sun = if toward_sun.length_squared() > 1e-8 { toward_sun.normalize() } else { Vec3::Y };
    let up = if sun.y.abs() > 0.95 { Vec3::Z } else { Vec3::Y };
    let view = glam::camera::rh::view::look_at_mat4(center + sun * above, center, up);
    let proj = glam::camera::rh::proj::directx::orthographic(-extent, extent, -extent, extent, 0.1, above + below);
    let vp = proj * view;
    let ndc_texel = 2.0 / res.max(1) as f32;
    let o = vp * Vec4::new(0.0, 0.0, 0.0, 1.0);
    let snap = |v: f32| (v / ndc_texel).round() * ndc_texel - v;
    Mat4::from_translation(Vec3::new(snap(o.x), snap(o.y), 0.0)) * vp
}

/// Interleaved bits back to (x, y): Morton order, x in the even bits.
pub fn morton_decode(i: u32) -> (u32, u32) {
    fn compact(mut v: u32) -> u32 {
        v &= 0x5555_5555;
        v = (v | (v >> 1)) & 0x3333_3333;
        v = (v | (v >> 2)) & 0x0f0f_0f0f;
        v = (v | (v >> 4)) & 0x00ff_00ff;
        v = (v | (v >> 8)) & 0x0000_ffff;
        v
    }
    (compact(i), compact(i >> 1))
}

/// Place square tiles (powers of two, at least `TILE_UNIT`) in an atlas of side `atlas`: largest
/// first, each at the next free place in Morton order, which for sizes taken largest first is always
/// an aligned square, so nothing overlaps and nothing is wasted until the atlas is full. Returns each
/// request's texel origin in request order, None where it did not fit.
pub fn pack_tiles(sizes: &[u32], atlas: u32) -> Vec<Option<(u32, u32)>> {
    let mut out = vec![None; sizes.len()];
    if atlas < TILE_UNIT {
        return out;
    }
    let units = atlas / TILE_UNIT;
    let total = (units as u64) * (units as u64);
    let mut order: Vec<usize> = (0..sizes.len()).collect();
    order.sort_by(|&a, &b| sizes[b].cmp(&sizes[a]).then(a.cmp(&b)));
    let mut cursor: u64 = 0;
    for i in order {
        let s = sizes[i];
        if s < TILE_UNIT || s > atlas || !s.is_power_of_two() {
            continue;
        }
        let side = (s / TILE_UNIT) as u64;
        let cells = side * side;
        // Largest first keeps the cursor aligned; aligning again costs nothing and keeps a caller's
        // odd order from overlapping.
        let at = cursor.div_ceil(cells) * cells;
        if at + cells > total {
            continue;
        }
        let (x, y) = morton_decode(at as u32);
        out[i] = Some((x * TILE_UNIT, y * TILE_UNIT));
        cursor = at + cells;
    }
    out
}

/// How far a light's shadow is worth drawing: to where its light has dropped to `least` lux (the
/// level's `least_lux`), or to its reach, if that comes first. A shadow there is hard to see, while
/// drawing it costs every caster out to it: a street's post lamp (4,800 lumens) throws shadows for
/// about 11 m at 2 lux, a room's ceiling panel for about 5.5 m. The shader fades the shadow out over
/// the last fifth. (Until 2026-12-23 it stopped at a twentieth of the light a metre away whatever the
/// lamp, so a post lamp's shadows ended 5.3 m off.)
pub fn shadow_reach(l: &RoomLight, least: f32) -> f32 {
    let r = l.range.max(0.1);
    let lux_beside = luminance(l.color).max(0.0) * l.intensity * LUX_PER_UNIT;
    let want = least.max(0.01) / lux_beside.max(1.0e-6);
    if falloff(r * 0.999, r) >= want {
        return r;
    }
    let (mut lo, mut hi) = (0.0f32, r);
    for _ in 0..24 {
        let mid = (lo + hi) * 0.5;
        if falloff(mid, r) > want {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    hi.max(0.5).min(r)
}

/// Where the view's light is judged: the eye and three points ahead of it along the view (2, 4 and
/// 8 m), so a lamp over what you look at outranks a brighter one in the next room.
pub fn view_probes(eye: Vec3, forward: Vec3) -> [Vec3; 4] {
    let f = forward.normalize_or_zero();
    [eye, eye + f * 2.0, eye + f * 4.0, eye + f * 8.0]
}

/// How much a light matters to this frame: its brightness (luminance times intensity) times the
/// light it puts where the view is (the shader's own falloff at the nearest of `probes`), plus a
/// thousandth of the share of the view its reach covers, so a lamp lighting only far surfaces in view
/// still ranks above nothing. None for a light that cannot be shadowed in rung 1 (a line light) or
/// whose SHADOW reach (`shadow_reach`) none of the views (the eye's, a mirror's) can see: such a light still lights what you see,
/// but its shadows would all fall out of view, so it would only spend a slot of the budget.
pub fn light_importance(l: &RoomLight, probes: &[Vec3], views: &[[Vec4; 6]], least: f32) -> Option<f32> {
    if l.cos_outer < -1.5 || l.range <= 0.0 || l.intensity <= 0.0 {
        return None;
    }
    if !views.iter().any(|v| sphere_in(v, l.pos, shadow_reach(l, least))) {
        return None;
    }
    let lum = (0.2126 * l.color[0] + 0.7152 * l.color[1] + 0.0722 * l.color[2]).max(0.0) * l.intensity;
    let near = probes.iter().map(|p| falloff(l.pos.distance(*p), l.range)).fold(0.0f32, f32::max);
    let d = probes.first().map_or(l.range, |e| l.pos.distance(*e));
    let cover = if d <= l.range { 1.0 } else { (l.range / d).powi(2) };
    Some(lum * (near + 0.001 * cover))
}

/// Whether a view (a cube face or a spot's cone, its view-projection `vp`) can hold anything the
/// camera sees: false when all five corners of its pyramid (the light and the four corners of its far
/// plane) lie outside one of the camera's planes, so no visible surface ever looks it up. Conservative
/// (a pyramid crossing a frustum's corner may pass), which only costs a face.
pub fn view_touches(vp: &Mat4, camera: &[Vec4; 6]) -> bool {
    let inv = vp.inverse();
    let mut pts = [Vec3::ZERO; 5];
    // The near plane's centre stands in for the apex (the light, 5 cm behind it).
    let c = inv * Vec4::new(0.0, 0.0, 0.0, 1.0);
    pts[0] = c.truncate() / c.w;
    for (k, (x, y)) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)].into_iter().enumerate() {
        let p = inv * Vec4::new(x, y, 1.0, 1.0);
        pts[k + 1] = p.truncate() / p.w;
    }
    !camera.iter().any(|pl| pts.iter().all(|p| pl.truncate().dot(*p) + pl.w < 0.0))
}

/// Whether a caster is big enough to show in a view: its diameter covers at least one texel at its
/// distance (`texel_m` per metre of depth for a perspective view from `origin`, flat for an
/// orthographic one). A caster smaller than a texel stamps nothing a filter would keep.
pub fn big_enough(centre: Vec3, radius: f32, origin: Vec3, texel_m: f32, ortho: bool) -> bool {
    if !radius.is_finite() {
        return true;
    }
    let texel = if ortho { texel_m } else { texel_m * (centre.distance(origin) - radius).max(0.05) };
    2.0 * radius >= texel
}

/// A light's identity across frames for the hysteresis: its position to the centimetre (lights have
/// no ids; a light that moves is a new light, which is what the hysteresis should think).
pub fn light_key(l: &RoomLight) -> (i32, i32, i32) {
    let q = |v: f32| (v * 100.0).round() as i32;
    (q(l.pos.x), q(l.pos.y), q(l.pos.z))
}

/// The lights to shadow this frame, most important first: indices into `lights`, at most `budget`.
/// `prev` (last frame's keys; empty with reuse off) ranks a light shadowed last frame `HYSTERESIS`
/// times higher. `least`: the lux a shadow is drawn down to (`shadow_reach`).
pub fn select_lights(lights: &[RoomLight], probes: &[Vec3], views: &[[Vec4; 6]], budget: usize, prev: &[(i32, i32, i32)], least: f32) -> Vec<usize> {
    if budget == 0 {
        return Vec::new();
    }
    let mut ranked: Vec<(f32, usize)> = lights
        .iter()
        .enumerate()
        .filter_map(|(i, l)| {
            let w = light_importance(l, probes, views, least)?;
            let w = if prev.contains(&light_key(l)) { w * HYSTERESIS } else { w };
            Some((w, i))
        })
        .collect();
    ranked.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    ranked.into_iter().take(budget).map(|(_, i)| i).collect()
}

/// A shadowed light's face size by its rank: the two most important get the level's largest face,
/// the next two half of it, the rest a quarter, never under `face_min`.
pub fn face_for_rank(rank: usize, face: u32, face_min: u32) -> u32 {
    let f = match rank {
        0 | 1 => face,
        2 | 3 => face / 2,
        _ => face / 4,
    };
    f.max(face_min).max(TILE_UNIT)
}

/// One view in the atlas this frame.
#[derive(Debug, Clone, Copy)]
pub struct AtlasView {
    pub view_proj: Mat4,
    /// Texel origin and side in the atlas; side 0 = no tile (nothing casts into it: reads as lit). One that begins an atlas's
    /// side and more across lies in the second layer (the Sun's wide view, renderer/wide_kept.rs).
    pub tile: (u32, u32, u32),
    /// A perspective view's light position, or an orthographic view's direction toward the light.
    pub origin: Vec3,
    pub ortho: bool,
    /// World size of a texel per metre of depth (perspective) or flat (orthographic).
    pub texel_m: f32,
    /// The light's reach (perspective): casters farther than this cannot shadow anything it lights.
    pub range: f32,
    /// A partial caster (glass, film) is drawn into this view's tile of the transmittance atlas, so
    /// the shading reads it there (the table's row 6 y; renderer/shadow_transmit.rs).
    pub partial: bool,
    /// The view that carries this one's shadows on past its edge (the near sun view's: its next step, sun_steps.rs, and
    /// the last step's on a ring: the wide one).
    pub beyond: Option<usize>,
    /// What an orthographic view's depth from 0 to 1 is, metres (0 for a perspective one).
    pub deep_m: f32,
    /// How large its light is, which its shadows blur by: a lamp's radius in metres (`RoomLight::radius_m`), or how
    /// far the edge of the Sun is from its middle, as a slope (`SUN_SLOPE`). 0 = as sharp everywhere.
    pub light: f32,
}

/// The Sun's radius over its distance: 0.267 degrees (the Moon's is within a tenth of it).
pub const SUN_SLOPE: f32 = 0.00465;
/// The widest a shadow is blurred, texels either way, and as a share of its tile (the share alone under a ring's strip of light,
/// which is wide: `RingShade::strip_slope`). LOCKSTEP with `shadow_soft` in
/// 00-bindings-vertex.wgsl.
pub const SOFT_MOST: f32 = 16.0;
pub const SOFT_SHARE: f32 = 32.0;

/// The filter's room round a face at `res` texels a side: what a soft shadow may reach over its edge.
pub fn soft_margin(res: u32) -> f32 {
    SOFT_MOST.min(res as f32 / SOFT_SHARE) + 4.0
}

/// How many texels a view's shadows blur for each unit of difference between two depths it stores: a lamp's
/// radius x (1 / blocker - 1 / receiver) over a texel's slope, where a stored depth is
/// far / (far - near) x (1 - near / distance); or the Sun's slope x the metres between them over a texel.
pub fn spread(v: &AtlasView) -> f32 {
    if v.light <= 0.0 || v.texel_m <= 0.0 {
        0.0
    } else if v.ortho {
        v.light * v.deep_m / v.texel_m
    } else {
        v.light / v.texel_m * (v.range - NEAR_M) / (v.range * NEAR_M)
    }
}

/// The views from above that say how open a place is: the one straight down (a ring's wide view, or a
/// planet's), and a planet's views along the sky's directions (renderer/open_sky.rs).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct FromAbove {
    pub over: Option<usize>,
    pub first_sky: Option<usize>,
    pub skies: u32,
    /// `open_sky::look_round`.
    pub look_round: f32,
}

/// The table the shader reads (group 0 binding 10, `shadow_table`), as `vec4<f32>` rows:
/// - row 0: lights the lookup covers, the first view row, the near sun view + 1 (0 = none), the taps;
/// - row 1: `FromAbove`: the view straight down + 1, the first of the sky's views + 1 (0 = none), how
///   many, and how far each looks round;
/// - row 2: the view over the whole ship (`ship_shade::row`), 0 without one;
/// - then the lookup, four lights a row: `kind * KIND_STRIDE + first view + 1`, 0 = unshadowed;
/// - then `kept`, the kept lamps' rows (`KeptLamps::rows`), which the shader counts back from the views;
/// - then `VIEW_ROWS` rows per view (see `VIEW_ROWS`), the last [a lamp's shadow reach, or the Sun's `spread`;
///   whether it holds glass or film; the view that carries it on + 1; a lamp's `spread`, or the Sun's `deep_m`];
/// - then, with the wide view drawn, the squares of ground round the eye (`GroundSquares::append`).
/// `lookups` are (light index, code); `filter_texels` the filter's radius.
pub fn pack_table(lookups: &[(usize, u32)], kept: &[[f32; 4]], views: &[AtlasView], near_sun: Option<usize>, above: FromAbove, atlas: u32, filter_texels: f32, taps: u32) -> Vec<[f32; 4]> {
    let covered = lookups.iter().map(|(i, _)| i + 1).max().unwrap_or(0);
    let lookup_rows = covered.div_ceil(4);
    let first_kept = HEAD_ROWS + lookup_rows;
    let first_view = first_kept + kept.len();
    let mut rows = vec![[0.0f32; 4]; first_view + views.len() * VIEW_ROWS];
    rows[first_kept..first_view].copy_from_slice(kept);
    rows[0] = [covered as f32, first_view as f32, near_sun.map_or(0.0, |v| (v + 1) as f32), taps as f32];
    let named = |v: Option<usize>| v.map_or(0.0, |v| (v + 1) as f32);
    rows[1] = [named(above.over), named(above.first_sky), above.skies as f32, above.look_round];
    for &(i, code) in lookups {
        rows[HEAD_ROWS + i / 4][i % 4] = code as f32;
    }
    let inv = 1.0 / atlas.max(1) as f32;
    for (k, v) in views.iter().enumerate() {
        let b = first_view + k * VIEW_ROWS;
        let c = v.view_proj.to_cols_array_2d();
        rows[b..b + 4].copy_from_slice(&c);
        let (x, y, s) = v.tile;
        rows[b + 4] = [x as f32 * inv, y as f32 * inv, s as f32 * inv, filter_texels * inv];
        let w = if v.ortho { -v.texel_m } else { v.texel_m };
        rows[b + 5] = [v.origin.x, v.origin.y, v.origin.z, w];
        let spread = spread(v) * inv;
        let (x, w) = if v.ortho { (spread, v.deep_m) } else { (if v.range.is_finite() { v.range } else { 0.0 }, spread) };
        rows[b + 6] = [x, if v.partial { 1.0 } else { 0.0 }, v.beyond.map_or(0.0, |b| (b + 1) as f32), w];
    }
    rows
}

/// What the shadows did this frame, for the log line and the Dev readouts.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ShadowStats {
    /// Room lights this frame, and how many of them could be shadowed (points and spots in view).
    pub lights: u32,
    pub candidates: u32,
    /// Lights given sharp shadows; lights that look themselves up in a small kept map instead (renderer/kept_lamps.rs)
    /// and how many of those maps were drawn this frame; lights in view left without either.
    pub shadowed: u32,
    pub kept: u32,
    pub kept_drawn: u32,
    pub over_budget: u32,
    /// Views with a tile, and caster draws across them; the casters near enough to be considered.
    pub views: u32,
    pub draws: u32,
    pub casters: u32,
    pub near_sun: bool,
    /// Whether the wide view over a ring's deck was drawn, and how many views of a planet's sky.
    pub wide: bool,
    pub skies: u32,
    pub atlas: u32,
    /// Whether the shading has the atlas lookups compiled in this frame (`Pipeline::
    /// shadow_atlas_compiled`), and whether the other variant is compiling (shadows rung 1b): at Off
    /// with the lookups still in, the scene pass still pays for them until the build lands.
    pub lookups_compiled: bool,
    pub lookups_building: bool,
    /// (Caster, face) pairs the shadow-caster cull left out this frame (`shadow_reaches_view`,
    /// shadows rung 1b): casters whose shadow cannot reach anything the camera sees. Counts the pairs
    /// the processor tested; the GPU-driven cull's own are not read back.
    pub culled: u32,
    /// How the plain casters were drawn (`shadow_gpu::DrawPath`), the Settings notice's answer.
    pub path: shadow_gpu::DrawPath,
    /// Views drawn from the GPU's own list, the commands that drew them (one a draw set a view, the
    /// sheets' included), the casters it culled, the batches (meshes of a set) it drew, and the plain
    /// casters left on the per-draw loop (meshes that cannot be copied). `gpu_more` false: showcase
    /// `shadow_gpu_more` "0", only the plain arena casters on the GPU (as merged 2026-11-13).
    pub gpu_views: u32,
    pub gpu_commands: u32,
    pub gpu_casters: u32,
    pub gpu_meshes: u32,
    pub fast_left: u32,
    pub gpu_more: bool,
    /// The features the device lacks for the GPU-driven path (`shadow_gpu::missing_mask`), for the notice.
    pub gpu_missing: u8,
    /// Sheets of glass or film drawn into the transmittance atlas this frame (one per sheet per view:
    /// renderer/shadow_transmit.rs, the per-draw loop).
    pub partial_draws: u32,
}

/// The last frame's stats, for the Settings line (the GUI has no renderer to ask).
static PUBLISHED: std::sync::Mutex<Option<ShadowStats>> = std::sync::Mutex::new(None);

/// What the shadow atlas did on the last frame that drew the world (None before the first).
pub fn published_stats() -> Option<ShadowStats> {
    PUBLISHED.lock().ok().and_then(|g| *g)
}

fn publish(s: ShadowStats) {
    if let Ok(mut g) = PUBLISHED.lock() {
        *g = Some(s);
    }
}

/// One caster this frame: the object (in render space), its world bounding sphere, and how it draws.
#[derive(Clone)]
struct Caster {
    obj: RenderObject,
    centre: Vec3,
    radius: f32,
    cutout: bool,
    /// Draws through the fast path (`takes_fast_path`), instanced by mesh.
    fast: bool,
    /// Casts into the near sun view only (a celestial build piece: the room lights never reach the
    /// celestial pass's fragments).
    sun_only: bool,
    /// The fast path's instance matrix (the model matrix, column-major), worked out once a caster
    /// rather than once for every view that draws it.
    model: [f32; 16],
    /// Culled and drawn by the graphics card (`shadow_gpu`): its draw set, its batch (one per mesh
    /// of a set this frame) and what its set's pipeline reads beside the matrix.
    gpu: Option<GpuPick>,
    /// A PARTIAL caster (glass, frosted film: renderer/shadow_transmit.rs): drawn into the
    /// transmittance atlas with what it passes, never into the depth atlas. Its `model` is set.
    partial: Option<shadow_transmit::Partial>,
    /// A middle-tier body's region drawn from the shadow pool (renderer/shadow_pool.rs): its batch
    /// of its own (its range of the pool, its region of the body's indices), never shared by mesh.
    pool: Option<shadow_gpu::CullBatch>,
    /// Which of a thing's two shapes it is, for one that has a plainer (renderer/plainer_shapes.rs).
    shape: Option<Shape>,
    /// A number for it if it has stood in its place for a while (renderer/standing.rs), 0 for what moves: every body, and all that sways.
    still: u64,
    /// The part of its mesh that it is, for a mesh in patches (humanity_terrain::patches); its sphere is that part's.
    patch: Option<Patch>,
}

impl Caster {
    /// Which of `mesh`'s indices it draws.
    fn indices(&self, mesh: &Mesh) -> std::ops::Range<u32> {
        self.patch.map_or(mesh.indices(), |p| mesh.first_index + p.first..mesh.first_index + p.first + p.count)
    }

    /// Whether it is this shape of its thing that casts into a view (`Shape::casts`).
    fn casts(&self, lamp: Option<Vec3>, texel_m: f32) -> bool {
        self.shape.map_or(true, |s| s.casts(lamp, texel_m))
    }
}

/// How a lamp's face is drawn this frame (renderer/still_faces.rs).
#[derive(Clone, Copy, Debug, PartialEq)]
enum How {
    /// All of it.
    Whole,
    /// Its picture of what stands still laid in, and what moves drawn on top.
    Laid,
    /// The same, and the picture is made first.
    Made,
}

/// A lamp's face: its view, the casters it draws on the per-draw loop, the draw sets it has GPU-driven casters in (a bit each),
/// and how. With a picture laid in, both hold only what moves.
struct Face {
    view: Mat4,
    list: Vec<u32>,
    mask: u64,
    how: How,
}

impl Face {
    /// Whether anything casts in it, so that it needs a tile.
    fn casts(&self) -> bool {
        !self.list.is_empty() || self.mask != 0 || self.how != How::Whole
    }
}

/// A GPU-driven caster's place this frame (`Caster::gpu`).
#[derive(Clone, Copy, Debug)]
struct GpuPick {
    /// Its draw set (an index of the frame's `shadow_gpu::DrawSet`s).
    set: u32,
    /// Its batch (u32::MAX until the batches are numbered).
    batch: u32,
    /// `shadow_gpu::CullCaster::extra`.
    extra: [f32; 4],
}

/// Whether a caster can take the fast path (`assets/shaders/shadow_atlas_instanced.wgsl`): a plain
/// surface whose vertices the megashader's vs_main never moves and that needs no alpha test. The wind
/// classes (material types 19 to 23) and the water shell (16) displace their vertices there, and a
/// cutout's shape is its texture, so those keep the classic path and their shadows match them.
pub fn takes_fast_path(material_type: f32, cutout: bool) -> bool {
    !cutout && is_plain(pipeline::shader_class(material_type)) && !(18.5..19.5).contains(&material_type)
}

/// The classes whose vertices stay where the mesh has them.
fn is_plain(class: ShaderClass) -> bool {
    matches!(class, ShaderClass::Surface | ShaderClass::People)
}

/// One draw of the fast path: a mesh and its casters' instance range in this frame's instance buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FastRun {
    pub mesh: usize,
    pub first: u32,
    pub count: u32,
}

/// The fast path's runs for a set of (caster, view) pairs (the renderer passes one view's): sorted by
/// mesh, each run of one mesh a single instanced draw. Appends the pairs in run order to `order` (the
/// instance buffer's order) and returns the runs, whose `first` counts from `order`'s length on entry.
pub fn fast_runs(items: &[(u32, u32)], mesh_of: impl Fn(u32) -> usize, order: &mut Vec<(u32, u32)>) -> Vec<FastRun> {
    let mut sorted: Vec<(u32, u32)> = items.to_vec();
    sorted.sort_by_key(|&(c, v)| (mesh_of(c), v, c));
    let mut runs: Vec<FastRun> = Vec::new();
    for (c, v) in sorted {
        let mesh = mesh_of(c);
        let at = order.len() as u32;
        order.push((c, v));
        match runs.last_mut() {
            Some(r) if r.mesh == mesh => r.count += 1,
            _ => runs.push(FastRun { mesh, first: at, count: 1 }),
        }
    }
    runs
}

/// The fast path's GPU side: its pipeline, the views' matrices (a storage array the instances index)
/// and the casters' instances (a model matrix each, one per caster per view). Both buffers are made at
/// start for the Full level's worst case and grow (rarely) by doubling.
struct FastPath {
    pso: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    views: wgpu::Buffer,
    view_cap: u64,
    group: wgpu::BindGroup,
    instances: wgpu::Buffer,
    instance_cap: u64,
}

/// One view in the fast path's storage array: its view-projection matrix.
const FAST_VIEW_BYTES: u64 = 64;
/// One caster instance: its model matrix, four columns, the view's index in the first column's w.
const FAST_INSTANCE_BYTES: u64 = 64;
/// The fast path's shader (its own small module, not the megashader: no `PSO_REGISTRY` row).
const FAST_WGSL: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/shadow_atlas_instanced.wgsl"));

impl FastPath {
    fn new(device: &wgpu::Device) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Shadow Atlas Instanced Shader"),
            source: wgpu::ShaderSource::Wgsl(FAST_WGSL.into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Shadow Atlas Instanced Views"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(FAST_VIEW_BYTES),
                },
                count: None,
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Shadow Atlas Instanced Layout"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let instance_attrs = [
            wgpu::VertexAttribute { offset: 0, shader_location: 1, format: wgpu::VertexFormat::Float32x4 },
            wgpu::VertexAttribute { offset: 16, shader_location: 2, format: wgpu::VertexFormat::Float32x4 },
            wgpu::VertexAttribute { offset: 32, shader_location: 3, format: wgpu::VertexFormat::Float32x4 },
            wgpu::VertexAttribute { offset: 48, shader_location: 4, format: wgpu::VertexFormat::Float32x4 },
        ];
        let position = [wgpu::VertexAttribute { offset: 0, shader_location: 0, format: wgpu::VertexFormat::Float32x3 }];
        let pso = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Shadow Atlas Instanced Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_shadow_instanced"),
                buffers: &[
                    // The mesh's own vertices (humanity_core::vertex::Vertex, 32 bytes): the position only.
                    Some(wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<humanity_core::vertex::Vertex>() as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &position,
                    }),
                    Some(wgpu::VertexBufferLayout { array_stride: FAST_INSTANCE_BYTES, step_mode: wgpu::VertexStepMode::Instance, attributes: &instance_attrs }),
                ],
                compilation_options: Default::default(),
            },
            // Depth only: no fragment stage, so the depth test runs early.
            fragment: None,
            // The sun shadow PSOs' state (pipeline.rs `build_skinned_shadow_pso`): the two paths write
            // the same depth for the same triangle.
            primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        // Full's worst case: the near sun tile and eight cube lights, 49 views; 16,384 instances (1 MB)
        // is several times the ground hall's 4,400 (caster, view) pairs.
        let view_cap = 64;
        let views = Self::view_buffer(device, view_cap);
        let group = Self::view_group(device, &layout, &views);
        let instance_cap = 16_384;
        let instances = Self::instance_buffer(device, instance_cap);
        FastPath { pso, layout, views, view_cap, group, instances, instance_cap }
    }

    fn view_buffer(device: &wgpu::Device, n: u64) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Shadow Atlas Instanced Views"),
            size: n * FAST_VIEW_BYTES,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    fn view_group(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, views: &wgpu::Buffer) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Shadow Atlas Instanced Views BG"),
            layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: views.as_entire_binding(),
            }],
        })
    }

    fn instance_buffer(device: &wgpu::Device, n: u64) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Shadow Atlas Caster Instances"),
            size: n * FAST_INSTANCE_BYTES,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    /// Write this frame's view matrices and caster instances, growing a buffer that is too small.
    fn upload(&mut self, device: &wgpu::Device, queue: &impl TakesWork, views: &[[f32; 16]], instances: &[[f32; 16]]) {
        let n_views = views.len() as u64;
        if n_views > self.view_cap {
            self.view_cap = n_views.next_power_of_two();
            self.views = Self::view_buffer(device, self.view_cap);
            self.group = Self::view_group(device, &self.layout, &self.views);
        }
        if instances.len() as u64 > self.instance_cap {
            self.instance_cap = (instances.len() as u64).next_power_of_two();
            self.instances = Self::instance_buffer(device, self.instance_cap);
        }
        if !views.is_empty() {
            queue.write_buffer(&self.views, 0, bytemuck::cast_slice(views));
        }
        if !instances.is_empty() {
            queue.write_buffer(&self.instances, 0, bytemuck::cast_slice(instances));
        }
    }

    fn vram_bytes(&self) -> u64 {
        self.views.size() + self.instances.size()
    }
}

/// Which list a group of casters came from, and so which views it casts into.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CasterList {
    /// The scene list (homes, furniture, bodies, the piece in hand): every view.
    Scene,
    /// The celestial list: the near sun view only, and only its plain surfaces (build pieces, props),
    /// never the terrain or the vegetation, which the far map already holds.
    CelestialSurfaces,
    /// The see-through list (2026-11-13): only its sheets of glass and frosted film cast, and only
    /// partially (renderer/shadow_transmit.rs). Whatever else rides it at full opacity (a mirror, a
    /// tent's zipper tapes, an editor highlight) never cast before and does not now: seen red the
    /// first time the list joined the casters, when the racks gate's open floor at noon fell from
    /// 200 to 52 codes in both arms, with and without the sheets.
    SeeThrough,
}

/// The renderer's shadow-atlas state.
pub struct LocalShadows {
    /// Showcase pin over the setting (`local_shadows` "0" / "1" / "auto" / a level id): `None` follows
    /// Settings, `Some("")` = off, a level id = that level.
    pub pin: Option<String>,
    /// Showcase pin over the near sun view (`near_levels` "0" / "1" / "auto").
    pub near_pin: Option<bool>,
    /// Showcase pin `sun_steps` "0": the Sun's shadows of people and furniture end with the near view, as before
    /// 2026-12-23.
    pub steps_off: bool,
    /// What has a plainer shape for a coarse map (renderer/plainer_shapes.rs).
    pub plainer: super::plainer_shapes::PlainerShapes,
    /// The heads near you this frame, which may each have a view of their own.
    pub heads: head_shade::Heads,
    /// Settings > Graphics > Room light shadows: the level id (data/gui/shadow_levels.json), set each
    /// frame by lib.rs.
    pub level: String,
    /// Showcase pin `fp_shadow_twin` "0": the first-person body pushes no unfolded twin, so its
    /// shadow loses the head again (the twin's red twin; engine/animation.rs).
    pub twin_off: bool,
    /// Showcase pin `atlas_code` "1": keep the atlas lookups compiled into the shading even at Off,
    /// the rung 1 state (the red twin of compiling them out, shadows rung 1b: what Off cost before).
    pub keep_code: bool,
    /// Showcase pin `shadow_cull` "0": every caster inside a face's frustum is drawn, whether or not
    /// its shadow can reach the view (the shadow-caster cull's red twin, shadows rung 1b: the picture
    /// must not change, only the cost).
    pub cull_off: bool,
    /// Showcase pin `soft_shadows` "0": every shadow as sharp everywhere, as before 2026-12-23.
    pub soft_off: bool,
    /// The atlas: its texture, the view that samples every layer, each layer to draw into, and its side.
    atlas: Option<(wgpu::Texture, wgpu::TextureView, Vec<wgpu::TextureView>, u32)>,
    /// The small maps kept for every near lamp (renderer/kept_lamps.rs).
    pub kept: kept_lamps::KeptLamps,
    /// The Sun's wide view, kept for a few pictures (renderer/wide_kept.rs).
    pub wide: wide_kept::WideKept,
    /// How little light the sharp ones are drawn in, by the eye (renderer/least_light.rs).
    pub least: least_light::LeastLight,
    /// What of the scene stands still.
    pub standing: super::standing::Standing,
    /// The sharp lamps' pictures of it (renderer/still_faces.rs).
    pub still_faces: still_faces::StillFaces,
    /// The frames whose faces were counted (`shadow.lamp_faces`).
    frames_counted: u64,
    dummy_view: wgpu::TextureView,
    sampler: wgpu::Sampler,
    table: wgpu::Buffer,
    table_rows: u64,
    /// The views' camera uniforms for the classic and skinned paths: ONE buffer, a slot of
    /// `view_stride` bytes a view, written in one upload a frame (a queue write per view cost about
    /// 15 microseconds each: 40 views were most of the "uploads" share of cpu.shadow_local,
    /// 2026-11-11). Grows by doubling; `view_groups` are made again when it does.
    view_cams: Option<wgpu::Buffer>,
    view_stride: u64,
    /// Group 0 per view, each binding its slot of `view_cams` (and the 1x1 dummy at the atlas
    /// binding: the atlas is the pass's own depth attachment). Cleared when the camera groups are
    /// rebuilt (a buffer they bind grew).
    view_groups: Vec<wgpu::BindGroup>,
    /// The fast caster path (plain surfaces, instanced by mesh).
    fast: FastPath,
    /// Showcase pin `shadow_fast` "0": every caster takes the classic path (the fast path's red twin:
    /// the picture must not change, only the cost).
    pub fast_off: bool,
    /// The GPU-driven casters (renderer/shadow_gpu.rs): the arena, the cull, the indirect draws.
    pub gpu: shadow_gpu::GpuCasters,
    /// The partial casters (renderer/shadow_transmit.rs): glass and frosted film in the
    /// transmittance atlas beside the depth atlas.
    pub transmit: shadow_transmit::TransmitPass,
    /// Showcase pin `partial_shadows` "0": glass and film cast nothing, as before 2026-11-13 (the
    /// partial casters' red twin).
    pub partial_off: bool,
    /// Showcase pin `shadow_gpu` "0": the plain casters go through the per-draw loop even where the
    /// device could cull and draw them itself (the GPU-driven path's red twin: the picture must not
    /// change, only the cost).
    pub gpu_off: bool,
    /// Showcase pin `shadow_gpu_more` "0": only the plain casters copied into the arena go through the
    /// GPU-driven path, as merged on 2026-11-13; the skinned bodies, the card hair and the sheets go
    /// back to the per-draw loop (the red twin of carrying the path to them, 2026-11-14).
    pub gpu_more_off: bool,
    /// Showcase pin `shadow_gpu_sway` "0": the swaying plants (types 19 to 22) go back to the per-draw
    /// loop, as merged on 2026-11-14 (the sway sets' red twin, rung 4).
    pub sway_off: bool,
    /// Showcase `shadow_patches` "0": a garden casts whole into every view that sees any of it, as before 2027-01-02.
    pub patches_off: bool,
    /// Showcase pin `shadow_gpu_crowd` "0": the middle-tier bodies and the first-person twin go back
    /// to the per-draw loop, skinned in the vertex stage per face, as merged on 2026-11-14 (the shadow
    /// pool's red twin, rung 4; renderer/shadow_pool.rs).
    pub crowd_off: bool,
    /// The middle tier's shadow pool (renderer/shadow_pool.rs).
    pool: shadow_pool::ShadowPool,
    /// Which mesh is which batch this frame (by mesh id; u32::MAX = none), cleared after each frame
    /// for the entries it set. Reuse: scratch memory only, nothing in it outlives the frame.
    batch_scratch: Vec<u32>,
    /// The list of the casters, emptied after each frame: its room alone is kept. Grown from nothing each time, it was moved a dozen
    /// times a picture, in blocks of up to some megabytes (2027-01-02).
    casters_room: Vec<Caster>,
    /// Last frame's shadowed lights (the hysteresis; empty with reuse off).
    prev: Vec<(i32, i32, i32)>,
    pub stats: ShadowStats,
    last_log: Option<(std::time::Instant, ShadowStats)>,
    /// The log line's stage times, smoothed over about twenty frames (microseconds): one frame's split
    /// is noisy on a busy machine.
    split_avg: [f32; 6],
    /// When the draw path last changed (a showcase A/B): the log line is said again a few seconds
    /// later, once the smoothed stage times hold only frames of the new path.
    path_changed: Option<std::time::Instant>,
}

impl LocalShadows {
    /// `downlevel` is the adapter's downlevel flags (the GPU-driven path needs indirect execution),
    /// `texture_layout` the megashader's group 3 (a material's albedo), which the GPU-driven
    /// cutout sets bind.
    pub fn new(device: &wgpu::Device, downlevel: wgpu::DownlevelFlags, texture_layout: &wgpu::BindGroupLayout) -> Self {
        let dummy = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Shadow Atlas Stand-in"),
            size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let dummy_view = dummy.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Shadow Atlas Comparison Sampler"),
            compare: Some(wgpu::CompareFunction::LessEqual),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let table_rows = 256u64;
        let table = Self::table_buffer(device, table_rows);
        let fast = FastPath::new(device);
        let gpu = shadow_gpu::GpuCasters::new(device, downlevel, &fast.layout, texture_layout);
        if gpu.available {
            log::info!("[Shadows] GPU-driven casters: SUPPORTED (the graphics card culls the shadow casters and draws each face from its own list)");
        } else {
            log::info!("[Shadows] GPU-driven casters: unsupported, this device lacks {}: the per-draw loop draws every caster", gpu.missing.join(", "));
        }
        LocalShadows {
            pin: None,
            near_pin: None,
            steps_off: false,
            plainer: Default::default(),
            heads: Default::default(),
            level: DEFAULT_LEVEL.to_string(),
            twin_off: false,
            keep_code: false,
            cull_off: false,
            soft_off: false,
            atlas: None,
            kept: Default::default(),
            wide: Default::default(),
            least: Default::default(),
            standing: Default::default(),
            still_faces: Default::default(),
            frames_counted: 0,
            dummy_view,
            sampler,
            table,
            table_rows,
            view_cams: None,
            // The camera uniform rounded up to the uniform offset alignment the device asks for.
            view_stride: (std::mem::size_of::<camera::CameraUniforms>() as u64).next_multiple_of(device.limits().min_uniform_buffer_offset_alignment.max(16) as u64),
            view_groups: Vec::new(),
            fast,
            fast_off: false,
            gpu,
            gpu_off: false,
            gpu_more_off: false,
            sway_off: false,
            patches_off: false,
            crowd_off: false,
            pool: shadow_pool::ShadowPool::new(device),
            transmit: shadow_transmit::TransmitPass::new(device),
            partial_off: false,
            batch_scratch: Vec::new(),
            prev: Vec::new(),
            casters_room: Vec::new(),
            stats: ShadowStats::default(),
            last_log: None,
            split_avg: [0.0; 6],
            path_changed: None,
        }
    }

    fn table_buffer(device: &wgpu::Device, rows: u64) -> wgpu::Buffer {
        // Zeroed at creation: row 0 all zeros = no shadowed lights and no near sun view.
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Shadow Atlas Table"),
            size: rows * 16,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    /// What the colour passes bind at group 0 binding 8: the atlas with all its layers (`texture_depth_2d_array`), or
    /// the 1x1 stand-in when this level has none (the table then says nothing is shadowed, so it is never sampled).
    pub fn atlas_view(&self) -> &wgpu::TextureView {
        self.atlas.as_ref().map_or(&self.dummy_view, |a| &a.1)
    }

    /// The table (`pack_table`), for a pass with bindings of its own that asks 82-from-above.wgsl. It is made
    /// anew when it grows, as the atlas is with its level: take both whenever the group is made.
    pub fn table(&self) -> &wgpu::Buffer {
        &self.table
    }

    /// What the colour passes (and the sun shadow pass) bind at group 0 bindings 8-10.
    pub fn colour_binding<'a>(&'a self, film: &'a film_blur::FilmBlur, marks: &'a surface_marks::SurfaceMarks) -> pipeline::ShadowAtlasBinding<'a> {
        pipeline::ShadowAtlasBinding { atlas: self.atlas_view(), sampler: &self.sampler, table: &self.table, transmit: self.transmit.colour_view(), film_behind: film.view(), film_sampler: &film.read_sampler, marks }
    }

    /// What the atlas pass's own group 0 binds: the 1x1 stand-in at 8 (the atlas is the pass's depth
    /// attachment), the same sampler and table.
    pub fn atlas_pass_binding<'a>(&'a self, film: &'a film_blur::FilmBlur, marks: &'a surface_marks::SurfaceMarks) -> pipeline::ShadowAtlasBinding<'a> {
        pipeline::ShadowAtlasBinding { atlas: &self.dummy_view, sampler: &self.sampler, table: &self.table, transmit: &self.transmit.dummy_view, film_behind: film.view(), film_sampler: &film.read_sampler, marks }
    }

    /// The per-view groups bind buffers that just grew: make them again on next need.
    pub fn forget_view_groups(&mut self) {
        self.view_groups.clear();
    }

    /// Video memory: the atlas and the transmittance atlas beside it, the table and the views'
    /// camera buffers.
    pub fn vram_bytes(&self) -> u64 {
        let atlas = self.atlas.as_ref().map_or(0, |a| a.3 as u64 * a.3 as u64 * 4 * a.2.len() as u64);
        atlas + self.still_faces.vram_bytes() + self.table.size() + self.view_cams.as_ref().map_or(0, |b| b.size()) + self.fast.vram_bytes() + self.gpu.vram_bytes() + self.transmit.vram_bytes() + self.pool.vram_bytes()
    }

    /// The atlas side in use (0 = none).
    pub fn atlas_side(&self) -> u32 {
        self.atlas.as_ref().map_or(0, |a| a.3)
    }
}

impl Renderer {
    /// The level the shadows run at this frame: the pin, else the setting.
    fn shadow_level_now(&self) -> Option<&'static ShadowLevel> {
        let id = match self.local_shadows.pin.as_deref() {
            Some("") => return None,
            Some(id) => id,
            None => self.local_shadows.level.as_str(),
        };
        let l = level(id);
        (l.atlas > 0).then_some(l)
    }

    /// Whether anything will draw into the shadow maps this frame (the first-person body pushes its
    /// unfolded twin only then: renderer/skinning.rs `skin_shadow_only`).
    pub fn shadow_casters_wanted(&self) -> bool {
        self.shadow_level_now().is_some()
    }

    /// Whether the first-person body should push its unfolded twin for the shadow maps this frame.
    pub fn shadow_twin_wanted(&self) -> bool {
        self.shadow_casters_wanted() && !self.local_shadows.twin_off
    }

    /// Allocate (or drop) the atlas of `layers` layers of `side`; true when the colour groups must be rebuilt.
    fn ensure_atlas(&mut self, side: u32, layers: u32) -> bool {
        if self.local_shadows.atlas_side() == side && self.local_shadows.atlas.as_ref().map_or(0, |a| a.2.len() as u32) == if side > 0 { layers } else { 0 } {
            return false;
        }
        self.local_shadows.kept.forget();
        self.local_shadows.wide.forget();
        self.local_shadows.still_faces.forget();
        self.local_shadows.atlas = (side > 0).then(|| {
            let tex = self.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("Shadow Atlas"),
                size: wgpu::Extent3d { width: side, height: side, depth_or_array_layers: layers },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Depth32Float,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            let view = tex.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() });
            let each = (0..layers).map(|base_array_layer| tex.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2), base_array_layer, array_layer_count: Some(1), ..Default::default() }));
            let each: Vec<_> = each.collect();
            log::info!("[Shadows] shadow atlas {side} x {side}, {layers} layers ({:.0} MB)", (side as f64 * side as f64 * 4.0 * layers as f64) / 1_048_576.0);
            (tex, view, each, side)
        });
        // The transmittance atlas beside it, at half its side (renderer/shadow_transmit.rs).
        self.local_shadows.transmit.ensure(&self.device, side);
        true
    }

    /// The views' camera buffer (room for at least `n` views; made for 64, Full's 49 and some, and
    /// doubled when a level asks for more) and each view's group 0 over its slot (made on first need).
    fn ensure_view_groups(&mut self, n: usize) {
        let stride = self.local_shadows.view_stride;
        let cap = self.local_shadows.view_cams.as_ref().map_or(0, |b| b.size() / stride) as usize;
        if cap < n {
            let views = n.max(64).next_power_of_two() as u64;
            self.local_shadows.view_cams = Some(self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Shadow View Cameras"),
                size: views * stride,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
            self.local_shadows.view_groups.clear();
        }
        let buf = self.local_shadows.view_cams.as_ref().expect("made above");
        while self.local_shadows.view_groups.len() < n {
            let k = self.local_shadows.view_groups.len() as u64;
            let slot = wgpu::BufferBinding { buffer: buf, offset: k * stride, size: wgpu::BufferSize::new(std::mem::size_of::<camera::CameraUniforms>() as u64) };
            let group = pipeline::camera_bind_group(
                &self.device,
                &self.pipeline.camera_bind_group_layout,
                "Shadow View Camera BG",
                slot,
                &self.lights_buffer,
                &self.tile_counts_buffer,
                &self.tile_indices_buffer,
                &self.env_regions_buffer,
                &self.room_gi,
                self.local_shadows.atlas_pass_binding(&self.film_blur, &self.surface_marks),
            );
            self.local_shadows.view_groups.push(group);
        }
    }

    /// Write the table, growing its buffer when needed (a grow rebuilds every camera group).
    fn write_shadow_table(&mut self, rows: &[[f32; 4]]) {
        let need = rows.len().max(HEAD_ROWS) as u64;
        if need > self.local_shadows.table_rows {
            let grown = need.next_power_of_two();
            self.local_shadows.table = LocalShadows::table_buffer(&self.device, grown);
            self.local_shadows.table_rows = grown;
            self.rebuild_camera_bind_groups();
        }
        if rows.is_empty() {
            self.queue.write_buffer(&self.local_shadows.table, 0, bytemuck::cast_slice(&[[0.0f32; 4]; HEAD_ROWS]));
        } else {
            self.queue.write_buffer(&self.local_shadows.table, 0, bytemuck::cast_slice(rows));
        }
    }

    /// THE SHADOW ATLAS FOR THIS FRAME (see the file's header). Call once a frame after the lights
    /// (`set_point_lights`), the sun (`set_sun_light`) and the people's skinning (`skin_submit`) are
    /// set, and BEFORE `render_celestial_onto`: the terrain and the scene sample what this draws.
    /// `lists` are the casters with the offset that takes each list into render space (the home's
    /// list rides the station: `station_off`).
    pub fn render_shadow_atlas(&mut self, camera: &Camera, lists: &[(&[RenderObject], Vec3, CasterList)]) {
        let level = self.shadow_level_now();
        let ship_ask = self.ship_shade.ask.take().filter(|_| !self.ship_shade.off && self.sun_cascades.shadows_on(self.sun_shadows));
        // Off compiles the lookups out of the shading (shadows rung 1b, `pipeline::ATLAS_TWINS`): the
        // variant follows the level, built in the background when it crosses Off. Showcase
        // `atlas_code` "1" keeps them in at Off, as rung 1 did (its red twin).
        self.pipeline.want_shadow_atlas(&self.device, level.is_some() || self.local_shadows.keep_code);
        let lookups_compiled = self.pipeline.shadow_atlas_compiled();
        let lookups_building = self.pipeline.shadow_atlas_building();
        let side = level.map_or(0, |l| l.atlas);
        if self.ensure_atlas(side, level.map_or(1, |l| l.layers())) {
            self.rebuild_camera_bind_groups();
        }
        let path = shadow_gpu::draw_path(if self.local_shadows.gpu.available { shadow_gpu::Granted::all() } else { shadow_gpu::Granted::none() }, self.local_shadows.gpu_off);
        let Some(level) = level else {
            self.write_shadow_table(&[]);
            let stats = ShadowStats { lookups_compiled, lookups_building, path, gpu_missing: self.local_shadows.gpu.missing_mask, ..ShadowStats::default() };
            self.local_shadows.stats = stats;
            self.local_shadows.prev.clear();
            publish(stats);
            return;
        };
        let eye = camera.drawn_from();
        let cam_planes = frustum_planes(&camera.view_projection_matrix());
        // What a mirror in view reflects is seen as well: the lamps and faces it needs are drawn too, and
        // every caster is kept (the caster cull knows one view).
        let mut seen_by = vec![cam_planes];
        seen_by.extend(self.mirror.sees.as_ref().map(frustum_planes));
        let cull_off = self.local_shadows.cull_off || seen_by.len() > 1;
        let filter = level.filter_texels();
        let soft = level.soft && !self.local_shadows.soft_off;
        let margin_of = |res: u32| if soft { soft_margin(res) } else { filter + 1.5 };
        // The widest of them, for what must hold for any view.
        let margin = margin_of(u32::MAX);

        // The camera's forward, for the probes the lights are judged at: the view matrix's own -z, so it
        // holds in every camera mode (the surface basis, third person, a frame-locked planet).
        let forward = (camera.view_matrix().inverse() * Vec4::new(0.0, 0.0, -1.0, 0.0)).truncate().normalize_or_zero();
        let probes = view_probes(eye, forward);

        // ── 1. The near sun view's frustum and the lights that matter most. ──
        let near_cost = frame_costs::stage("cpu.shadow_near");
        let sun_on = self.local_shadows.near_pin.unwrap_or(true)
            && self.sun_cascades.shadows_on(self.sun_shadows)
            && level.sun_tile > 0
            && self.near_light().2 > 0.0;
        // A ring's own light while the eye is in one or about to be, else the Sun's or the Moon's.
        let toward_sun = Vec3::from(self.near_light().0);
        // On a ring's deck both views from above look from under the roof (renderer/ring_shade.rs).
        // An eye outside the ring has no deck under it.
        let deck = self.ring_shade_now().filter(|_| self.ring_light.near.is_some());
        let sun_reach = deck.map_or(SUN_REACH_M, |d| (d.view_top_m() - d.eye_m).clamp(4.0, SUN_REACH_M));
        let sun_view = (sun_on && toward_sun.length_squared() > 1e-8)
            .then(|| view_from_above(eye, toward_sun, level.sun_extent_m, level.sun_tile, sun_reach, level.sun_extent_m * 1.5));
        // A view for each head close by, never without it either: they stand before it in the table.
        let heads = if sun_view.is_some() { head_shade::views(level, &self.local_shadows.heads, toward_sun, &seen_by) } else { Vec::new() };
        // Its further steps, never without it: it names the first in the table.
        let steps = if sun_view.is_some() && !self.local_shadows.steps_off { sun_steps::steps(level, eye, toward_sun, deck.as_ref()) } else { Vec::new() };
        // THE WIDE VIEW (2026-12-22): what stands on the deck round the eye, for the light in the
        // shade and the sunline's shadows past the near view. Never without the near view, which
        // names it in the table.
        // Drawn every fourth picture, in a place of its own in the second layer, where there is one (renderer/wide_kept.rs).
        let wide_stays = level.layers() > 1 && wide_kept::has_room(level.atlas, level.wide_tile);
        let wide_view = deck.filter(|_| sun_view.is_some() && level.wide_tile > 0 && !self.ring_wide_off).map(|d| {
            let (way, home) = (toward_sun.normalize(), self.local_shadows.kept.home);
            let under = d.deck_under(eye, way);
            let fresh = view_from_above(under, toward_sun, level.wide_extent_m, level.wide_tile, d.view_top_m(), WIDE_BELOW_M);
            let size = (level.atlas, level.wide_tile, level.wide_extent_m);
            self.local_shadows.wide.choose(fresh, way, under, size, home, wide_stays && humanity_core::reuse::enabled())
        });
        // Not drawn in this picture, only looked up: nothing is asked whether it casts into it.
        let wide_rests = wide_view.is_some_and(|w| !w.draw);
        // ON A PLANET (2026-12-22, open_sky.rs) the same question is asked of the whole sky: a view straight
        // down and one along each of its directions. By night too, with no sun view: rain asks as well.
        let ground = self.open_ground.filter(|_| deck.is_none() && self.open_sky_pin.unwrap_or(self.open_sky_on));
        let open = ground.map(|g| open_sky::views(level, &g, eye)).unwrap_or_default();
        let open_planes: Vec<[Vec4; 6]> = open.iter().map(|v| frustum_planes(&v.view_proj)).collect();
        let wide_planes = wide_view.filter(|w| w.draw).map(|w| frustum_planes(&w.view));
        // THE WHOLE SHIP from the star, for its outside (ship_shade.rs): the one view that goes with the ship.
        let ship = ship_ask.and_then(|ask| ship_shade::view(level, &ask, eye, deck.is_some()));
        let sun_planes = sun_view.as_ref().map(frustum_planes);
        let sun_texel = level.sun_extent_m * 2.0 / level.sun_tile.max(1) as f32;
        drop(near_cost);
        let local_cost = frame_costs::stage("cpu.shadow_local");
        let prev: Vec<(i32, i32, i32)> = if humanity_core::reuse::enabled() { std::mem::take(&mut self.local_shadows.prev) } else { Vec::new() };
        let lights: Vec<RoomLight> = self.cur_lights.clone();
        // To where nobody could see them: by day long before the level's own two lux (renderer/least_light.rs).
        let unseen = least_light::lux_seen_as(level.least_seen, self.eyes.widest(), self.eyes.look());
        let least = self.local_shadows.least.now(level.least_lux, unseen, humanity_core::reuse::enabled());
        let candidate: Vec<bool> = lights.iter().map(|l| light_importance(l, &probes, &seen_by, least).is_some()).collect();
        let candidates = candidate.iter().filter(|c| **c).count() as u32;
        let picked = select_lights(&lights, &probes, &seen_by, level.lights as usize, &prev, least);
        // Where each stands in the home, whose space goes on with the ship, and how far its shadows go.
        let (turn, home) = self.local_shadows.kept.home;
        self.local_shadows.still_faces.begin(level, turn, humanity_core::reuse::enabled());
        self.local_shadows.still_faces.ready(&self.device);
        let stands_at: Vec<Vec3> = picked.iter().map(|&li| turn.conjugate() * (lights[li].pos - home)).collect();
        let reaches: Vec<f32> = picked.iter().zip(&stands_at).map(|(&li, &at)| self.local_shadows.still_faces.reach(at, shadow_reach(&lights[li], least))).collect();
        // The lamps whose small kept map is drawn this frame (renderer/kept_lamps.rs).
        let (meshes, serials, materials) = (&self.meshes, &self.mesh_serials, &self.materials);
        // What casts into them, by the casters' own rules below: solid, and standing still.
        let things = lists.iter().filter(|l| matches!(l.2, CasterList::Scene)).flat_map(|&(list, off, _)| list.iter().map(move |o| (o, off))).filter_map(|(o, off)| {
            let mesh = meshes.get(o.mesh).filter(|m| m.index_count > 0 && m.prev_vertex_buffer.is_none())?;
            let mat = materials.get(o.material).filter(|m| casts(m) && pipeline::shader_class(m.material_type).draws_opaque())?;
            let ([x, y, z, r], at) = (mesh.bounds, o.position + off);
            let (centre, radius) = if r < 0.0 { (at, f32::INFINITY) } else { (at + o.rotation * (o.scale * Vec3::new(x, y, z)), r * o.scale.abs().max_element()) };
            Some(kept_lamps::Thing { shape: serials.get(o.mesh) << 1 | u64::from(mat.casts_cutout_shadow()), centre, radius, turn: o.rotation, scale: o.scale })
        });
        let fresh = self.local_shadows.kept.choose(&lights, eye, level, humanity_core::reuse::enabled(), |asked| kept_lamps::rounds(asked, things));
        self.local_shadows.kept.ready(&self.device);
        // What of them stands still, in the home's own space (the ship goes on with everything aboard).
        self.local_shadows.standing.begin(humanity_core::reuse::enabled());
        let mut still: Vec<Vec<Option<u64>>> = Vec::with_capacity(lists.len());
        for &(list, off, kind) in lists {
            let of = if kind == CasterList::CelestialSurfaces { &[][..] } else { list };
            still.push(of.iter().map(|o| {
                let at = turn.conjugate() * (o.position + off + o.rotation * (o.scale * kept_lamps::ODD) - home);
                self.local_shadows.standing.still(self.mesh_serials.get(o.mesh), at)
            }).collect());
        }
        drop(local_cost);

        // ── 2. The casters near enough to matter: inside the near sun view or a picked light's reach,
        //       in render space with their bounding spheres. ──
        let near_cost = frame_costs::stage("cpu.shadow_near");
        let mut casters = std::mem::take(&mut self.local_shadows.casters_room);
        // The GPU-driven path's arena: with reuse off it forgets every mesh now, so each is copied in
        // again this frame (shadow_gpu, THE REUSE SWITCH).
        let gpu_on = path == shadow_gpu::DrawPath::Gpu;
        if gpu_on {
            self.local_shadows.gpu.book.begin_frame(humanity_core::reuse::enabled());
            self.local_shadows.gpu.book.forget_replaced(&self.mesh_serials);
        }
        let mut fast_left = 0u32;
        // This frame's draw sets (a pipeline and a vertex source each) and the skinned vertex sources
        // met (source k + 1 is `gpu_sources[k]`; source 0 is the arena).
        let mut gpu_sets: Vec<shadow_gpu::DrawSet> = Vec::new();
        let mut gpu_sources: Vec<(wgpu::Buffer, wgpu::Buffer)> = Vec::new();
        // From where on a plainer shape casts, and how far apart the points of each picked lamp's map are at the least, for every metre.
        let coarse_from = self.local_shadows.plainer.pin.unwrap_or(level.coarse_from_m);
        let points: Vec<f32> = picked.iter().enumerate().map(|(rank, &li)| {
            let res = face_for_rank(rank, level.face, level.face_min);
            let wide = if lights[li].cos_outer > -1.0 { lights[li].cos_outer.clamp(0.0, 1.0).acos().tan().min(1.0) } else { 1.0 };
            2.0 * wide * face_tan_half(res, margin_of(res)) / res as f32
        }).collect();
        for (&(list, off, kind), still) in lists.iter().zip(&still) {
            let plainer = &self.local_shadows.plainer;
            for ((n, o), (mesh_at, material_at, shape)) in list.iter().enumerate().flat_map(move |(n, o)| plainer.shapes(o, off, coarse_from).map(move |s| ((n, o), s))) {
                let Some(mesh) = self.meshes.get(mesh_at) else { continue };
                if mesh.index_count == 0 {
                    continue;
                }
                let [bx, by, bz, br] = mesh.bounds;
                let pos = o.position + off;
                let (centre, radius) = if br < 0.0 {
                    (pos, f32::INFINITY)
                } else {
                    (pos + o.rotation * (o.scale * Vec3::new(bx, by, bz)), br * o.scale.abs().max_element())
                };
                let sun_only = kind == CasterList::CelestialSurfaces;
                // A celestial caster is a build piece or a prop: never a planet, a moon or the Sun,
                // whose coarse spheres would stamp the ground they stand for into the tile.
                if sun_only && !(radius.is_finite() && radius < 50.0) {
                    continue;
                }
                // Deep snow shades its own holes, but is no roof over the grass that stands in it.
                let snow = sun_only && self.materials.get(o.material).is_some_and(|m| m.material_type == super::materials::MATERIAL_TYPE_SNOW);
                // Whether a view sees any of it: the near Sun, the ones past it, the sharp lamps, and the kept maps, which hold what stands
                // still: no body skinned this frame.
                let seen = |centre: Vec3, radius: f32| {
                    let sun = sun_planes.as_ref().is_some_and(|p| sphere_in(p, centre, radius));
                    let wide = !snow && (wide_planes.iter().chain(&open_planes).any(|p| sun_keeps(p, WIDE_LEAST_M, centre, radius)) || steps.iter().chain(&ship).any(|s| sun_keeps(&s.planes, s.least_m(), centre, radius)));
                    let light = !sun_only && picked.iter().zip(&reaches).any(|(&li, &reach)| !radius.is_finite() || centre.distance(lights[li].pos) < reach + radius);
                    let kept = !sun_only && mesh.prev_vertex_buffer.is_none() && fresh.iter().any(|f| !radius.is_finite() || centre.distance(f.pos) < f.reach + radius);
                    [sun, wide, light, kept]
                };
                let [in_sun, in_wide, in_light, in_kept] = seen(centre, radius);
                if !in_sun && !in_wide && !in_light && !in_kept {
                    continue;
                }
                // As fine as it is only where a map is fine enough to show it.
                if let Some(fine) = shape.filter(|s| !s.plain) {
                    let flat = if heads.is_empty() { sun_texel } else { 0.0 };
                    let wide = steps.iter().chain(&ship).fold(WIDE_LEAST_M, |least, s| least.min(s.least_m()));
                    let in_lamps = || picked.iter().zip(&points).any(|(&li, &p)| fine.casts(Some(lights[li].pos), p)) || fresh.iter().any(|f| fine.casts(Some(f.pos), kept_lamps::Fresh::texel_m()));
                    if !(in_sun && fine.casts(None, flat) || in_wide && fine.casts(None, wide) || (in_light || in_kept) && in_lamps()) {
                        continue;
                    }
                }
                let Some(mat) = self.materials.get(material_at) else { continue };
                // A see-through sheet (glass, frosted film) casts a PARTIAL shadow into the
                // transmittance atlas (renderer/shadow_transmit.rs); anything else that is not opaque
                // casts nothing. Showcase `partial_shadows` "0" leaves the sheets out (its red twin).
                let partial = if kind != CasterList::SeeThrough && casts(mat) {
                    None
                } else if self.local_shadows.partial_off {
                    continue;
                } else {
                    match shadow_transmit::partial_of(mat.material_type, mat.base_color, mat.params2, mat.emissive) {
                        Some(p) => Some(p),
                        None => continue,
                    }
                };
                let class = pipeline::shader_class(mat.material_type);
                if !class.draws_opaque() || (sun_only && !is_plain(class)) {
                    continue;
                }
                let obj = RenderObject { position: pos, mesh: mesh_at, material: material_at, ..o.clone() };
                let cutout = partial.is_none() && mat.casts_cutout_shadow();
                let fast = partial.is_none() && !self.local_shadows.fast_off && takes_fast_path(mat.material_type, cutout);
                // Card hair that does not sway: alpha-tested by the GPU-driven cutout sets.
                let gpu_cut = cutout && !self.local_shadows.fast_off && shadow_gpu::gpu_cutout_type(mat.material_type) && takes_fast_path(mat.material_type, false);
                // A swaying plant (types 19 to 22, rung 4): the wind as vs_main moves it and its cut,
                // by the GPU-driven sway sets. Never a skinned body (none is a plant type).
                let sway = partial.is_none() && !fast && !gpu_cut && !self.local_shadows.fast_off && shadow_gpu::gpu_sway_type(mat.material_type) && mesh.prev_vertex_buffer.is_none();
                let model = if fast || gpu_cut || sway || partial.is_some() { Mat4::from_scale_rotation_translation(obj.scale, obj.rotation, obj.position).to_cols_array() } else { [0.0; 16] };
                // THE GPU-DRIVEN CASTERS (shadow_gpu): a plain caster, a card-hair cutout or a sheet,
                // from the arena (a still mesh copied in once) or from the skinned bodies' own buffers
                // (their vertices skinned this frame, the ones the main view draws). Showcase
                // `shadow_gpu_more` "0" keeps only the plain arena casters here, as merged on
                // 2026-11-13 (this rung's red twin). The rest stay on the per-draw loop.
                let mut gpu = None;
                let skinned = mesh.prev_vertex_buffer.is_some();
                let more = !self.local_shadows.gpu_more_off;
                let kind = if partial.is_some() {
                    more.then_some(shadow_gpu::SetKind::Sheet)
                } else if gpu_cut {
                    more.then_some(shadow_gpu::SetKind::Cutout(material_at))
                } else if sway {
                    (more && !self.local_shadows.sway_off).then_some(shadow_gpu::SetKind::Sway(material_at))
                } else if fast {
                    (more || !skinned).then_some(shadow_gpu::SetKind::Plain)
                } else {
                    None
                };
                if let (true, Some(kind)) = (gpu_on, kind) {
                    let source = if skinned {
                        // The skinned bodies' buffers: one source per vertex and index buffer pair (the
                        // own-mesh pool holds every pooled body in one).
                        let pair = (&mesh.vertex_buffer, &mesh.index_buffer);
                        match gpu_sources.iter().position(|(v, i)| (v, i) == pair) {
                            Some(k) => Some(k as u32 + 1),
                            None => {
                                gpu_sources.push((mesh.vertex_buffer.clone(), mesh.index_buffer.clone()));
                                Some(gpu_sources.len() as u32)
                            }
                        }
                    } else {
                        let serial = self.mesh_serials.get(mesh_at);
                        (shadow_gpu::arena_eligible(mesh) && self.local_shadows.gpu.place(&self.device, mesh_at, serial, mesh).is_some()).then_some(0)
                    };
                    let set = source.and_then(|source| {
                        let ds = shadow_gpu::DrawSet { kind, source };
                        match gpu_sets.iter().position(|s| *s == ds) {
                            Some(k) => Some(k as u32),
                            None if gpu_sets.len() < shadow_gpu::MAX_SETS => {
                                gpu_sets.push(ds);
                                Some(gpu_sets.len() as u32 - 1)
                            }
                            None => None,
                        }
                    });
                    if let Some(set) = set {
                        let extra = match (partial, gpu_cut) {
                            (Some(p), _) => p.to_vec4(),
                            (None, true) => [mat.material_type, mat.params2[2], 0.0, 0.0],
                            _ if sway => [mat.material_type, shadow_gpu::wind_class(mat.material_type, mat.emissive), obj.fade, 0.0],
                            _ => [0.0; 4],
                        };
                        gpu = Some(GpuPick { set, batch: u32::MAX, extra });
                    }
                }
                if gpu_on && gpu.is_none() && fast {
                    fast_left += 1;
                }
                // Only what the shader leaves where its mesh has it, and nothing that lets light through.
                let stays = !skinned && partial.is_none() && (fast || gpu_cut || sway && obj.fade == 0.0 && shadow_gpu::wind_class(mat.material_type, mat.emissive) == 0.0);
                let number = still.get(n).copied().flatten().filter(|_| stays);
                let still = number.map_or(0, |s| standing::mix(s ^ self.mesh_serials.get(mesh_at).rotate_left(32) ^ if cutout { material_at as u64 } else { 0 }) | 1);
                let whole = Caster { obj, centre, radius, cutout, fast, sun_only, model, gpu, partial, pool: None, shape, still, patch: None };
                // A garden casts patch by patch: into a lamp's map go those in its light, not every plant of the plot. (The fast path draws
                // whole meshes.)
                if mesh.patches.is_empty() || self.local_shadows.patches_off || whole.gpu.is_none() && fast {
                    casters.push(whole);
                } else {
                    for p in &mesh.patches {
                        let [x, y, z, r] = p.bounds;
                        let (centre, radius) = (pos + o.rotation * (o.scale * Vec3::new(x, y, z)), r * o.scale.abs().max_element());
                        if seen(centre, radius).contains(&true) {
                            let still = if still == 0 { 0 } else { standing::mix(still ^ u64::from(p.first)) | 1 };
                            casters.push(Caster { centre, radius, still, patch: Some(*p), ..whole.clone() });
                        }
                    }
                }
                if casters.len() >= MAX_OBJECTS {
                    break;
                }
            }
        }

        // The middle tier and the first-person twin from the shadow pool (renderer/shadow_pool.rs):
        // each body that reaches a view skinned once, its regions GPU-driven casters. Showcase
        // `shadow_gpu_crowd` "0" (or `shadow_gpu_more` "0") leaves them all on the per-draw loop.
        let mut pool_casters = 0u32;
        if gpu_on && !self.local_shadows.gpu_more_off && !self.local_shadows.crowd_off && !self.local_shadows.fast_off && casters.len() < MAX_OBJECTS {
            let reaches_view = |centre: Vec3, radius: f32| sun_planes.iter().chain(steps.iter().map(|s| &s.planes)).any(|p| sphere_in(p, centre, radius)) || picked.iter().zip(&reaches).any(|(&li, &reach)| centre.distance(lights[li].pos) < reach + radius);
            pool_casters = self.gather_pool_casters(&mut casters, &mut gpu_sets, &mut gpu_sources, reaches_view);
        } else {
            self.local_shadows.pool.forget_jobs();
            self.skin_set_shadow_gpu(Vec::new());
        }

        // The GPU-driven casters' batches: one per mesh of a set, each set's batches one run (its
        // draws are one run of a view's section of the argument buffer), numbered as first met.
        let mut batches: Vec<shadow_gpu::CullBatch> = Vec::new();
        // Each set's run of batches: (first, len).
        let mut set_runs: Vec<(u32, u32)> = vec![(0, 0); gpu_sets.len()];
        let mut gpu_casters = 0u32;
        if gpu_on && !gpu_sets.is_empty() {
            let mut by_set: Vec<Vec<u32>> = vec![Vec::new(); gpu_sets.len()];
            for (i, c) in casters.iter().enumerate() {
                if let Some(p) = c.gpu {
                    by_set[p.set as usize].push(i as u32);
                }
            }
            let scratch = &mut self.local_shadows.batch_scratch;
            if scratch.len() < self.meshes.len() {
                scratch.resize(self.meshes.len(), u32::MAX);
            }
            for (s, members) in by_set.iter().enumerate() {
                let first = batches.len() as u32;
                for &i in members {
                    let c = &mut casters[i as usize];
                    // A shadow pool body's region, and a patch of a garden: a batch of its own (its range of the pool, or of the mesh).
                    let own = c.pool.or_else(|| {
                        let (p, whole) = (c.patch?, self.local_shadows.gpu.book.slot(c.obj.mesh)?.batch());
                        Some(shadow_gpu::CullBatch { index_count: p.count, first_index: whole.first_index + p.first, ..whole })
                    });
                    if c.patch.is_some() && own.is_none() {
                        // (The fast path draws whole meshes: the per-draw loop takes it.)
                        (c.gpu, c.fast) = (None, false);
                        continue;
                    }
                    if let Some(mut batch) = own {
                        batch.set = s as u32;
                        batch.set_first = first;
                        if let Some(p) = c.gpu.as_mut() {
                            p.batch = batches.len() as u32;
                        }
                        batches.push(batch);
                        gpu_casters += 1;
                        continue;
                    }
                    let m = c.obj.mesh;
                    if scratch[m] == u32::MAX {
                        let batch = if gpu_sets[s].source == 0 {
                            self.local_shadows.gpu.book.slot(m).map(|slot| slot.batch())
                        } else {
                            self.meshes.get(m).map(|mesh| shadow_gpu::CullBatch { index_count: mesh.index_count, first_index: mesh.first_index, base_vertex: mesh.base_vertex, ..Default::default() })
                        };
                        let Some(mut batch) = batch else {
                            c.gpu = None;
                            continue;
                        };
                        batch.set = s as u32;
                        batch.set_first = first;
                        scratch[m] = batches.len() as u32;
                        batches.push(batch);
                    }
                    if let Some(p) = c.gpu.as_mut() {
                        p.batch = scratch[m];
                    }
                    gpu_casters += 1;
                }
                for &i in members {
                    if casters[i as usize].pool.is_none() {
                        scratch[casters[i as usize].obj.mesh] = u32::MAX;
                    }
                }
                set_runs[s] = (first, batches.len() as u32 - first);
            }
        }
        // Which sets hold sheets (drawn into the transmittance atlas, never the depth atlas).
        let sheet_sets: u64 = gpu_sets.iter().enumerate().filter(|(_, s)| s.kind == shadow_gpu::SetKind::Sheet).fold(0, |m, (k, _)| m | 1 << k);
        let body_sets = shadow_gpu::body_sets(&gpu_sets);
        let plain_arena: Option<u32> = gpu_sets.iter().position(|s| s.kind == shadow_gpu::SetKind::Plain && s.source == 0).map(|k| k as u32);

        // ── 3. The near sun view. ──
        let mut views: Vec<AtlasView> = Vec::new();
        let mut view_casters: Vec<Vec<u32>> = Vec::new();
        // Which draw sets a view has GPU-driven casters in (a bit each; drawn from the GPU's own
        // list), and which light (by rank) a face belongs to, for the instance buffer's bound.
        let mut view_gpu: Vec<u64> = Vec::new();
        let mut view_light: Vec<Option<usize>> = Vec::new();
        let mut near_sun: Option<usize> = None;
        // How far across a thing is that each draws, metres.
        let mut view_least: Vec<f32> = Vec::new();
        // The Sun's further steps after the near view, then the wide view, or a planet's views in its place, each with what it leaves
        // out as too small.
        let up = toward_sun.normalize_or_zero();
        let near = sun_view.map(|vp| open_sky::View { view_proj: vp, toward: up, tile: level.sun_tile, texel_m: sun_texel, deep_m: sun_reach + level.sun_extent_m * 1.5 });
        let wide_texel = level.wide_extent_m * 2.0 / level.wide_tile.max(1) as f32;
        let wide = deck.and_then(|d| wide_view.map(|w| open_sky::View { view_proj: w.view, toward: w.toward, tile: level.wide_tile, texel_m: wide_texel, deep_m: d.view_top_m() + WIDE_BELOW_M }));
        let above = heads.iter().map(|s| (&s.view, &s.planes, s.least_m(), false));
        let above = above.chain(near.iter().zip(&sun_planes).map(|(v, p)| (v, p, sun_texel, true)));
        let above = above.chain(steps.iter().map(|s| (&s.view, &s.planes, s.least_m(), false)));
        let resting = [Vec4::ZERO; 6];
        let above = above.chain(wide.iter().map(|v| (v, wide_planes.as_ref().unwrap_or(&resting), WIDE_LEAST_M, false)));
        let above = above.chain(open.iter().zip(&open_planes).map(|(v, p)| (v, p, WIDE_LEAST_M, false)));
        // The whole ship's is the last of them.
        let above = above.chain(ship.iter().map(|s| (&s.view, &s.planes, s.least_m(), false)));
        // The near view, its steps and the wide view hand a place on, each to the next.
        let sun_only = heads.len() + near.iter().count() + steps.len();
        let handed_on = sun_only + wide.iter().count();
        let wide_at = wide.as_ref().map(|_| sun_only);
        for (seen, planes, least, is_near) in above {
            let mut list: Vec<u32> = Vec::new();
            let rests = wide_rests && wide_at == Some(views.len());
            // The plain arena set is taken as present when it has casters (the GPU culls its many);
            // every other set's few casters are tested here, so a set is drawn only where it has one.
            let mut mask = plain_arena.filter(|&s| !rests && set_runs[s as usize].1 > 0).map_or(0u64, |s| 1 << s);
            for (i, c) in casters.iter().enumerate().filter(|_| !rests) {
                match c.gpu {
                    Some(p) if mask & (1 << p.set) != 0 => {}
                    Some(p) => {
                        if c.casts(None, least) && sun_keeps(planes, least, c.centre, c.radius) {
                            mask |= 1 << p.set;
                        }
                    }
                    None => {
                        if c.casts(None, least) && sun_keeps(planes, least, c.centre, c.radius) {
                            list.push(i as u32);
                        }
                    }
                }
            }
            let of_a_head = views.len() < heads.len();
            if !is_near && !of_a_head {
                // Glass and film cast their part of a shadow near you only: seen from above, a
                // glasshouse is as open to the light as the ground beside it.
                mask &= !sheet_sets;
                list.retain(|&i| casters[i as usize].partial.is_none());
            }
            if views.len() == sun_only && !open.is_empty() {
                // Straight down on a planet, where the snow and the rain ask for a roof: nobody is one over their own feet.
                mask &= !body_sets;
                list.retain(|&i| self.meshes.get(casters[i as usize].obj.mesh).map_or(true, |m| m.prev_vertex_buffer.is_none()));
            }
            let partial = list.iter().any(|&i| casters[i as usize].partial.is_some()) || mask & sheet_sets != 0;
            if is_near {
                near_sun = Some(views.len());
            }
            let carried = Some(views.len() + 1).filter(|&next| next < handed_on && !of_a_head);
            views.push(AtlasView { view_proj: seen.view_proj, tile: (0, 0, seen.tile), origin: seen.toward, ortho: true, texel_m: seen.texel_m, range: f32::INFINITY, partial, beyond: carried, deep_m: seen.deep_m, light: if soft && (is_near || deck.is_some()) { deck.map_or(SUN_SLOPE, |d| d.strip_slope()) } else { 0.0 } });
            view_casters.push(list);
            view_gpu.push(mask);
            view_light.push(None);
            view_least.push(least);
        }
        if let Some(k) = wide_at.filter(|_| wide_stays) {
            let (x, y) = wide_kept::corner(level.atlas, level.wide_tile);
            views[k].tile = (level.atlas + x, y, level.wide_tile);
        }
        // Every view from above, and those of them past the Sun's own.
        let sun_views = views.len();
        let past_near = sun_only..sun_views;
        let ship_at = ship.as_ref().map(|_| sun_views - 1);
        let from_above = FromAbove {
            over: (wide.is_some() || !open.is_empty()).then_some(past_near.start),
            first_sky: (!open.is_empty()).then_some(past_near.start + 1),
            skies: open.len().saturating_sub(1) as u32,
            look_round: open_sky::look_round(level.sky_views),
        };
        drop(near_cost);

        // ── 4. The picked lights' views, their casters and their places in the atlas. ──
        let local_cost = frame_costs::stage("cpu.shadow_local");
        // Where cpu.shadow_local goes, for the log line (the dev answer to "what does it spend on?"):
        // culling the faces, the uploads, the near bodies' skinning, recording the draws, the submit.
        let mut mark = std::time::Instant::now();
        let mut split_us = [0u32; 6];
        let mut lap = |i: usize, mark: &mut std::time::Instant| {
            let now = std::time::Instant::now();
            split_us[i] = now.duration_since(*mark).as_micros() as u32;
            *mark = now;
        };
        // Each picked light's casters (inside its reach), once, before its faces split them: what moves first.
        let mut in_reach: Vec<Vec<u32>> = picked
            .iter()
            .zip(&reaches)
            .map(|(&li, &reach)| {
                let l = &lights[li];
                let mut near: Vec<u32> = (0..casters.len() as u32)
                    .filter(|&i| {
                        let c = &casters[i as usize];
                        !c.sun_only && (!c.radius.is_finite() || c.centre.distance(l.pos) < reach + c.radius)
                    })
                    .collect();
                near.sort_by_key(|&i| casters[i as usize].still != 0);
                near
            })
            .collect();
        let mut faces: Vec<u32> = picked.iter().enumerate().map(|(r, _)| face_for_rank(r, level.face, level.face_min)).collect();
        let kinds: Vec<u32> = picked
            .iter()
            .map(|&li| if lights[li].cos_outer > -1.0 && spot_fits_one_view(lights[li].cos_outer) { KIND_SPOT } else { KIND_CUBE })
            .collect();
        let tan_half_of = |k: usize, li: usize, res: u32| -> f32 {
            if kinds[k] == KIND_SPOT {
                let half = lights[li].cos_outer.clamp(-1.0, 1.0).acos();
                (half.tan() * face_tan_half(res, margin_of(res))).min(80f32.to_radians().tan())
            } else {
                face_tan_half(res, margin_of(res))
            }
        };
        // Which faces of each light have a caster in them and touch what the camera sees (a face with
        // neither needs no tile and reads lit, which no visible surface will ask). A light whose faces
        // do not all fit is halved and the atlas packed again; a light that does not fit at its
        // smallest is left out (unshadowed) and the rest packed without it, so a light is either
        // wholly in the atlas or not at all (a face with casters and no tile would read lit).
        let mut face_lists: Vec<Vec<Face>> = Vec::new();
        // What each lamp's pictures of the still things are of, and where they lie if it has any (renderer/still_faces.rs).
        let mut pictures: Vec<(still_faces::Of, Option<usize>)> = Vec::new();
        let mut placed: Vec<Vec<Option<(u32, u32)>>> = Vec::new();
        let mut excluded = vec![false; picked.len()];
        let mut settled = false;
        let mut culled = 0u32;
        for _round in 0..8 {
            face_lists.clear();
            pictures.clear();
            culled = 0;
            let mut may_make = still_faces::FACES_A_FRAME;
            let mut sizes: Vec<u32> = Vec::new();
            // The wide view lies in the second layer, where its place is its own.
            sizes.extend(views[..sun_views].iter().map(|v| if v.tile.0 < level.atlas { v.tile.2 } else { 0 }));
            let mut owner: Vec<(usize, usize)> = Vec::new();
            for (k, &li) in picked.iter().enumerate() {
                let l = &lights[li];
                let n = if kinds[k] == KIND_SPOT { 1 } else { 6 };
                let texel_m = 2.0 * tan_half_of(k, li, faces[k]) / faces[k] as f32;
                let mut fl = Vec::with_capacity(n);
                let of = still_faces::Of {
                    at: stands_at[k],
                    way: if kinds[k] == KIND_SPOT { l.dir } else { Vec3::ZERO },
                    wide: tan_half_of(k, li, faces[k]),
                    reach: reaches[k],
                    round: in_reach[k].iter().map(|&i| &casters[i as usize]).filter(|c| c.still != 0 && c.casts(Some(l.pos), texel_m)).fold(0, |sum, c| sum.wrapping_add(c.still)),
                };
                let held = self.local_shadows.still_faces.holds(faces[k], &of);
                pictures.push((of, held.map(|(slot, _)| slot)));
                for f in 0..n {
                    let mut how = match held {
                        Some((_, there)) if there & 1 << f != 0 => How::Laid,
                        Some(_) if may_make > 0 => How::Made,
                        _ => How::Whole,
                    };
                    // Whether a still thing's shadow falls on anything in view: without one there is nothing to lay in.
                    let mut shades = false;
                    let vp = if kinds[k] == KIND_SPOT {
                        spot_view(l.pos, l.dir, l.cos_outer, reaches[k], faces[k], margin_of(faces[k]))
                    } else {
                        cube_face_view(l.pos, f, reaches[k], faces[k], margin_of(faces[k]))
                    };
                    // The casters this face draws on the per-draw loop, and which draw sets have a
                    // GPU-driven caster passing the same rule (the GPU draws those; one is enough for
                    // the set to be drawn and the face to need its tile, so the rest of that set's
                    // casters are not tested here).
                    let mut list: Vec<u32> = Vec::new();
                    let mut mask = 0u64;
                    if seen_by.iter().any(|v| view_touches(&vp, v)) {
                        let planes = frustum_planes(&vp);
                        for &i in &in_reach[k] {
                            let c = &casters[i as usize];
                            if how != How::Whole && c.still != 0 {
                                if c.casts(Some(l.pos), texel_m) && face_test(&planes, &cam_planes, l.pos, reaches[k], texel_m, margin, cull_off, c.centre, c.radius) == FaceTest::Kept {
                                    // One is enough, and only still ones come after it.
                                    shades = true;
                                    break;
                                }
                                continue;
                            }
                            if let Some(p) = c.gpu {
                                if mask & (1 << p.set) != 0 {
                                    continue;
                                }
                            }
                            if !c.casts(Some(l.pos), texel_m) {
                                continue;
                            }
                            // Only a caster whose shadow can fall on something in view (the filter's
                            // few texels of spread as the pad).
                            match (face_test(&planes, &cam_planes, l.pos, reaches[k], texel_m, margin, cull_off, c.centre, c.radius), c.gpu) {
                                (FaceTest::Out, _) => {}
                                (FaceTest::Culled, _) => culled += 1,
                                (FaceTest::Kept, Some(p)) => mask |= 1 << p.set,
                                (FaceTest::Kept, None) => list.push(i),
                            }
                        }
                    }
                    if !shades {
                        how = How::Whole;
                    }
                    let face = Face { view: vp, list, mask, how };
                    if face.casts() && !excluded[k] {
                        may_make -= u32::from(how == How::Made);
                        sizes.push(faces[k]);
                        owner.push((k, f));
                    }
                    fl.push(face);
                }
                face_lists.push(fl);
            }
            let spots = pack_tiles(&sizes, level.atlas);
            let base = sun_views;
            for (v, at) in views.iter_mut().zip(&spots) {
                if let Some((x, y)) = at {
                    v.tile = (*x, *y, v.tile.2);
                }
            }
            placed = face_lists.iter().map(|fl| vec![None; fl.len()]).collect();
            let mut failed = vec![false; picked.len()];
            for (j, &(k, f)) in owner.iter().enumerate() {
                match spots.get(base + j).copied().flatten() {
                    Some(at) => placed[k][f] = Some(at),
                    None => failed[k] = true,
                }
            }
            if !failed.iter().any(|&f| f) {
                settled = true;
                break;
            }
            for k in 0..picked.len() {
                if failed[k] {
                    if faces[k] / 2 >= level.face_min.max(TILE_UNIT) {
                        faces[k] /= 2;
                    } else {
                        excluded[k] = true;
                    }
                }
            }
        }
        if !settled {
            // Out of rounds: nothing is left half placed.
            excluded.iter_mut().for_each(|e| *e = true);
        }
        // HOW MUCH OF IT STANDS STILL (rung 2d): the faces in use, those whose still things are laid in and those pictures made for it; now
        // and then those with something that moves in them and the triangles of both kinds, which takes a test of every caster against
        // every face.
        let weigh = self.local_shadows.frames_counted % 64 == 0;
        self.local_shadows.frames_counted += 1;
        let (mut all, mut laid, mut made, mut moving, mut tris) = (0u64, 0u64, 0u64, 0u64, [0u64; 2]);
        for (k, fl) in face_lists.iter().enumerate().filter(|(k, _)| !excluded[*k]) {
            let (lamp, texel_m) = (lights[picked[k]].pos, 2.0 * tan_half_of(k, picked[k], faces[k]) / faces[k] as f32);
            for face in fl.iter().zip(&placed[k]).filter(|(_, p)| p.is_some()).map(|(f, _)| f) {
                all += 1;
                laid += u64::from(face.how != How::Whole);
                made += u64::from(face.how == How::Made);
                if !weigh {
                    continue;
                }
                let planes = frustum_planes(&face.view);
                let of_it = in_reach[k].iter().map(|&i| &casters[i as usize]).filter(|c| c.casts(Some(lamp), texel_m) && matches!(face_test(&planes, &cam_planes, lamp, reaches[k], texel_m, margin, cull_off, c.centre, c.radius), FaceTest::Kept));
                let mut moves = false;
                for c in of_it {
                    moves |= c.still == 0;
                    tris[usize::from(c.still == 0)] += c.pool.as_ref().map_or_else(|| self.meshes.get(c.obj.mesh).map_or(0, |m| u64::from(m.index_count)), |b| u64::from(b.index_count)) / 3;
                }
                moving += u64::from(moves);
            }
        }
        frame_costs::set_count("shadow.lamp_faces", all);
        frame_costs::set_count("shadow.lamp_faces_laid", laid);
        frame_costs::set_count("shadow.lamp_faces_made", made);
        if weigh {
            frame_costs::set_count("shadow.lamp_faces_moving", moving);
            frame_costs::set_count("shadow.lamp_triangles_still", tris[0]);
            frame_costs::set_count("shadow.lamp_triangles_moving", tris[1]);
        }
        lap(0, &mut mark);
        let mut lookups: Vec<(usize, u32)> = Vec::new();
        let mut shadowed_keys: Vec<(i32, i32, i32)> = Vec::new();
        // What each shadowed light is, for the log line (the dev answer to "which lamps cast?").
        let mut words: Vec<String> = Vec::new();
        // From where to where each view's picture of the still things is laid, and the pictures made for it now: whose, which face, where.
        let mut lay: Vec<Option<u32>> = vec![None; views.len()];
        let mut makes: Vec<(usize, Mat4, (u32, u32))> = Vec::new();
        let mut asked: Vec<(u32, still_faces::Of, u8)> = Vec::new();
        for (k, &li) in picked.iter().enumerate() {
            if excluded[k] {
                continue;
            }
            let (Some(p), Some(fl)) = (placed.get(k), face_lists.get(k)) else { continue };
            // Every face with a caster must have its tile, or the light stays unshadowed.
            if fl.iter().zip(p.iter()).any(|(face, at)| face.casts() && at.is_none()) {
                continue;
            }
            let l = &lights[li];
            let first = views.len();
            let texel_m = 2.0 * tan_half_of(k, li, faces[k]) / faces[k] as f32;
            let (of, slot) = pictures[k];
            let made = (0..fl.len()).filter(|&f| p[f].is_some() && fl[f].how == How::Made).fold(0u8, |m, f| m | 1 << f);
            asked.push((faces[k], of, made));
            for (f, Face { view: vp, list, mask, how }) in fl.iter().enumerate() {
                let tile = p[f].map_or((0, 0, 0), |(x, y)| (x, y, faces[k]));
                let from = slot.filter(|_| tile.2 > 0 && *how != How::Whole).map(|s| self.local_shadows.still_faces.corner(s, f));
                lay.push(from.map(|from| still_faces::from_to(from, (tile.0, tile.1))));
                makes.extend(from.filter(|_| *how == How::Made).map(|from| (k, *vp, from)));
                let partial = tile.2 > 0 && (list.iter().any(|&i| casters[i as usize].partial.is_some()) || mask & sheet_sets != 0);
                views.push(AtlasView { view_proj: *vp, tile, origin: l.pos, ortho: false, texel_m, range: reaches[k], partial, beyond: None, deep_m: 0.0, light: if soft { l.radius_m() } else { 0.0 } });
                view_casters.push(if tile.2 > 0 { list.clone() } else { Vec::new() });
                view_gpu.push(if tile.2 > 0 { *mask } else { 0 });
                view_light.push(Some(k));
            }
            lookups.push((li, kinds[k] * KIND_STRIDE + first as u32 + 1));
            shadowed_keys.push(light_key(l));
            words.push(format!(
                "#{li} at ({:.1}, {:.1}, {:.1}) intensity {:.0} reach {:.1} of {:.0} m, {} faces at {}",
                l.pos.x,
                l.pos.y,
                l.pos.z,
                l.intensity,
                reaches[k],
                l.range,
                p.iter().filter(|x| x.is_some()).count(),
                faces[k]
            ));
        }
        if humanity_core::reuse::enabled() {
            self.local_shadows.prev = shadowed_keys;
        }
        // The small maps drawn this frame, six faces a lamp, after every other view: they need no rows in the table
        // (the shader works their faces out). People and glass are not in them.
        let shadowed = lookups.len() as u32;
        let kept_from = views.len();
        for f in &fresh {
            let near: Vec<u32> = (0..casters.len() as u32)
                .filter(|&i| {
                    let c = &casters[i as usize];
                    let still = c.pool.is_none() && c.partial.is_none() && self.meshes.get(c.obj.mesh).is_some_and(|m| m.prev_vertex_buffer.is_none());
                    still && !c.sun_only && (!c.radius.is_finite() || c.centre.distance(f.pos) < f.reach + c.radius)
                })
                .collect();
            for face in 0..6 {
                let vp = f.view(face);
                let planes = frustum_planes(&vp);
                let (mut list, mut mask) = (Vec::new(), 0u64);
                for &i in &near {
                    let c = &casters[i as usize];
                    if c.gpu.is_some_and(|p| mask & (1 << p.set) != 0) || !c.casts(Some(f.pos), kept_lamps::Fresh::texel_m()) || face_test(&planes, &cam_planes, f.pos, f.reach, kept_lamps::Fresh::texel_m(), margin, true, c.centre, c.radius) != FaceTest::Kept {
                        continue;
                    }
                    match c.gpu {
                        Some(p) => mask |= 1 << p.set,
                        None => list.push(i),
                    }
                }
                views.push(AtlasView { view_proj: vp, tile: f.tile(face, level.atlas), origin: f.pos, ortho: false, texel_m: kept_lamps::Fresh::texel_m(), range: f.reach, partial: false, beyond: None, deep_m: 0.0, light: 0.0 });
                view_casters.push(list);
                view_gpu.push(mask);
                view_light.push(Some(in_reach.len()));
            }
            in_reach.push(near);
        }
        // The pictures of what stands still that are made now, whole, for whatever way you look next; then where each lamp's lie.
        let still_from = views.len();
        for &(k, vp, (x, y)) in &makes {
            let (lamp, planes) = (lights[picked[k]].pos, frustum_planes(&vp));
            let texel_m = 2.0 * tan_half_of(k, picked[k], faces[k]) / faces[k] as f32;
            let (mut list, mut mask) = (Vec::new(), 0u64);
            for &i in &in_reach[k] {
                let c = &casters[i as usize];
                if c.still == 0 || c.gpu.is_some_and(|p| mask & (1 << p.set) != 0) || !c.casts(Some(lamp), texel_m) || !face_keeps(&planes, &cam_planes, lamp, reaches[k], texel_m, margin, true, c.centre, c.radius) {
                    continue;
                }
                match c.gpu {
                    Some(p) => mask |= 1 << p.set,
                    None => list.push(i),
                }
            }
            views.push(AtlasView { view_proj: vp, tile: (x, y, faces[k]), origin: lamp, ortho: false, texel_m, range: reaches[k], partial: false, beyond: None, deep_m: 0.0, light: 0.0 });
            view_casters.push(list);
            view_gpu.push(mask);
            view_light.push(Some(k));
        }
        self.local_shadows.still_faces.settle(&asked);
        lay.resize(views.len(), None);
        // Every lamp with a kept map looks itself up there, unless it has a sharp one this frame.
        let mut has_map = vec![false; lights.len()];
        lookups.iter().for_each(|&(i, _)| has_map[i] = true);
        for (i, code) in self.local_shadows.kept.lookups() {
            if !has_map[i] {
                has_map[i] = true;
                lookups.push((i, code));
            }
        }
        let kept = lookups.len() as u32 - shadowed;
        let over_budget = candidate.iter().zip(&has_map).filter(|(c, m)| **c && !**m).count() as u32;

        // ── 5. The table, the views' cameras and the object uniforms of the casters some view draws. ──
        let mut rows = pack_table(&lookups, &self.local_shadows.kept.rows(level.atlas), &views[..kept_from], near_sun, from_above, level.atlas, filter, level.taps);
        if let (Some(w), Some(ground)) = (wide.as_ref().and(from_above.over), &self.ring_ground) {
            let first = rows[0][1] as usize;
            ground.append(&mut rows, first + w * VIEW_ROWS);
        }
        // The whole ship's view, once it has its place, and what the ship's outside needs to draw into it.
        let mut ship_groups = None;
        if let (Some(ask), Some(s), Some(k)) = (ship_ask, &ship, ship_at.filter(|&k| views[k].tile.2 > 0)) {
            rows[2] = ship_shade::row(rows[0][1] as usize + k * VIEW_ROWS, &s.view, ask.middle);
            ship_groups = Some(self.ship_shade.groups(&self.device, &self.queue, &ship_shade::told(&views[k], ask.middle), &self.local_shadows.dummy_view, self.local_shadows.atlas_view()));
        }
        self.write_shadow_table(&rows);
        let drawn: Vec<usize> = (0..views.len()).filter(|&k| views[k].tile.2 > 0 && !(wide_rests && wide_at == Some(k))).collect();
        // Which drawn views have classic work: a caster the fast path does not take, or a skinned body
        // the scene list does not hold (the middle tier, the first-person twin). Only those get the
        // megashader's group 0 written and bound: most faces hold only plain surfaces.
        let view_planes: Vec<[Vec4; 6]> = views.iter().map(|v| frustum_planes(&v.view_proj)).collect();
        let bodies = self.skinned_shadow_spheres();
        let body_in = |k: usize, c: Vec3, r: f32| sphere_in(&view_planes[k], c, r) && (views[k].ortho || c.distance(views[k].origin) < views[k].range + r);
        let classic: Vec<bool> = (0..views.len())
            .map(|k| views[k].tile.2 > 0 && (view_casters[k].iter().any(|&ci| !casters[ci as usize].fast && casters[ci as usize].partial.is_none()) || (!past_near.contains(&k) && k < kept_from && bodies.iter().any(|&(c, r)| body_in(k, c, r)))))
            .collect();
        self.ensure_view_groups(views.len());
        // Every classic view's camera in its slot of the one buffer, in ONE upload up to the last.
        if let Some(last) = drawn.iter().copied().filter(|&k| classic[k]).max() {
            let base_u = self.lit_uniform(camera.uniforms());
            let stride = self.local_shadows.view_stride as usize;
            let mut staging = vec![0u8; last * stride + std::mem::size_of::<camera::CameraUniforms>()];
            for &k in &drawn {
                if !classic[k] {
                    continue;
                }
                let mut u = base_u;
                u.view_proj = views[k].view_proj.to_cols_array_2d();
                let bytes = bytemuck::bytes_of(&u);
                staging[k * stride..k * stride + bytes.len()].copy_from_slice(bytes);
            }
            if let Some(buf) = self.local_shadows.view_cams.as_ref() {
                self.queue.write_buffer(buf, 0, &staging);
            }
        }
        // The fast path: every view's matrix, each drawn view's plain surfaces sorted into runs of one
        // mesh (one instanced draw each), their model matrices in run order in one instance upload, the
        // view's index in each matrix's spare w.
        let fast_views: Vec<[f32; 16]> = views.iter().map(|v| v.view_proj.to_cols_array()).collect();
        let mesh_of = |ci: u32| casters[ci as usize].obj.mesh;
        let mut order: Vec<(u32, u32)> = Vec::new();
        let mut runs: Vec<Vec<FastRun>> = vec![Vec::new(); views.len()];
        for &k in &drawn {
            let pairs: Vec<(u32, u32)> = view_casters[k].iter().filter(|&&ci| casters[ci as usize].fast).map(|&ci| (ci, k as u32)).collect();
            runs[k] = fast_runs(&pairs, mesh_of, &mut order);
        }
        let instances: Vec<[f32; 16]> = order
            .iter()
            .map(|&(ci, k)| {
                let mut m = casters[ci as usize].model;
                m[3] = k as f32;
                m
            })
            .collect();
        self.local_shadows.fast.upload(&self.device, &self.queue, &fast_views, &instances);
        if super::triangles::asked(super::triangles::SHADOWS) {
            let mut sum = super::triangles::Tally::default();
            for &k in &drawn {
                let v = &views[k];
                let kind = match k {
                    _ if k >= still_from => "lamps' still things",
                    _ if k >= kept_from => "kept maps",
                    _ if k >= sun_views => "lamps",
                    _ if k < past_near.start => "near Sun",
                    _ => "wide Sun",
                };
                for c in casters.iter().filter(|c| if k >= still_from { c.still != 0 } else { lay[k].is_none() || c.still == 0 }) {
                    let kept = if v.ortho { sun_keeps(&view_planes[k], view_least[k], c.centre, c.radius) } else { !c.sun_only && face_keeps(&view_planes[k], &cam_planes, v.origin, v.range, v.texel_m, margin, cull_off || k >= kept_from, c.centre, c.radius) };
                    let of = self.materials.get(c.obj.material).map_or(0.0, |m| m.material_type);
                    let n = c.pool.map_or_else(|| self.meshes.get(c.obj.mesh).map_or(0, |m| c.indices(m).len() as u32), |b| b.index_count) as u64 / 3;
                    let one = if v.ortho { c.casts(None, view_least[k]) } else { c.casts(Some(v.origin), v.texel_m) };
                    if kept && one && n > 0 {
                        sum.add(&format!("{kind} type {of}"), format!("mesh {} (type {of}, {:.1} m)", c.obj.mesh, c.radius), n);
                    }
                }
            }
            log::info!("[Triangles] {} shadow maps: {}", drawn.len(), sum.said());
        }
        // The GPU-driven casters: every plain caster in the arena once, every drawn view that has
        // one, and the instance buffer sized for every candidate pair (a face's casters within its
        // light's reach, every caster for the sun tile), so the cull can never run past it.
        let mut gpu_index: Vec<Option<u32>> = vec![None; views.len()];
        if gpu_on && !batches.is_empty() {
            // All of them, and those that move.
            let count = |l: &Vec<u32>, moving: bool| l.iter().filter(|&&i| casters[i as usize].gpu.is_some() && !(moving && casters[i as usize].still != 0)).count() as u64;
            let arena_in_reach: Vec<[u64; 2]> = in_reach.iter().map(|l| [count(l, false), count(l, true)]).collect();
            let mut cull_views: Vec<shadow_gpu::CullView> = Vec::new();
            let mut bound = 0u64;
            for &k in &drawn {
                if view_gpu[k] == 0 {
                    continue;
                }
                gpu_index[k] = Some(cull_views.len() as u32);
                match view_light[k] {
                    None => {
                        cull_views.push(shadow_gpu::CullView::sun(&view_planes[k], eye, view_least[k], k as u32));
                        bound += gpu_casters as u64;
                    }
                    Some(r) => {
                        let face = shadow_gpu::CullView::face(&view_planes[k], views[k].origin, views[k].range, views[k].texel_m, k as u32);
                        cull_views.push(match k {
                            _ if k >= still_from => face.whole().only(true),
                            _ if k >= kept_from => face.whole(),
                            _ if lay[k].is_some() => face.only(false),
                            _ => face,
                        });
                        bound += arena_in_reach[r][usize::from(lay[k].is_some())];
                    }
                }
            }
            let cull_casters: Vec<shadow_gpu::CullCaster> = casters.iter().filter_map(|c| c.gpu.map(|p| shadow_gpu::CullCaster::new(c.model, c.centre, c.radius, p.batch, c.sun_only).standing(c.still != 0).with_extra(p.extra).with_shape(c.shape))).collect();
            let params = shadow_gpu::CullParams { cam: cam_planes.map(|p| p.to_array()), cull_off: u32::from(cull_off), margin, ..Default::default() };
            self.local_shadows.gpu.upload(&self.device, &self.queue, params, &cull_views, &cull_casters, &batches, gpu_sets.len() as u32, bound, humanity_core::reuse::enabled());
            // The sway sets' wind and clock: the per-draw loop's view uniform's own (`lit_uniform`).
            if let (true, Some(dp)) = (gpu_sets.iter().any(|s| matches!(s.kind, shadow_gpu::SetKind::Sway(_))), self.local_shadows.gpu.draw_pipes()) {
                let u = self.lit_uniform(camera.uniforms());
                dp.write_sway(&self.queue, u.light_cone_inner[7], u.sun_color[3]);
            }
        } else {
            self.local_shadows.gpu.n_views = 0;
        }
        // The classic path: only the casters a drawn view holds and the fast path does not get a
        // uniform slot (the rest were culled), so the upload and its matrix inverses scale with what
        // is drawn, not with the scene.
        let mut slot = vec![u32::MAX; casters.len()];
        let mut used: Vec<usize> = Vec::new();
        for &k in &drawn {
            for &ci in &view_casters[k] {
                if !casters[ci as usize].fast && casters[ci as usize].partial.is_none() && slot[ci as usize] == u32::MAX {
                    slot[ci as usize] = used.len() as u32;
                    used.push(ci as usize);
                }
            }
        }
        self.upload_object_uniforms(used.iter().map(|&ci| &casters[ci].obj));
        // The partial casters (renderer/shadow_transmit.rs): every drawn view that holds a sheet of
        // glass or film, each sheet once per view it falls in, in one instance upload.
        let mut transmit_draws: Vec<(usize, Vec<(usize, u32)>)> = Vec::new();
        if drawn.iter().any(|&k| views[k].partial) {
            let tv: Vec<[f32; 20]> = views.iter().map(|v| shadow_transmit::view_entry(&v.view_proj, v.origin, v.ortho)).collect();
            let mut inst: Vec<[f32; 20]> = Vec::new();
            for &k in drawn.iter().filter(|&&k| views[k].partial) {
                let mut list = Vec::new();
                for &ci in &view_casters[k] {
                    let c = &casters[ci as usize];
                    if let Some(p) = c.partial {
                        list.push((c.obj.mesh, inst.len() as u32));
                        inst.push(shadow_transmit::instance_entry(&c.model, k as u32, p));
                    }
                }
                transmit_draws.push((k, list));
            }
            self.local_shadows.transmit.upload(&self.device, &self.queue, &tv, &inst);
        }
        lap(1, &mut mark);

        // The per-draw loop's casters of each view in (material, mesh) order, so a run of one mesh or one
        // material binds it once (the depth is the same in any order).
        for list in view_casters.iter_mut() {
            list.sort_by_key(|&ci| {
                let c = &casters[ci as usize];
                (c.obj.material, c.obj.mesh)
            });
        }
        // ── 6. Draw: this frame's skinning first (the near bodies' vertices), then each view. ──
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("Shadow Atlas Encoder") });
        self.encode_skinning(&mut encoder);
        // The middle tier's bodies that cast, each skinned once into the shadow pool.
        self.encode_shadow_pool(&mut encoder);
        lap(2, &mut mark);
        // The arena's copies and the GPU's cull, before either atlas pass reads what they write.
        let cull_timer = if self.local_shadows.gpu.n_views > 0 { self.gpu_timers.as_ref().and_then(|t| t.compute_writes("gpu.shadow_cull")) } else { None };
        let gpu_copies = self.local_shadows.gpu.encode(&mut encoder, &self.meshes, cull_timer);
        lap(3, &mut mark);
        let mut classic_draws = 0u32;
        let mut classic_cutouts = 0u32;
        let mut skinned_draws = 0u32;
        let mut draws = 0u32;
        let mut gpu_views = 0u32;
        let mut gpu_commands = 0u32;
        let mut fast_instances = 0u32;
        let layers = &self.local_shadows.atlas.as_ref().expect("allocated above").2;
        // A pass each, so each has its own timer: the Sun's near view and its steps (clears the first layer), the wide view
        // over a ring's deck or a planet's views of the sky, the room lights' faces, then the kept lamps' small
        // ones in the second layer, which is never cleared whole: each face is emptied as its turn comes.
        let (past_label, past_timer) = if open.is_empty() { ("Wide Shadow Pass", "gpu.shadow_wide") } else { ("Open Sky Pass", "gpu.open_sky") };
        let of_the_ship = |k: usize| ship_at == Some(k);
        // Which lie in the second layer, where each place is emptied when it is drawn again and never the whole.
        let second = |k: usize| k >= kept_from || views[k].tile.0 >= level.atlas;
        let groups: [(&'static str, &'static str, Vec<usize>); 6] = [
            ("Near Sun Shadow Pass", "gpu.shadow_near", drawn.iter().copied().filter(|&k| k < past_near.start).collect()),
            (past_label, past_timer, drawn.iter().copied().filter(|&k| past_near.contains(&k) && !of_the_ship(k)).collect()),
            ("Ship Shadow Pass", "gpu.shadow_ship", drawn.iter().copied().filter(|&k| of_the_ship(k)).collect()),
            // Into a texture of their own, and from there into the faces of the next pass.
            ("Still Shadow Faces Pass", "gpu.shadow_still", drawn.iter().copied().filter(|&k| k >= still_from).collect()),
            ("Room Light Shadow Pass", "gpu.shadow_local", drawn.iter().copied().filter(|&k| k >= sun_views && k < kept_from).collect()),
            ("Kept Lamp Shadow Pass", "gpu.shadow_kept", drawn.iter().copied().filter(|&k| k >= kept_from && k < still_from).collect()),
        ];
        let mut cleared = false;
        for (label, timer, ks) in groups.iter() {
            if ks.is_empty() && cleared {
                continue;
            }
            let apart = self.local_shadows.still_faces.view().filter(|_| ks.first().is_some_and(|&k| k >= still_from));
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some(label),
                timestamp_writes: if ks.is_empty() { None } else { self.pass_timer(timer) },
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: apart.unwrap_or(&layers[usize::from(ks.first().is_some_and(|&k| second(k)))]),
                    depth_ops: Some(wgpu::Operations {
                        load: if cleared { wgpu::LoadOp::Load } else { wgpu::LoadOp::Clear(1.0) },
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            cleared = true;
            // Whether the fast path's pipeline and view group are the pass's current state (the
            // classic path's views change them), whether its instances are at slot 1, and whether the
            // GPU-driven path's arena and instances are bound (a fast run or a classic draw changes
            // them).
            let mut fast_bound = false;
            let mut fast_instances_bound = false;
            // The GPU-driven sets' bound state: the pipeline (0 plain, 1 cutout), the cutout's
            // material, the vertex source; None after anything else changed it.
            let mut gpu_bound: Option<(u8, usize, u32)> = None;
            for &k in ks {
                let v = &views[k];
                let (x, y, s) = (v.tile.0 % level.atlas, v.tile.1, v.tile.2);
                pass.set_viewport(x as f32, y as f32, s as f32, s as f32, 0.0, 1.0);
                pass.set_scissor_rect(x, y, s, s);
                if second(k) {
                    self.local_shadows.kept.empty_face(&mut pass);
                    fast_bound = false;
                    gpu_bound = None;
                }
                if let Some(code) = lay[k] {
                    self.local_shadows.still_faces.lay(&mut pass, code);
                    fast_bound = false;
                    gpu_bound = None;
                }
                // The GPU-driven casters first: ONE command for each draw set the face holds, the
                // draws the cull wrote (the sheets go to the transmittance atlas, step 7).
                if let (Some(g), Some(dp), Some(inst)) = (gpu_index[k], self.local_shadows.gpu.draw_pipes(), self.local_shadows.gpu.instances()) {
                    let fp = &self.local_shadows.fast;
                    let mut drew = false;
                    for (si, set) in gpu_sets.iter().enumerate() {
                        if view_gpu[k] & (1 << si) == 0 || set.kind == shadow_gpu::SetKind::Sheet {
                            continue;
                        }
                        let (pipe, material) = match set.kind {
                            shadow_gpu::SetKind::Cutout(m) => (1u8, m),
                            shadow_gpu::SetKind::Sway(m) => (2u8, m),
                            _ => (0u8, usize::MAX),
                        };
                        let Some((sv, si_buf)) = (if set.source == 0 { self.local_shadows.gpu.arena() } else { gpu_sources.get(set.source as usize - 1).map(|(v, i)| (v, i)) }) else { continue };
                        let was = gpu_bound;
                        if was.map(|b| b.0) != Some(pipe) {
                            pass.set_pipeline(match pipe {
                                1 => &dp.cutout,
                                2 => &dp.sway,
                                _ => &dp.plain,
                            });
                            pass.set_bind_group(0, &fp.group, &[]);
                            pass.set_vertex_buffer(1, inst.slice(..));
                            if pipe == 2 {
                                pass.set_bind_group(2, &dp.sway_group, &[]);
                            }
                        }
                        if pipe != 0 && was.map(|b| (b.0, b.1)) != Some((pipe, material)) {
                            let group = self.materials.get(material).and_then(|m| m.shadow_albedo_group()).unwrap_or(&self.shadow_pass_texture_bind_group);
                            pass.set_bind_group(1, group, &[]);
                        }
                        if was.map(|b| b.2) != Some(set.source) || was.is_none() {
                            pass.set_vertex_buffer(0, sv.slice(..));
                            pass.set_index_buffer(si_buf.slice(..), wgpu::IndexFormat::Uint32);
                        }
                        gpu_bound = Some((pipe, material, set.source));
                        let (first, len) = set_runs[si];
                        if self.local_shadows.gpu.draw_set(&mut pass, g, si as u32, first, len) {
                            draws += 1;
                            gpu_commands += 1;
                            drew = true;
                        }
                    }
                    if drew {
                        gpu_views += 1;
                        fast_bound = false;
                        fast_instances_bound = false;
                    }
                }
                // The fast path: one instanced draw per run of one mesh, no per-caster binding (the
                // instance carries the caster's matrix and this view's index).
                if !runs[k].is_empty() {
                    let fp = &self.local_shadows.fast;
                    if !fast_bound {
                        pass.set_pipeline(&fp.pso);
                        pass.set_bind_group(0, &fp.group, &[]);
                        fast_bound = true;
                    }
                    if !fast_instances_bound {
                        pass.set_vertex_buffer(1, fp.instances.slice(..));
                        fast_instances_bound = true;
                    }
                    gpu_bound = None;
                    for r in &runs[k] {
                        let Some(mesh) = self.meshes.get(r.mesh) else { continue };
                        mesh.bind_vertices(&mut pass);
                        pass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                        pass.draw_indexed(mesh.indices(), mesh.base_vertex, r.first..r.first + r.count);
                        draws += 1;
                        fast_instances += r.count;
                    }
                }
                // Then the classic path (cutouts, swaying classes) and the skinned bodies, which share
                // the megashader's group 0: only in the views that have any.
                if !classic[k] {
                    continue;
                }
                fast_bound = false;
                fast_instances_bound = false;
                gpu_bound = None;
                pass.set_bind_group(0, &self.local_shadows.view_groups[k], &[]);
                pass.set_bind_group(1, &self.object_bind_group, &[0]);
                for cutout in [false, true] {
                    if !view_casters[k].iter().any(|&ci| !casters[ci as usize].fast && casters[ci as usize].partial.is_none() && casters[ci as usize].cutout == cutout) {
                        continue;
                    }
                    pass.set_pipeline(self.pipeline.shadow_for(cutout));
                    pass.set_vertex_buffer(1, self.dummy_instance_buf.slice(..));
                    let mut bound_material = usize::MAX;
                    let mut bound_mesh = usize::MAX;
                    for &ci in &view_casters[k] {
                        let c = &casters[ci as usize];
                        if c.fast || c.partial.is_some() || c.cutout != cutout {
                            continue;
                        }
                        let (Some(mesh), Some(material)) = (self.meshes.get(c.obj.mesh), self.materials.get(c.obj.material)) else { continue };
                        pass.set_bind_group(1, &self.object_bind_group, &[256 * slot[ci as usize]]);
                        if bound_material != c.obj.material {
                            bound_material = c.obj.material;
                            pass.set_bind_group(2, &material.bind_group, &[]);
                            pass.set_bind_group(3, material.shadow_albedo_group().unwrap_or(&self.shadow_pass_texture_bind_group), &[]);
                        }
                        if bound_mesh != c.obj.mesh {
                            bound_mesh = c.obj.mesh;
                            mesh.bind_vertices(&mut pass);
                            pass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                        }
                        pass.draw_indexed(c.indices(mesh), mesh.base_vertex, 0..1);
                        draws += 1;
                        classic_draws += 1;
                        classic_cutouts += u32::from(cutout);
                    }
                }
                // The skinned bodies the scene list does not hold: the middle tier and the
                // first-person body's unfolded twin (renderer/skinning.rs).
                let bodies_drawn = self.draw_skinned_shadow(&mut pass, |c, r| !past_near.contains(&k) && k < kept_from && body_in(k, c, r));
                draws += bodies_drawn;
                skinned_draws += bodies_drawn;
                // What the ship's outside draws by itself.
                if let Some([solids, _]) = ship_groups.as_ref().filter(|_| of_the_ship(k)) {
                    self.shade_solids(&mut pass, solids);
                }
            }
        }
        if let Some([_, leaves]) = &ship_groups {
            self.shade_nearest(&mut encoder, leaves);
        }
        // ── 7. The partial casters into the transmittance atlas (cleared to "nothing here" first):
        //       each sheet into its view's tile at half the side, the per-draw loop (few sheets). ──
        let mut partial_draws = 0u32;
        if let (false, Some((_, tview, _))) = (transmit_draws.is_empty() && ship_groups.is_none(), self.local_shadows.transmit.atlas.as_ref()) {
            let tp = &self.local_shadows.transmit;
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Partial Caster Shadow Pass"),
                timestamp_writes: self.pass_timer("gpu.shadow_partial"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: tview, depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color { r: 1.0, g: 1.0, b: 1.0, a: shadow_transmit::NOTHING_M as f64 }), store: wgpu::StoreOp::Store },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&tp.pso);
            pass.set_bind_group(0, &tp.group, &[]);
            let mut cpu_instances = false;
            for (k, list) in &transmit_draws {
                let (x, y, s) = shadow_transmit::transmit_tile(views[*k].tile);
                if s == 0 {
                    continue;
                }
                pass.set_viewport(x as f32, y as f32, s as f32, s as f32, 0.0, 1.0);
                pass.set_scissor_rect(x, y, s, s);
                for &(m, i) in list {
                    let Some(mesh) = self.meshes.get(m) else { continue };
                    if !cpu_instances {
                        pass.set_vertex_buffer(1, tp.instances.slice(..));
                        cpu_instances = true;
                    }
                    pass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
                    pass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                    pass.draw_indexed(mesh.indices(), mesh.base_vertex, i..i + 1);
                    partial_draws += 1;
                }
                // The GPU-driven sheets of this view: ONE command a sheet set, through the same
                // pipeline (the cull's instances are its 80-byte layout).
                let (Some(g), Some(inst)) = (gpu_index[*k], self.local_shadows.gpu.instances()) else { continue };
                for (si, set) in gpu_sets.iter().enumerate() {
                    if view_gpu[*k] & (1 << si) == 0 || set.kind != shadow_gpu::SetKind::Sheet {
                        continue;
                    }
                    let Some((sv, si_buf)) = (if set.source == 0 { self.local_shadows.gpu.arena() } else { gpu_sources.get(set.source as usize - 1).map(|(v, i)| (v, i)) }) else { continue };
                    pass.set_vertex_buffer(1, inst.slice(..));
                    cpu_instances = false;
                    pass.set_vertex_buffer(0, sv.slice(..));
                    pass.set_index_buffer(si_buf.slice(..), wgpu::IndexFormat::Uint32);
                    let (first, len) = set_runs[si];
                    if self.local_shadows.gpu.draw_set(&mut pass, g, si as u32, first, len) {
                        partial_draws += 1;
                        gpu_commands += 1;
                    }
                }
            }
            // The ship's leaves let through what their film does.
            if let (Some([_, leaves]), Some(k)) = (&ship_groups, ship_at) {
                let (x, y, s) = shadow_transmit::transmit_tile(views[k].tile);
                pass.set_viewport(x as f32, y as f32, s as f32, s as f32, 0.0, 1.0);
                pass.set_scissor_rect(x, y, s, s);
                self.shade_leaves(&mut pass, leaves);
            }
        }
        draws += partial_draws;
        lap(4, &mut mark);
        self.queue.hand_in(encoder);
        lap(5, &mut mark);
        drop(local_cost);

        let stats = ShadowStats {
            lights: lights.len() as u32,
            candidates,
            shadowed,
            kept,
            kept_drawn: fresh.len() as u32,
            over_budget,
            views: drawn.len() as u32,
            draws,
            casters: casters.len() as u32,
            near_sun: near_sun.is_some(),
            wide: wide.is_some(),
            skies: from_above.skies,
            atlas: level.atlas,
            lookups_compiled,
            lookups_building,
            culled,
            path,
            gpu_views,
            gpu_casters,
            gpu_meshes: batches.len() as u32,
            gpu_commands,
            gpu_more: !self.local_shadows.gpu_more_off,
            fast_left,
            gpu_missing: self.local_shadows.gpu.missing_mask,
            partial_draws,
        };
        self.local_shadows.stats = stats;
        casters.clear();
        self.local_shadows.casters_room = casters;
        publish(stats);
        for (avg, &us) in self.local_shadows.split_avg.iter_mut().zip(&split_us) {
            *avg += (us as f32 - *avg) * 0.05;
        }
        let now = std::time::Instant::now();
        let say = match self.local_shadows.last_log {
            None => true,
            Some((t, s)) => {
                let quiet = now.duration_since(t).as_secs_f32();
                let changed = s.shadowed != stats.shadowed || s.near_sun != stats.near_sun || s.atlas != stats.atlas || (s.culled > 0) != (stats.culled > 0) || s.path != stats.path || s.gpu_more != stats.gpu_more;
                if s.path != stats.path || s.gpu_more != stats.gpu_more {
                    self.local_shadows.path_changed = Some(now);
                }
                // Said again 4 s after a path change, once the smoothed times hold only the new path.
                let settled = self.local_shadows.path_changed.is_some_and(|t| now.duration_since(t).as_secs_f32() > 4.0);
                if settled {
                    self.local_shadows.path_changed = None;
                }
                quiet > 30.0 || (changed && quiet > 5.0) || settled
            }
        };
        if say {
            log::info!(
                "[Shadows] atlas {}: {} of {} room lights shadowed ({} in view, {} without for the budget; {} more by the small maps kept for the lamps near you, {} of those drawn this frame), {} views, {} caster draws of {} casters near ({} casters drawn instanced; {} caster-face pairs left out, their shadow out of view), near sun {}",
                stats.atlas,
                stats.shadowed,
                stats.lights,
                stats.candidates,
                stats.over_budget,
                stats.kept,
                stats.kept_drawn,
                stats.views,
                stats.draws,
                stats.casters,
                fast_instances,
                stats.culled,
                if stats.near_sun { "on" } else { "off" }
            );
            log::info!("[Shadows] the shadowed lamps, most important first: {}", words.join("; "));
            let g = &self.local_shadows.gpu;
            let set_words: Vec<String> = gpu_sets
                .iter()
                .zip(&set_runs)
                .map(|(s, r)| {
                    let kind = match s.kind {
                        shadow_gpu::SetKind::Plain => "plain".to_string(),
                        shadow_gpu::SetKind::Cutout(m) => format!("cutout of material {m}"),
                        shadow_gpu::SetKind::Sheet => "sheets".to_string(),
                        shadow_gpu::SetKind::Sway(m) => format!("sway of material {m}"),
                    };
                    format!("{kind} from {} ({} meshes)", if s.source == 0 { "the arena".to_string() } else { format!("skinned buffers {}", s.source) }, r.1)
                })
                .collect();
            log::info!(
                "[Shadows] GPU-driven casters ({:?}{}): {} views drawn from the GPU's own list in {} commands ({} draw sets: {}), {} casters of {} meshes culled on the GPU ({} of them written to it this frame), {} plain casters left on the per-draw loop, {} meshes copied into the arena this frame; the arena holds {} meshes ({:.1} MB with the cull's buffers); {} classic caster draws ({} of them cutouts) and {} skinned body draws (the middle tier and the first-person twin) on the per-draw loop; {} middle-tier regions of {} bodies drawn from the shadow pool ({:.1} MB){}{}",
                stats.path,
                if self.local_shadows.gpu_more_off { ", plain arena casters only: shadow_gpu_more 0" } else { "" },
                stats.gpu_views,
                gpu_commands,
                gpu_sets.len(),
                set_words.join("; "),
                stats.gpu_casters,
                stats.gpu_meshes,
                g.written,
                stats.fast_left,
                gpu_copies,
                g.book.len(),
                g.vram_bytes() as f64 / 1_048_576.0,
                classic_draws,
                classic_cutouts,
                skinned_draws,
                pool_casters,
                self.local_shadows.pool.jobs().len(),
                self.local_shadows.pool.vram_bytes() as f64 / 1_048_576.0,
                if self.local_shadows.sway_off { ", swaying plants on the per-draw loop: shadow_gpu_sway 0" } else { "" },
                if self.local_shadows.crowd_off { ", middle tier on the per-draw loop: shadow_gpu_crowd 0" } else { "" }
            );
            log::info!(
                "[Shadows] cpu this frame (microseconds; smoothed over about twenty frames in brackets): cull the faces {} ({:.0}), uploads {} ({:.0}), the near bodies' skinning {} ({:.0}), the arena's copies and the GPU cull's commands {} ({:.0}), record the draws {} ({:.0}), submit {} ({:.0})",
                split_us[0],
                self.local_shadows.split_avg[0],
                split_us[1],
                self.local_shadows.split_avg[1],
                split_us[2],
                self.local_shadows.split_avg[2],
                split_us[3],
                self.local_shadows.split_avg[3],
                split_us[4],
                self.local_shadows.split_avg[4],
                split_us[5],
                self.local_shadows.split_avg[5]
            );
            self.local_shadows.last_log = Some((now, stats));
        }
    }
}

/// Whether a material blocks light at all: a surface that gives off light (a lamp's bulb or panel,
/// a screen) does not, or every lamp would sit inside its own fixture's shadow.
pub(super) fn casts(m: &Material) -> bool {
    m.emissive.abs() <= 0.05 && m.base_color[3] >= 0.999
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pt(pos: Vec3, intensity: f32, range: f32) -> RoomLight {
        RoomLight::point(pos, [1.0, 1.0, 1.0], intensity, range)
    }

    fn look() -> ([Vec3; 4], [Vec4; 6]) {
        let eye = Vec3::new(0.0, 1.6, 0.0);
        let vp = glam::camera::rh::proj::directx::perspective(70f32.to_radians(), 16.0 / 9.0, 0.1, 500.0) * glam::camera::rh::view::look_at_mat4(eye, eye + Vec3::NEG_Z, Vec3::Y);
        (view_probes(eye, Vec3::NEG_Z), frustum_planes(&vp))
    }

    /// The cube face is the major axis of the direction, both signs, ties to x then y; and the face
    /// a direction picks is the one whose view sees it inside its tile (the face views and the pick
    /// agree, which is what the shader relies on).
    #[test]
    fn the_cube_face_is_the_major_axis_and_its_view_sees_the_point() {
        assert_eq!(cube_face_of(Vec3::new(2.0, 1.0, -1.0)), 0);
        assert_eq!(cube_face_of(Vec3::new(-2.0, 1.0, -1.0)), 1);
        assert_eq!(cube_face_of(Vec3::new(0.5, 3.0, -1.0)), 2);
        assert_eq!(cube_face_of(Vec3::new(0.5, -3.0, 1.0)), 3);
        assert_eq!(cube_face_of(Vec3::new(0.5, 0.2, 1.0)), 4);
        assert_eq!(cube_face_of(Vec3::new(0.5, 0.2, -1.0)), 5);
        assert_eq!(cube_face_of(Vec3::new(1.0, 1.0, 1.0)), 0);
        let l = Vec3::new(3.0, 2.7, -4.0);
        let mut seed = 1u32;
        for _ in 0..500 {
            let mut r = || {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (seed >> 8) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0
            };
            let d = Vec3::new(r(), r(), r());
            if d.length() < 0.2 {
                continue;
            }
            let p = l + d * 3.0;
            let f = cube_face_of(p - l);
            let c = cube_face_view(l, f, 7.0, 512, 3.25) * p.extend(1.0);
            let ndc = c.truncate() / c.w;
            assert!(ndc.x.abs() <= 1.0 && ndc.y.abs() <= 1.0, "face {f} must see {p:?}: ndc {ndc:?}");
            // And with its filter margin to spare, so a lookup at a face edge stays on the face.
            assert!(ndc.x.abs() < 1.0 - 2.0 / 512.0 && ndc.y.abs() < 1.0 - 2.0 / 512.0, "margin at {ndc:?}");
            assert!(ndc.z > 0.0 && ndc.z < 1.0, "depth inside 0..1: {}", ndc.z);
        }
    }

    /// Tiles taken largest first never overlap, stay inside the atlas, sit aligned to their own size
    /// (so a tile is a whole Morton block), and a full atlas refuses the rest (None) rather than
    /// overlapping. Seen red first (2026-11-10) with the sort and the alignment removed (tiles placed in
    /// request order at the cursor): "tile 9 (1024 texels at 3072, 768) is aligned to its size, left:
    /// (0, 768) right: (0, 0)".
    #[test]
    fn packed_tiles_never_overlap_and_a_full_atlas_says_no() {
        let sizes = [2048u32, 512, 512, 512, 512, 512, 512, 256, 256, 1024, 128, 64, 4096];
        let at = pack_tiles(&sizes, 4096);
        let rects: Vec<(usize, u32, u32, u32)> = at.iter().enumerate().filter_map(|(i, p)| p.map(|(x, y)| (i, x, y, sizes[i]))).collect();
        for &(i, x, y, s) in &rects {
            assert!(x + s <= 4096 && y + s <= 4096, "tile {i} leaves the atlas");
            assert_eq!((x % s, y % s), (0, 0), "tile {i} ({s} texels at {x}, {y}) is aligned to its size");
            for &(j, x2, y2, s2) in &rects {
                if i < j {
                    let apart = x + s <= x2 || x2 + s2 <= x || y + s <= y2 || y2 + s2 <= y;
                    assert!(apart, "tiles {i} and {j} overlap");
                }
            }
        }
        // The 4096 tile cannot fit beside anything else: refused.
        assert!(at[12].is_none() || rects.len() == 1);
        // Exactly full: four 2048s fit, a fifth does not.
        let full = pack_tiles(&[2048, 2048, 2048, 2048, 2048], 4096);
        assert_eq!(full.iter().filter(|p| p.is_some()).count(), 4);
    }

    /// The budget takes the lights that light what you look at: a lamp over the room ahead beats a
    /// brighter one far away and a brighter one whose reach holds the eye but lights little of what is
    /// ahead; a light behind the camera whose reach the view cannot see is not a candidate; a line
    /// light is never one in rung 1. Seen red first (2026-11-10) with the first ranking (brightness
    /// times the share of the view the reach covers): "left: [5, 0] right: [0, 4]", the bright panel
    /// in the next room over the lamp ahead, which is what the hall capture showed (eight shadowed
    /// lamps, none of them the lamp over the chair).
    #[test]
    fn the_budget_takes_the_lights_that_matter_most() {
        let (probes, view) = look();
        let lights = vec![
            pt(Vec3::new(0.0, 2.7, -3.0), 8.0, 7.0),   // over the room ahead: matters most
            pt(Vec3::new(0.0, 2.7, -60.0), 15.0, 7.0), // brighter, far
            pt(Vec3::new(0.0, 2.7, 40.0), 15.0, 7.0),  // behind, reach out of view
            RoomLight::line(Vec3::new(-1.0, 2.6, -2.0), Vec3::new(1.0, 2.6, -2.0), [1.0; 3], 6.0, 5.0),
            pt(Vec3::new(3.0, 2.7, -8.0), 4.0, 4.0),
            pt(Vec3::new(-11.0, 2.7, 3.0), 10.0, 14.0), // next room: bright, its reach holds the eye
        ];
        let picked = select_lights(&lights, &probes, &[view], 2, &[], 2.0);
        assert_eq!(picked, vec![0, 4]);
        assert!(light_importance(&lights[2], &probes, &[view], 2.0).is_none());
        assert!(light_importance(&lights[3], &probes, &[view], 2.0).is_none());
        // The hysteresis lets last frame's light hold its place against a slightly stronger rival...
        let rivals = vec![pt(Vec3::new(1.0, 2.7, -10.0), 1.0, 4.0), pt(Vec3::new(-1.0, 2.7, -10.0), 1.15, 4.0)];
        assert_eq!(select_lights(&rivals, &probes, &[view], 1, &[], 2.0), vec![1]);
        assert_eq!(select_lights(&rivals, &probes, &[view], 1, &[light_key(&rivals[0])], 2.0), vec![0]);
        // ... but not against a clearly stronger one.
        let rivals2 = vec![rivals[0], pt(Vec3::new(-1.0, 2.7, -10.0), 2.0, 4.0)];
        assert_eq!(select_lights(&rivals2, &probes, &[view], 1, &[light_key(&rivals2[0])], 2.0), vec![1]);
    }

    /// A lamp behind you is chosen for the mirror in front of you, which shows the wall it lights.
    #[test]
    fn a_mirror_keeps_the_lamps_behind_you() {
        let (probes, view) = look();
        let behind = [pt(Vec3::new(0.0, 2.7, 9.0), 8.0, 4.0)];
        assert!(select_lights(&behind, &probes, &[view], 8, &[], 2.0).is_empty(), "out of the eye's view");
        // A glass 1 m wide and 2 m tall, 2 m ahead, facing you.
        let glass = crate::renderer::mirror::reflected_view(Vec3::new(-0.5, 2.0, -2.0), Vec3::X, Vec3::NEG_Y * 2.0, Vec3::Z, Vec3::new(0.0, 1.6, 0.0), 80.0).expect("the eye is in front of it");
        let mirror = frustum_planes(&(glass.proj * glass.view));
        assert_eq!(select_lights(&behind, &probes, &[view, mirror], 8, &[], 2.0), vec![0]);
    }

    /// A face whose pyramid lies wholly outside the camera's view is skipped (no visible surface can
    /// look it up), one in view is kept; a caster smaller than a texel at its distance is skipped. Seen
    /// red first (2026-11-10) with view_touches answering true for every face: the face behind the
    /// camera was kept.
    #[test]
    fn faces_out_of_view_and_casters_under_a_texel_are_skipped() {
        let (_, view) = look();
        // A lamp 3 m ahead: its face looking back at the camera (+z) and its face looking ahead (-z)
        // both touch the view; a lamp 30 m behind the camera, facing away (+z), cannot.
        let ahead = Vec3::new(0.0, 2.7, -3.0);
        assert!(view_touches(&cube_face_view(ahead, 5, 7.0, 512, 3.25), &view));
        assert!(view_touches(&cube_face_view(ahead, 4, 7.0, 512, 3.25), &view));
        let behind = Vec3::new(0.0, 2.7, 30.0);
        assert!(!view_touches(&cube_face_view(behind, 4, 7.0, 512, 3.25), &view));
        // At 512 texels a face, a texel 4 m from the lamp is about 1.6 cm.
        let tm = 2.0 * face_tan_half(512, 3.25) / 512.0;
        assert!(big_enough(ahead + Vec3::new(0.0, -2.0, 3.0), 0.3, ahead, tm, false), "a 60 cm chair");
        assert!(!big_enough(ahead + Vec3::new(0.0, -2.0, 3.0), 0.005, ahead, tm, false), "a 1 cm screw");
        assert!(big_enough(Vec3::ZERO, f32::INFINITY, ahead, tm, false), "an unknown size always casts");
    }

    /// The table's header, lookup and views sit where the shader reads them.
    #[test]
    fn the_table_is_laid_out_as_the_shader_reads_it() {
        let v = AtlasView { view_proj: Mat4::IDENTITY, tile: (512, 1024, 256), origin: Vec3::new(1.0, 2.0, 3.0), ortho: false, texel_m: 0.01, range: 7.0, partial: false, beyond: Some(1), deep_m: 0.0, light: 0.0 };
        let s = AtlasView { ortho: true, tile: (0, 0, 2048), origin: Vec3::Y, texel_m: 0.015, partial: true, beyond: None, deep_m: 84.0, ..v };
        let above = FromAbove { over: Some(0), first_sky: Some(1), skies: 12, look_round: 0.5 };
        let rows = pack_table(&[(5, KIND_CUBE * KIND_STRIDE + 2)], &[], &[s, v], Some(0), above, 4096, 1.75, 16);
        // Covers lights 0..=5: two lookup rows; views from row 5.
        assert_eq!(rows[0], [6.0, 5.0, 1.0, 16.0]);
        assert_eq!(rows[1], [1.0, 2.0, 12.0, 0.5], "the views from above");
        assert_eq!(rows[2], [0.0; 4], "no view over the whole ship");
        assert_eq!(rows[4][1], (KIND_CUBE * KIND_STRIDE + 2) as f32);
        assert_eq!(rows[3], [0.0; 4]);
        let b = 5 + VIEW_ROWS;
        assert_eq!(rows[b], [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(rows[b + 4], [512.0 / 4096.0, 1024.0 / 4096.0, 256.0 / 4096.0, 1.75 / 4096.0]);
        assert_eq!(rows[b + 5], [1.0, 2.0, 3.0, 0.01]);
        assert_eq!(rows[5 + 5][3], -0.015, "an orthographic view's texel is negated");
        assert_eq!(rows[b + 6], [7.0, 0.0, 2.0, 0.0], "a perspective view's shadow reach, and the view after it that carries it on");
        assert_eq!(rows[5 + 6], [0.0, 1.0, 0.0, 84.0], "an orthographic view has no reach to fade over, and says how deep it is; this one holds a sheet of glass or film (renderer/shadow_transmit.rs)");
        assert_eq!(rows.len(), 5 + 2 * VIEW_ROWS);
        // How large the light is sits in the one of the two places its kind of view leaves free.
        let soft = pack_table(&[], &[], &[AtlasView { light: SUN_SLOPE, ..s }, AtlasView { light: 0.3, ..v }], None, above, 4096, 1.75, 16);
        let (sun, lamp) = (soft[HEAD_ROWS + 6], soft[HEAD_ROWS + VIEW_ROWS + 6]);
        assert!((sun[0] * 4096.0 - 0.00465 * 84.0 / 0.015).abs() < 1.0e-3 && sun[3] == 84.0, "{sun:?}");
        assert!((lamp[3] * 4096.0 - 0.3 / 0.01 * 6.95 / 0.35).abs() < 0.1 && lamp[0] == 7.0, "{lamp:?}");
        // The squares of ground follow the views, four a row under their head, and the wide view (here
        // the second) says at which row; without them its row 6 z stays 0.
        let ground = crate::renderer::ring_shade::GroundSquares { head: [3.5, 60.25, 4.0, 8.0], eye: Vec3::new(1.0, 2.0, 3.0), squares: (0..4096).map(|i| i as f32).collect() };
        let mut with = rows.clone();
        ground.append(&mut with, b);
        assert_eq!(with[b + 6][2] as usize, rows.len());
        assert_eq!(with[rows.len()], ground.head);
        assert_eq!(with[rows.len() + 1], [1.0, 2.0, 3.0, 0.0]);
        assert_eq!(with[rows.len() + 2 + 70], [280.0, 281.0, 282.0, 283.0]);
        assert_eq!(with.len(), rows.len() + 2 + 1024);
    }

    /// A lamp's shadow goes on while its light is worth `least` lux, and never past the lamp's reach: a
    /// person 4 m from a street's post lamp has a shadow, and one 9 m from it.
    #[test]
    fn the_shadow_reach_is_where_the_light_has_faded() {
        let lamp = |id: &str| {
            let t = crate::renderer::light::light_type(id).expect("a lamp of the catalogue");
            let c = [t.color.0, t.color.1, t.color.2];
            RoomLight::point(Vec3::ZERO, c, t.intensity(t.lumens, c), t.range)
        };
        let lux = |l: &RoomLight, d: f32| luminance(l.color) * l.intensity * LUX_PER_UNIT * falloff(d, l.range);
        let (post, panel) = (shadow_reach(&lamp("post_lamp"), 2.0), shadow_reach(&lamp("ceiling_panel"), 2.0));
        assert!((10.0..12.0).contains(&post), "a post lamp's shadows reach {post} m");
        assert!((5.0..6.0).contains(&panel), "a ceiling panel's shadows reach {panel} m");
        for t in crate::renderer::light::light_types() {
            let l = lamp(&t.id);
            for least in [0.1f32, 2.0, 20.0] {
                let s = shadow_reach(&l, least);
                assert!(s > 0.0 && s <= l.range + 1.0e-4, "{}: reach {s} for range {}", t.id, l.range);
                let there = lux(&l, s);
                assert!((there - least).abs() < 0.02 * least || (s >= l.range - 1.0e-3 && there <= least) || s <= 0.5, "{}: {there} lux at {s} m, not {least}", t.id);
            }
        }
    }

    /// The table's constants and the face pick are the shader's: read out of 00-bindings-vertex.wgsl.
    #[test]
    fn table_constants_match_the_shader() {
        let src = super::super::shader_loader::assembled_pbr_source();
        assert!(src.contains(&format!("const SHADOW_VIEW_ROWS: u32 = {VIEW_ROWS}u;")), "SHADOW_VIEW_ROWS");
        assert!(src.contains(&format!("const SHADOW_KIND_STRIDE: u32 = {KIND_STRIDE}u;")), "SHADOW_KIND_STRIDE");
        assert!(src.contains(&format!("const SHADOW_KIND_CUBE: u32 = {KIND_CUBE}u;")), "SHADOW_KIND_CUBE");
        assert!(src.contains(&format!("const SHADOW_KIND_KEPT: u32 = {}u;", kept_lamps::KIND_KEPT)), "SHADOW_KIND_KEPT");
        assert!(src.contains(&format!("const SHADOW_NEAR_M: f32 = {NEAR_M};")), "SHADOW_NEAR_M");
        let at = src.find("fn shadow_cube_face").expect("shadow_cube_face");
        let body = &src[at..at + 600];
        for want in ["a.x >= a.y && a.x >= a.z", "a.y >= a.z"] {
            assert!(body.contains(want), "shadow_cube_face must test {want:?} as cube_face_of does");
        }
    }

    /// The near sun view holds the eye's surroundings and the casters above them, and its grid does
    /// not move with a small step of the eye (texel snap).
    #[test]
    fn the_near_sun_view_holds_the_room_and_does_not_swim() {
        let sun = Vec3::new(0.3, 0.9, 0.2).normalize();
        let eye = Vec3::new(10.2, 1.6, -4.3);
        let vp = view_from_above(eye, sun, 16.0, 2048, SUN_REACH_M, 24.0);
        let planes = frustum_planes(&vp);
        assert!(sphere_in(&planes, eye - Vec3::Y * 1.6, 0.1), "the floor under the eye");
        assert!(sphere_in(&planes, eye + sun * 40.0, 0.1), "a caster 40 m toward the sun");
        assert!(!sphere_in(&planes, eye + Vec3::X * 40.0, 1.0), "40 m to the side is outside");
        // A point fixed in the world lands on the same texel offset after a 3 mm step.
        let p = Vec3::new(11.0, 0.0, -5.0);
        let vp2 = view_from_above(eye + Vec3::new(0.003, 0.0, 0.002), sun, 16.0, 2048, SUN_REACH_M, 24.0);
        let texel = 2.0 / 2048.0;
        let frac = |m: Mat4| {
            let c = m * p.extend(1.0);
            ((c.x / texel).rem_euclid(1.0), (c.y / texel).rem_euclid(1.0))
        };
        let (a, b) = (frac(vp), frac(vp2));
        assert!((a.0 - b.0).abs() < 1e-2 && (a.1 - b.1).abs() < 1e-2, "texel phase moved: {a:?} -> {b:?}");
    }

    /// THE WIDE VIEW HOLDS WHAT STANDS ON A RING'S DECK AND LEAVES ITS ROOF OUT (2026-12-22): the deck
    /// itself 110 m round and along, where it has risen by its own curve, a tall house there, and the
    /// top of a way down; but not the roof's beams, whose share of the light is out of the sunline
    /// already, wherever the eye is.
    #[test]
    fn the_wide_view_holds_the_deck_and_not_the_roof() {
        let deck = super::super::ring_shade::RingShade { from_above: [0.0; 3], from_below: [0.0; 3], panes: [0.0; 3], key: 0.0, floor_radius_m: 2286.0, ends_m: [-100.0, 2500.0], along: 1.0, strip_half_m: 300.0, eye_m: 0.0, roof_m: 30.0, hall: [0.0; 4] };
        for eye_m in [1.7f32, 24.0, 60.0] {
            let d = super::super::ring_shade::RingShade { eye_m, ..deck };
            let eye = Vec3::new(3.0, 1.0, -2.0);
            let under = d.deck_under(eye, Vec3::Y);
            assert!((eye.y - under.y - eye_m).abs() < 1e-4);
            let planes = frustum_planes(&view_from_above(under, Vec3::Y, 128.0, 1024, d.view_top_m(), WIDE_BELOW_M));
            let round = |m: f32, up: f32| {
                let a = m / d.floor_radius_m;
                let r = d.floor_radius_m - up;
                under + Vec3::new(0.0, d.floor_radius_m - r * a.cos(), r * a.sin())
            };
            for (m, up) in [(0.0, 0.0), (110.0, 0.0), (-110.0, 20.0), (0.0, 25.0), (0.0, -5.0)] {
                assert!(sphere_in(&planes, round(m, up), 0.01), "eye {eye_m} m up: {up} m over the deck {m} m round");
                assert!(sphere_in(&planes, round(m, up) + Vec3::X * 110.0, 0.01), "and 110 m along");
            }
            assert!(!sphere_in(&planes, round(0.0, 30.0), 0.5), "eye {eye_m} m up: the roof's beams are over the view");
        }
    }

    /// The levels file is held to what the renderer can do, and a missing file still gives a level.
    #[test]
    fn levels_are_held_to_what_the_renderer_can_do() {
        let text = r#"{"levels":[
            {"id":"off"},
            {"id":"odd","lights":99,"atlas":3000,"face":700,"face_min":10,"sun_tile":9000,"sun_extent_m":500,"wide_tile":9000,"wide_extent_m":1,"taps":9},
            {"id":"odd","lights":1,"atlas":1024}
        ]}"#;
        let l = parse_levels(Some(text));
        assert_eq!(l.len(), 2);
        assert_eq!(l[0].atlas, 0);
        assert_eq!(l[0].lights, 0);
        let odd = &l[1];
        assert_eq!(odd.atlas, 4096);
        assert_eq!(odd.lights, 64);
        assert_eq!(odd.face, 1024);
        assert_eq!(odd.face_min, TILE_UNIT);
        assert_eq!(odd.sun_tile, 2048);
        assert_eq!(odd.sun_extent_m, 64.0);
        assert_eq!(odd.taps, 4);
        assert_eq!(parse_levels(None), vec![built_in_level()]);
        // The shipped file parses into Off, Simplified and Full, Full the default.
        let shipped = std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/data/gui/shadow_levels.json")).expect("the shipped levels");
        let s = parse_levels(Some(&shipped));
        let ids: Vec<&str> = s.iter().map(|l| l.id.as_str()).collect();
        assert_eq!(ids, ["off", "simplified", "full"]);
        assert!(s.iter().any(|l| l.id == DEFAULT_LEVEL));
    }

    /// The fast path draws one run per mesh across every view of a pass, its (caster, view) instances
    /// contiguous and in the order the instance buffer is written, counting on from what the pass
    /// before appended. SEEN RED 2026-11-11 with a run pushed for every pair (no merge): "left:
    /// [FastRun { mesh: 3, first: 2, count: 1 }, FastRun { mesh: 3, first: 3, count: 1 }, ...] right:
    /// [FastRun { mesh: 3, first: 2, count: 2 }, FastRun { mesh: 10, first: 4, count: 3 }]".
    #[test]
    fn the_fast_path_draws_one_run_per_mesh() {
        let mesh_of = |c: u32| match c {
            5 | 7 => 10,
            _ => 3,
        };
        let mut order = vec![(99, 0), (98, 0)];
        let runs = fast_runs(&[(5, 0), (2, 1), (7, 0), (3, 0), (5, 2)], mesh_of, &mut order);
        assert_eq!(runs, vec![FastRun { mesh: 3, first: 2, count: 2 }, FastRun { mesh: 10, first: 4, count: 3 }]);
        assert_eq!(order, vec![(99, 0), (98, 0), (3, 0), (2, 1), (5, 0), (7, 0), (5, 2)]);
        // Every pair appears once, inside its own mesh's run.
        for r in &runs {
            for &(c, _) in &order[r.first as usize..(r.first + r.count) as usize] {
                assert_eq!(mesh_of(c), r.mesh);
            }
        }
        assert!(fast_runs(&[], mesh_of, &mut order).is_empty());
    }

    /// The fast path's shader parses and validates the way the device will, with its entry. SEEN RED
    /// 2026-11-11 with the matrix array misspelt in the entry: "the fast path shader parses:
    /// ParseError { message: \"no definition in scope for identifier: `view_projs`\" ...".
    #[test]
    fn the_fast_path_shader_validates() {
        let module = wgpu::naga::front::wgsl::parse_str(FAST_WGSL).expect("the fast path shader parses");
        let mut v = wgpu::naga::valid::Validator::new(wgpu::naga::valid::ValidationFlags::all(), wgpu::naga::valid::Capabilities::all());
        v.validate(&module).expect("the fast path shader validates");
        let entries: Vec<&str> = module.entry_points.iter().map(|e| e.name.as_str()).collect();
        assert!(entries.contains(&"vs_shadow_instanced"), "vs_shadow_instanced missing from {entries:?}");
    }

    /// Only casters vs_main never moves and that need no alpha test take the fast path: the wind
    /// classes and the water shell displace their vertices there, a cutout's shape is its texture.
    #[test]
    fn only_still_opaque_surfaces_take_the_fast_path() {
        assert!(takes_fast_path(0.0, false));
        assert!(takes_fast_path(3.0, false));
        #[cfg(feature = "native")]
        {
            let model = super::super::model_materials::MATERIAL_TYPE_MODEL;
            assert!(takes_fast_path(model, super::super::shadow_cutout::type_casts_cutout_shadow(model)), "a model with its own surface is solid and still");
        }
        assert!(!takes_fast_path(0.0, true), "a cutout needs fs_shadow");
        assert!(!takes_fast_path(19.0, false), "type 19 sways in vs_main");
        assert!(!takes_fast_path(20.0, false), "vegetation sways");
        assert!(!takes_fast_path(16.0, false), "the water shell moves");
        assert!(!takes_fast_path(12.0, false), "terrain is not a scene caster's class");
    }

    /// THE SHADOW-CASTER CULL (shadows rung 1b): a caster is kept when its shadow can fall inside the
    /// camera's view and left out when every part of it, out to the light's reach, lies outside one
    /// of the view's planes. Seen red first (2026-11-12) with the far sphere left out of the test
    /// (only the caster itself checked against the view): "a caster behind the camera whose shadow
    /// falls in front of it is kept" failed.
    #[test]
    fn a_caster_is_drawn_only_when_its_shadow_can_reach_the_view() {
        // A camera at the origin looking down -z, 90 degrees wide, 0.1 to 100 m.
        let cam = frustum_planes(&(glam::camera::rh::proj::directx::perspective(90f32.to_radians(), 1.0, 0.1, 100.0) * glam::camera::rh::view::look_at_mat4(Vec3::ZERO, Vec3::NEG_Z, Vec3::Y)));
        let reach = 6.0;
        // In view: kept.
        assert!(shadow_reaches_view(&cam, Vec3::new(0.0, 2.0, -4.0), Vec3::new(0.0, 0.5, -4.0), 0.4, reach, 0.02), "a caster in view is kept");
        // Behind the camera, the light further behind: its shadow falls toward the view.
        assert!(shadow_reaches_view(&cam, Vec3::new(0.0, 0.5, 4.0), Vec3::new(0.0, 0.5, 1.0), 0.4, reach, 0.02), "a caster behind the camera whose shadow falls in front of it is kept");
        // Behind the camera, the light in front of it: its shadow falls further behind, out of view.
        assert!(!shadow_reaches_view(&cam, Vec3::new(0.0, 0.5, -1.0), Vec3::new(0.0, 0.5, 2.0), 0.4, reach, 0.02), "a caster whose shadow falls behind the camera is left out");
        // Off to the side, the light beside it, its shadow going further out: out of view.
        assert!(!shadow_reaches_view(&cam, Vec3::new(8.0, 0.5, -3.0), Vec3::new(10.0, 0.5, -3.0), 0.4, reach, 0.02), "a caster whose shadow falls out to the side is left out");
        // The light inside the caster, and an unbounded caster: always kept.
        assert!(shadow_reaches_view(&cam, Vec3::new(0.0, 0.5, 5.0), Vec3::new(0.0, 0.5, 5.1), 0.4, reach, 0.02), "a caster around the light is kept");
        assert!(shadow_reaches_view(&cam, Vec3::new(0.0, 0.5, 5.0), Vec3::new(0.0, 0.5, 9.0), f32::INFINITY, reach, 0.02), "an unbounded caster is kept");
    }

}

#[cfg(all(test, feature = "native"))]
#[path = "soft_shadows_tests.rs"]
mod soft_shadows_tests;
