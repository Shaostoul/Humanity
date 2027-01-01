// THE PLANT IMPOSTORS (docs/design/plant-impostors.md; src/renderer/plant_impostors.rs).
//
// A garden's lone plants past the far mesh level, out to 600 m: one camera-facing quad a plant,
// drawn from the plant's picture (64 views over the upper half of the sphere, hemi-octahedral,
// plant_impostor_bake.wgsl). The vertex stage picks the three views nearest the direction the eye
// sees the plant from and blends them, so the plant never pops as the view moves round it; the
// fragment stage lights the blended colour and normal live, as the megashader lights a plant
// (the copied functions below), writes the plant's own depth, and dissolves in and out through the
// same threshold the mesh levels use (`RenderObject::fade`), so a plant hands over pixel by pixel.
//
// THE COPIES. This is not the megashader (the orchestrator's decision, 2026-12-20: its own pipeline
// and bind group, the megashader's last texture slot left to the ship generator), and WGSL has no
// include. The camera uniform and every function marked COPIED below are the megashader's text
// verbatim; plant_impostors.rs `the_copies_are_the_megashaders` fails if one drifts by a space.
//
// Group 0 is the camera's (the bind group every scene pass binds); group 1 the pictures.

// COPIED: the megashader's camera uniform (00-bindings-vertex.wgsl).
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
    ring_shade: array<vec4<f32>, 3>,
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

@group(0) @binding(0) var<uniform> camera: CameraUniforms;

// The pictures: one layer of each array a plant and growth.
@group(1) @binding(0) var colour_tex: texture_2d_array<f32>;
@group(1) @binding(1) var normal_depth_tex: texture_2d_array<f32>;
@group(1) @binding(2) var picture_samp: sampler;

// The picture's grid: FRAMES x FRAMES views (plant_impostors.rs `FRAMES`, kept equal by
// `the_shader_grid_is_the_rusts`).
const FRAMES: f32 = 8.0;
// A view's texels a side and the pictures' last mip (plant_impostors.rs `FRAME_PX`, `MIPS`).
const FRAME_PX: f32 = 64.0;
const LAST_MIP: f32 = 4.0;

// ── THE HEMI-OCTAHEDRAL MAP (plant_impostors.rs `hemi_oct_encode` / `hemi_oct_decode` are the twins)
// A direction in the upper half of the sphere (y up) to the square [-1, 1]^2 and back: the
// octahedron's upper half pressed flat and turned 45 degrees, so straight up is the square's centre
// and the horizon its edge.
fn hemi_oct_encode(d: vec3<f32>) -> vec2<f32> {
    let p = d.xz / (abs(d.x) + abs(d.y) + abs(d.z));
    return vec2<f32>(p.x + p.y, p.x - p.y);
}

fn hemi_oct_decode(e: vec2<f32>) -> vec3<f32> {
    let px = (e.x + e.y) * 0.5;
    let pz = (e.x - e.y) * 0.5;
    return normalize(vec3<f32>(px, 1.0 - abs(px) - abs(pz), pz));
}

// The direction view (i, j) of the grid was taken from, in the plant's frame.
fn frame_dir(cell: vec2<f32>) -> vec3<f32> {
    return hemi_oct_decode((cell + vec2<f32>(0.5)) / FRAMES * 2.0 - vec2<f32>(1.0));
}

// A view's right and up in the plant's frame (plant_impostors.rs `frame_basis` is the twin): its
// right is level, so no view of the grid rolls.
fn frame_right(d: vec3<f32>) -> vec3<f32> {
    return normalize(vec3<f32>(d.z, 0.0, -d.x));
}

struct ImpostorIn {
    // xyz = the picture's centre (render frame, m), w = its radius (m).
    @location(0) centre_radius: vec4<f32>,
    // xyz = the plant's up, w = its fade (RenderObject::fade: + dissolving in, - out, 0 whole).
    @location(1) up_fade: vec4<f32>,
    // xyz = the plant's forward (its +z), w = the picture's layer.
    @location(2) fwd_layer: vec4<f32>,
};

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    // The three views' picture coordinates (whole atlas, [0, 1]).
    @location(0) uv_a: vec2<f32>,
    @location(1) uv_b: vec2<f32>,
    @location(2) uv_c: vec2<f32>,
    @location(3) @interpolate(flat) weights: vec3<f32>,
    // The three views' frames, as cell offsets (whole atlas), so a coordinate is clamped to its own.
    @location(4) @interpolate(flat) cell_a: vec2<f32>,
    @location(5) @interpolate(flat) cell_b: vec2<f32>,
    @location(6) @interpolate(flat) cell_c: vec2<f32>,
    @location(7) world: vec3<f32>,
    @location(8) @interpolate(flat) centre_radius: vec4<f32>,
    @location(9) @interpolate(flat) axis_x: vec3<f32>,
    @location(10) @interpolate(flat) axis_y: vec3<f32>,
    @location(11) @interpolate(flat) axis_z: vec3<f32>,
    @location(12) @interpolate(flat) layer_fade: vec2<f32>,
};

// Where the view ray through `p` (a point of the quad) meets view `d`'s frame, in the frame's own
// coordinates (x right, y down, [0, 1] across the frame), put in the frame's place of the picture.
// Past the frame it runs on into the next one's place: `view_sample` cuts it there.
fn frame_uv(p: vec3<f32>, eye_dir: vec3<f32>, c: vec3<f32>, r: f32, d_w: vec3<f32>, right_w: vec3<f32>, up_w: vec3<f32>, cell: vec2<f32>) -> vec2<f32> {
    let along = max(dot(eye_dir, d_w), 0.1);
    let q = p - eye_dir * (dot(p - c, d_w) / along);
    let f = vec2<f32>(dot(q - c, right_w), dot(q - c, up_w)) / r;
    let local = vec2<f32>(f.x * 0.5 + 0.5, 0.5 - f.y * 0.5);
    return (cell + local) / FRAMES;
}

@vertex
fn vs_impostor(@builtin(vertex_index) vi: u32, inst: ImpostorIn) -> VsOut {
    let c = inst.centre_radius.xyz;
    let r = inst.centre_radius.w;
    let ay = normalize(inst.up_fade.xyz);
    let ax = normalize(cross(ay, inst.fwd_layer.xyz));
    let az = cross(ax, ay);
    // The direction the eye sees the plant from, world and plant frame (kept in the upper half).
    let to_eye = camera.view_pos.xyz - c;
    let v = to_eye / max(length(to_eye), 1.0e-3);
    var vl = vec3<f32>(dot(v, ax), max(dot(v, ay), 0.0), dot(v, az));
    vl = select(vec3<f32>(0.0, 1.0, 0.0), normalize(vl), dot(vl, vl) > 1.0e-8);
    // The three nearest views: the grid cell's triangle the direction falls in, by barycentric weight.
    let g = (hemi_oct_encode(vl) * 0.5 + vec2<f32>(0.5)) * FRAMES - vec2<f32>(0.5);
    let base = clamp(floor(g), vec2<f32>(0.0), vec2<f32>(FRAMES - 2.0));
    let f = clamp(g - base, vec2<f32>(0.0), vec2<f32>(1.0));
    var ca = base;
    var w = vec3<f32>(1.0 - f.x - f.y, f.x, f.y);
    if (f.x + f.y > 1.0) {
        ca = base + vec2<f32>(1.0, 1.0);
        w = vec3<f32>(f.x + f.y - 1.0, 1.0 - f.y, 1.0 - f.x);
    }
    let cb = base + vec2<f32>(1.0, 0.0);
    let cc = base + vec2<f32>(0.0, 1.0);
    // The quad, facing the eye, the plant's up kept as up on screen where it can be.
    var bx = cross(ay, v);
    bx = select(ax, normalize(bx), dot(bx, bx) > 1.0e-6);
    let by = cross(v, bx);
    let corner = vec2<f32>(f32(vi & 1u) * 2.0 - 1.0, f32((vi >> 1u) & 1u) * 2.0 - 1.0);
    // A little wider than the radius: a view's frame is the radius about the centre, and the views
    // blended from either side of the eye's reach past it a little.
    let p = c + (bx * corner.x + by * corner.y) * (r * 1.05);
    var out: VsOut;
    var views = array<vec2<f32>, 3>(ca, cb, cc);
    var uvs: array<vec2<f32>, 3>;
    for (var k = 0; k < 3; k = k + 1) {
        let d = frame_dir(views[k]);
        let rt = frame_right(d);
        let up = cross(d, rt);
        let to_w = mat3x3<f32>(ax, ay, az);
        uvs[k] = frame_uv(p, v, c, r, to_w * d, to_w * rt, to_w * up, views[k]);
    }
    out.uv_a = uvs[0];
    out.uv_b = uvs[1];
    out.uv_c = uvs[2];
    out.weights = w;
    out.cell_a = ca;
    out.cell_b = cb;
    out.cell_c = cc;
    out.world = p;
    out.centre_radius = inst.centre_radius;
    out.axis_x = ax;
    out.axis_y = ay;
    out.axis_z = az;
    out.layer_fade = vec2<f32>(inst.fwd_layer.w, inst.up_fade.w);
    out.clip = taa_jitter(camera.view_proj * vec4<f32>(p, 1.0));
    return out;
}

struct ImpostorOut {
    @location(0) color: vec4<f32>,
    @location(1) motion: vec4<f32>,
    // Too far off for the near shade (near_shade.wgsl).
    @location(2) near: vec2<u32>,
    // The surface target (00-bindings-vertex.wgsl `Surf`): a leaf leaves the reflections nothing to add.
    @location(3) surf: vec2<u32>,
    @builtin(frag_depth) depth: f32,
};

// The mip the pictures are read at: where one of a view's texels covers about one pixel. Worked out
// once for the three views (one size on screen) before their coordinates are clamped, so a clamped
// edge never reads as a texture standing still.
fn picture_lod(uv: vec2<f32>) -> f32 {
    let shown = 1.0 - camera.taa_hash.z; // as 80-fragment-shared.wgsl has it
    let dx = dpdx(uv) * FRAMES * FRAME_PX * shown;
    let dy = dpdy(uv) * FRAMES * FRAME_PX * shown;
    return clamp(0.5 * log2(max(max(dot(dx, dx), dot(dy, dy)), 1.0e-8)), 0.0, LAST_MIP);
}

// One view's picture at a point: its colour with coverage, and its normal and depth. A point
// outside the view's frame covers nothing there. That is asked here, a pixel at a time: the quad's
// corners stand past every frame, so a flag worked out at the corners is "outside" at all four and
// across the whole quad between them, and no plant draws (plant_impostors.rs `a_drawn_picture_is_the_plant`).
fn view_sample(uv: vec2<f32>, cell: vec2<f32>, layer: i32, lod: f32) -> array<vec4<f32>, 2> {
    let lo = cell / FRAMES;
    let hi = (cell + vec2<f32>(1.0)) / FRAMES;
    let inside = all(uv >= lo) && all(uv <= hi);
    // Kept half a texel of the coarser mip read inside the frame, so the filter never reaches the next view.
    let inset = vec2<f32>(0.5 * exp2(ceil(lod)) / (FRAMES * FRAME_PX));
    let t = clamp(uv, lo + inset, hi - inset);
    var col = textureSampleLevel(colour_tex, picture_samp, t, layer, lod);
    let nd = textureSampleLevel(normal_depth_tex, picture_samp, t, layer, lod);
    col.a = select(0.0, col.a, inside);
    return array<vec4<f32>, 2>(col, nd);
}

@fragment
fn fs_impostor(in: VsOut) -> ImpostorOut {
    let layer = i32(in.layer_fade.x + 0.5);
    let lod = picture_lod(in.uv_a);
    let sa = view_sample(in.uv_a, in.cell_a, layer, lod);
    let sb = view_sample(in.uv_b, in.cell_b, layer, lod);
    let sc = view_sample(in.uv_c, in.cell_c, layer, lod);
    let wa = in.weights.x * sa[0].a;
    let wb = in.weights.y * sb[0].a;
    let wc = in.weights.z * sc[0].a;
    let cover = wa + wb + wc;
    // Coverage and the dissolve share the threshold the megashader's cutouts and fades use: under
    // temporal anti-aliasing the hashed one, so the resolve averages it into a soft edge and a
    // smooth hand-off; otherwise a hard cut at a half and the 4x4 Bayer table for the fade.
    let hashed = taa_hashed();
    var h = 0.5;
    if (hashed) {
        h = taa_hash_threshold(in.clip.xy);
    }
    if (cover < h || cover <= 1.0e-4) {
        discard;
    }
    let fade = in.layer_fade.y;
    if (fade != 0.0) {
        var t = h;
        if (!hashed) {
            let px = vec2<u32>(u32(in.clip.x), u32(in.clip.y));
            let bx = px.x % 4u;
            let by = px.y % 4u;
            let bayer_i = (bx % 2u) * 8u + (by % 2u) * 4u + ((bx / 2u) % 2u) * 2u + (by / 2u) % 2u;
            t = (f32(bayer_i) + 0.5) / 16.0;
        }
        if (fade > 0.0) {
            if (t >= fade) { discard; }
        } else {
            if (t < -fade) { discard; }
        }
    }
    let inv = 1.0 / cover;
    let albedo = (sa[0].rgb * wa + sb[0].rgb * wb + sc[0].rgb * wc) * inv;
    let nd = (sa[1] * wa + sb[1] * wb + sc[1] * wc) * inv;
    let nl = normalize(nd.xyz * 2.0 - vec3<f32>(1.0));
    let normal = normalize(in.axis_x * nl.x + in.axis_y * nl.y + in.axis_z * nl.z);
    // The surface's own place: the quad's point moved toward the eye by the depth the views hold.
    let to_eye = camera.view_pos.xyz - in.world;
    let view_dir = to_eye / max(length(to_eye), 1.0e-3);
    let surface = in.world + view_dir * ((nd.w * 2.0 - 1.0) * in.centre_radius.w);

    // Lit as the megashader lights a plant in the scene pass (frag_tail): the key light from the
    // ring's axis (or the Sun, or the Moon), and the light in the shade of a ring's deck over the
    // ambient floor; roughness 0.9, no metal.
    let metallic = 0.0;
    let roughness = 0.9;
    let f0 = mix(vec3<f32>(0.04), albedo, metallic);
    let key_dir = key_light_dir(surface);
    let key = key_light(surface);
    var lo = evaluate_light(
        key_dir, key.rgb, sun_shown(key.w),
        normal, view_dir, albedo, metallic, roughness, f0);
    let shade = ring_env(surface, normal, vec4<f32>(RING_PLANT_SEEN)) + ring_along(surface, normal, key.rgb * sun_shown(key.w)) * RING_PLANT_SEEN;
    var color = albedo * max(shade, AMBIENT_FLOOR * camera.exposure.y) + lo;
    // What of the light round it comes through the leaves from behind, as frag_tail has it; of the green only, for a picture does
    // not say which of it is a leaf. The key light's is left out: in a plant that far off nearly all of it falls in its own shade.
    if (leaves_have(LEAF_THROUGH) && albedo.g > max(albedo.r, albedo.b)) {
        color = color + leaf_shares(albedo, 1.0).passes * ring_env(surface, -normal, vec4<f32>(RING_PLANT_SEEN));
    }
    // Light, as frag_tail writes it (07-tone-curve.wgsl, compiled in front of this file).
    var out: ImpostorOut;
    out.color = vec4<f32>(light_out(color * camera.exposure.x), 1.0);
    let cur = camera.view_proj * vec4<f32>(surface, 1.0);
    let prev = camera.prev_view_proj * vec4<f32>(surface, 1.0);
    // The mark, as frag_tail sets it: 5 where the sunlight was held back.
    let held = sun_shown(key.w) < key.w && dot(lo, vec3<f32>(1.0)) > dot(color - lo, vec3<f32>(1.0));
    out.motion = vec4<f32>(taa_motion(cur.xyw, prev.xyw), 0.0, select(1.0, 5.0, held));
    out.surf = vec2<u32>(0u);
    out.depth = clamp(cur.z / max(cur.w, 1.0e-6), 0.0, 1.0);
    return out;
}

// ── COPIED from the megashader, verbatim (`the_copies_are_the_megashaders`) ──
const PI: f32 = 3.14159265359;
const LEAF_THROUGH: u32 = 1u;
fn leaves_have(part: u32) -> bool {
    return (u32(camera.leaves[0].w) & part) != 0u;
}
fn leaf_green(albedo: vec3<f32>) -> f32 {
    return clamp((albedo.g / max(max(albedo.r, albedo.b), 1.0e-4) - 1.0) * 5.0, 0.0, 1.0);
}
struct LeafShares {
    sends: vec3<f32>,
    passes: vec3<f32>,
};
fn leaf_shares(albedo: vec3<f32>, thick: f32) -> LeafShares {
    let one = albedo * mix(vec3<f32>(camera.leaves[1].z), camera.leaves[0].rgb, leaf_green(albedo));
    let both = albedo + one;
    let share = min(1.0, 0.95 / max(max(both.r, max(both.g, both.b)), 1.0e-4));
    let passes = one * share * pow(clamp(one, vec3<f32>(1.0e-3), vec3<f32>(0.9)), vec3<f32>(thick - 1.0));
    return LeafShares(albedo * share, min(passes, vec3<f32>(0.95) - albedo * share));
}
const AMBIENT_FLOOR: vec3<f32> = vec3<f32>(0.005, 0.005, 0.006);
const RING_PLANT_SEEN: f32 = 0.6;
var<private> g_gsaa_kernel: f32 = 0.0;
fn taa_jitter(c: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(c.xy + camera.taa.xy * c.w, c.z, c.w);
}

fn taa_hashed() -> bool {
    return camera.taa_hash.y > 0.5;
}

fn taa_hash_threshold(frag_xy: vec2<f32>) -> f32 {
    let p = floor(frag_xy);
    let ign = fract(52.9829189 * fract(dot(p, vec2<f32>(0.06711056, 0.00583715))));
    let k = u32(camera.taa_hash.x + 0.5);
    return fract(ign + f32((k * 5u) % 8u) * 0.125);
}

fn taa_motion(c: vec3<f32>, p: vec3<f32>) -> vec2<f32> {
    if (p.z <= 1.0e-6 || c.z <= 1.0e-6) {
        return vec2<f32>(2.0, 2.0);
    }
    let cur = c.xy / c.z;
    let prev = p.xy / p.z;
    return (cur - prev) * vec2<f32>(0.5, -0.5);
}

fn sun_shown(sun_i: f32) -> f32 {
    let white = sun_i / PI * camera.exposure.x;
    if (camera.exposure.w <= 0.0 || white <= camera.exposure.w) {
        return sun_i;
    }
    return sun_i * camera.exposure.w / white;
}
// Straight toward the axis of the ring `p` stands in, and w = 1; w = 0 where the ship's own light is not: outside
// it, and under its deck seen from outside. (From inside the hull bounds it: the rooms under the deck are the ring's.)
fn ring_up(p: vec3<f32>) -> vec4<f32> {
    let ring = camera.ring_key[1];
    if (ring.x < 1.0) {
        return vec4<f32>(0.0);
    }
    let along = normalize(camera.ring_light[1].xyz);
    let to_axis = camera.ring_light[0].xyz - p;
    let t = -dot(to_axis, along);
    let up = to_axis + along * t;
    let r = length(up);
    let out = select(ring.x + min(0.3 + 0.002 * length(p - camera.view_pos.xyz), 4.0), ring.w, camera.ring_light[0].w > 0.5);
    if (t < ring.y || t > ring.z || r > out) {
        return vec4<f32>(0.0);
    }
    if (r < 1.0e-3) {
        return vec4<f32>(normalize(camera.sun_direction.xyz), 1.0);
    }
    return vec4<f32>(up / r, 1.0);
}
// The way to it from `p`: straight up from a ring's deck, else the one way to the Sun or the Moon.
fn key_light_dir(p: vec3<f32>) -> vec3<f32> {
    let up = ring_up(p);
    if (up.w > 0.5) {
        return up.xyz;
    }
    if (camera.ring_light[0].w > 0.5) {
        return camera.true_sun.xyz;
    }
    return camera.sun_direction.xyz;
}
// The key light at `p`: rgb, w how strong.
fn key_light(p: vec3<f32>) -> vec4<f32> {
    if ((ring_up(p).w > 0.5) != (camera.ring_light[0].w > 0.5)) {
        return camera.ring_key[0];
    }
    return vec4<f32>(camera.sun_color.rgb, camera.sun_direction.w);
}

fn ring_env(p: vec3<f32>, n: vec3<f32>, seen: vec4<f32>) -> vec3<f32> {
    let above = camera.ring_shade[0];
    if (above.w < 1.0) {
        return vec3<f32>(0.0);
    }
    let along = normalize(camera.ring_light[1].xyz);
    let to_axis = camera.ring_light[0].xyz - p;
    let t = -dot(to_axis, along);
    let up = to_axis + along * t;
    let r = max(length(up), 1.0e-3);
    let ends = camera.ring_shade[2].xy;
    if (t < ends.x || t > ends.y || r > above.w + min(0.3 + 0.002 * length(p - camera.view_pos.xyz), 4.0)) {
        return vec3<f32>(0.0);
    }
    let w = 0.5 + 0.5 * dot(n, up) / r;
    return above.rgb * (w * seen.x) + camera.ring_shade[1].rgb * ((1.0 - w) * seen.yzw);
}

// The strip of light has a length (80-fragment-shared.wgsl `ring_along`, the same).
fn ring_along(p: vec3<f32>, n: vec3<f32>, key: vec3<f32>) -> vec3<f32> {
    let strip = camera.ring_shade[2];
    let deck = camera.ring_shade[0].w;
    if (deck < 1.0 || strip.z <= 0.0) {
        return vec3<f32>(0.0);
    }
    let along = normalize(camera.ring_light[1].xyz);
    let to_axis = camera.ring_light[0].xyz - p;
    let t = -dot(to_axis, along);
    let up = to_axis + along * t;
    let r = max(length(up), 1.0e-3);
    if (t < strip.x || t > strip.y || r > deck + min(0.3 + 0.002 * length(p - camera.view_pos.xyz), 4.0)) {
        return vec3<f32>(0.0);
    }
    let rise = dot(n, up) / r;
    let ahead = dot(n, along);
    // The stretch of it in front of the surface, in distances from the axis.
    let off = max(r, strip.w);
    var a = (strip.x - t) / off;
    var b = (strip.y - t) / off;
    if (ahead > 1.0e-4) {
        a = max(a, -rise / ahead);
    } else if (ahead < -1.0e-4) {
        b = min(b, -rise / ahead);
    }
    if (b <= a) {
        return vec3<f32>(0.0);
    }
    let wa = 1.0 / (1.0 + a * a);
    let wb = 1.0 / (1.0 + b * b);
    let all = 0.31831 * (rise * (b * wb + atan(b) - a * wa - atan(a)) + ahead * (wa - wb));
    return key * (max(all - max(rise, 0.0), 0.0) * strip.z * min(deck / off, 100.0) / 3.14159265);
}

fn gsaa_roughness(roughness: f32) -> f32 {
    let a2 = roughness * roughness * roughness * roughness;
    return sqrt(sqrt(clamp(a2 + g_gsaa_kernel, 0.0, 1.0)));
}

fn evaluate_light(
    light_dir: vec3<f32>,
    light_color: vec3<f32>,
    light_intensity: f32,
    normal: vec3<f32>,
    view_dir: vec3<f32>,
    albedo: vec3<f32>,
    metallic: f32,
    roughness: f32,
    f0: vec3<f32>,
) -> vec3<f32> {
    let l = normalize(light_dir);
    let h = normalize(view_dir + l);

    let n_dot_l = max(dot(normal, l), 0.0);
    let n_dot_v = max(dot(normal, view_dir), 0.001);
    let n_dot_h = max(dot(normal, h), 0.0);
    let h_dot_v = max(dot(h, view_dir), 0.0);

    // Cook-Torrance specular BRDF, the roughness widened where the normal aliases (gsaa_roughness).
    let spec_r = gsaa_roughness(roughness);
    let ndf = distribution_ggx(n_dot_h, spec_r);
    let geo = geometry_smith(n_dot_v, n_dot_l, spec_r);
    let fresnel = fresnel_schlick(h_dot_v, f0);

    let numerator = ndf * geo * fresnel;
    let denominator = 4.0 * n_dot_v * n_dot_l + 0.0001;
    let specular = numerator / denominator;

    // Energy conservation: diffuse is reduced by specular reflection
    let ks = fresnel;
    var kd = vec3<f32>(1.0) - ks;
    kd = kd * (1.0 - metallic); // Metals have no diffuse

    let diffuse = kd * albedo / PI;

    return (diffuse + specular) * light_color * light_intensity * n_dot_l;
}

fn distribution_ggx(n_dot_h: f32, roughness: f32) -> f32 {
    let a = roughness * roughness;
    let a2 = a * a;
    let denom = n_dot_h * n_dot_h * (a2 - 1.0) + 1.0;
    return a2 / (PI * denom * denom);
}

fn geometry_schlick_ggx(n_dot_v: f32, roughness: f32) -> f32 {
    let r = roughness + 1.0;
    let k = (r * r) / 8.0;
    return n_dot_v / (n_dot_v * (1.0 - k) + k);
}

fn geometry_smith(n_dot_v: f32, n_dot_l: f32, roughness: f32) -> f32 {
    return geometry_schlick_ggx(n_dot_v, roughness) * geometry_schlick_ggx(n_dot_l, roughness);
}

fn fresnel_schlick(cos_theta: f32, f0: vec3<f32>) -> vec3<f32> {
    let t = clamp(1.0 - cos_theta, 0.0, 1.0);
    let t2 = t * t;
    return f0 + (vec3<f32>(1.0) - f0) * (t2 * t2 * t);
}
