// pbr_simple.wgsl — Cook-Torrance GGX PBR shader with procedural materials.
//
// Bind groups:
//   Group 0: Camera (view_proj, view_pos)
//   Group 1: Object (model, normal_matrix) — dynamic offset
//   Group 2: Material (base_color, params: metallic/roughness/material_type)
//   Group 3: Albedo texture + sampler (v0.811, per-pixel planet imagery).
//            Every pipeline sharing this shader binds SOMETHING here: draws
//            without real imagery get a 1x1 white fallback, so only material
//            type 12 with params.w > 0.5 ever actually samples it.

struct CameraUniforms {
    view_proj: mat4x4<f32>,
    view_pos: vec4<f32>,
    // Point lights: xyz = position, w = intensity. Up to 8 lights.
    light0: vec4<f32>,
    light1: vec4<f32>,
    light2: vec4<f32>,
    light3: vec4<f32>,
    light4: vec4<f32>,
    light5: vec4<f32>,
    light6: vec4<f32>,
    light7: vec4<f32>,
    // xyz = color for each light, w = radius
    light0_color: vec4<f32>,
    light1_color: vec4<f32>,
    light2_color: vec4<f32>,
    light3_color: vec4<f32>,
    light4_color: vec4<f32>,
    light5_color: vec4<f32>,
    light6_color: vec4<f32>,
    light7_color: vec4<f32>,
    // Spot cone aim (v0.639): xyz = aim direction (light-to-fragment sense), w = cos(outer
    // cone half-angle). w == -1.0 is the Point/Bar sentinel -- no cone, skipped entirely.
    light0_spot: vec4<f32>,
    light1_spot: vec4<f32>,
    light2_spot: vec4<f32>,
    light3_spot: vec4<f32>,
    light4_spot: vec4<f32>,
    light5_spot: vec4<f32>,
    light6_spot: vec4<f32>,
    light7_spot: vec4<f32>,
    // Spot cone inner angle: x = cos(inner cone half-angle), yzw unused.
    light0_cone_inner: vec4<f32>,
    light1_cone_inner: vec4<f32>,
    light2_cone_inner: vec4<f32>,
    light3_cone_inner: vec4<f32>,
    light4_cone_inner: vec4<f32>,
    light5_cone_inner: vec4<f32>,
    light6_cone_inner: vec4<f32>,
    light7_cone_inner: vec4<f32>,
    // x = number of active point lights
    light_count: vec4<f32>,
    // The LEADING light: xyz = direction (toward it), w = intensity. The Sun, or by night the Moon
    // (key_lights::leading_moon; 08-sky-light.wgsl says who must ask for the Sun itself).
    sun_direction: vec4<f32>,
    // Its color through the air: rgb, w = the clouds' clock
    sun_color: vec4<f32>,
    // The Sun itself: xyz = direction (toward it), w = 1 while the Moon leads
    true_sun: vec4<f32>,
    // The Moon's light above the air while it leads: rgb; w = the sea's state
    moonlight: vec4<f32>,
    // Ocean disaster events (ABYSSAL adoption rung 2, v0.1239). Rows 0..10 =
    // 4 vortices / 2x2 solitons / rogue a+b / hurricane (see the CPU twin's
    // layout doc, src/terrain/ocean_events.rs::to_uniform_vec4s); row 11 =
    // event tangent-frame anchor in planet-model meters, w = active flag;
    // rows 12/13 = east/north basis (12.w reserved for the swirl clock).
    // Appended at the struct TAIL so every byte-offset pad poke stays valid.
    ocean_event: array<vec4<f32>, 14>,
    // TEMPORAL ANTI-ALIASING (renderer/taa.rs, 2026-11-13), at the tail like the ocean rows:
    // last frame's UNJITTERED view-projection, re-expressed in this frame's render space (the
    // floating origin), for the motion target; `view_proj` above is unjittered too.
    prev_view_proj: mat4x4<f32>,
    // xy = this frame's jitter in NDC (vs_main adds xy * clip.w after the view-projection),
    // z = 2 while temporal anti-aliasing runs, 1 while motion is only written for motion blur (the
    // main view before the resolve; 0 in the shadow passes, the off-screen views and after the
    // resolve), w = the animation clock LAST frame (the wind and the waves at the previous time).
    taa: vec4<f32>,
    // HASHED ALPHA (renderer roadmap rung 1b, renderer/hashed_alpha.rs): x = the jitter phase (0 to
    // 7), y = 1 while hashed alpha replaces the hard cutouts and the hair's blended fringe (the
    // main view's colour passes under Temporal; 0 in the shadow passes and the off-screen views),
    // z = how much finer than the pixels it is drawn in the world is shown (render_scale.rs; 0 at Native),
    // w = 1 while the reflections pass follows this one (renderer/reflect.rs): the main view with
    // Reflections on, under every Anti-aliasing choice.
    taa_hash: vec4<f32>,
    // THE SUNLINE (ship generator rung 3, 2026-12-19; renderer/camera.rs `ring_light`): row 0 = the
    // point of a ring's axis nearest the camera (render frame), w = 1 while the camera is inside a
    // ring of the world ship; row 1 = the axis's direction, w = 1 while the shadow views look along the
    // ring's light and not the Sun's. 80-fragment-shared.wgsl `ring_up`.
    ring_light: array<vec4<f32>, 2>,
    // THE LAMPS' REACH (2026-12-22; renderer/light.rs `reach_rows`): one box round every scene
    // light's range, row 0 = its centre, w = 1 while it holds, row 1 = its half size. A fragment
    // outside it leaves the light loop out (80-fragment-shared.wgsl `frag_tail`).
    lamp_reach: array<vec4<f32>, 2>,
    // THE LIGHT IN THE SHADE ON A RING'S DECK (ship generator rung 3f, 2026-12-22;
    // renderer/ring_shade.rs): row 0 = the light from overhead, w = the deck's radius from the axis
    // (0 outside every ring); row 1 = the light from the ground, w = how much of row 0 the roof's panes
    // send, 8 bits a colour (`ring_sky`); row 2 xy = the ring's ends along
    // the axis from ring_light's point, z = how much of the strip's light goes out along the ship, w = its
    // half width. 80-fragment-shared.wgsl `ring_env`, `ring_along`.
    ring_shade: array<vec4<f32>, 4>,
    // THE STREETS' LAMPS ON A RING (ship generator rung 3g, 2026-12-23): the light, w = its reach (0 by
    // day and off the ring); straight down at the camera, w = the lamps' height; then where the lines of
    // lamps lie from the camera. 87-street-lamps.wgsl reads them.
    street_lamps: array<vec4<f32>, 8>,
    // THE ROOF'S FRAME FROM AFAR (ship generator rung 3h, 2026-12-22; engine/zone_view.rs `ship_lines`):
    // row 0 = the point of the world ship's axis nearest the camera, w = how far a round bar is drawn
    // as itself for each metre of its width (0: no ship); row 1 = the axis's direction, w = the deep
    // arches round a ring (0: none); row 2 = straight down from the axis, w = the first arch's turn from
    // there; row 3 = an arch's width, depth and gap off the glass, w = as row 0's for the arches. Row 4 = the
    // second ring: how far along the axis from row 0's point it begins, and how far round it has turned past the first.
    // 90-fragment-main.wgsl `ship_frame_at`.
    ship_lines: array<vec4<f32>, 5>,
    // THE EXPOSURE (2026-12-22, renderer/exposure.rs): x = what this frame's light is multiplied by
    // before it is written, y = one over it (a colour chosen for the screen times this lands as it
    // was chosen), z = the light a glowing material of strength 1 gives, w = the most a white surface in
    // full sun is shown at (0: no such limit).
    exposure: vec4<f32>,
    // WET GROUND AND SNOW on a planet (2026-12-22; 84-ground-cover.wgsl): how wet, how full the hollows,
    // the snow's depth in metres, how hard it rains; the eye in the planet's frame, every 64 m the same (w
    // = 1 where there is any of it); the turn from here into that frame, a quaternion.
    ground_cover: vec4<f32>,
    cover_place: vec4<f32>,
    cover_turn: vec4<f32>,
    // RAISED SURFACES (2026-12-23, renderer/surface_relief.rs; 89-surface-relief.wgsl): the steps down, the
    // least of them, the reach in metres, the steps of the shade; then how deep each ground material goes.
    relief: array<vec4<f32>, 3>,
    // CLEAR WATER (2026-12-23, renderer/clear_water.rs; 92-clear-water.wgsl): straight up at the camera and how
    // high the eye is over the calm sea, metres; then how strong the net of light on the bottom is, the steps of
    // the mirrored ray, 1 while there is a sea.
    sea: vec4<f32>,
    sea_more: vec4<f32>,
    // THE SEA'S WAVES (2026-12-23, renderer/sea_waves.rs; 94-sea-waves.wgsl): the eye's place in each of the four squares
    // of water, how many times it repeats in a metre and how many of its points lie in one; the sheet's two directions
    // in the planet's frame (w: 1 while there are waves to read; which half of the movement layers is this frame's);
    // how much of the sea's steepness is in waves of each length.
    waves: array<vec4<f32>, 8>,
    // WHOSE LIGHT A PLACE HAS near the world ship (2026-12-23, renderer/ring_shade.rs `RingLights`): row 0 = the key
    // light on the other side of a ring's glass from the camera, rgb and how strong (sun_color and sun_direction.w
    // are the camera's own side's); row 1 = what of the ship its own light is on: the deck's radius (0: no ring near),
    // from where to where along the axis from ring_light's point, the hull's radius. 80-fragment-shared.wgsl `ring_up`.
    ring_key: array<vec4<f32>, 2>,
    // LEAVES AND GRASS (2026-12-25, renderer/leaves.rs; 81-leaves.wgsl): what a green leaf passes on of the light behind it,
    // by colour, w = which of the three parts of their light are on; the roughness of a leaf's skin and of a blade's, what a
    // petal passes on.
    leaves: array<vec4<f32>, 2>,
    // THE LIGHT OF THE PLANET beside the ship (2026-12-25, renderer/planet_light.rs), for what stands outside its rings:
    // the way to it, w = the sine of half its width (0: none); its light over pi. 80-fragment-shared.wgsl `planet_shines_on`.
    planet_light: array<vec4<f32>, 2>,
};

struct ObjectUniforms {
    model: mat4x4<f32>,
    normal_matrix: mat4x4<f32>,
    // Last frame's model matrix in this frame's render space (the motion target, renderer/taa.rs).
    prev_model: mat4x4<f32>,
    // Up to the 256 bytes from one thing's numbers to the next one's.
    rest: mat4x4<f32>,
};
// How many things' numbers are bound at once (pipeline::OBJECT_ROWS).
const OBJECT_ROWS: u32 = 64u;

struct MaterialUniforms {
    base_color: vec4<f32>,
    // x = metallic, y = roughness, z = material_type, w = emissive_strength
    params: vec4<f32>,
    // Second per-material data vector (clouds depth increment). Semantics
    // per material type; today only the cloud shell (type 15): x = slab
    // BASE as a planet-radius multiple, y = slab TOP, z = planet radius in
    // KM, w = 1 when the dev coverage pin is active (cloud_weather ignores
    // the live MODIS placement). Zero everywhere else - treat 0 as "absent".
    params2: vec4<f32>,
    // How it takes light past its colour and gloss: skin, cloth, a clear coat, an eye (renderer/surface_finishes.rs
    // `Packed`, read by 88-surface-finishes.wgsl and 88-skin-relief.wgsl alone). finish[0].x says which; 0 = none.
    finish: array<vec4<f32>, 24>,
    // How raised it is (renderer/surface_relief.rs, 89-surface-relief.wgsl), metres: a joint's depth, an edge's
    // width, how unevenly the plates lie, the grain's height. Then how fine it is up close: how wide its hard edges
    // are rounded, its widest bumps' height and width, how high each next size is; how worn their tops are, how much
    // lighter, how much glossier. Then what time has left on it, 0 to 1 (91-lived-in.wgsl): moss, lichen, splashed
    // soil, streaks; worn paint, dust, and the colour under the paint as one 24-bit sRGB number.
    relief: array<vec4<f32>, 5>,
};

// One scene light in the UNCAPPED storage-buffer list (v0.782). Packing
// matches light::gpu_packed_with_slabs: pos_intensity = [pos.xyz, intensity],
// color_range = [rgb, range], spot = [aim.xyz, cos_outer (-1 = no cone)],
// cone_inner = [cos_inner, first slab row, slab row count, its one layer's
// plane height] (the light's run of floor slabs, ship homes increment 7; 0
// rows for a light no floor is near; slab_blocks_light in 85-room-gi.wgsl).
// The light0..7 fields above are legacy (unused, kept so no uniform byte
// offset shifts); camera.light_count.x bounds the loop over this buffer.
struct GpuLight {
    pos_intensity: vec4<f32>,
    color_range: vec4<f32>,
    spot: vec4<f32>,
    cone_inner: vec4<f32>,
};

@group(0) @binding(0) var<uniform> camera: CameraUniforms;
@group(0) @binding(1) var<storage, read> scene_lights: array<GpuLight>;
// Light-tile lists (clustering L1b): per-screen-tile counts + indices into
// scene_lights, from renderer/light_tiles.rs. Active when shadow_u.params2.z
// (the tile pixel width) is non-zero; zero = the classic full loop.
@group(0) @binding(2) var<storage, read> tile_counts: array<u32>;
@group(0) @binding(3) var<storage, read> tile_indices: array<u32>;

// ENVIRONMENT REGIONS (v0.1329). Positioned, sized environmental effects -
// storms, fog banks, fires - that every consumer reads the same way, instead of
// each one scavenging a spare lane in a uniform. Same uncapped-storage shape
// v0.782 gave scene lights at binding 1. See src/renderer/env_regions.rs for the
// CPU twin, which MUST stay in lockstep with env_region_influence below, and
// docs/design/environment-fields.md for why this exists.
//
// THE RULE: a region sits on the WORLD. Its weight at a point is a function of
// that point and never of the camera. BUG-080 was a weather term faded by camera
// altitude, which made the sky change as you descended.
struct EnvRegion {
    // xyz = unit direction from the body centre to the ground point, in the
    //       body frame (planet-fixed). w = great-circle angular radius, radians.
    dir_radius: vec4<f32>,
    // x = kind (0 = empty slot), y = intensity 0..1, z = edge softness 0..1,
    // w = altitude band, interpreted per kind.
    kind_shape: vec4<f32>,
    // Per-kind payload. Storm clouds use x = coverage floor, y = placement weight.
    params: vec4<f32>,
};
@group(0) @binding(4) var<storage, read> env_regions: array<EnvRegion>;

// ROOM GI, RUNG 1 (2026-09-27, docs/design/room-gi.md): each room's DDGI
// irradiance probes. The atlas holds every probe's 8x8 octahedral irradiance
// tile and 16x16 depth-moment tile; the room table (GiRooms, declared with the
// sampling code in 85-room-gi.wgsl) holds each room's box, lattice and place in
// the atlas. Written only by the probe update's compute pass
// (renderer/room_probes_gpu.rs); read by frag_tail behind HAS_ROOM_GI.
@group(0) @binding(5) var room_gi_atlas: texture_2d<f32>;
@group(0) @binding(6) var room_gi_samp: sampler;
@group(0) @binding(7) var<storage, read> room_gi: GiRooms;

// THE SHADOW ATLAS (2026-11-10, docs/design/local-light-shadows.md): one depth
// atlas a frame holding the shadowed room lights' cube faces and spot views and
// the near sun view (renderer/local_shadows.rs, drawn before the celestial
// pass), a comparison sampler, and the table. The table is vec4 rows: row 0 =
// (lights the lookup covers, first view row, near sun view + 1 or 0, taps), row 1 =
// (the view straight down + 1 or 0, the first of the sky's views + 1 or 0, how many,
// how far each looks round: 83-open-sky.wgsl), the view over the whole ship (09-ship-shade.wgsl), then the lookup four lights a row (kind * SHADOW_KIND_STRIDE + first view + 1, 0 =
// unshadowed), then SHADOW_VIEW_ROWS rows per view (the view-projection's four
// columns, the tile (u0, v0, side, filter radius) in atlas uv, and (the light's
// position or the direction toward it, the world texel per metre of depth or
// negated and flat for an orthographic view), and (the light's shadow reach, 0 for
// an orthographic view; 1 with glass or film in it; the view that carries the near
// sun view's shadows on + 1, or 0; the wide view's: the row the squares of ground
// round the eye start at, or 0; an orthographic view's depth in metres)), then those
// squares (`ring_ground`, 80-fragment-shared.wgsl). CPU twin and lockstep test:
// local_shadows::pack_table, table_constants_match_the_shader.
// The atlas's second layer holds the small maps kept for every near lamp (2026-12-23,
// renderer/kept_lamps.rs); each has two rows of the table, counted back from the first view's.
@group(0) @binding(8) var shadow_atlas: texture_depth_2d_array;
@group(0) @binding(9) var shadow_atlas_samp: sampler_comparison;
@group(0) @binding(10) var<storage, read> shadow_table: array<vec4<f32>>;
// THE TRANSMITTANCE ATLAS (2026-11-13, renderer/shadow_transmit.rs): the same
// views at half the texels, Rgba16Float, where glass and frosted film write how
// much of the light gets through them (rgb, the sheets in front multiplied) and
// how far from the light the nearest sheet is (a: metres from a lamp, or along
// the sunlight for the near sun view). A view's row 6 y is 1 when a sheet was
// drawn into it; no other view reads this. Read with textureLoad (no sampler).
@group(0) @binding(11) var shadow_transmit: texture_2d<f32>;
// The colour of the light the last shadow lookup let through, its brightest
// channel 1 (the lookup's returned visibility carries how much): set by
// shadow_atlas_view, and back to white at the start of every lookup, so the
// light loop and the sun term can tint their light by what a sheet passed.
var<private> g_shadow_tint: vec3<f32> = vec3<f32>(1.0);
// For the soft shadows (shadow_soft below), set by frag_prologue: the way the surface itself faces, without the
// grain a texture gives it, and the turn (its cosine and sine) of this pixel's filter while temporal
// anti-aliasing runs (0 without: a turn of its own on every pixel is grain unless frames are put together).
var<private> g_face_n: vec3<f32> = vec3<f32>(0.0);
var<private> g_soft_turn: vec2<f32> = vec2<f32>(0.0);
// THE BLUR BEHIND A FROSTED FILM (2026-11-13, renderer/film_blur.rs): the
// colour pyramid of the scene behind the films (half the render's size at its
// base, halving per level; layer 0 the covered scene times its coverage with
// the coverage in alpha, layer 1's base the view depth behind: film_blur.wgsl),
// and its sampler (linear between texels and levels). Read only by a film's
// near faces in the see-through pass's NEAR mode (film_frost,
// 90-fragment-main.wgsl).
@group(0) @binding(12) var film_behind: texture_2d_array<f32>;
@group(0) @binding(13) var film_behind_samp: sampler;
const SHADOW_VIEW_ROWS: u32 = 7u;
const SHADOW_HEAD_ROWS: u32 = 3u;
const SHADOW_KIND_STRIDE: u32 = 4096u;
const SHADOW_KIND_CUBE: u32 = 1u;
const SHADOW_KIND_KEPT: u32 = 3u;
// The nearest a lamp's map sees, metres (local_shadows::NEAR_M).
const SHADOW_NEAR_M: f32 = 0.05;

// Influence of ONE region at the ground point under sample_dir (expected unit).
// The CPU twin is EnvRegion::influence; the contract both owe is pinned by
// env_influence_matches_the_shader_contract in src/renderer/env_regions.rs:
// full strength at the centre, zero outside the radius, smooth in between.
fn env_region_influence(r: EnvRegion, sample_dir: vec3<f32>) -> f32 {
    let kind = r.kind_shape.x;
    let intensity = r.kind_shape.y;
    let radius = r.dir_radius.w;
    if (kind < 0.5 || intensity <= 0.0 || radius <= 0.0) {
        return 0.0;
    }
    // clamp before acos: a dot of two unit vectors can land a hair outside
    // [-1,1] in f32 and turn the whole term into NaN, which would then
    // propagate silently into a coverage value.
    let angle = acos(clamp(dot(r.dir_radius.xyz, sample_dir), -1.0, 1.0));
    let soft = clamp(r.kind_shape.z, 0.0, 1.0);
    let inner = radius * (1.0 - soft);
    if (angle <= inner) {
        return intensity;
    }
    if (angle >= radius) {
        return 0.0;
    }
    // The two returns above already exclude inner == radius, so this divisor
    // cannot be zero.
    let t = (angle - inner) / (radius - inner);
    return intensity * (1.0 - (t * t * (3.0 - 2.0 * t)));
}

// Total influence of one KIND at a point: summed (two storms are worse than
// one, which is what weather does) then clamped so a pile-up cannot drive a
// consumer past its own range. Mirrors env_regions::influence_of_kind.
fn env_influence_of_kind(kind: f32, sample_dir: vec3<f32>) -> f32 {
    var total = 0.0;
    let n = arrayLength(&env_regions);
    for (var i = 0u; i < n; i = i + 1u) {
        let r = env_regions[i];
        if (abs(r.kind_shape.x - kind) < 0.5) {
            total = total + env_region_influence(r, sample_dir);
        }
    }
    return clamp(total, 0.0, 1.0);
}

// ENVIRONMENT LAYER 1 (2026-09-27): each world's analytic climate. The air
// temperature, air pressure and prevailing wind at any point, a pure function
// of the point (unit direction from the body centre in the BODY frame, metres
// of altitude, the share of land around it) and of the year fraction. Layer 2
// (the regions above) places weather ON this; it never replaces it.
//
// TWINS: the CPU copy, in f64, is src/systems/env_layer1.rs, and each world's
// numbers are a row in data/environment/climate.ron (EnvClimate is that row,
// packed by ClimateRow::pack_gpu). They are held together by
// env_layer1::tests::wgsl_twin_matches_the_cpu_model, which RUNS the functions
// below on the CPU (naga IR) over a grid of places, altitudes and dates and
// compares the answers, and by a layout check that builds this struct from the
// Rust pack using this struct's own member offsets. Change one twin, change
// both.
//
// NO GPU CALLER YET. The first should be cloud advection: env_l1_wind_body at
// the ray's ground point, evaluated ONCE per ray and carried into the march
// (the region-mask trap in docs/design/environment-fields.md applies exactly),
// with EnvClimate reaching the shader as one uniform the consumer adds. The
// struct holds no array read with a RUN-TIME index: the wind is a sine series
// whose four vec4 per coefficient set are read with constant indices, so
// nothing lands in per-invocation private memory (the H1 cost in
// docs/design/frame-cost-arc.md). f32 discipline: every input is small; no
// planet radius is multiplied into anything here.
struct EnvClimate {
    // x = annual-mean sea-level temperature C, y = P2 (Legendre) coefficient C,
    // z = year fraction of the northern winter solstice, w = unused.
    temp: vec4<f32>,
    // Seasonal (cos, sin) coefficients, C per unit sin(latitude):
    // xy = north over sea, zw = north over land.
    season_north: vec4<f32>,
    // xy = south over sea, zw = south over land.
    season_south: vec4<f32>,
    // x = datum pressure kPa, y = g M / R (K per m), z = geopotential radius m,
    // w = altitude of the lapse break m.
    air_column: vec4<f32>,
    // x = lapse below the break K/m, y = lapse above it K/m, zw unused.
    lapse: vec4<f32>,
    // Prevailing wind as a sine series in colatitude, terms 1..16 in four vec4:
    // u toward east, v toward north; the annual mean, then the first annual
    // harmonic's cos and sin parts.
    u_mean: array<vec4<f32>, 4>,
    u_cos: array<vec4<f32>, 4>,
    u_sin: array<vec4<f32>, 4>,
    v_mean: array<vec4<f32>, 4>,
    v_cos: array<vec4<f32>, 4>,
    v_sin: array<vec4<f32>, 4>,
};

// 2 pi times the years since the northern winter solstice.
fn env_l1_season_angle(c: EnvClimate, year_fraction: f32) -> f32 {
    return 6.2831855 * fract(year_fraction - c.temp.z);
}

// Sea-level air temperature, C. sin_lat is the direction's y (bodies spin
// about +Y); land is the share of land around the place, 0 open sea to 1 deep
// inland. North, Cahalan and Coakley's form: a P2 profile plus a seasonal term
// proportional to sin(latitude), so it is exactly zero at the equator and the
// two hemispheres' coefficient pairs meet there without a seam.
fn env_l1_sea_level_temp_c(c: EnvClimate, sin_lat: f32, land: f32, year_fraction: f32) -> f32 {
    let x = clamp(sin_lat, -1.0, 1.0);
    let l = clamp(land, 0.0, 1.0);
    let pairs = select(c.season_south, c.season_north, x >= 0.0);
    let ab = mix(pairs.xy, pairs.zw, l);
    let ang = env_l1_season_angle(c, year_fraction);
    let p2 = 1.5 * x * x - 0.5;
    return c.temp.x + c.temp.y * p2 + x * (ab.x * cos(ang) + ab.y * sin(ang));
}

// The air column: (temperature K, pressure kPa) at geometric altitude alt_m for
// a column whose sea-level temperature is t_sea_level_k. The 1976 US Standard
// Atmosphere's two lowest layers, generalised so another world is a data row.
fn env_l1_column(c: EnvClimate, t_sea_level_k: f32, alt_m: f32) -> vec2<f32> {
    let h = alt_m / (1.0 + alt_m / c.air_column.z);
    let k = c.air_column.y;
    let hb = c.air_column.w;
    let l1 = c.lapse.x;
    let l2 = c.lapse.y;
    let ts = max(t_sea_level_k, 1.0);
    let hl = min(h, hb);
    let t1 = max(ts - l1 * hl, 1.0);
    var p1: f32;
    if (abs(l1) > 1e-9) {
        p1 = c.air_column.x * pow(t1 / ts, k / l1);
    } else {
        p1 = c.air_column.x * exp(-k * hl / ts);
    }
    if (h <= hb) {
        return vec2<f32>(t1, p1);
    }
    let hu = h - hb;
    let t2 = max(t1 - l2 * hu, 1.0);
    var p2: f32;
    if (abs(l2) > 1e-9) {
        p2 = p1 * pow(t2 / t1, k / l2);
    } else {
        p2 = p1 * exp(-k * hu / t1);
    }
    return vec2<f32>(t2, p2);
}

// Air (temperature C, pressure kPa) at a place and time.
fn env_l1_air(c: EnvClimate, dir: vec3<f32>, alt_m: f32, land: f32, year_fraction: f32) -> vec2<f32> {
    let ts = env_l1_sea_level_temp_c(c, dir.y, land, year_fraction) + 273.15;
    let tp = env_l1_column(c, ts, alt_m);
    return vec2<f32>(tp.x - 273.15, tp.y);
}

// sin(n theta), n = 1..16, theta the colatitude, from sin(latitude) alone:
// cos(theta) = sin_lat, then sin((n+1)t) = 2 cos(t) sin(nt) - sin((n-1)t). No
// trigonometry, and the CPU twin runs the identical recurrence.
struct EnvSineBasis {
    b0: vec4<f32>,
    b1: vec4<f32>,
    b2: vec4<f32>,
    b3: vec4<f32>,
};
fn env_l1_sine_basis(sin_lat: f32) -> EnvSineBasis {
    let y = clamp(sin_lat, -1.0, 1.0);
    let c2 = 2.0 * y;
    let s1 = sqrt(max(1.0 - y * y, 0.0));
    let s2 = c2 * s1;
    let s3 = c2 * s2 - s1;
    let s4 = c2 * s3 - s2;
    let s5 = c2 * s4 - s3;
    let s6 = c2 * s5 - s4;
    let s7 = c2 * s6 - s5;
    let s8 = c2 * s7 - s6;
    let s9 = c2 * s8 - s7;
    let s10 = c2 * s9 - s8;
    let s11 = c2 * s10 - s9;
    let s12 = c2 * s11 - s10;
    let s13 = c2 * s12 - s11;
    let s14 = c2 * s13 - s12;
    let s15 = c2 * s14 - s13;
    let s16 = c2 * s15 - s14;
    return EnvSineBasis(
        vec4<f32>(s1, s2, s3, s4),
        vec4<f32>(s5, s6, s7, s8),
        vec4<f32>(s9, s10, s11, s12),
        vec4<f32>(s13, s14, s15, s16),
    );
}

// One coefficient set of the series. Constant indices only (see above).
fn env_l1_series(b: EnvSineBasis, m: array<vec4<f32>, 4>) -> f32 {
    return dot(b.b0, m[0]) + dot(b.b1, m[1]) + dot(b.b2, m[2]) + dot(b.b3, m[3]);
}

// Prevailing wind (toward east, toward north), m/s, at unit direction dir.
fn env_l1_wind_en(c: EnvClimate, dir: vec3<f32>, year_fraction: f32) -> vec2<f32> {
    let b = env_l1_sine_basis(dir.y);
    let ang = env_l1_season_angle(c, year_fraction);
    let ca = cos(ang);
    let sa = sin(ang);
    let u = env_l1_series(b, c.u_mean) + env_l1_series(b, c.u_cos) * ca + env_l1_series(b, c.u_sin) * sa;
    let v = env_l1_series(b, c.v_mean) + env_l1_series(b, c.v_cos) * ca + env_l1_series(b, c.v_sin) * sa;
    return vec2<f32>(u, v);
}

// The prevailing wind as a body-frame vector tangent to the surface at dir,
// m/s: what an advecting consumer wants. East is the direction of increasing
// longitude (terrain::planet_heightmap::latlon_to_dir's handedness); at a pole
// east does not exist and the series is zero there anyway.
fn env_l1_wind_body(c: EnvClimate, dir: vec3<f32>, year_fraction: f32) -> vec3<f32> {
    let e = vec3<f32>(dir.z, 0.0, -dir.x);
    let len = length(e);
    if (len < 1e-6) {
        return vec3<f32>(0.0);
    }
    let east = e / len;
    let north = cross(dir, east);
    let en = env_l1_wind_en(c, dir, year_fraction);
    return east * en.x + north * en.y;
}

const TILE_COLS: u32 = 16u;
const TILE_ROWS: u32 = 9u;
const TILE_CAP: u32 = 64u;
// BEGIN OBJECT-SOURCE. Everything between these markers is the CLASSIC
// object plumbing (one uniform slot per thing, dynamic offset).
// The terrain-batch pipeline compiles a SECOND module where
// shader_loader::batched_variant_of() replaces this whole block with a
// version that rebuilds the model matrix from the per-INSTANCE vertex
// attribute (inst_pos_fade, vertex buffer slot 1) plus one shared batch
// uniform -- that is how 12k patch draws share one bind group with zero
// per-draw rebinds, and it works for BOTH direct draws (i..i+1 ranges)
// and multi_draw_indexed_indirect, because instance-rate ATTRIBUTE fetch
// respects first_instance everywhere (unlike the instance_index builtin,
// which this DX12 adapter reports broken for indirect draws). Shared code
// must therefore NEVER touch `objects` directly: go through obj_model() /
// obj_normal_matrix() / obj_lod_fade(), which both variants define.
// g_inst_data is set at the top of vs_main (the attribute) and of every
// fragment entry (flat varying, in frag_prologue and in fs_shadow) so the
// accessors work identically in both stages; the
// classic variant ignores it (classic draws bind a 16-byte zero dummy at
// slot 1).
// OBJECT_ROWS slots are bound at once, from the dynamic offset on, and a draw's instance says which of them is its own: none said, the
// first, as where every draw has an offset to itself. So the scene's things need no binding each, and those that are alike and lie one
// after another are one draw (renderer/scene_share.rs, 2027-01-01).
@group(1) @binding(0) var<uniform> objects: array<ObjectUniforms, OBJECT_ROWS>;
var<private> g_inst_data: vec4<f32> = vec4<f32>(0.0);
var<private> g_row: u32 = 0u;
// The row as a vertex's or a fragment's own numbers carry it: below nought, where a copy or a tuft has what is its own.
fn row_told(x: f32) { g_row = select(0u, u32(0.5 - x), x < -0.5); }
fn obj_model() -> mat4x4<f32> { return objects[g_row].model; }
fn obj_normal_matrix() -> mat4x4<f32> { return objects[g_row].normal_matrix; }
fn obj_prev_model() -> mat4x4<f32> { return objects[g_row].prev_model; }
// (A copy of a mesh drawn many times, renderer/copies.rs, rides an object slot whose fade is 0 and
// brings its own; every other draw's per-instance fade is the zero dummy's.)
fn obj_lod_fade() -> f32 { return objects[g_row].model[0].w + g_inst_data.w; }
// One number the mesh tells its draws (mesh::Mesh::told): how a patch of the sea meets its neighbours.
fn obj_told() -> f32 { return objects[g_row].model[1].w; }
// END OBJECT-SOURCE
@group(2) @binding(0) var<uniform> material: MaterialUniforms;
// Per-pixel planet albedo imagery (v0.811): an equirectangular sRGB texture
// (sampling returns LINEAR automatically) with the orbital-look grading
// already baked in at upload time (terrain::planet_surface::
// bake_albedo_rgba). Non-planet draws bind a 1x1 white fallback and never
// sample it (the type-12 params.w flag gates the lookup), so this group is
// harmless to every other material type.
@group(3) @binding(0) var albedo_texture: texture_2d<f32>;
@group(3) @binding(1) var albedo_sampler: sampler;
// Tiling 3D cloud-noise volumes (clouds increment 3, material type 15 High
// quality). Generated procedurally at startup (renderer::cloud_noise) and
// shared engine-wide: SHAPE = 128^3 Perlin-Worley (R) + inverted-Worley
// octaves (GBA); DETAIL = 64^3 inverted-Worley octaves (RGB). The sampler
// repeats on all axes -- the volumes tile seamlessly by construction. Only
// the type-15 High path ever samples these; every other draw binds them
// inertly (same pattern as the albedo texture above).
@group(3) @binding(2) var cloud_shape_tex: texture_3d<f32>;
@group(3) @binding(3) var cloud_detail_tex: texture_3d<f32>;
@group(3) @binding(4) var cloud_tile_sampler: sampler;
// The made clouds (renderer/cloud_bodies.rs): how deep each place lies in its cloud, and its water; 41-cloud-bodies.wgsl reads it.
@group(3) @binding(12) var cloud_bodies_tex: texture_3d<f32>;
// Live weather map (v0.874): equirect RG8 from NASA GIBS MODIS cloud
// fraction. R = real cloud fraction 0..1, G = validity (0 = no data ->
// pure procedural coverage). Zero-filled until the fetcher delivers, so
// the procedural sky is always the fallback with no mode flag needed.
@group(3) @binding(5) var weather_map: texture_2d<f32>;
// Sun shadow map (v0.899): a 4096^2 near-field ortho depth map rendered
// from the sun each frame (renderer::render_celestial_onto), covering
// ~1.5 km around the camera. Terrain, vegetation cards, and celestial
// geometry all cast; every lit fragment (terrain AND interior) receives.
@group(3) @binding(6) var shadow_map: texture_depth_2d;
@group(3) @binding(7) var shadow_samp: sampler_comparison;
struct ShadowUniforms {
    light_vp: mat4x4<f32>,
    // x = enable, y = shadow strength (0..1), z = 1/map size,
    // w = tree-card HIDE radius (cards yield to 3D models inside it).
    params: vec4<f32>,
    // v0.924 vegetation LOD: x = tree-card FAR cutoff (m) - the silhouette
    // stage's outer distance, the "Tree silhouette distance" Settings
    // slider. yzw reserved for the grass/shrub ladder stages.
    params2: vec4<f32>,
    // THE CLOUDS' SHADE (2026-12-22; 08-sky-light.wgsl, renderer/cloud_shade.rs): row 0 = straight up
    // at the camera, w = 1 while this frame's map of it is drawn; row 1 = across the map from there;
    // row 2 = the planet's centre, w = how far out from it the clouds begin, metres.
    clouds: array<vec4<f32>, 3>,
    // A FLASH OF LIGHTNING (2026-12-23; 08-sky-light.wgsl, renderer/lightning.rs): where its light comes from, and w =
    // how much, over pi, on a place facing it a metre off; 0 without one.
    flash: vec4<f32>,
};
@group(3) @binding(8) var<uniform> shadow_u: ShadowUniforms;
// Ground PBR texture array (v0.907): the ambientCG CC0 material sets that
// give terrain REAL close-range surface texture. Layers 0..3 = color
// (grass, dirt, rock, sand) already converted to LINEAR bytes on load;
// layers 4..7 = the matching OpenGL tangent-space normal maps. ground_samp
// wraps (tiling) with 4x anisotropy; the albedo sampler clamps, hence the
// separate binding. A build without the asset pack gets neutral 1x1 layers
// that render identically to the pre-texture look.
@group(3) @binding(9) var ground_tex: texture_2d_array<f32>;
@group(3) @binding(10) var ground_samp: sampler;
// The far homes seen from above (ship generator rung 3b, 2026-12-22): three layers a garden, its
// colour (square-rooted, with the share of sky each spot sees), its surface (normal x and z,
// roughness) and its own lamps' light (square-rooted, rung 3d). Carried by the ring floors' materials alone, whose albedo_texture is
// then their table of which garden each cell shows (renderer/plot_pictures.rs); every other
// material has the ground array here, unread.
@group(3) @binding(11) var plot_pictures: texture_2d_array<f32>;
// Sky-view LUT (stage 3c): per-frame distant-sky radiance, sampled by the
// near-surface sky hybrid in atmosphere_scattering.
@group(3) @binding(13) var sky_view_tex: texture_2d<f32>;
// Tree-card sprite atlas (v0.961): 3x2 grid of baked conifer sprites the
// type-12 sprite-card branch samples (gated by material.params.w bit 2).
@group(3) @binding(14) var tree_atlas_tex: texture_2d<f32>;
// The sea's waves (renderer/sea_waves.rs): four squares of water worked out anew every frame, twelve layers
// (94-sea-waves.wgsl says which).
@group(3) @binding(15) var sea_waves_tex: texture_2d_array<f32>;

// WORLD SIZE OF ONE SHADOW TEXEL, in metres. LOCKSTEP with renderer::mod's
// SUN_SHADOW_EXTENT_M / SUN_SHADOW_MAP_SIZE (2 * 1500 / 4096); the test
// renderer::sky_ambient::tests::shadow_texel_constant_matches_the_shader
// fails if either side drifts. Not a uniform because ShadowUniforms has no
// free slot left (params.xyzw and params2.xyzw are all spoken for) and adding
// one is a layout change - and this repo lost ten releases to a bind-group
// layout change (v0.1029-v0.1038).
const SHADOW_TEXEL_M: f32 = 0.732421875;

// 3x3 PCF visibility of the sun from a world-space point, with a NORMAL
// OFFSET (v0.1104, Holbert's normal-offset shadow mapping).
// Shadow acne is the depth ramp WITHIN one texel: at a grazing sun a single
// 0.73 m texel spans metres of depth, and the one depth value it stores
// cannot be right for the whole footprint. Nudging the LOOKUP along the
// surface normal, scaled by the sine of the incidence angle, moves the sample
// off that ramp instead of paying for it with more depth bias - which is the
// mechanism that also causes peter-panning.
//
// Deliberately HALF a texel, and the depth bias below is UNCHANGED. v0.1104
// takes the shadow strength from 0.6 to 1.0, which raises the contrast of
// every shadow-map artefact by 1.67x, so this is the monotone half of the
// retune: at grazing it adds at most 0.37 m of contact detachment on top of
// an existing ~8 m depth bias (+4.6%) while removing the artefact class that
// bias is worst at. Rebalancing the bias itself needs measured captures, not
// arithmetic, and is deliberately NOT done blind here.
//
// Pass vec3(0) for `n` to opt out (cards and blades, whose normals are not
// the geometry the shadow map rasterised).
//
// This is the MAP's half of the sun's visibility; every caller goes through
// sun_shadow_offset below, which tests the floors between storeys first.
fn sun_map_offset(world_pos: vec3<f32>, n_dot_l: f32, n: vec3<f32>) -> f32 {
    if (shadow_u.params.x < 0.5) {
        return 1.0;
    }
    var sample_pos = world_pos;
    if (dot(n, n) > 0.5) {
        let ndl = clamp(n_dot_l, 0.0, 1.0);
        let slope = sqrt(max(1.0 - ndl * ndl, 0.0)); // sin of the incidence angle
        sample_pos = world_pos + normalize(n) * (SHADOW_TEXEL_M * 0.5 * slope);
    }
    let lc = shadow_u.light_vp * vec4<f32>(sample_pos, 1.0);
    let ndc = lc.xyz / lc.w;
    if (abs(ndc.x) > 0.99 || abs(ndc.y) > 0.99 || ndc.z <= 0.001 || ndc.z >= 0.999) {
        return 1.0;
    }
    // F5 (water catalog, environment-program.md 12w): the hard return
    // above used to be the ONLY box exit, so at ~1485 m from the camera
    // (1500 m ortho half-extent) shadowing terminated on a straight
    // step - a visible line across water/terrain, 1.67x harsher since
    // shadow strength went to 1.0 (v0.1104). The outer 7% of the box
    // now RAMPS to fully lit, applied at the return below. Shared blast
    // radius: terrain, trees, grass, and water all read this helper -
    // the ramp only alters a band that was previously a discontinuity.
    let box_edge = max(abs(ndc.x), abs(ndc.y));
    let edge_fade = smoothstep(0.92, 0.99, box_edge);
    let uv = vec2<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
    // Slope-scaled bias: grazing sun needs more to dodge acne on the
    // 1056-vert terrain triangles; vegetation cards (normal = radial up)
    // land near the flat-bias end.
    let bias = max(0.0025 * (1.0 - n_dot_l), 0.0006);
    let texel = shadow_u.params.z;
    var lit = 0.0;
    for (var dy = -1; dy <= 1; dy = dy + 1) {
        for (var dx = -1; dx <= 1; dx = dx + 1) {
            let o = vec2<f32>(f32(dx), f32(dy)) * texel;
            lit = lit + textureSampleCompareLevel(shadow_map, shadow_samp, uv + o, ndc.z - bias);
        }
    }
    lit = lit / 9.0;
    return mix(mix(1.0 - shadow_u.params.y, 1.0, lit), 1.0, edge_fade);
}

// The sun's visibility from a world-space point: the FLOORS between a home's
// storeys, then the shadow map. Every sun-derived term reaches the sun through
// here (frag_tail's sun term with the normal offset, and through sun_shadow
// the type-19 lobe, the cluster cards', leaves' and grass blades'
// transmission, and the ocean's sun terms), so a floor blocks all of them: a
// term that skipped it would glow under a solid floor (the BUG-060 lesson,
// where one transmission term missed the shadow map and shaded crowns glowed).
//
// The floor test comes FIRST and does not look at the shadow map's switch:
// the home never casts into the map (its texels are 0.73 m and its depth bias
// metres), and a floor between you and the sun is not a quality option, so
// it holds with sun shadows off. A floor is opaque, so a blocked point skips
// the map and returns 0 (the map's shadow strength softens only ITS shade).
// HAS_SLAB_OCCLUSION is live in the surface and vegetation PSOs (where a
// home's inside is drawn) and folds this to the map alone everywhere else;
// with no slab rows (a one-storey home) it is one compare. 85-room-gi.wgsl
// holds the test, room_probes::sun_blocked_by_slabs its CPU twin.
//
// A place lit by the light on the other side of a ring's glass (80-fragment-shared.wgsl `stand_at`) has its floors
// asked along ITS light, and no view: every one of them looks along the camera's side's.
var<private> g_key_dir: vec3<f32>;
var<private> g_unviewed: bool = false;
fn sun_shadow_offset(world_pos: vec3<f32>, n_dot_l: f32, n: vec3<f32>) -> f32 {
    g_shadow_tint = vec3<f32>(1.0);
    // None of the day gets under a ring's deck, and with the eye down there no map of the Sun's is drawn (80-fragment-shared.wgsl).
    if (under_the_deck(world_pos)) {
        return 0.0;
    }
    if (HAS_SLAB_OCCLUSION && room_gi.header.atlas.w > 0u) {
        if (slab_sun_blocked(world_pos, select(camera.sun_direction.xyz, g_key_dir, g_unviewed))) {
            return 0.0;
        }
    }
    if (g_unviewed) {
        return with_ship_shade(1.0, world_pos, n);
    }
    var vis = sun_map_offset(world_pos, n_dot_l, n);
    // THE NEAR SUN VIEW (2026-11-10, the shadow atlas): the people, furniture
    // and homes near you, which the far map never holds, multiplied in after
    // it, so every sun term (this one in frag_tail, and every in-entry
    // sun_shadow call) sees them. Row 0's z is the view's index + 1, 0 when the
    // CPU drew none (sun shadows off, the level Off, the sun down).
    if (HAS_SHADOW_ATLAS && shadow_table[0].z > 0.5) {
        vis = vis * near_sun_visibility(world_pos, n_dot_l, n);
    }
    return with_ship_shade(vis, world_pos, n);
}

// THE SHIP'S OUTSIDE is shaded by the ship too (2026-12-26, 09-ship-shade.wgsl): the leaves, the armor, the hull. `vis` is what the views
// round the eye found. What is solid may be in both, so the darker of the two holds; the leaves are in the ship's alone. Only for
// a place outside the rings, lit by the star that view looks from: a ring's deck has a light of its own.
fn with_ship_shade(vis: f32, p: vec3<f32>, n: vec3<f32>) -> f32 {
    if (HAS_SHADOW_ATLAS && shadow_table[SHIP_SHADE_ROW].x > 0.5) {
        let star = shadow_table[u32(shadow_table[SHIP_SHADE_ROW].x + 0.5) + 5u].xyz;
        if (dot(g_key_dir, star) > 0.999 && ring_up(p).w <= 0.5) {
            let parts = ship_shade_parts(p, select(n, g_face_n, dot(g_face_n, g_face_n) > 0.5));
            let film = max(parts.r, max(parts.g, parts.b));
            if (film > 0.0) {
                g_shadow_tint = g_shadow_tint * parts.rgb / film;
            }
            return min(vis, mix(1.0 - shadow_u.params.y, 1.0, parts.w)) * film;
        }
    }
    return vis;
}

// Plain entry point: fragments outside the ortho box (or with shadows off)
// return fully lit, so the effect fades to the status quo beyond the near
// field. Opts out of the normal offset by passing a zero normal.
fn sun_shadow(world_pos: vec3<f32>, n_dot_l: f32) -> f32 {
    return sun_shadow_offset(world_pos, n_dot_l, vec3<f32>(0.0));
}

// ── THE SHADOW ATLAS'S LOOKUPS (2026-11-10, docs/design/local-light-shadows.md) ──
//
// One view of the atlas from a world-space point: 1 lit, 0 in shadow. The
// receiver is moved toward the light by 1.5 of the view's texels at that
// distance and along its normal by half a texel to two (by the sine of the
// incidence angle), the normal-offset bias in WORLD units (Holbert 2010, the
// far map's own scheme above), so a face 3 m from a lamp at 512 texels a face
// biases by about 2 cm and the sun's 1.6 cm texels by about 2.4 cm: no acne,
// and a chair leg's shadow still meets the floor. Then 16 comparisons on a
// Vogel disk (or 4 on a square for the simplified level), each a bilinear
// hardware comparison, inside the tile less the filter's reach, so a lookup
// never reads its neighbour's tile. A view with no tile (nothing cast into it)
// reads lit; an orthographic view fades to lit over its outer 13%.
//
// THE PARTIAL CASTERS (2026-11-13, renderer/shadow_transmit.rs): where the view
// holds a sheet of glass or film (row 6's y) and the point is lit, the light is
// also multiplied by what the sheets nearer the light pass (shadow_transmit_at):
// the returned visibility carries how much, g_shadow_tint its colour.
fn shadow_atlas_view(v: u32, p: vec3<f32>, n: vec3<f32>, ndl: f32) -> f32 {
    g_shadow_tint = vec3<f32>(1.0);
    let base = u32(shadow_table[0].y + 0.5) + v * SHADOW_VIEW_ROWS;
    var rect = shadow_table[base + 4u];
    if (rect.z <= 0.0) {
        return 1.0;
    }
    let layer = shadow_layer(rect);
    rect.x = rect.x - f32(layer);
    let info = shadow_table[base + 5u];
    // The view's matrix is read column by column where it is used, never held
    // as a mat4 (2026-11-11): 16 more live registers in the lighting tail cost
    // about 0.15 ms of the hall's scene pass, even with shadows off, because a
    // shader's register count is set by its fullest path, taken or not.
    let ortho = info.w < 0.0;
    var texel = -info.w;
    var to_light = info.xyz;
    if (!ortho) {
        let w0 = shadow_table[base].w * p.x + shadow_table[base + 1u].w * p.y + shadow_table[base + 2u].w * p.z + shadow_table[base + 3u].w;
        texel = info.w * max(w0, 0.0);
        to_light = normalize(info.xyz - p);
    }
    let cosl = clamp(ndl, 0.0, 1.0);
    let slope = sqrt(max(1.0 - cosl * cosl, 0.0));
    var sample_pos = p + to_light * (texel * 1.5);
    if (dot(n, n) > 0.5) {
        sample_pos = sample_pos + normalize(n) * (texel * (0.5 + 1.5 * slope));
    }
    let lc = shadow_table[base] * sample_pos.x + shadow_table[base + 1u] * sample_pos.y + shadow_table[base + 2u] * sample_pos.z + shadow_table[base + 3u];
    if (lc.w <= 0.0) {
        return 1.0;
    }
    let ndc = lc.xyz / lc.w;
    let edge = max(abs(ndc.x), abs(ndc.y));
    if (edge > 1.0 || ndc.z <= 0.0 || ndc.z >= 1.0) {
        return 1.0;
    }
    let local_uv = vec2<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
    let atlas_texel = 1.0 / f32(textureDimensions(shadow_atlas).x);
    let border = rect.w + atlas_texel;
    let lo = rect.xy + vec2<f32>(border);
    let hi = rect.xy + vec2<f32>(rect.z - border);
    let uv = rect.xy + local_uv * rect.z;
    let row6 = shadow_table[base + 6u];
    // How large its light is (0: as sharp at any distance). A place in the air has no face to be soft on.
    let spread = select(row6.w, row6.x, ortho);
    var lit = 0.0;
    if (spread > 0.0 && dot(n, n) > 0.5 && !g_shadow_coarse) {
        lit = shadow_soft(base, uv, ndc, lo, hi, select(n, g_face_n, dot(g_face_n, g_face_n) > 0.5), sample_pos, spread);
    } else if (shadow_table[0].w > 8.0 && !g_shadow_coarse) {
        for (var k = 0u; k < 16u; k = k + 1u) {
            let r = sqrt((f32(k) + 0.5) / 16.0) * rect.w;
            let a = f32(k) * 2.3999632;
            let o = vec2<f32>(cos(a), sin(a)) * r;
            lit = lit + textureSampleCompareLevel(shadow_atlas, shadow_atlas_samp, clamp(uv + o, lo, hi), layer, ndc.z);
        }
        lit = lit / 16.0;
    } else {
        let h = rect.w * 0.5;
        lit = textureSampleCompareLevel(shadow_atlas, shadow_atlas_samp, clamp(uv + vec2<f32>(-h, -h), lo, hi), layer, ndc.z)
            + textureSampleCompareLevel(shadow_atlas, shadow_atlas_samp, clamp(uv + vec2<f32>(h, -h), lo, hi), layer, ndc.z)
            + textureSampleCompareLevel(shadow_atlas, shadow_atlas_samp, clamp(uv + vec2<f32>(-h, h), lo, hi), layer, ndc.z)
            + textureSampleCompareLevel(shadow_atlas, shadow_atlas_samp, clamp(uv + vec2<f32>(h, h), lo, hi), layer, ndc.z);
        lit = lit * 0.25;
    }
    // What the sheets nearer the light let through, where the point is lit at
    // all: compared by the metric the transmit pass wrote (metres from a lamp, or
    // along the sunlight), two of the view's texels behind the nearest sheet.
    var tr = vec3<f32>(1.0);
    if (lit > 0.0 && row6.y > 0.5) {
        var tmetric = -dot(sample_pos, info.xyz);
        if (!ortho) {
            tmetric = length(sample_pos - info.xyz);
        }
        tr = shadow_transmit_at(uv, rect, tmetric, texel * 2.0);
    }
    var fade = 0.0;
    if (ortho) {
        fade = smoothstep(0.87, 0.99, edge);
    } else if (row6.x > 0.0) {
        // Past the light's shadow reach (local_shadows::shadow_reach, where its
        // falloff is a twentieth of its value at a metre) its casters were not
        // drawn: the shadow fades out over the reach's last fifth, so the edge
        // never shows.
        fade = smoothstep(0.8 * row6.x, row6.x, length(p - info.xyz));
    }
    lit = mix(lit, 1.0, fade);
    tr = mix(tr, vec3<f32>(1.0), fade);
    let tmax = max(tr.r, max(tr.g, tr.b));
    if (tmax > 0.0) {
        g_shadow_tint = tr / tmax;
    }
    return lit * tmax;
}

// SOFTER WITH DISTANCE (2026-12-23; Fernando 2005, "Percentage-Closer Soft Shadows", SIGGRAPH sketches): a lamp
// has a size, so a shadow is sharp where a thing stands and blurs with the distance to what it falls on. First a
// look round the place for what stands nearer the light, then a filter as wide as the light's edge is seen past
// it. In a map from a lamp the blur is its radius x (1 / blocker - 1 / receiver), and a stored depth is
// 1 - near / distance, so the blur is a plain multiple, `spread`, of the DIFFERENCE of the two stored depths; from
// the Sun, whose map stores metres, it is too (local_shadows::spread).
//
// A wide filter asks about places far from its middle, so each is compared at the depth the surface itself has
// there (its depth changes evenly over the map, by `tilt`), or a floor would shade itself.
//
// Nothing found: lit, for the look alone. Nothing but blockers under the whole filter: dark, for the look alone.
const SHADOW_SOFT_MOST: f32 = 16.0;
const SHADOW_SOFT_SHARE: f32 = 32.0;
// The looks of each of the two where the disk turns with the pixel and the frame, whose mean anti-aliasing takes:
// in a room at night 4 ms cheaper than 16, and the same picture (2026-12-23).
const SHADOW_SOFT_TURNED: u32 = 8u;
// THE STRIP OVER A RING'S DECK is 600 m wide, 2.3 km up (2026-12-25, data/ship/sunline.ron `strip_half_m`): a light wider
// than this slope from its middle to its edge. Its shadows blur over a metre under a tree's crown, too far for looks spread
// evenly to find a bench's leg, so they lie the denser the nearer the place. How high over the ground a thing may
// be and still blur in full, metres.
const SHADOW_STRIP_SLOPE: f32 = 0.05;
const SHADOW_STRIP_HIGH_M: f32 = 8.0;
// ON A WALL NEARLY ALONG THE LIGHT (2027-01-01) a dot of the map is drawn out long: the chin's shadow on a white coat under a high
// Sun had teeth 1 cm deep, the steps of a map of 1.6 mm a dot. There the least blur is wider, up to this many dots, so the steps run
// into each other. A wall that looks at the light keeps its sharp edge, and no more places are asked than before.
const SHADOW_STEEP_DOTS: f32 = 2.5;
fn shadow_soft(base: u32, uv: vec2<f32>, ndc: vec3<f32>, lo: vec2<f32>, hi: vec2<f32>, n: vec3<f32>, at: vec3<f32>, spread: f32) -> f32 {
    let rect = shadow_table[base + 4u];
    let info = shadow_table[base + 5u];
    let row6 = shadow_table[base + 6u];
    let dims = f32(textureDimensions(shadow_atlas).x);
    let half_side = abs(info.w) * rect.z * dims * 0.5;
    let way = half_side * half_side * vec2<f32>(
        dot(n, vec3<f32>(shadow_table[base].x, shadow_table[base + 1u].x, shadow_table[base + 2u].x)),
        dot(n, vec3<f32>(shadow_table[base].y, shadow_table[base + 1u].y, shadow_table[base + 2u].y)));
    var tilt = vec2<f32>(0.0);
    var look = 0.0;
    var facing = 1.0;
    if (info.w < 0.0) {
        facing = row6.w * dot(n, vec3<f32>(shadow_table[base].z, shadow_table[base + 1u].z, shadow_table[base + 2u].z));
        tilt = -way / (row6.w * select(min(facing, -0.05), max(facing, 0.05), facing > 0.0));
        look = spread * ndc.z;
    } else {
        let deep = row6.x / (row6.x - SHADOW_NEAR_M);
        let off = dot(n, at - info.xyz);
        facing = off / max(distance(at, info.xyz), 0.02);
        tilt = -way * deep * SHADOW_NEAR_M / select(min(off, -0.02), max(off, 0.02), off > 0.0);
        // What hangs nearer the lamp than a third of the way is looked for no wider than what hangs there.
        look = spread * (deep - ndc.z) * 2.0;
    }
    tilt = tilt * vec2<f32>(2.0, -2.0) / rect.z;
    let turned = dot(g_soft_turn, g_soft_turn) > 0.5;
    let strip = info.w < 0.0 && spread * dims * -info.w > SHADOW_STRIP_SLOPE * row6.w;
    var widest = min(SHADOW_SOFT_MOST / dims, rect.z / SHADOW_SOFT_SHARE);
    if (strip) {
        widest = min(rect.z / SHADOW_SOFT_SHARE, spread * SHADOW_STRIP_HIGH_M / row6.w);
    }
    let least = rect.w * clamp(0.5 / max(abs(facing), 0.05), 1.0, SHADOW_STEEP_DOTS);
    let most = max(widest * select(0.4, 1.0, turned), least);
    look = clamp(look, least, most);
    let first = select(vec2<f32>(1.0, 0.0), g_soft_turn, turned);
    // A Vogel disk, each place a golden angle on from the last.
    let taps = select(u32(shadow_table[0].w), SHADOW_SOFT_TURNED, turned);
    var arm = first;
    var found = 0.0;
    var ahead = 0.0;
    for (var k = 0u; k < taps; k = k + 1u) {
        let out = (f32(k) + 0.5) / f32(taps);
        let q = clamp(uv + arm * (look * select(sqrt(out), out * out, strip)), lo, hi);
        let nearer = min(ndc.z + dot(tilt, q - uv), 1.0) - textureLoad(shadow_atlas, vec2<i32>(q * dims), 0, 0);
        if (nearer > 0.0) {
            found = found + 1.0;
            ahead = ahead + nearer;
        }
        arm = vec2<f32>(-0.7373688 * arm.x - 0.6754903 * arm.y, 0.6754903 * arm.x - 0.7373688 * arm.y);
    }
    if (found < 0.5) {
        return 1.0;
    }
    let wide = clamp(spread * ahead / found, least, most);
    if (found > f32(taps) - 0.5 && wide <= look) {
        return 0.0;
    }
    arm = first;
    var lit = 0.0;
    for (var k = 0u; k < taps; k = k + 1u) {
        let q = clamp(uv + arm * (wide * sqrt((f32(k) + 0.5) / f32(taps))), lo, hi);
        lit = lit + textureSampleCompareLevel(shadow_atlas, shadow_atlas_samp, q, 0, min(ndc.z + dot(tilt, q - uv), 1.0));
        arm = vec2<f32>(-0.7373688 * arm.x - 0.6754903 * arm.y, 0.6754903 * arm.x - 0.7373688 * arm.y);
    }
    return lit / f32(taps);
}

// What the sheets in a view let through to a point `metric` from the light
// (the four transmittance texels round `uv`, kept inside the view's tile, each
// passing everything unless its nearest sheet is nearer the light than the
// point by `bias`, blended bilinearly). CPU twin: shadow_transmit::
// receiver_transmit (transmit_formula_matches_the_shader).
fn shadow_transmit_at(uv: vec2<f32>, rect: vec4<f32>, metric: f32, bias: f32) -> vec3<f32> {
    let dims = vec2<f32>(textureDimensions(shadow_transmit));
    let t = uv * dims - vec2<f32>(0.5);
    let i0 = vec2<i32>(floor(t));
    let f = t - floor(t);
    let tmin = vec2<i32>(rect.xy * dims);
    let tmax = vec2<i32>((rect.xy + vec2<f32>(rect.z)) * dims) - vec2<i32>(1);
    var acc = vec3<f32>(0.0);
    for (var k = 0u; k < 4u; k = k + 1u) {
        let o = vec2<i32>(i32(k & 1u), i32(k >> 1u));
        let s = textureLoad(shadow_transmit, clamp(i0 + o, tmin, tmax), 0);
        let w = select(1.0 - f.x, f.x, o.x == 1) * select(1.0 - f.y, f.y, o.y == 1);
        acc = acc + w * select(vec3<f32>(1.0), s.rgb, metric > s.a + bias);
    }
    return acc;
}

// The cube face a direction from a point light falls on: its major axis, ties
// to x then y (0 +x, 1 -x, 2 +y, 3 -y, 4 +z, 5 -z). CPU twin:
// local_shadows::cube_face_of (the test reads these two comparisons back).
fn shadow_cube_face(d: vec3<f32>) -> u32 {
    let a = abs(d);
    if (a.x >= a.y && a.x >= a.z) {
        return select(1u, 0u, d.x >= 0.0);
    }
    if (a.y >= a.z) {
        return select(3u, 2u, d.y >= 0.0);
    }
    return select(5u, 4u, d.z >= 0.0);
}

// A place's visibility from a lamp by its small kept map (2026-12-23, renderer/kept_lamps.rs): 1 lit, 0 in
// shadow. The face and the depth are worked out here as local_shadows::cube_face_view lays them, so a lamp
// takes two rows of the table: (its place, how far its shadows go) and (its corner in the atlas, a face's side,
// as shares of the atlas; a texel's size for each metre from the lamp). A texel is 8 cm wide 5 m off, so the
// place moves out along its normal by it, but toward the lamp by no more than 2 cm: farther and it would pass
// through a wall, and light a line along the wall's foot on the dark side.
fn kept_light_visibility(slot: u32, p: vec3<f32>, n: vec3<f32>, ndl: f32) -> f32 {
    let row = u32(shadow_table[0].y + 0.5) - 2u * (slot + 1u);
    let lamp = shadow_table[row];
    let tile = shadow_table[row + 1u];
    let to = p - lamp.xyz;
    let far = length(to);
    let gone = smoothstep(0.8 * lamp.w, lamp.w, far);
    if (gone >= 1.0 || far < 0.01) {
        return 1.0;
    }
    let texel = tile.w * far;
    let cosl = clamp(ndl, 0.0, 1.0);
    var q = to - to / far * min(texel * 1.5, 0.02);
    if (dot(n, n) > 0.5) {
        q = q + normalize(n) * (texel * (0.5 + 1.5 * sqrt(max(1.0 - cosl * cosl, 0.0))));
    }
    let face = shadow_cube_face(q);
    var across = vec3<f32>(-sign(q.z) * q.x, q.y, abs(q.z));
    if (face < 2u) {
        across = vec3<f32>(sign(q.x) * q.z, q.y, abs(q.x));
    } else if (face < 4u) {
        across = vec3<f32>(sign(q.y) * q.x, q.z, abs(q.y));
    }
    let side = tile.z * f32(textureDimensions(shadow_atlas).x);
    let at = vec2<f32>(0.5) + vec2<f32>(across.x, -across.y) / (across.z * tile.w * side);
    let depth = lamp.w / (lamp.w - SHADOW_NEAR_M) * (1.0 - SHADOW_NEAR_M / max(across.z, SHADOW_NEAR_M));
    let corner = tile.xy + vec2<f32>(f32(face % 3u), f32(face / 3u)) * tile.z;
    let one = tile.z / side;
    let uv = corner + at * tile.z;
    let lo = corner + vec2<f32>(one);
    let hi = corner + vec2<f32>(tile.z - one);
    let h = one * 0.75;
    let lit = textureSampleCompareLevel(shadow_atlas, shadow_atlas_samp, clamp(uv + vec2<f32>(-h, -h), lo, hi), 1, depth)
        + textureSampleCompareLevel(shadow_atlas, shadow_atlas_samp, clamp(uv + vec2<f32>(h, -h), lo, hi), 1, depth)
        + textureSampleCompareLevel(shadow_atlas, shadow_atlas_samp, clamp(uv + vec2<f32>(-h, h), lo, hi), 1, depth)
        + textureSampleCompareLevel(shadow_atlas, shadow_atlas_samp, clamp(uv + vec2<f32>(h, h), lo, hi), 1, depth);
    return mix(lit * 0.25, 1.0, gone);
}

// A room light's visibility from a point: 1 for a light without a map
// (its lookup is 0, or past the lookup's end), else its cube face
// (picked by the direction from the light), its one spot view, or its small kept map.
fn local_light_visibility(i: u32, p: vec3<f32>, n: vec3<f32>, ndl: f32) -> f32 {
    g_shadow_tint = vec3<f32>(1.0);
    if (f32(i) >= shadow_table[0].x) {
        return 1.0;
    }
    let code = u32(shadow_table[SHADOW_HEAD_ROWS + i / 4u][i % 4u] + 0.5);
    if (code == 0u) {
        return 1.0;
    }
    var v = code % SHADOW_KIND_STRIDE - 1u;
    if (code / SHADOW_KIND_STRIDE == SHADOW_KIND_KEPT) {
        return kept_light_visibility(v, p, n, ndl);
    }
    if (code / SHADOW_KIND_STRIDE == SHADOW_KIND_CUBE) {
        let origin = shadow_table[u32(shadow_table[0].y + 0.5) + v * SHADOW_VIEW_ROWS + 5u].xyz;
        v = v + shadow_cube_face(p - origin);
    }
    return shadow_atlas_view(v, p, n, ndl);
}

// A HEAD CLOSE BY has a small view of its own (2026-12-26, renderer/head_shade.rs): those come first, before the near view. Which one
// holds `p`: x its first row, y how far inside its edge (0 = in none), z how many metres under its top.
fn head_view_at(p: vec3<f32>) -> vec3<f32> {
    let heads = u32(shadow_table[0].z + 0.5);
    for (var h = 1u; h < heads; h = h + 1u) {
        let row = u32(shadow_table[0].y + 0.5) + (h - 1u) * SHADOW_VIEW_ROWS;
        let at = shadow_table[row].xyz * p.x + shadow_table[row + 1u].xyz * p.y + shadow_table[row + 2u].xyz * p.z + shadow_table[row + 3u].xyz;
        let edge = max(abs(at.x), abs(at.y));
        if (edge < 0.99 && at.z > 0.0 && at.z < 1.0) {
            return vec3<f32>(f32(row), 1.0 - smoothstep(0.87, 0.99, edge), at.z * shadow_table[row + 6u].w);
        }
    }
    return vec3<f32>(0.0);
}

// The near sun view's visibility, softened by Settings' shadow strength as the
// far map's is (sun_map_offset), so the two read as one shadow.
// In a view past the near one a texel (12 cm and more) is wider than the Sun's own blur of a shadow, so four looks do.
var<private> g_shadow_coarse: bool = false;
fn near_sun_visibility(place: vec3<f32>, ndl: f32, n: vec3<f32>) -> f32 {
    var p = place;
    var face = 1.0;
    var face_tint = vec3<f32>(1.0);
    if (HAS_FINISHES && g_finish && g_strand_wide.x <= 0.0) {
        // What is in a head's view it says itself; what stands over that, the near view, asked from its top.
        let head = head_view_at(place);
        if (head.y > 0.0) {
            let row = u32(head.x);
            face = shadow_atlas_view((row - u32(shadow_table[0].y + 0.5)) / SHADOW_VIEW_ROWS, place, n, ndl);
            face_tint = g_shadow_tint;
            p = place + shadow_table[row + 5u].xyz * (head.z * head.y);
        }
    }
    // Past its edge the near view's shadows are carried on, by its steps (2026-12-23, renderer/sun_steps.rs) and, on a
    // ring's deck, the wide view (local_shadows.rs): each place takes from the next what the last has faded by there.
    let first = u32(shadow_table[0].y + 0.5);
    var v = u32(shadow_table[0].z + 0.5);
    var dark = 0.0;
    var left = 1.0;
    var tint = vec3<f32>(1.0);
    for (var k = 0u; k < 4u; k = k + 1u) {
        if (v == 0u || left <= 0.0) {
            break;
        }
        let row = first + (v - 1u) * SHADOW_VIEW_ROWS;
        let at = shadow_table[row].xy * p.x + shadow_table[row + 1u].xy * p.y + shadow_table[row + 2u].xy * p.z + shadow_table[row + 3u].xy;
        let past = smoothstep(0.87, 0.99, max(abs(at.x), abs(at.y)));
        if (past < 1.0) {
            g_shadow_coarse = k > 0u;
            dark = dark + left * (1.0 - shadow_atlas_view(v - 1u, p, n, ndl));
            g_shadow_coarse = false;
            // Only the near view knows of glass.
            if (k == 0u) {
                tint = g_shadow_tint;
            }
        }
        left = left * past;
        v = u32(shadow_table[row + 6u].z + 0.5);
    }
    g_shadow_tint = tint * face_tint;
    return mix(1.0 - shadow_u.params.y, 1.0, max(1.0 - dark, 0.0) * face);
}

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    // Vertex slot 2 (temporal anti-aliasing, renderer/taa.rs; mesh::prev_position_layout): this
    // vertex's object-space position LAST frame. A compute-skinned near body binds its last-frame
    // copy (skinned by the previous palette); every other mesh binds its own buffer again, so this
    // equals `position`.
    @location(3) prev_position: vec3<f32>,
    // Per-INSTANCE data from vertex buffer slot 1 (step_mode Instance):
    // xyz = batched-patch translation, w = LOD fade. Classic draws bind a
    // 48-byte zero dummy here and never read it; the terrain-batch
    // variant's accessors are built from it.
    @location(4) inst_pos_fade: vec4<f32>,
    // GRASS STRANDS ONLY (material type 23, v0.1091). The shared tiller mesh
    // is drawn once per tiller, so a tiller's whole transform has to arrive
    // per instance: xyz = its local radial UP in render space, w = the height
    // it stands at RIGHT NOW in metres (nominal height x live emergence, so
    // the CPU can grow a blade in without touching the mesh).
    @location(5) inst_up_scale: vec4<f32>,
    // x = yaw about that up, y = wind phase, z = packed albedo (8:8:8 as an
    // exact integer, see mesh::GrassInstance::pack_color), w = how far it leans along the second of
    // grass_axes (the first is inst_pos_fade.w): a foot has pushed it over (engine/tread.rs).
    // A COPY of a mesh drawn many times (renderer/copies.rs, 2026-12-22) says so with w = 1: then xyz
    // here is what its colours are multiplied by, inst_up_scale its turn (a unit quaternion) and
    // inst_pos_fade its place and its LOD fade. Any material but grass can be drawn so.
    @location(6) inst_grass: vec4<f32>,
};

// ── The transform vs_main actually uses (v0.1091) ────────────────────────
// Identical to obj_model()/obj_normal_matrix() for everything on the planet
// EXCEPT grass strands. A grass tiller has no object uniform of its own: it
// is one of tens of thousands of instances of one shared mesh, and its
// position, orientation and height arrive on vertex slot 1. Rather than
// fork the whole wind + water block, the branch below fills these two and
// every use in vs_main goes through the accessors.
//
// Only the VERTEX stage needs this. The fragment stage's uses of
// obj_model() are all inside branches grass never takes.
var<private> g_inst_xform: bool = false;
var<private> g_inst_model: mat4x4<f32> = mat4x4<f32>(
    vec4<f32>(1.0, 0.0, 0.0, 0.0),
    vec4<f32>(0.0, 1.0, 0.0, 0.0),
    vec4<f32>(0.0, 0.0, 1.0, 0.0),
    vec4<f32>(0.0, 0.0, 0.0, 1.0),
);
var<private> g_inst_rot: mat4x4<f32> = mat4x4<f32>(
    vec4<f32>(1.0, 0.0, 0.0, 0.0),
    vec4<f32>(0.0, 1.0, 0.0, 0.0),
    vec4<f32>(0.0, 0.0, 1.0, 0.0),
    vec4<f32>(0.0, 0.0, 0.0, 1.0),
);
fn vs_model() -> mat4x4<f32> {
    if (g_inst_xform) { return g_inst_model; }
    return obj_model();
}
// Last frame's model matrix (the motion target): an instanced grass tiller stands still; a classic
// object's comes from the motion book (renderer/taa.rs), a terrain patch's is its current one.
fn vs_prev_model() -> mat4x4<f32> {
    if (g_inst_xform) { return g_inst_model; }
    return obj_prev_model();
}
fn vs_rot() -> mat4x4<f32> {
    if (g_inst_xform) { return g_inst_rot; }
    return obj_normal_matrix();
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_position: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    // Per-instance data carried to the fragment stage (flat = no
    // interpolation): the terrain-batch variant's fragment accessors
    // rebuild the model matrix from it. Zero for classic draws.
    @location(3) @interpolate(flat) inst_data: vec4<f32>,
    // The packed per-face color/flags channel, FLAT (v0.1013, draw-batching
    // increment 3): flat interpolation takes the triangle's FIRST vertex,
    // which lets terrain grid vertices be SHARED between faces while each
    // face still reads its own pack from its provoking vertex. Cards and
    // the water shell keep reading the smooth `uv` (sprite texcoords and
    // the baked shoreline depth genuinely interpolate); only the type-12
    // per-face decode reads this. With unshared meshes pack == uv exactly.
    @location(4) @interpolate(flat) pack: vec2<f32>,
    // World-space wind displacement applied to this vertex (zero outside the
    // type-20 wind branch). The fragment's plant material domain subtracts it
    // to sample from the PRE-WIND position, so the bark/leaf pattern rides
    // the swaying geometry instead of staying nailed to space while the mesh
    // moves through it (operator: "the texture moves differently than the
    // leaves... the bark shifts instead of being static", v0.1086).
    @location(5) wind_offset: vec3<f32>,
    // TEMPORAL ANTI-ALIASING (renderer/taa.rs): this vertex's clip position now and on the last
    // frame, both unjittered, as (x, y, w). The fragment divides each and writes the difference
    // to the motion target (`taa_motion`, `frag_out`).
    @location(6) motion_cur: vec3<f32>,
    @location(7) motion_prev: vec3<f32>,
    // How far this place is from its flat face's hard edges, metres (renderer/soft_edges.rs); 0: not told. A plant's leaf has how
    // open it stands here (renderer/leaf_depth.rs), and a lawn's blade the way its own face looks, w = 1.
    @location(8) edges: vec4<f32>,
    // Where it is on its own mesh, metres: what its bumps go by, so that they stay on it when it moves. A plant's has where on its
    // leaf it lies here (`LeafCorner`).
    @location(9) own: vec3<f32>,
};

// What a corner is told (renderer/soft_edges.rs packs it; twin: its tests' `read`): its direction, and how far it is
// from its face's hard edges. A mesh that is told nothing has its plain direction, never above 1.
struct Corner {
    way: vec3<f32>,
    edges: vec4<f32>,
};
fn corner_of(n: vec3<f32>) -> Corner {
    if (n.x < 1.5) {
        return Corner(n, vec4<f32>(0.0));
    }
    let p = u32(n.x - 2.0);
    let o = vec2<f32>(f32(p >> 12u), f32(p & 4095u)) / 4094.0 * 2.0 - 1.0;
    let z = 1.0 - abs(o.x) - abs(o.y);
    let t = max(-z, 0.0);
    let way = normalize(vec3<f32>(o - select(vec2<f32>(-t), vec2<f32>(t), o >= vec2<f32>(0.0)), z));
    return Corner(way, vec4<f32>(unpack2x16float(bitcast<u32>(n.y)), unpack2x16float(bitcast<u32>(n.z))));
}

// What a plant's corner is told (humanity-core's vertex.rs `Vertex::tell_plant`): its direction, how open it stands (to above and to
// below in front of it, then both behind it; 0: not told), and where on its leaf it lies: along it, across it, and which kind of leaf (0: none,
// 255: a blade of grass, renderer/leaf_depth.rs `tell_blades`).
struct LeafCorner {
    way: vec3<f32>,
    open: vec4<f32>,
    spot: vec3<f32>,
};
fn leaf_corner_of(n: vec3<f32>) -> LeafCorner {
    if (n.x < 1.5) {
        return LeafCorner(n, vec4<f32>(0.0), vec3<f32>(0.0));
    }
    let open = (vec4<u32>(bitcast<u32>(n.y)) >> vec4<u32>(0u, 7u, 14u, 21u)) & vec4<u32>(127u);
    let spot = (vec3<u32>(bitcast<u32>(n.z)) >> vec3<u32>(0u, 10u, 20u)) & vec3<u32>(1023u, 1023u, 255u);
    return LeafCorner(corner_of(n).way, vec4<f32>(open) / 127.0, vec3<f32>(spot) / vec3<f32>(1023.0, 1023.0, 1.0));
}

// The jitter (renderer/taa.rs): this frame's sub-pixel offset, added in clip space so it is the
// same fraction of a pixel at every depth.
fn taa_jitter(c: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(c.xy + camera.taa.xy * c.w, c.z, c.w);
}

// HASHED ALPHA (renderer roadmap rung 1b, 2026-11-13; renderer/hashed_alpha.rs is the CPU twin and
// names the papers): under temporal anti-aliasing a partly transparent cutout keeps or drops each
// pixel by comparing its alpha with `taa_hash_threshold`, and the resolve averages that into the
// soft edge. On in the main view's colour passes under Temporal (camera.taa_hash.y, stamped by
// `Renderer::taa_camera`); off (anti-aliasing Off, the showcase `taa_hashed` "0", the reuse switch
// off, the shadow passes, the off-screen views) every caller keeps its hard cut.
fn taa_hashed() -> bool {
    return camera.taa_hash.y > 0.5;
}

// The threshold for this pixel and frame, in [0, 1): Jimenez's interleaved gradient noise (2014)
// spreads it evenly over the pixel's neighbours (the resolve's clip box), and the jitter phase
// (camera.taa_hash.x, 0 to 7) moves it on by (phase * 5 mod 8) / 8, so over the eight phases one
// still pixel takes one value in each eighth of [0, 1) and its averaged coverage is the authored
// alpha. `frag_xy` is the fragment's @builtin(position).xy. Pinned to the twin by
// hashed_alpha.rs `the_shader_hash_is_the_twin`.
fn taa_hash_threshold(frag_xy: vec2<f32>) -> f32 {
    let p = floor(frag_xy);
    let ign = fract(52.9829189 * fract(dot(p, vec2<f32>(0.06711056, 0.00583715))));
    let k = u32(camera.taa_hash.x + 0.5);
    return fract(ign + f32((k * 5u) % 8u) * 0.125);
}

// The motion a fragment writes, in UV: where it is now minus where it was (x right, y down), from
// the two unjittered clip positions. A point behind the camera last frame leaves the screen, so
// the resolve rejects its history. CPU twin: renderer/taa.rs `motion_uv` (pinned by
// `the_shader_motion_is_the_twin`).
fn taa_motion(c: vec3<f32>, p: vec3<f32>) -> vec2<f32> {
    if (p.z <= 1.0e-6 || c.z <= 1.0e-6) {
        return vec2<f32>(2.0, 2.0);
    }
    let cur = c.xy / c.z;
    let prev = p.xy / p.z;
    return (cur - prev) * vec2<f32>(0.5, -0.5);
}

// What every class entry returns: the colour, and the motion target (renderer/taa.rs): xy the
// motion, z the responsive mask (how much a BLENDED surface covers the pixel; an opaque one says
// 0), w = g_mark (the clear value 0 is the sky sentinel): 1 a lit surface, 3 one whose colour was chosen
// for the screen and is no light, 5 one mostly lit by sunlight that was held back (sun_shown), both for
// exposure_meter.wgsl. Odd, so that a share from 0 to 1 can be added to any of them: how much of a shiny
// surface's light gets to the eye through the haze (surf_seen reads it back). An opaque PSO writes all four; a blended one writes only z, as the larger of what is there and its own
// (taa::scene_targets).
//
// THE SURFACE TARGET (2026-12-22, renderer/reflect.rs) is the fourth: what a full-screen pass needs to
// know of the surface in a pixel, packed in 64 bits. Read it through `surf_unpack` alone.
//   x: the shading normal (octahedral, 12 bits each way), the roughness (8 bits)
//   y: the square root of the mirror's colour f0 (8 bits each), how open the spot is (6 bits), and
//      WHERE it is (2 bits): 0 = nothing for the reflections to add, SURF_SKY = under a planet's sky
//      (the celestial pass, whose depth the scene pass clears), SURF_SCENE = in the scene pass.
// An opaque PSO writes it, a blended one never does.
struct FragOut {
    @location(0) color: vec4<f32>,
    @location(1) motion: vec4<f32>,
    // For the near shade (near_shade.wgsl, renderer/near_shade.rs SHARE_FORMAT): how much of this pixel's light came
    // from everywhere (the low 8 bits) and from the one lamp, or the Sun, that lights it most (the high 8);
    // and which that is: 0 none, 1 the key light, 2 and on the lamps in their order.
    @location(2) near: vec2<u32>,
    @location(3) surf: vec2<u32>,
};

var<private> g_near: vec2<u32> = vec2<u32>(0u);
var<private> g_mark: f32 = 1.0;

const SURF_NONE: u32 = 0u;
const SURF_SKY: u32 = 1u;
const SURF_SCENE: u32 = 2u;

// What frag_tail found of a shiny surface (86-shiny.wgsl `surf_ambient`); nothing, for every other.
var<private> g_surf: vec2<u32> = vec2<u32>(0u);
var<private> g_surf_seen: f32 = 0.0;

struct Surf {
    normal: vec3<f32>,
    roughness: f32,
    f0: vec3<f32>,
    open: f32,
    place: u32,
};

fn surf_pack(s: Surf) -> vec2<u32> {
    let o = vec2<u32>(clamp(gi_oct_encode(s.normal) * 0.5 + 0.5, vec2<f32>(0.0), vec2<f32>(1.0)) * 4095.0 + 0.5);
    let r = u32(clamp(s.roughness, 0.0, 1.0) * 255.0 + 0.5);
    let f = vec3<u32>(sqrt(clamp(s.f0, vec3<f32>(0.0), vec3<f32>(1.0))) * 255.0 + 0.5);
    let k = u32(clamp(s.open, 0.0, 1.0) * 63.0 + 0.5);
    return vec2<u32>(o.x | (o.y << 12u) | (r << 24u), f.x | (f.y << 8u) | (f.z << 16u) | (k << 24u) | (s.place << 30u));
}

fn surf_unpack(p: vec2<u32>) -> Surf {
    var s: Surf;
    let o = vec2<f32>(vec2<u32>(p.x & 4095u, (p.x >> 12u) & 4095u)) / 4095.0;
    s.normal = gi_oct_decode(o * 2.0 - 1.0);
    s.roughness = f32(p.x >> 24u) / 255.0;
    let f = vec3<f32>(vec3<u32>(p.y & 255u, (p.y >> 8u) & 255u, (p.y >> 16u) & 255u)) / 255.0;
    s.f0 = f * f;
    s.open = f32((p.y >> 24u) & 63u) / 63.0;
    s.place = p.y >> 30u;
    return s;
}

// The share a motion target's w carries on top of its mark (1, 3 or 5): how much of a reflection gets through.
fn surf_seen(w: f32) -> f32 {
    return clamp(w - 1.0 - 2.0 * clamp(floor((w - 1.0) * 0.5), 0.0, 2.0), 0.0, 1.0);
}

fn frag_out(in: VertexOutput, c: vec4<f32>, responsive: f32) -> FragOut {
    var o: FragOut;
    o.color = c;
    o.motion = vec4<f32>(taa_motion(in.motion_cur, in.motion_prev), clamp(responsive, 0.0, 1.0), g_mark + g_surf_seen);
    o.near = g_near;
    o.surf = g_surf;
    return o;
}

// ── Ocean surface waves (material type 16, v0.876 real-water Stage 1) ──
//
// GEOMETRIC wave height for the water-shell mesh: four directional trains
// (a subset of the shading octaves' wavelengths) summed as plain vertical
// sinusoids. Heights are REAL-WORLD swell amplitudes, deliberately separate
// from the WAVE*_SLOPE shading table above (those are slope-only tunings for
// normal perturbation; converting them to heights via A = slope*lambda/tau
// would give 16 m swells). No domain warp here: the CPU physics twin
// (terrain::ocean_waves) must reproduce this height EXACTLY (the drawn ==
// sampled golden rule from docs/design/ocean.md), and keeping the sum to
// pure cosines makes the twin trivial + testable. Crest snaking still comes
// from the fragment normal warp, which is shading-only.
// KEEP IN LOCKSTEP with terrain/ocean_waves.rs (guard test parses this
// file for the OCEAN_W* constants).
const OCEAN_W1_LAMBDA: f32 = 2000.0;
const OCEAN_W1_CPS: f32 = 0.028;
const OCEAN_W1_HEIGHT: f32 = 1.1;
const OCEAN_W2_LAMBDA: f32 = 360.0;
const OCEAN_W2_CPS: f32 = 0.07;
const OCEAN_W2_HEIGHT: f32 = 0.7;
const OCEAN_W3_LAMBDA: f32 = 150.0;
const OCEAN_W3_CPS: f32 = 0.105;
const OCEAN_W3_HEIGHT: f32 = 0.45;
// W4 joined the anchored-domain family (v0.1018, residual jitter: at
// lambda 50 the planet-coordinate f32 noise was still ~1% of a wavelength
// of camera-coupled wobble). 32 divides the 64 m anchor modulus;
// dispersion retuned (c ~ 1.25 sqrt(lambda)).
const OCEAN_W4_LAMBDA: f32 = 32.0;
const OCEAN_W4_CPS: f32 = 0.221;
const OCEAN_W4_HEIGHT: f32 = 0.4;
// v0.912 (operator: "add fake geometry to the ocean to simulate the
// smaller waves... right now the waves seem exclusively texture
// related"): two SHORT geometric trains give near water real moving
// chop. Speeds follow deep-water dispersion (c ~ 1.25 sqrt(lambda)).
// Faded out by ~800 m in the vertex shader - beyond that they are
// sub-vertex and shading owns the detail.
// v0.957 (operator: "still just look like a flat 2D shape. No actual
// wave height"): trains 4-6 lifted to Beaufort-4-ish amplitudes now that
// WATER_MAX_PATCH_DEPTH 17 gives ~4.8 m vertices near the camera - the
// chop is real displaced geometry with silhouettes, not shading fiction.
// CPU twin: terrain::ocean_waves::TRAINS (lockstep-tested).
// v0.1017 (operator: "the water is very jittery... all the verts are
// kinda bouncing up and down rapidly"): the chop trains used to phase off
// planet-radius f32 coordinates, whose ~0.5 m quantization SHIFTS as the
// camera moves - most of a 6 m wavelength of camera-coupled noise. They
// now phase in the camera-ANCHORED small domain (the wave texture's 64 m
// modulus anchor) with AXIS-ALIGNED directions and wavelengths that
// DIVIDE 64, so anchor re-snaps shift phase by exact integers (no pops)
// and the CPU twin's f64 planet-coordinate phase matches mod 1 exactly.
// Dispersion retuned to the new lengths (c ~ 1.25 sqrt(lambda)).
const OCEAN_W5_LAMBDA: f32 = 16.0;
const OCEAN_W5_CPS: f32 = 0.31;
const OCEAN_W5_HEIGHT: f32 = 0.35;
const OCEAN_W6_LAMBDA: f32 = 6.4;
const OCEAN_W6_CPS: f32 = 0.49;
const OCEAN_W6_HEIGHT: f32 = 0.1;
const OCEAN_W4_DIR: vec3<f32> = vec3<f32>(0.0, 1.0, 0.0);
const OCEAN_W5_DIR: vec3<f32> = vec3<f32>(1.0, 0.0, 0.0);
const OCEAN_W6_DIR: vec3<f32> = vec3<f32>(0.0, 0.0, 1.0);

// One train's vertical height contribution at planet-local point p_m.
// Phase = distance along the fixed 3D direction in wavelengths, wrapped
// through fract() BEFORE the cos exactly like wave_octave above (at
// planet-radius coordinates a raw phase argument kills GPU sin precision).
fn ocean_height_train(p_m: vec3<f32>, d: vec3<f32>, lambda_m: f32, cps: f32, h: f32, t: f32) -> f32 {
    let phase = fract(dot(p_m, d) / lambda_m - t * cps);
    return h * cos(phase * TAU);
}

// Total wave height (metres, signed) at planet-local position p_m. Wave
// directions reuse the shading octaves' fixed unit vectors so crests align
// with what the fragment normals show.
//
// PER-TRAIN RESOLUTION FADES (v0.1017, water arc increment 1 - operator:
// "holes through the water along the seams" + the hard checkerboard tile
// lines at altitude). The water mesh's vertex spacing grows with camera
// distance (screen-size-driven LOD, ~dist/300 at default split), so each
// train stops being resolvable past dist ~ 60 * lambda: beyond that the
// COARSE side of a cross-depth patch border draws the wave as a straight
// under-sampled edge while the fine side follows the curve - T-junction
// GAPS up to the train's amplitude (the reported holes), and each LOD
// ring polygonalizes the train differently (the reported tile lines).
// Fading every train out BEFORE its under-resolution distance makes any
// border's displacement negligible exactly where neighbors stop agreeing,
// which is the promise the old single global fade only kept for the
// longest swell. The CPU physics twin evaluates at the player (dist ~ 0,
// every fade = 1), so drawn == sampled still holds where it matters.
fn ocean_train_fade(cam_dist: f32, lambda_m: f32) -> f32 {
    let reach = 60.0 * lambda_m;
    return 1.0 - smoothstep(reach * 0.6, reach, cam_dist);
}

// Live sea crest height (m) - light5_cone_inner.x, v0.1051. The shoal fade's
// outer edge scales with it: with 3 m crests a 7 m shelf was plenty, but a 10 m
// storm crest in 7 m of water would punch through the seabed. LOCKSTEP with
// ocean_waves::shoal_top_m.
fn ocean_shoal_top() -> f32 {
    return max(7.0, 2.5 * camera.light5_cone_inner.x);
}

// Water patch vertex spacing, baked per-vertex into uv.y by the shell
// builder. LOCKSTEP with WATER_CELL_CODE_SCALE in planet_chunks.rs.
const WATER_CELL_CODE_SCALE: f32 = 65536.0;

// How far under the live crest the water's BACKSTOP shell sits, metres. LOCKSTEP with
// BACKSTOP_CLEARANCE_M in engine/frame_water.rs (`the_backstop_drop_is_the_shaders`).
const BACKSTOP_CLEARANCE_M: f32 = 0.5;

// ── MEASURED Nyquist gate (v0.1049) ──
// ocean_train_fade above is really a Nyquist gate written in DISTANCE: it
// dies at 60 * lambda because the vertex spacing there is ASSUMED to be
// ~dist/325 (screen-error LOD at split_px 4, px_per_rad ~1300), which puts
// the fade at cell ~ lambda/5.4. The assumption fails exactly where the
// operator sees the artifact: the water leaf budget saturates, so out at the
// horizon the real spacing is 10-15x coarser than dist/325 ([WaterDiag]
// measured 38-60 px of leaf error against a 4 px target at 700 m). The
// shader then displaces waves the mesh cannot represent - 16 verts spanning
// hundreds of metres turn a wave field into big randomly-tilted facets, the
// "flat triangles... only the very furthest", worse on ascent because a
// higher eye sees more sea and the budget cuts coarser still.
//
// So gate on the spacing we MEASURED instead of the one we assumed, at the
// same lambda/9 .. lambda/5.4 threshold the distance version implies. Where
// the budget is not saturated the two agree and nothing changes; where it is,
// this one is right. Taken as a MIN with the distance fade, so it can only
// ever remove displacement, never add it - no new pop anywhere that already
// looked correct. At the player cell is ~0.4 m and every gate is exactly 1,
// so the CPU buoyancy twin (drawn == sampled) is untouched.
fn ocean_cell_gate(cell_m: f32, lambda_m: f32) -> f32 {
    return 1.0 - smoothstep(lambda_m * 0.111, lambda_m * 0.185, cell_m);
}

// The two gates combined: displacement survives only if BOTH the distance
// and the actual mesh resolution can carry the wavelength.
fn ocean_wave_gate(cam_dist: f32, cell_m: f32, lambda_m: f32) -> f32 {
    return min(ocean_train_fade(cam_dist, lambda_m), ocean_cell_gate(cell_m, lambda_m));
}

// `p_m` is the planet-radius position (long swells tolerate its f32
// noise: <= 1% of wavelength at lambda >= 50); `p_anch` is the SAME point
// in the camera-anchored small domain (see the chop constants above).
fn ocean_wave_height(p_m: vec3<f32>, p_anch: vec3<f32>, t: f32, cam_dist: f32, cell_m: f32) -> f32 {
    // Long swells: the global 2-8 km fade (applied by the caller) is well
    // inside their resolution reach, so they need no per-train fade.
    var h = ocean_height_train(p_m, WAVE1_DIR, OCEAN_W1_LAMBDA, OCEAN_W1_CPS, OCEAN_W1_HEIGHT, t)
        * ocean_cell_gate(cell_m, OCEAN_W1_LAMBDA);
    h = h + ocean_height_train(p_m, WAVE3_DIR, OCEAN_W2_LAMBDA, OCEAN_W2_CPS, OCEAN_W2_HEIGHT, t)
        * ocean_cell_gate(cell_m, OCEAN_W2_LAMBDA);
    h = h + ocean_height_train(p_m, WAVE4_DIR, OCEAN_W3_LAMBDA, OCEAN_W3_CPS, OCEAN_W3_HEIGHT, t)
        * ocean_wave_gate(cam_dist, cell_m, OCEAN_W3_LAMBDA);
    h = h + ocean_height_train(p_anch, OCEAN_W4_DIR, OCEAN_W4_LAMBDA, OCEAN_W4_CPS, OCEAN_W4_HEIGHT, t)
        * ocean_wave_gate(cam_dist, cell_m, OCEAN_W4_LAMBDA);
    // Short chop: resolution-faded like the rest (the old fixed 250-800 m
    // band under-resolved the 6 m train past ~360 m), phased in the
    // anchored domain (the jitter fix).
    let near5 = ocean_wave_gate(cam_dist, cell_m, OCEAN_W5_LAMBDA);
    let near6 = ocean_wave_gate(cam_dist, cell_m, OCEAN_W6_LAMBDA);
    if (near5 > 0.001 || near6 > 0.001) {
        h = h + ocean_height_train(p_anch, OCEAN_W5_DIR, OCEAN_W5_LAMBDA, OCEAN_W5_CPS, OCEAN_W5_HEIGHT, t) * near5;
        h = h + ocean_height_train(p_anch, OCEAN_W6_DIR, OCEAN_W6_LAMBDA, OCEAN_W6_CPS, OCEAN_W6_HEIGHT, t) * near6;
    }
    return h;
}

// ── Ocean disaster events (ABYSSAL adoption rung 2, v0.1239) ──
// Analytic tsunami / rogue / maelstrom / hurricane height fields layered on
// top of the wave sea. CPU TWIN: src/terrain/ocean_events.rs - the drawn
// height here must equal event_height_m exactly (buoyancy and the camera
// ride it); every literal below is pinned by that file's
// wgsl_twin_pins_the_adopted_constants test. Positions are projected into
// the event tangent frame from planet-model p_m: the f32 subtraction against
// the anchor quantizes at ~0.5 m, acceptable because every event feature is
// 70 m or wider (same acceptability class as the analytic long swells; the
// f32-at-planet-scale rule's coarse-data boundary).

fn ocean_event_p2(p_m: vec3<f32>) -> vec2<f32> {
    let rel = p_m - camera.ocean_event[11].xyz;
    return vec2<f32>(dot(rel, camera.ocean_event[12].xyz), dot(rel, camera.ocean_event[13].xyz));
}

// sech with the shared argument clamp (SECH_ARG_CLAMP = 12): the clamp is
// part of the profile, keep it identical to the CPU twin.
fn ocean_event_sech(x: f32) -> f32 {
    return 1.0 / cosh(clamp(x, -12.0, 12.0));
}

// Tsunami soliton: sech^2 with the LEADING half of the coordinate compressed
// (the shoaled standing-up face) and a drawdown trough 1.6 widths ahead (the
// receding-sea precursor). a = (dir.xy, crest_dist, amp), b = (width, steep,
// lateral, reserved).
fn ocean_event_soliton(p: vec2<f32>, a: vec4<f32>, b: vec4<f32>) -> f32 {
    if (a.w <= 0.001) {
        return 0.0;
    }
    let dir = a.xy;
    let x = dot(p, dir) - a.z;
    let w = max(b.x, 1.0);
    let lateral = dot(p, vec2<f32>(-dir.y, dir.x));
    let lat_env = exp(-lateral * lateral / (b.z * b.z + 1.0));
    var xf = x;
    if (x > 0.0) {
        xf = x * (1.0 + b.y * 1.35);
    }
    let s = ocean_event_sech(xf / w);
    let d = ocean_event_sech((x - w * 1.6) / (w * 1.1));
    return a.w * (s * s - d * d * 0.16 * b.y) * lat_env;
}

// Vertical-only sum of every active event, mirroring the CPU twin's
// event_height_m: vortex funnel depressions, both solitons, the rogue
// group's full peaky carrier, and the hurricane eyewall ring minus its
// glassy-eye depression. (The CPU BUOYANCY path differs in exactly one
// documented way: it rides the rogue's envelope, never the carrier.)
fn ocean_event_height(p: vec2<f32>) -> f32 {
    var h = 0.0;
    for (var i = 0u; i < 4u; i++) {
        let v = camera.ocean_event[i];
        if (v.w <= 0.0001) {
            continue;
        }
        let x = (length(p - v.xy) + 1e-3) / max(v.z, 1.0);
        h -= v.w / (1.0 + x * x * 2.2);
    }
    h += ocean_event_soliton(p, camera.ocean_event[4], camera.ocean_event[5]);
    h += ocean_event_soliton(p, camera.ocean_event[6], camera.ocean_event[7]);
    let ra = camera.ocean_event[8];
    if (ra.w > 0.001) {
        let rb = camera.ocean_event[9];
        let d = p - ra.xy;
        let r = max(ra.z, 1.0);
        let env = exp(-dot(d, d) / (r * r));
        let phase = dot(d, rb.xy) * (6.28318530718 / max(rb.z, 4.0)) + rb.w;
        let g = (cos(phase) + cos(phase * 1.87 + 1.1) * 0.42 + cos(phase * 0.61 - 0.7) * 0.55)
            / 1.97;
        h += sign(g) * pow(abs(g), 0.72) * env * ra.w;
    }
    let hu = camera.ocean_event[10];
    if (hu.w > 0.001) {
        let x = (length(p - hu.xy) + 1e-3) / max(hu.z, 50.0);
        // Squared manually, NOT pow(q, 2.0): q is negative inside the
        // eyewall radius and WGSL pow with a negative base is undefined
        // (NaN on many drivers). ABYSSAL's GLSL shipped the pow form and
        // got away with it under ANGLE; we do not get to.
        let q = (x - 1.25) * 1.4;
        let ring = exp(-q * q);
        h += ring * hu.w * 3.0 - exp(-x * x * 1.6) * hu.w * 0.4;
    }
    return h;
}

// Breaking-lip foam band of one soliton, on the crest and the forward face
// only (a foamed shoulder reads as a painted slab). Mirrors the CPU twin's
// Soliton::modifiers crest output.
fn ocean_event_soliton_crest(p: vec2<f32>, a: vec4<f32>, b: vec4<f32>) -> f32 {
    if (a.w <= 0.001) {
        return 0.0;
    }
    let dir = a.xy;
    let x = dot(p, dir) - a.z;
    let w = max(b.x, 1.0);
    let lateral = dot(p, vec2<f32>(-dir.y, dir.x));
    let lat_env = exp(-lateral * lateral / (b.z * b.z + 1.0));
    var xf = x;
    if (x > 0.0) {
        xf = x * (1.0 + b.y * 1.35);
    }
    let s = ocean_event_sech(xf / w);
    let d = ocean_event_sech((x - w * 1.6) / (w * 1.1));
    let prof = s * s - d * d * 0.16 * b.y;
    let face_bias = mix(0.25, 1.0, smoothstep(-w * 0.35, w * 0.2, x));
    return smoothstep(0.80, 0.985, prof) * lat_env * face_bias;
}

// Event foam seed + glassy-eye calm for the water SHADING (rung 2b): x =
// crest in [0,~1] (vortex shear saturating at 0.62 - fully broken water
// cannot get whiter - plus soliton breaking lips and the rogue's crest
// band), y = the hurricane's eye calm in [0,1]. Mirrors the CPU twin's
// OceanEvents::modifiers crest/calm outputs; visual-only, so buoyancy is
// untouched.
fn ocean_event_crest_calm(p: vec2<f32>) -> vec2<f32> {
    var crest = 0.0;
    for (var i = 0u; i < 4u; i++) {
        let v = camera.ocean_event[i];
        if (v.w <= 0.0001) {
            continue;
        }
        let x = (length(p - v.xy) + 1e-3) / max(v.z, 1.0);
        var vt = x;
        if (x >= 1.0) {
            vt = 1.0 / (x * x * 0.65 + 0.35);
        }
        crest += vt * exp(-x * x * 0.55) * min(v.w * 0.022, 0.62);
    }
    crest = max(crest, ocean_event_soliton_crest(p, camera.ocean_event[4], camera.ocean_event[5]));
    crest = max(crest, ocean_event_soliton_crest(p, camera.ocean_event[6], camera.ocean_event[7]));
    let ra = camera.ocean_event[8];
    if (ra.w > 0.001) {
        let rb = camera.ocean_event[9];
        let d = p - ra.xy;
        let r = max(ra.z, 1.0);
        let env = exp(-dot(d, d) / (r * r));
        let phase = dot(d, rb.xy) * (6.28318530718 / max(rb.z, 4.0)) + rb.w;
        let g = (cos(phase) + cos(phase * 1.87 + 1.1) * 0.42 + cos(phase * 0.61 - 0.7) * 0.55)
            / 1.97;
        let peaky = sign(g) * pow(abs(g), 0.72);
        crest = max(crest, smoothstep(0.55, 1.0, peaky) * env);
    }
    var calm = 0.0;
    let hu = camera.ocean_event[10];
    if (hu.w > 0.001) {
        let x = (length(p - hu.xy) + 1e-3) / max(hu.z, 50.0);
        calm = exp(-x * x * 1.6);
    }
    return vec2<f32>(clamp(crest, 0.0, 1.0), calm);
}

// HOW FAR APART THE POINTS ARE of the coarsest patch of sea that has this one, metres (2026-12-23,
// crates/humanity-terrain/src/sea_borders.rs): inside a patch its own spacing (`own_m`), on a border what the draw says of
// the patch past it (`Borders::code`). It decides which waves lift the point, so every patch that has it puts it at
// one height. `mark`: 0 inside, 1 to 3 on an edge, 4 to 6 a corner.
fn sea_cell_m(own_m: f32, mark: f32) -> f32 {
    let k = u32(mark + 0.5);
    if (k == 0u) { return own_m; }
    let code = u32(obj_told() + 0.5);
    var levels = (code >> (3u * (k - 1u))) & 7u;
    if (k > 3u) { levels = (code >> (9u + 4u * (k - 4u))) & 15u; }
    return own_m * f32(1u << levels);
}

// THE WIND (the v0.1068 foliage wind and its v0.1079/v0.1089 refinements, moved here from
// vs_main on 2026-11-13 so TAA can evaluate it twice): the object-space position of a vertex of a
// wind class at clock `t`. vs_main calls it at this frame's clock for the drawn position and at
// last frame's (camera.taa.w) for the motion target. Reads vs_model()/vs_rot(), so it is called
// from vs_main only.
fn wind_displace(vpos: vec3<f32>, vuv_x: f32, grass_phase: f32, is_grass: bool, wind_class: f32, t: f32) -> vec3<f32> {
    // ── PER-MESH HEIGHT NORMALISATION (v0.1089) ──────────────────────
    // Everything below is written in METRES, and the cantilever profile
    // `hn` divides by a 12 m reference. Object-space height is metres for
    // a procedural tree (built at t.height_m, instance scale ~1) but MODEL
    // UNITS for a photoscan: the fir/pine meshes are 0.70-1.27 units tall
    // and are scaled 15.1-31.4x at draw time (TREE_MODEL_H in lib.rs). Raw
    // object height would therefore ask a 22 m fir to bend like a 1.27 m
    // shrub - about 11% of the intended lean, i.e. visually nothing.
    //
    // `length(obj_model()[0].xyz)` is the instance's uniform scale (every
    // tree is pushed with Vec3::splat), so h * s is a metric height valid
    // for BOTH mesh paths, and dividing the object-space displacement back
    // by s makes the WORLD displacement depend only on metres. No new
    // per-material data, no vertex channel, no wiring.
    let iscale = max(length(vs_model()[0].xyz), 1.0e-4);
    let h = max(vpos.y, 0.0) * iscale;
    // Reference height for the cantilever profile. A tree bends against a
    // 12 m stand; a 35 cm grass blade IS the whole cantilever, so its own
    // height is the reference - otherwise `hn` sits on its 0.1 floor and
    // the sward is rigid in a gale.
    let wind_ref_m = select(12.0, iscale, is_grass);
    // ── LIVE WIND INPUT (v0.1079) ────────────────────────────────────
    // light7_cone_inner = (wind_dir_world.xyz, wind_speed_m_s), poked by
    // the renderer from WeatherState. The light0..7 cone_inner fields are
    // LEGACY (see the struct comment above: real scene lights moved to the
    // uncapped storage buffer in v0.782), which is why light4/5/6 already
    // carry the ocean anchor, sea crest and sea sphere. light7 was the last
    // free one.
    //
    // THE POKE MUST LIVE BESIDE THE SEA POKES in the CELESTIAL-pass
    // uniform stamp (renderer/mod.rs, the block that re-writes offsets
    // 528/544/560 after celestial_uniforms() has stamped the whole
    // buffer). Planet-surface trees are pushed as celestial_objects, so a
    // poke made only against the main-pass stamp never reaches them.
    //
    // FALLBACK, deliberately not a zero: an unwritten or zero slot means
    // "no publisher yet / weather off", and a zero wind speed would freeze
    // every plant on the planet - strictly worse than what shipped before.
    // A 4 m/s default breeze reproduces the pre-v0.1079 look.
    var wind_w = camera.light7_cone_inner.xyz;
    var wind_v = camera.light7_cone_inner.w;
    if (dot(wind_w, wind_w) < 0.25 || wind_v <= 0.0) {
        wind_w = vec3<f32>(0.86, 0.0, 0.32);
        wind_v = 4.0;
    }
    wind_w = normalize(wind_w);
    // World wind -> OBJECT space. transpose(normal_matrix) is model^-1 for
    // the rotation + uniform-scale transforms plants use (the same
    // identity the water branch uses below and the leaf-detail branch in
    // 90-fragment-main uses). This is the fix for the fanning stand: the
    // displacement is applied BEFORE obj_model(), so undoing the instance
    // yaw here is exactly what makes every tree in a stand lean the SAME
    // compass direction. Before this the wind vector was a CONSTANT in
    // object space, so each tree's random yaw (planet_chunks.rs, `az`)
    // rotated it and neighbours swayed in opposite directions.
    //
    // Object +Y IS the trunk axis by construction, so zeroing it leaves a
    // purely tangential lean: trees bend across the ground, never into or
    // out of it, at any latitude.
    var wind_dir = (transpose(vs_rot()) * vec4<f32>(wind_w, 0.0)).xyz;
    wind_dir.y = 0.0;
    let wl = length(wind_dir);
    if (wl < 1.0e-4) {
        // Wind blowing straight down the trunk axis (only at a pole or on
        // a tipped-over instance): pick any tangent rather than NaN.
        wind_dir = vec3<f32>(1.0, 0.0, 0.0);
    } else {
        wind_dir = wind_dir / wl;
    }
    // Per-plant phase so a stand does not sway in lockstep.
    //
    // Built to be EXACTLY 64 m-PERIODIC in both horizontal axes. The
    // translation below is render space, which re-snaps as the floating
    // origin rebases; an arbitrary phase would jump at every rebase and
    // pop the whole forest. With integer harmonics of TAU/64 a rebase by a
    // multiple of 64 m shifts the phase by a whole number of periods, so
    // the sway is continuous across it. Same discipline the ocean chop
    // trains use (CLAUDE.md, f32-at-planet-scale).
    let o = vs_model()[3].xyz;
    let k = 6.283185307 / 64.0;
    // Grass adds its OWN phase from the planet-fixed stream. The
    // positional term alone spans 0.29 rad/m, and tillers stand 15 cm
    // apart at peak density, so a whole clump would sway in lockstep -
    // which is what a stiff mat looks like, not a sward. The stream phase
    // is a per-tiller constant, so it survives every floating-origin
    // rebase exactly like the 64 m-periodic term does.
    let phase = o.x * k * 3.0 + o.z * k * 5.0
        + select(0.0, grass_phase, is_grass);
    // TRAVELLING GUST FRONT. A gust is a spatial cell advecting downwind
    // at roughly the mean wind speed (the visible wave that crosses a
    // canopy), not a standing pulse - the old envelope used a
    // position-derived phase with no time-space coupling, so it throbbed
    // in place.
    //
    // The travel direction is SNAPPED to integer harmonics of TAU/64 for
    // the same reason the per-plant phase is: an arbitrary dot(o, wind)
    // is not 64 m-periodic and every floating-origin rebase would pop the
    // whole forest. Rounding the horizontal wind to a x2 integer lattice
    // gives a 32-64 m gust wavelength and an angular resolution far finer
    // than anyone can read off a canopy.
    var nz = round(vec2<f32>(wind_w.x, wind_w.z) * 2.0);
    if (abs(nz.x) + abs(nz.y) < 0.5) {
        nz = vec2<f32>(1.0, 0.0);
    }
    let kv = nz * k;
    // Phase = K.x - |K| v t: the crests move downwind at the wind speed.
    let travel = o.x * kv.x + o.z * kv.y - length(kv) * wind_v * t;
    let gust = 0.65 + 0.35 * sin(travel);
    // STATIC LEAN. Drag on a crown goes as v^2, so a stand holds a mean
    // downwind deflection proportional to the square of the wind speed and
    // oscillates ABOUT that lean; at Beaufort 8 (17-20 m/s) the textbook
    // description is "whole trees in motion". A zero-mean sway, which is
    // all this branch had, renders a hurricane as a calm day.
    //
    // hn is a cantilever profile: zero at the foot, growing to the tip, and
    // normalised against a 12 m reference so a 22 m fir does not fold flat
    // while an 8 m cherry barely moves. lean_frac is capped at 0.30 so even
    // a 25 m/s hurricane roll bends the stand hard without laying it down.
    //
    // GRASS (type 23) uses the same shape with its own two numbers, and
    // both have to move together. A 35 cm blade is a slender cantilever
    // with almost no section modulus: at 10 m/s it lies well over, where
    // a 20 m fir has barely started. Raising only the CAP would change
    // nothing - 6.0e-4 * 10^2 is 0.06, so the tree curve never reaches
    // even the tree cap at grass-relevant speeds. So the coefficient goes
    // up 10x AND the cap goes to 0.85: 4 m/s (the fallback breeze) leans
    // ~10%, 10 m/s leans ~60%, and anything past ~12 m/s pins at 0.85,
    // which is laid over without folding the blade through the ground.
    let v2 = wind_v * wind_v;
    let lean_frac = select(
        min(6.0e-4 * v2, 0.30),
        min(6.0e-3 * v2, 0.85),
        is_grass,
    );
    let hn = clamp(h / wind_ref_m, 0.1, 1.0);
    let lean_m = h * hn * lean_frac;
    // Sway about the lean: a wind-scaled term plus a small calm-air term,
    // so a still day still breathes instead of freezing. Grass ripples at
    // roughly twice a tree's period - the visible wave crossing a meadow
    // is a fast one.
    let sway_amp = h * (0.020 + 0.55 * hn * lean_frac);
    let sway_hz = select(0.9 + 0.02 * wind_v, 1.9 + 0.06 * wind_v, is_grass);
    let sway = sway_amp * sin(t * sway_hz + phase);
    // Metres of displacement -> OBJECT units (see iscale above).
    let obj_per_m = 1.0 / iscale;
    var wind_pos = vpos
        + wind_dir * ((lean_m + sway) * gust * obj_per_m);
    // Leaf flutter: blades only (organ bit 19), faster and smaller, partly
    // across the wind so foliage shimmers rather than shunting sideways.
    // Foliage class only, and structurally impossible on the other two
    // transports anyway: a cluster card's uv.x is 2*ao_code + u01 (max 127)
    // and a bark tube's is a tile coordinate, so bit 19 can never be set on
    // either - which is exactly why the class, not the packed bit, decides
    // whether a mesh sways at all.
    let packed = u32(round(max(vuv_x, 0.0)));
    if (wind_class >= 1.5 && (packed & 524288u) != 0u) {
        // Flutter scales with plant size. A flat amplitude made a 0.3 m
        // strawberry shake as hard as an 18 m oak, and the crop path uses
        // this same material. fv adds the wind-speed response: leaves are
        // the first thing to show a rising wind and the last to stop.
        // Grass: the same amplitudes are metres tuned for a ~10 cm tree
        // leaf, so a 35 cm blade needs its own weight (1.6/m puts a
        // full-height blade tip at ~0.56, i.e. ~3 cm of flutter), and it
        // flutters at roughly TWICE the frequency - a blade is far
        // lighter and stiffer relative to its length than a leaf on a
        // petiole, so it buzzes where foliage wafts.
        let fl = clamp(h * select(0.35, 1.6, is_grass), 0.10, 1.0);
        let fv = clamp(wind_v / 6.0, 0.35, 3.0);
        let fmul = select(1.0, 2.0, is_grass);
        let f = sin(t * (5.1 + 0.15 * wind_v) * fmul + phase * 3.7 + h * 2.3);
        let g = cos(t * (6.7 + 0.20 * wind_v) * fmul + phase * 2.1 + h * 1.7);
        wind_pos = wind_pos
            + wind_dir * (f * 0.055 * gust * fl * fv * obj_per_m)
            + vec3<f32>(0.0, 1.0, 0.0) * (g * 0.030 * gust * fl * fv * obj_per_m)
            + vec3<f32>(-wind_dir.z, 0.0, wind_dir.x)
                * (g * 0.040 * gust * fl * fv * obj_per_m);
    }
    return wind_pos;
}

// Blades of grass, or flowers, that stand in patches (engine/lawns.rs): of the grass's type, each patch a copy of its
// mesh and not one tuft of the planet's.
fn is_lawn() -> bool {
    return material.params.z >= 22.5 && material.params.z < 23.5 && material.params.w > 0.5;
}

// How far the wind bends a patch's vertex over at clock `t`: the way it blows, straight up, how far over for each unit of the
// patch's height, and that height in metres. The patch stands one high and is stretched to its height, so a vertex's own height
// says how far up its blade it is: the tip goes the farthest, the foot stays. The gusts run over the lawn as they do over the
// planet's grass (`wind_displace`, whose numbers these are).
struct LawnWind { way: vec3<f32>, up: vec3<f32>, over: f32, tall: f32 };
fn lawn_wind(vpos: vec3<f32>, t: f32) -> LawnWind {
    var wind = camera.light7_cone_inner;
    if (dot(wind.xyz, wind.xyz) < 0.25 || wind.w <= 0.0) { wind = vec4<f32>(0.86, 0.0, 0.32, 4.0); }
    let up_m = vs_model()[1].xyz;
    let tall = max(length(up_m), 1.0e-3);
    let up = up_m / tall;
    let blows = wind.xyz - up * dot(wind.xyz, up);
    let way = blows / max(length(blows), 1.0e-3);
    let at = (vs_model() * vec4<f32>(vpos.x, 0.0, vpos.z, 1.0)).xyz;
    let k = 6.283185307 / 64.0;
    let gust = 0.65 + 0.35 * sin(k * (at.x * 2.0 + at.z) - 2.236 * k * wind.w * t);
    let ripple = sin(t * (1.9 + 0.06 * wind.w) + k * (at.x * 37.0 + at.z * 29.0));
    let lean = min(6.0e-3 * wind.w * wind.w, 0.7);
    let over = (lean + (0.05 + 0.5 * lean) * ripple) * gust * vpos.y * vpos.y;
    return LawnWind(way, up, over, tall);
}

// Where that puts it, in the patch's own measures.
fn lawn_sway(vpos: vec3<f32>, t: f32) -> vec3<f32> {
    let w = lawn_wind(vpos, t);
    let moved = (w.way * w.over - w.up * (0.5 * w.over * w.over)) * w.tall;
    // The rotation of a copy goes by the inverse of its stretch, so turned round it takes the world back to the patch.
    return vpos + (transpose(vs_rot()) * vec4<f32>(moved, 0.0)).xyz;
}

// A BLADE OF A LAWN is told which way its own face looks (renderer/leaf_depth.rs `tell_blades`; what is planted in a bed is not): `face` in the still
// air. It is `lit` by mostly the sky's direction, as the ground under it is, so that a lawn is as light where its blades end as
// where they stand; its shine and the light that comes through it go by its `own`, which the wind turns as it bends the blade.
struct BladeWays { lit: vec3<f32>, own: vec3<f32> };
fn blade_ways(vpos: vec3<f32>, face: vec3<f32>, t: f32) -> BladeWays {
    let w = lawn_wind(vpos, t);
    let level = face - w.up * dot(face, w.up);
    // How far over it goes for each step up, and how far that takes it down (`lawn_sway`): `over` grows with the square of the height.
    let bends = 2.0 * w.over / max(vpos.y, 0.05);
    let drops = w.over * bends;
    let own = face * (1.0 - drops) - w.up * (bends * dot(face, w.way) - drops * dot(face, w.up));
    return BladeWays(normalize(w.up + level * (0.45 / max(length(level), 1.0e-3))), own / max(length(own), 1.0e-4));
}

// What marks a part of a living thing in its packed colour: a leaf, a fruit, or plain tissue as a stem and a flower's middle
// are (plant_mesh.rs `Organ`). The dark ground between a lawn's blades has none of them.
const GROWS: u32 = 3670016u;

// A patch's vertex while its patch is coming or going (`fade`, as `obj_lod_fade`; 0 is all of it). Each blade goes down into the
// ground, or comes up out of it, at a time of its own, so that a patch and the one that takes its place are together as thick
// as one of them, and no pixel is dropped for it (fs_grass). What is gone is all at one point, which is drawn nowhere. The dark
// on the ground (no leaf) stays, and goes over from the one's to the other's in its colour (90-fragment-main.wgsl).
fn lawn_stands(vpos: vec3<f32>, vuv_x: f32, fade: f32) -> vec3<f32> {
    let packed = u32(round(max(vuv_x, 0.0)));
    if (fade == 0.0 || (packed & GROWS) == 0u) { return vpos; }
    let share = select(1.0 + fade, fade, fade > 0.0);
    // A blade's own time, by its colour, which all of it has.
    let own = f32((packed * 2654435769u) >> 20u) / 4096.0;
    let high = clamp((share * 1.25 - own) * 4.0, 0.0, 1.0);
    return select(vec3<f32>(0.0), vec3<f32>(vpos.x, vpos.y * high, vpos.z), high > 0.0);
}

// Where the wind has a vertex at clock `t`: a lawn's patch by its own rule, every other plant by `wind_displace`, which the
// shadows' sway shader has word for word (shadow_atlas_sway.wgsl; a lawn's blades cast none).
fn blown(vpos: vec3<f32>, vuv_x: f32, grass_phase: f32, is_grass: bool, wind_class: f32, t: f32) -> vec3<f32> {
    if (is_lawn()) { return lawn_sway(lawn_stands(vpos, vuv_x, g_inst_data.w), t); }
    return wind_displace(vpos, vuv_x, grass_phase, is_grass, wind_class, t);
}

// A lake's sheet: of the sea's type, flat, and no part of the ball of the sea (93-lakes.wgsl).
fn is_lake() -> bool {
    return material.params.w > 0.5;
}

// The two directions along the ground at a tuft: `GrassInstance::axes` (renderer/mesh.rs) is the same on the other side.
struct GroundAxes { a: vec3<f32>, b: vec3<f32> };
fn grass_axes(up: vec3<f32>) -> GroundAxes {
    // The axis furthest from `up`, so the cross product never degenerates.
    let away = select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), abs(up.y) > 0.9);
    let a = normalize(cross(away, up));
    return GroundAxes(a, cross(up, a));
}

// `v` turned about a tuft's foot as far as the tuft leans (`lean` radians along `g`'s two directions).
fn grass_leans(v: vec3<f32>, up: vec3<f32>, g: GroundAxes, lean: vec2<f32>) -> vec3<f32> {
    let over = length(lean);
    if (over < 1.0e-4) { return v; }
    let way = (g.a * lean.x + g.b * lean.y) / over;
    let rise = dot(v, up);
    let along = dot(v, way);
    return v + up * (rise * (cos(over) - 1.0) - along * sin(over)) + way * (along * (cos(over) - 1.0) + rise * sin(over));
}

@vertex
fn vs_main(vertex: VertexInput) -> VertexOutput {
    g_inst_data = vertex.inst_pos_fade;
    var out: VertexOutput;
    // ── GRASS STRAND TRANSFORM (type 23, v0.1091) ────────────────────────
    // The shared tiller mesh is built at UNIT height in a Y-up frame, so an
    // instance is: rotate Y onto the local radial up, spin by yaw, scale by
    // the height it stands at, translate to its base. Assembled here as a
    // matrix so the wind + normal code below is shared verbatim with trees.
    let is_grass = material.params.z >= 22.5 && material.params.z < 23.5 && !is_lawn();
    if (is_grass) {
        let ground_up = normalize(vertex.inst_up_scale.xyz);
        let scl = max(vertex.inst_up_scale.w, 1.0e-4);
        // Any tangent will do (the mesh's own fan covers every azimuth and
        // the yaw below randomises what is left).
        let g = grass_axes(ground_up);
        // (Its tips' glow rides with the yaw, 8 for each 255th of it.)
        let yaw = vertex.inst_grass.x - 8.0 * floor(vertex.inst_grass.x / 8.0);
        let cs = cos(yaw);
        let sn = sin(yaw);
        // A foot leans the whole tuft over, about its own foot.
        let lean = vec2<f32>(vertex.inst_pos_fade.w, vertex.inst_grass.w);
        let up = grass_leans(ground_up, ground_up, g, lean);
        let sx = grass_leans(g.a * cs + g.b * sn, ground_up, g, lean);
        let sz = grass_leans(g.b * cs - g.a * sn, ground_up, g, lean);
        g_inst_rot = mat4x4<f32>(
            vec4<f32>(sx, 0.0),
            vec4<f32>(up, 0.0),
            vec4<f32>(sz, 0.0),
            vec4<f32>(0.0, 0.0, 0.0, 1.0),
        );
        g_inst_model = mat4x4<f32>(
            vec4<f32>(sx * scl, 0.0),
            vec4<f32>(up * scl, 0.0),
            vec4<f32>(sz * scl, 0.0),
            vec4<f32>(vertex.inst_pos_fade.xyz, 1.0),
        );
        g_inst_xform = true;
    }
    // One of many copies of a mesh (renderer/copies.rs): turned and placed by its own instance.
    let is_copy = !is_grass && vertex.inst_grass.w > 0.5;
    if (!is_grass) { row_told(vertex.inst_grass.w); }
    if (is_copy) {
        let q = vertex.inst_up_scale;
        let q2 = q.xyz * 2.0;
        let sq = q.xyz * q2;
        let w2 = q.w * q2;
        let xy = q.x * q2.y;
        let xz = q.x * q2.z;
        let yz = q.y * q2.z;
        g_inst_rot = mat4x4<f32>(
            vec4<f32>(1.0 - sq.y - sq.z, xy + w2.z, xz - w2.y, 0.0),
            vec4<f32>(xy - w2.z, 1.0 - sq.x - sq.z, yz + w2.x, 0.0),
            vec4<f32>(xz + w2.y, yz - w2.x, 1.0 - sq.x - sq.y, 0.0),
            vec4<f32>(0.0, 0.0, 0.0, 1.0),
        );
        // A stretched copy's mark is its three stretches, in hundredths, as the digits of one whole number.
        var stretch = vec3<f32>(1.0);
        if (vertex.inst_grass.w > 1.5) {
            let n = u32(vertex.inst_grass.w);
            stretch = vec3<f32>(f32(n & 255u), f32((n >> 8u) & 255u), f32(n >> 16u)) * 0.01;
        }
        g_inst_model = mat4x4<f32>(g_inst_rot[0] * stretch.x, g_inst_rot[1] * stretch.y, g_inst_rot[2] * stretch.z, vec4<f32>(vertex.inst_pos_fade.xyz, 1.0));
        // Its normals go by the inverse, so that they stay square to what was stretched.
        g_inst_rot[0] = g_inst_rot[0] / stretch.x;
        g_inst_rot[1] = g_inst_rot[1] / stretch.y;
        g_inst_rot[2] = g_inst_rot[2] / stretch.z;
        g_inst_xform = true;
    }
    var world_pos = vs_model() * vec4<f32>(vertex.position, 1.0);
    // TAA: this vertex in object space LAST frame (the wind below re-evaluates it at the previous
    // clock), placed by last frame's model; the water adds its previous displacement.
    var prev_local = vertex.prev_position;
    // Wind displacement in world space, for the fragment's pre-wind material
    // domain (VertexOutput.wind_offset). Written by the wind branch below for
    // every wind class (v0.1089; it used to be the type-20 branch alone).
    var wind_off_w = vec3<f32>(0.0, 0.0, 0.0);
    // The model matrix's w ROW carries per-object metadata (model[0].w =
    // LOD crossfade, v0.920), so rebuild the homogeneous w explicitly. For
    // an ordinary TRS matrix this is a no-op; with metadata present it is
    // what keeps clip_position correct. xyz is untouched by the w row.
    world_pos = vec4<f32>(world_pos.xyz, 1.0);
    // Water shell (type 16): displace the vertex radially by the analytic
    // wave height, computed in the planet-local frame via the same
    // center + inverse-rotation trick the planet fragment branch uses
    // (material.base_color.xyz = planet center in render space;
    // transpose(normal_matrix) = model^-1).
    //
    // params.x (the metallic slot, unused by water) > 0.5 marks the FLAT
    // BACKSTOP shell (v0.1019): the coarse deep-water layer under the
    // wave shell never takes WAVES - but since v0.1043 it DOES take the
    // borders (sea_cell_m), so its own patches meet too.
    // ── FOLIAGE WIND (type 20, v0.1068) ──────────────────────────────────
    // Static vegetation reads as dead more than any polygon count does, and
    // this is the cheapest large fidelity win available: it needs NO vertex
    // channel, NO new binding and NO new pipeline.
    //
    // The wind WEIGHT is free because of how the geometry is authored: a plant
    // is built with its base at the object origin and +Y up, so the raw
    // object-space height IS the weight - zero at the trunk foot, largest in
    // the canopy. The organ tag already in the packed UV separates a stiff
    // stem from a fluttering blade.
    //
    // Displacement happens in OBJECT space, before the model matrix, so it
    // inherits the instance rotation and scale for free (a bigger tree sways
    // proportionally further). It also runs in the shadow pass, which shares
    // this entry point, so shadows sway WITH the foliage instead of detaching.
    //
    // f32 safety: everything here is object-space (metres, small) plus a phase
    // taken from the model matrix translation, which is RENDER space and so
    // already camera-relative. No planet-radius magnitudes enter the math.
    // ── WHICH MATERIALS SWAY (v0.1089, wind coverage) ────────────────────
    // Through v0.1088 the gate was `type == 20` alone, so the two OTHER halves
    // of a tree stood dead still in an 18 m/s storm: the photoscanned conifers
    // (type 19) and the cluster cards that ARE the crown of a clustered species
    // (type 21). A crown displaced downwind over a rigid trunk, or a stand of
    // firs standing to attention beside a bending procedural stand, is a worse
    // artifact than no wind at all.
    //
    // The class is decided BY TYPE for the three plant-exclusive types, and by
    // an explicit per-material opt-in for type 19 - because type 19 is NOT
    // plant-exclusive. The same "textured mesh" type draws furniture and
    // machine glTFs (engine/home_meshes.rs) and world decorations
    // (engine/world_load.rs); stamping it wholesale would give every bed, sofa
    // and fridge a permanent indoor 4 cm sway (the fallback breeze below never
    // reaches zero), shadows included, forever. So type 19 sways only when its
    // creation site says so through params.w, which is free on this type: the
    // fragment branch zeroes emissive_strength for type 19 unconditionally.
    //   0 = static, 1 = woody (lean + sway), 2 = foliage (lean + sway, and
    //   flutter on faces carrying the leaf organ bit).
    var wind_class = 0.0;
    let wind_mt = material.params.z;
    if (wind_mt >= 19.5 && wind_mt < 20.5) {
        // type 20: procedural plant mesh (leaves + stems). A NEGATIVE params.w
        // marks a RIGID one (2026-09-27, plant_mesh::PLANT_RIGID_FLAG): a
        // mushroom rack's blocks, beds and fruit, which stand in the still
        // air of a tent. It can only turn the wind OFF, never on. The type-20
        // fragment branch zeroes emissive, so the slot carries nothing else.
        wind_class = select(2.0, 0.0, material.params.w < -0.5);
    } else if (wind_mt >= 20.5 && wind_mt < 21.5) {
        wind_class = 2.0; // type 21: foliage cluster card
    } else if (wind_mt >= 21.5 && wind_mt < 22.5) {
        wind_class = 1.0; // type 22: baked-bark wood mesh
    } else if (wind_mt >= 22.5 && wind_mt < 23.5) {
        wind_class = 2.0; // type 23: grass strand (its own constants below)
    } else if (wind_mt >= 18.5 && wind_mt < 19.5) {
        wind_class = clamp(material.params.w, 0.0, 2.0); // type 19: opt-in
    }
    if (wind_class >= 0.5) {
        let wind_pos = blown(vertex.position, vertex.uv.x, vertex.inst_grass.y - 8.0 * floor(vertex.inst_grass.y / 8.0), is_grass, wind_class, camera.sun_color.w);
        // TAA: the same sway at last frame's clock, for the motion target (renderer/taa.rs).
        if (camera.taa.z > 0.5) {
            prev_local = blown(vertex.position, vertex.uv.x, vertex.inst_grass.y - 8.0 * floor(vertex.inst_grass.y / 8.0), is_grass, wind_class, camera.taa.w);
        } else {
            prev_local = wind_pos;
        }
        world_pos = vs_model() * vec4<f32>(wind_pos, 1.0);
        world_pos = vec4<f32>(world_pos.xyz, 1.0);
        // The world-space displacement this branch just applied: rotation of
        // the object-space delta (w=0 - no translation).
        wind_off_w = (vs_model() * vec4<f32>(wind_pos - vertex.position, 0.0)).xyz;
    }

    // TAA: the water vertex last frame (its previous displacement), set in the branch below.
    var water_prev = world_pos;
    var disp_prev = 0.0;
    var sea_side_prev = vec3<f32>(0.0);
    let is_sea = material.params.z >= 15.5 && material.params.z < 16.5 && !is_lake();
    if (is_sea) {
        let inv_model = transpose(obj_normal_matrix());
        let dir_world = world_pos.xyz - material.base_color.xyz;
        let r = length(dir_world);
        if (r > 1.0) {
            let radial = dir_world / r;
            let dir = normalize((inv_model * vec4<f32>(dir_world, 0.0)).xyz);
            let cam_dist = length(camera.view_pos.xyz - world_pos.xyz);
            var disp = 0.0;
            if (material.params.x < 0.5) {
                // Distance fade (v0.878.2): waves are invisible beyond a
                // few km, so fading displacement to zero keeps the far
                // field a clean sphere. 2..8 km band; inside 2 km, full.
                let fade = 1.0 - smoothstep(2000.0, 8000.0, cam_dist);
                if (fade > 0.001) {
                    // Shoal damping (v0.957): the packed UV carries the
                    // baked water depth (low 16 bits = decimetres), so the
                    // taller chop dies toward the waterline instead of
                    // stabbing through beach terrain. CPU twin:
                    // ocean_waves::shoal_factor (drawn == sampled).
                    let depth_m = f32(u32(round(max(vertex.uv.x, 0.0))) & 65535u) / 10.0;
                    let shoal = smoothstep(0.4, ocean_shoal_top(), depth_m);
                    // Camera-anchored small-domain positions (v0.1017
                    // jitter fix + v0.1040 cascade B): camera-to-vertex
                    // delta in the planet-local frame plus each cascade's
                    // own modulus anchor - small magnitudes only.
                    let anchw = vec3<f32>(
                        camera.light0_cone_inner.y,
                        camera.light0_cone_inner.z,
                        camera.light0_cone_inner.w,
                    );
                    let dvw = (inv_model
                        * vec4<f32>(world_pos.xyz - camera.view_pos.xyz, 0.0)).xyz;
                    let p_m = dir * r;
                    let p64 = anchw + dvw;
                    let t = camera.sun_color.w;
                    // uv.y carries how far apart this patch's points are, the normal where on it this one is.
                    let cell_m = sea_cell_m(vertex.uv.y * WATER_CELL_CODE_SCALE, vertex.normal.x);
                    var h = 0.0;
                    // TAA: the same surface at the previous clock (p64 is the vertex's own
                    // planet-frame position modulo 64 m, so it holds for last frame).
                    var h_prev = 0.0;
                    if (sea_waves_on()) {
                        // The real waves (94-sea-waves.wgsl): the water moves sideways too, which draws its crests
                        // together. The fragment stage takes the step back to know which water it looks at.
                        let ahead = sea_flat(camera.waves[4].xyz, dir);
                        let aside = sea_flat(camera.waves[5].xyz, dir);
                        let moved = sea_moved(dvw, cell_m, false);
                        let step = ahead * moved.x + aside * moved.y;
                        h = moved.z;
                        h_prev = h;
                        wind_off_w = (vs_model() * vec4<f32>(step * (fade * shoal), 0.0)).xyz;
                        sea_side_prev = wind_off_w;
                        if (camera.taa.z > 0.5) {
                            let was = sea_moved(dvw, cell_m, true);
                            h_prev = was.z;
                            sea_side_prev = (vs_model() * vec4<f32>((ahead * was.x + aside * was.y) * (fade * shoal), 0.0)).xyz;
                        }
                    } else {
                        h = ocean_wave_height(p_m, p64, t, cam_dist, cell_m);
                        h_prev = h;
                        if (camera.taa.z > 0.5) {
                            h_prev = ocean_wave_height(p_m, p64, camera.taa.w, cam_dist, cell_m);
                        }
                    }
                    // Ocean disaster events (rung 2): added OUTSIDE the wave
                    // fade - a tsunami must not die at the 2-8 km wave
                    // displacement fade - but INSIDE the shoal gate so a
                    // pinned wall still cannot stab through beach terrain
                    // (surf run-up is lifecycle-rung work). The uniform
                    // branch costs nothing when row 11's flag is 0.
                    var event_h = 0.0;
                    if (camera.ocean_event[11].w > 0.5) {
                        event_h = ocean_event_height(ocean_event_p2(p_m));
                    }
                    disp_prev = disp + h_prev * fade * shoal + event_h * shoal;
                    disp = disp + h * fade * shoal + event_h * shoal;
                }
            } else {
                // The BACKSTOP's drop (2026-11-13): under this frame's crest by the clearance.
                // It was baked into each kept patch from the crest at build time, so a sea that
                // rose after (wind, a storm, an ocean event folded into the crest) left the kept
                // patches standing in the new troughs. CPU twin:
                // engine/frame_water.rs `backstop_shader_drop_m` (drawn == sampled).
                disp = disp - (camera.light5_cone_inner.x + BACKSTOP_CLEARANCE_M);
            }
            water_prev = vec4<f32>(world_pos.xyz + radial * disp_prev + sea_side_prev, 1.0);
            world_pos = vec4<f32>(world_pos.xyz + radial * disp + wind_off_w, 1.0);
        }
    }
    out.world_position = world_pos.xyz;
    out.wind_offset = wind_off_w;
    let cur_clip = camera.view_proj * world_pos;
    out.clip_position = taa_jitter(cur_clip);
    out.motion_cur = cur_clip.xyw;
    var prev_world = vs_prev_model() * vec4<f32>(prev_local, 1.0);
    prev_world = vec4<f32>(prev_world.xyz, 1.0);
    if (is_sea) {
        prev_world = water_prev;
    }
    out.motion_prev = (camera.prev_view_proj * prev_world).xyw;
    // A sea patch's points carry where they are on it in the normal slot (`sea_cell_m`), and how much of what lies
    // round them is sea (`sea_painted`), which goes on where another thing's own place does;
    // their geometric normal is the radial, which the water FS re-derives
    // from position anyway - this keeps the interpolated value sane.
    if (is_sea) {
        out.world_normal = normalize(world_pos.xyz - material.base_color.xyz);
        out.own = vec3<f32>(vertex.normal.y, 0.0, 0.0);
    } else if (is_lawn() || (material.params.z >= 19.5 && material.params.z < 20.5)) {
        // A PLANT. Its corners carry where on their leaf they lie in the place of where they are on the mesh (81-leaves.wgsl).
        let corner = leaf_corner_of(vertex.normal);
        out.world_normal = normalize((vs_rot() * vec4<f32>(corner.way, 0.0)).xyz);
        out.edges = corner.open;
        out.own = corner.spot;
        if (is_lawn() && corner.spot.z > 254.5) {
            let ways = blade_ways(vertex.position, out.world_normal, camera.sun_color.w);
            out.world_normal = ways.lit;
            out.edges = vec4<f32>(ways.own, 1.0);
        }
    } else {
        let corner = corner_of(vertex.normal);
        out.world_normal = normalize((vs_rot() * vec4<f32>(corner.way, 0.0)).xyz);
        out.edges = corner.edges;
        let m = vs_model();
        out.own = vertex.position * vec3<f32>(length(m[0].xyz), length(m[1].xyz), length(m[2].xyz));
        if (is_copy) {
            // Two copies of one mesh have bumps of their own, by their shade, which stays theirs wherever the eye is.
            out.own += fract(vertex.inst_grass.xyz * vec3<f32>(917.3, 613.7, 421.1)) * 40.0;
        }
    }
    out.uv = vertex.uv;
    out.pack = vertex.uv;
    // How far its patch has come or gone, and how far up its blade this is (90-fragment-main.wgsl, type 23).
    if (is_lawn()) { out.uv = vec2<f32>(vertex.inst_pos_fade.w, vertex.position.y); }
    // inst_data is the terrain-batch variant's per-patch transport. Grass is
    // never drawn through that variant, so for a grass instance the slot
    // carries the per-tiller ALBEDO instead - which is the only per-instance
    // thing the fragment stage needs and costs no new interpolant.
    if (is_grass) {
        // How far from the blade's rib this is toward its edges (-1 and 1), and how high up the tuft (1 is its full height).
        out.uv = vec2<f32>(vertex.uv.y, vertex.position.y);
        // And how brightly the tuft glows, and twice the number of its color. (Not in inst_data.w, which is a fade: obj_lod_fade.)
        out.pack.y = floor(vertex.inst_grass.x / 8.0) / 255.0 + 2.0 * floor(vertex.inst_grass.y / 8.0);
        let cpk = u32(round(max(vertex.inst_grass.z, 0.0)));
        out.inst_data = vec4<f32>(
            f32((cpk >> 16u) & 255u) / 255.0,
            f32((cpk >> 8u) & 255u) / 255.0,
            f32(cpk & 255u) / 255.0,
            0.0,
        );
    } else if (is_copy) {
        // A copy's tint and its fade: the fragment has no other use for its place.
        out.inst_data = vec4<f32>(vertex.inst_grass.xyz, vertex.inst_pos_fade.w);
    } else {
        out.inst_data = vertex.inst_pos_fade;
        if (g_row > 0u) { out.inst_data.x = -f32(g_row); }
        // A pane of glass says which room it stands in (85-room-gi.wgsl `pane_room`, read in frag_tail); x is never over 0,
        // by which the fragment knows it is no copy.
        if (HAS_ROOM_GI && abs(material.params.z - 1.0) < 0.5 && material.base_color.a < 0.999) {
            out.inst_data.y = pane_room(world_pos.xyz);
        }
    }
    return out;
}

