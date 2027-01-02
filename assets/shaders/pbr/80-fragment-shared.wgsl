// ── SHARED FRAGMENT PROLOGUE AND TAIL (increment P3 of the frame-cost arc,
//    docs/design/frame-cost-arc.md section 1(c), 2026-09-18) ──
//
// Until P3 the megashader had ONE colour fragment entry, fs_main, that
// carried every material's code in one function: the wall panels, the
// terrain block, the vegetation family, the atmosphere integrator, the
// cloud march and the ocean shell, dispatched on material.params.z. P1 and
// P2 switched the three heavyweight shell branches off per pipeline with
// override constants; P3 finishes the job structurally. Each material
// CLASS has its own entry point in 90-fragment-main.wgsl (fs_surface,
// fs_terrain, fs_vegetation, fs_grass, fs_water, fs_shell, fs_cloud), and a pipeline
// compiles ONLY the entry of the class it draws, so the backend never
// budgets registers or private storage for a path that pipeline cannot
// take. Which class a material type belongs to is `shader_class` in
// src/renderer/pipeline.rs, pinned to the type tests in the entries by
// its tests.
//
// What the entries share lives here, as two functions:
//   frag_prologue  the per-fragment setup every entry runs FIRST and
//                  unconditionally: the instance-data hand-off, the
//                  screen-space derivatives (taken in uniform control flow,
//                  before any discard or type branch, so textureSampleGrad
//                  is legal inside the branches), the normal and view
//                  direction, and the material reads with their defaults
//                  (frag_setup), then the LOD crossfade's discard (dissolve).
//                  fs_grass takes frag_setup alone.
//   frag_tail      the shared PBR lighting every surface class ends with:
//                  the shadowed and gated sun, the fill, the point-light
//                  loop (tiled or not), the sky-irradiance indirect term
//                  with AO, the emissives and the screen-emitter override,
//                  aerial perspective, underwater extinction and the ACES
//                  compose.
// A class entry is therefore: prologue, then only its own material blocks,
// then the tail (or an early return for the shells, which are participating
// media and never take the BRDF path).
//
// The text of both functions, and of every block in the class entries, is
// the fs_main text of v0.1315 moved VERBATIM: P3 is a code motion, gated
// by the probe rig on every capture matching the pre-split build. Keep it
// that way when editing: a lighting change goes in ONE place here and every
// class picks it up; a material change goes in its class entry.
//
// WGSL notes for anyone touching this file: `discard` and `dpdx`/`dpdy` are
// legal in a helper as long as every caller is a fragment entry (naga
// checks the call graph), and the derivatives must be taken in UNIFORM
// control flow, which is why frag_prologue is the first statement of every
// entry and is never called from inside a branch.

// Everything frag_prologue hands a class entry, and everything the entry
// hands back to frag_tail. One struct rather than a dozen parameters so a
// new per-fragment input (an AO channel, a second emissive) is one field
// added here and read in the tail, not a signature change at six sites.
// The class entries copy these into locals of the SAME names before their
// blocks and copy them back after, so the moved block text reads exactly
// as it did inside fs_main.
struct FragSetup {
    // Screen-space derivatives of the world position and the uv, valid
    // everywhere because they were taken before any branch.
    wp_dx: vec3<f32>,
    wp_dy: vec3<f32>,
    uv_dx: vec2<f32>,
    uv_dy: vec2<f32>,
    // Shading normal (a block may perturb it) and the unit fragment-to-eye
    // direction.
    normal: vec3<f32>,
    view_dir: vec3<f32>,
    // The material as read from the uniform, before the class block
    // rewrites what it needs to.
    albedo: vec3<f32>,
    metallic: f32,
    roughness: f32,
    material_type: f32,
    // Sun visibility for THIS fragment (the terrain terminator gate, the
    // canopy-card sun gain); 1 for everything else.
    sun_gate: f32,
    // Hemisphere occlusion, consumed by the indirect term only.
    ao: f32,
    // Local up for the sky-irradiance term (camera radial by default, the
    // fragment's own radial on a planet surface).
    frag_up: vec3<f32>,
    // Additive emissive from the material blocks (lava, leaf transmission,
    // the water term), independent of params.w.
    proc_emissive: vec3<f32>,
    // Type 24: the fragment is a display; its colour replaces the lit result.
    screen_emitter: bool,
    // Output alpha (the Fresnel atmosphere fallback modulates it).
    out_alpha: f32,
    // params.w as emissive strength, zeroed by the types that repurpose
    // params.w as a data channel.
    emissive_strength: f32,
}

// The setup every class entry runs first, in uniform control flow, and what a copy or a patch that is coming or going
// leaves out (`dissolve`, which may `discard`). The grass's entry takes `frag_setup` alone, and drops no pixel.
fn frag_prologue(in: VertexOutput) -> FragSetup {
    let s = frag_setup(in);
    dissolve(in);
    return s;
}

// Returns the defaults a fragment starts from; the entry's blocks then rewrite the fields their material needs.
fn frag_setup(in: VertexOutput) -> FragSetup {
    // Route the per-instance data to the obj_* accessors (flat varying;
    // zero for classic draws, the batched patch's translation + fade for
    // terrain-batch draws).
    g_inst_data = in.inst_data;
    row_told(in.inst_data.x);
    // Whose light falls here: the ship's own or the Sun's.
    stand_at(in.world_position);
    // Screen-space derivatives of the world position, taken FIRST - before
    // any discard or non-uniform branch - so they are valid
    // wherever they are later consumed (v0.977: the ground textures rotate
    // these into the pinned domain for textureSampleGrad anisotropy).
    // A world drawn smaller than it is shown (render_scale.rs) reads its textures as finely as the window's
    // pixels, not its own: the resolve puts that detail together over the next frames.
    let shown = 1.0 - camera.taa_hash.z;
    let wp_dx = dpdx(in.world_position) * shown;
    let wp_dy = dpdy(in.world_position) * shown;
    // Screen-space derivatives of the TEXTURE coordinate, taken here for the
    // same reason and under the same rule (v0.1089, baked bark): they are what
    // `textureSampleGrad` needs to pick a mip level, and textureSampleGrad is
    // the LOD-selecting sample that is legal inside non-uniform control flow -
    // which every material-type branch below is. Meaningless for the material
    // types whose uv carries a packed integer; those never read it.
    let uv_dx = dpdx(in.uv) * shown;
    let uv_dy = dpdy(in.uv) * shown;
    // GEOMETRIC SPECULAR ANTI-ALIASING (renderer roadmap rung 1a, 2026-11-13; Kaplanyan et al. 2016,
    // "Filtering Distributions of Normals for Shading Antialiasing", HPG; Tokuyoshi and Kaplanyan
    // 2019, "Improved Geometric Specular Antialiasing", I3D): where the surface normal turns fast
    // inside a pixel, a sharp highlight falls between pixel centres one frame and on one the next,
    // so it sparkles. The normal's screen-space change widens the GGX lobe by that much (the kernel
    // added to alpha squared, at the papers' screen-space variance 0.25 and clamp 0.18), so the
    // highlight covers the pixel it is in. Taken here, with the other derivatives, before any
    // non-uniform branch. On while temporal anti-aliasing runs (camera.taa.z is 2), so Off draws exactly
    // the picture from before rung 1a.
    let gsaa_n = normalize(in.world_normal);
    // What the soft shadows ask (shadow_soft, 00-bindings-vertex.wgsl).
    g_face_n = gsaa_n;
    if (camera.taa.z > 1.5) {
        let a = 6.2831853 * fract(52.9829189 * fract(dot(in.clip_position.xy + camera.taa_hash.x * 5.588238, vec2<f32>(0.06711056, 0.00583715))));
        g_soft_turn = vec2<f32>(cos(a), sin(a));
    }
    let gsaa_dx = dpdx(gsaa_n);
    let gsaa_dy = dpdy(gsaa_n);
    g_turns = dot(gsaa_dx, gsaa_dx) + dot(gsaa_dy, gsaa_dy);
    g_gsaa_kernel = select(0.0, min(2.0 * 0.25 * g_turns, 0.18), camera.taa.z > 1.5);
    g_turns = g_turns * shown * shown;
    // var (not let) since v0.907: the ground PBR pass perturbs the terrain
    // normal with the material's normal map before the lighting below.
    var normal = normalize(in.world_normal);
    let view_dir = normalize(camera.view_pos.xyz - in.world_position);

    var albedo = material.base_color.rgb;
    var metallic = material.params.x;
    var roughness = material.params.y;
    let material_type = material.params.z;
    // Sun visibility for THIS fragment, 1 unless a branch knows better. Only
    // the planet-surface branch sets it (v0.1052 terminator gate); everything
    // else - ship interiors, props, the other bodies - is unaffected.
    var sun_gate = 1.0;
    // ── AMBIENT OCCLUSION, OFF ALBEDO (v0.1104) ──
    // Two branches used to fold their cavity occlusion straight into albedo
    // (ground detail, baked bark), both with a comment admitting why: "the
    // shared PBR tail has no AO input on this path". It has one now. Darkening
    // albedo attenuates the SUN exactly as much as it attenuates the sky,
    // which no occlusion term should ever do - a crevice is shielded from the
    // hemisphere, not from a collimated beam it happens to face. This is
    // consumed by the indirect term at the bottom of fs_main and by nothing
    // else. (What things near by keep off it is the near shade, near_shade.wgsl.)
    var ao = 1.0;
    // Local up for this fragment, for the sky-irradiance term. Default is the
    // camera's radial up (light3_cone_inner.yzw, published every frame by
    // lib.rs) which is right for anything within a few km of the camera -
    // trees, props, grass, machines. The planet-surface branch overwrites it
    // per fragment, because that one pass draws the whole disc from orbit and
    // a single camera-relative up would be wrong across most of it.
    var frag_up = vec3<f32>(
        camera.light3_cone_inner.y,
        camera.light3_cone_inner.z,
        camera.light3_cone_inner.w,
    );
    // What is drawn very far off stands under no sky of ours: the ship 400 km overhead.
    if (distance(in.world_position, camera.view_pos.xyz) > OWN_SKY_M) {
        frag_up = vec3<f32>(0.0);
    }
    var proc_emissive = vec3<f32>(0.0); // extra emissive from procedural materials (e.g. lava cracks)
    // Type 24 (in-world screen) sets this: the fragment is a DISPLAY and its
    // colour is the sampled page times brightness, replacing the lit result
    // at the compose step below (a display emits, it does not reflect).
    var screen_emitter = false;
    var out_alpha = material.base_color.a; // types below may modulate (atmosphere fresnel)
    // Emissive strength normally rides in params.w -- but material type 12
    // REPURPOSES params.w as the "albedo texture present" flag (v0.811), so
    // the type-12 branch zeroes this to keep planets from self-glowing.
    var emissive_strength = material.params.w;

    // The clouds' shade here (08-sky-light.wgsl): on every surface, never on a shell of air or cloud.
    if (!(material_type >= 13.5 && material_type < 15.5)) {
        g_shade = cloud_shade(in.world_position);
        g_flash = flash_at(in.world_position);
    }

    // Hand everything above to the class entry as one value.
    var s: FragSetup;
    s.wp_dx = wp_dx;
    s.wp_dy = wp_dy;
    s.uv_dx = uv_dx;
    s.uv_dy = uv_dy;
    s.normal = normal;
    s.view_dir = view_dir;
    s.albedo = albedo;
    s.metallic = metallic;
    s.roughness = roughness;
    s.material_type = material_type;
    s.sun_gate = sun_gate;
    s.ao = ao;
    s.frag_up = frag_up;
    s.proc_emissive = proc_emissive;
    s.screen_emitter = screen_emitter;
    s.out_alpha = out_alpha;
    s.emissive_strength = emissive_strength;
    return s;
}

// Leaves out of a fragment's mesh what its fade says. Asks `g_inst_data`, which `frag_setup` sets.
fn dissolve(in: VertexOutput) {
    if (!HAS_HOLES) { return; }
    // LOD crossfade (v0.920): model[0].w carries the per-object fade (see
    // RenderObject::fade). 0 = normal. Positive f = fading IN: keep pixels
    // whose 4x4 Bayer threshold is below f. Negative -f = fading OUT: keep
    // pixels at/above f. A rising patch at t and its falling partner at -t
    // partition the screen per-pixel, so terrain LOD swaps dissolve instead
    // of popping - with opaque depth intact and zero overdraw holes.
    var lod_fade = obj_lod_fade();
    if (lod_fade > 1.5) {
        // A distance (RenderObject::fade): whole to four fifths of it, gone at all of it.
        lod_fade = clamp((lod_fade - length(in.world_position - camera.view_pos.xyz)) / (0.2 * lod_fade), 1.0e-4, 1.0);
        lod_fade = select(lod_fade, 0.0, lod_fade >= 1.0);
    }
    if (lod_fade != 0.0 && taa_hashed()) {
        // Under temporal anti-aliasing (rung 1b, renderer/hashed_alpha.rs `fade_kept`) the threshold
        // changes per pixel AND per frame, so the resolve turns the dissolve into a smooth blend
        // instead of a still screen door; the two levels share it, so they still cover each pixel
        // once. The Bayer table below stays for Off (and is what fs_shadow mirrors).
        let h = taa_hash_threshold(in.clip_position.xy);
        if (lod_fade > 0.0) {
            if (h >= lod_fade) { discard; }
        } else {
            if (h < -lod_fade) { discard; }
        }
    } else if (lod_fade != 0.0) {
        let px = vec2<u32>(u32(in.clip_position.x), u32(in.clip_position.y));
        // 4x4 Bayer matrix via bit interleaving: thresholds (0.5..15.5)/16.
        let bx = px.x % 4u;
        let by = px.y % 4u;
        let bayer_i = (bx % 2u) * 8u + (by % 2u) * 4u + ((bx / 2u) % 2u) * 2u + (by / 2u) % 2u;
        let b = (f32(bayer_i) + 0.5) / 16.0;
        if (lod_fade > 0.0) {
            if (b >= lod_fade) { discard; }
        } else {
            if (b < -lod_fade) { discard; }
        }
    }
}

// ── THE SUN A BODY IN THE SKY IS LIT BY (2026-10-21) ──
// camera.sun_color and camera.sun_direction.w are the sun AT THE CAMERA:
// lib.rs tints the colour by the air toward the Sun from where the camera
// stands and the celestial pass scales the strength by the camera's day
// factor, so both go to zero after sunset. Right for the ground and the near
// scene; wrong for another body in the sky, which the Sun lights whatever the
// hour here (the Moon was drawn black at night, its phase unseen). Such a
// body's material carries its own sunlight in params2 (rgb, w = strength;
// lib.rs from renderer::key_lights::sky_body_params). Zero is read as absent.
// Every type over 24 keeps DATA OF ITS OWN there, and the cloud deck (type 15)
// its slab, so none of those is ever a sky body: read as one, a ship look was
// lit by a "sun" of (1012, 12, 2.5), solid red (2026-12-18), and a model with a
// lit dial by the dial's own cyan (type 30), hair by its mean brightness (26)
// and a tent's film by its blur (27; BUG-701). A new type that is a body in the
// sky takes a number under 24. Rust twin: key_lights::celestial_sun_for.
fn is_sky_body() -> bool {
    let t = material.params.z;
    return material.params2.w > 0.0 && t < 24.5 && !(t >= 14.5 && t < 15.5);
}

// WHAT THE SUN LIGHTS KEEPS ITS FACE (2026-12-22). The Moon's sunlit ground is thousands of times
// brighter than ours by moonlight, so at an exposure that shows our ground it would be a white hole;
// so would the garden seen from a dim room. An eye still sees both: the few cells that look at
// something bright adapt by themselves. So the sunlight on what is drawn is held to where a white
// surface would be shown at camera.exposure.w. By day nothing is held back.
// Rust twin: key_lights::sun_shown.
fn sun_shown(sun_i: f32) -> f32 {
    let white = sun_i / PI * camera.exposure.x;
    if (camera.exposure.w <= 0.0 || white <= camera.exposure.w) {
        return sun_i;
    }
    return sun_i * camera.exposure.w / white;
}

// How far from the eye a thing is still taken to stand under the same sky, metres: past every tree and hut
// that is drawn, short of a ship in orbit. (The ground works out its own up.)
const OWN_SKY_M: f32 = 200000.0;

// Whether the sunlight on this fragment is held back.
fn sun_held() -> bool {
    let sun_i = select(g_key.w, material.params2.w, is_sky_body());
    return sun_shown(sun_i) < sun_i;
}

// Where the light on this fragment comes from: the key light of the place it stands in (`stand_at`), or on a
// body in the sky (the Moon itself) always the Sun.
fn body_sun_dir() -> vec3<f32> {
    if (is_sky_body()) {
        return true_sun();
    }
    return g_key_dir;
}

// The sun this fragment is lit by: rgb, w = strength (2.5 at full day).
fn body_sun() -> vec4<f32> {
    if (is_sky_body()) {
        return vec4<f32>(material.params2.rgb, sun_shown(material.params2.w) * g_shade.x);
    }
    return vec4<f32>(g_key.rgb, sun_shown(g_key.w) * g_shade.x);
}

// ── THE SUN ANOTHER BODY'S AIR AND CLOUDS ARE LIT BY (2026-10-21) ──
// The same miss as body_sun() above, for the shells: an atmosphere (type 14)
// and a cloud deck (type 15) were lit by the camera's sun, so from the Moon's
// night side Earth's clouds and its blue limb were drawn unlit over a lit
// ground. A shell is the frame body's when its centre (the object's
// translation, the planet centre for both shells) is the frame body's centre:
// camera.light2_spot carries that sphere (xyz the centre in the render frame,
// w the radius in metres; w <= 0 when there is no frame body, and then every
// shell keeps the camera's sun, which in space is the plain Sun anyway).
// Any other shell takes the Sun before any air, camera.light3_spot (rgb, w the
// strength), its day and night coming from its own per-sample geometry. The
// cloud deck needs this route because its params2 carries the slab. Rust twin:
// key_lights::layer_sun_for.
// (Since 2026-12-26 clouds take the Sun before any air on every body and ask for the air at their own place,
// cloud_sun_at in 40-clouds.wgsl; only by night do the frame body's take the camera's light, the Moon's.)
fn is_frame_layer() -> bool {
    let frame = camera.light2_spot;
    if (frame.w <= 0.0) {
        return true;
    }
    return distance(obj_model()[3].xyz, frame.xyz) < 0.01 * frame.w;
}

// A shell's sun: rgb, w = strength.
// Where it comes from: this body's own clouds take the leading light, another's the Sun.
fn layer_sun_dir() -> vec3<f32> {
    if (is_frame_layer()) {
        return normalize(camera.sun_direction.xyz);
    }
    return true_sun();
}
fn layer_sun() -> vec4<f32> {
    if (is_frame_layer()) {
        return vec4<f32>(camera.sun_color.rgb, sun_shown(camera.sun_direction.w));
    }
    return bare_sun();
}
// The Sun before any air.
fn bare_sun() -> vec4<f32> {
    if (camera.light3_spot.w <= 0.0) {
        return vec4<f32>(camera.sun_color.rgb, sun_shown(camera.sun_direction.w));
    }
    return vec4<f32>(camera.light3_spot.rgb, sun_shown(camera.light3_spot.w));
}

// ── THE SUN'S DISC (2026-10-21, renderer/sun_disc.rs) ──
// The photosphere at its true size, limb-darkened, at its real radiance; the
// type-17 sphere draws it where no air is in front of it and the scattering
// atmosphere draws it through its own air (30-atmosphere.wgsl). The pads, set by
// the celestial pass from lib.rs:
//   camera.light6_spot: rgb = the disc-CENTRE radiance before any air, in scene
//     units (about 46,000: a sunlit white wall is 0.8), w = the true angular
//     radius in radians; w <= 0 when there is no Sun to draw (the showroom).
//   camera.light7_spot: xyz = the unit direction from the camera to the Sun's
//     centre (the exact one; camera.sun_direction is taken from the frame origin).
// Limb darkening per channel, I(mu)/I(1) = mu^alpha: Hestroffer & Magnan (1998)
// weighted over each sRGB channel. Rust twin: sun_disc::LIMB_ALPHA.
const SUN_LIMB_ALPHA: vec3<f32> = vec3<f32>(0.4346, 0.5132, 0.6417);
// Below this many pixels of radius the disc stops shrinking and dims instead
// (sun_disc::DISC_FLOOR_PX), so a far Sun is still a point of the right light.
const SUN_DISC_FLOOR_PX: f32 = 0.7;

// The angle between two unit vectors, precise when they are nearly equal
// (acos is not: at 0.3 degrees it has three good digits in f32).
fn sun_angle_between(a: vec3<f32>, b: vec3<f32>) -> f32 {
    return 2.0 * asin(clamp(0.5 * length(a - b), 0.0, 1.0));
}

// The photosphere on the ray `rd`: rgb = its radiance before any air (scene
// units, limb-darkened, dimmed below the pixel floor), a = how much of this
// pixel the disc covers (0..1, antialiased over one pixel's angle).
fn sun_disc(rd: vec3<f32>) -> vec4<f32> {
    let disc = camera.light6_spot;
    if (disc.w <= 0.0) {
        return vec4<f32>(0.0);
    }
    let px = max(camera.light1_spot.x, 1.0e-7);
    let ang = sun_angle_between(rd, normalize(camera.light7_spot.xyz));
    let r = max(disc.w, SUN_DISC_FLOOR_PX * px);
    let cov = 1.0 - smoothstep(r - 0.5 * px, r + 0.5 * px, ang);
    if (cov <= 0.0) {
        return vec4<f32>(0.0);
    }
    let energy = (disc.w / r) * (disc.w / r);
    // mu at this ray, held at the half-pixel point inside the edge so the
    // antialiased rim carries the rim's light, not the limb's zero.
    let b = min(ang / r, max(1.0 - 0.5 * px / r, 0.0));
    let mu = sqrt(max(1.0 - b * b, 0.0));
    let ld = pow(vec3<f32>(max(mu, 1.0e-3)), SUN_LIMB_ALPHA);
    return vec4<f32>(disc.rgb * ld * energy, cov);
}

// The corona on the ray `rd`, scene units: Baumbach's (1937) mean K+F corona,
// I(r) = 0.0532 r^-2.5 + 1.425 r^-7 + 2.565 r^-17 millionths of the disc-centre
// brightness, r in solar radii (sun_disc::baumbach_corona). Zero inside the disc
// and beyond three radii. Seen only where it really is: round a covered disc in
// a dark sky; next to the disc itself or in daylight it is a millionth of what
// is beside it.
fn sun_corona(rd: vec3<f32>) -> vec3<f32> {
    let disc = camera.light6_spot;
    if (disc.w <= 0.0) {
        return vec3<f32>(0.0);
    }
    let rho = sun_angle_between(rd, normalize(camera.light7_spot.xyz)) / disc.w;
    if (rho < 1.0 || rho > 3.0) {
        return vec3<f32>(0.0);
    }
    let i = 0.0532 * pow(rho, -2.5) + 1.425 * pow(rho, -7.0) + 2.565 * pow(rho, -17.0);
    return disc.rgb * (1.0e-6 * i);
}

// ── THE SUNLINE: THE KEY LIGHT FROM A RING'S AXIS (ship generator rung 3, 2026-12-19) ──
// Inside a ring of the world ship the key light is the ship's own, lighting every point from the
// ring's axis straight down its own up (data/ship/sunline.ron), so the far side overhead is lit like
// the floor underfoot. camera.ring_light row 0 = the axis point nearest the camera, row 1 = the axis's
// direction (engine/zone_view.rs `ring_light`).
//
// WHOSE LIGHT A PLACE HAS is asked of the place, never of the camera (2026-12-23, BUG-726). It was the
// camera's: looked into from outside, a ring was lit by the Sun straight through its hull, as day at the
// ship's midnight, and it changed as you passed the glass. camera.sun_color and sun_direction are the key
// light where the camera is, camera.ring_key row 0 the one on the other side of the glass. The shadow views
// (one direction a view) look along the ring's from a little before you are in it (camera.ring_light[1].w).
// (The lamps' slices, renderer/lamp_slabs.rs: how many a side, and how many numbers of 32 lamps each.)
const LAMP_SLABS: u32 = 64u;
const LAMP_WORDS: u32 = 8u;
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
// Ask it all once for this fragment, or this place in the air, before anything about the key light is asked.
var<private> g_key: vec4<f32>;
// Whether it is the rings' own light that falls here.
var<private> g_rings: bool = false;
fn stand_at(p: vec3<f32>) {
    g_key = key_light(p);
    g_key_dir = key_light_dir(p);
    g_rings = ring_up(p).w > 0.5;
    g_unviewed = g_rings != (camera.ring_light[1].w > 0.5);
}

// THE LIGHT OF THE PLANET beside the ship (2026-12-25, renderer/planet_light.rs) on a face turned to `n` outside the
// rings, in the unit sky_ambient returns (irradiance over pi). Earth is 17 degrees wide from there, so it goes down behind
// a face's own horizon by degrees. Where the ship itself hides more of it (a pier on the hull, the mast) nothing asks:
// such a light throws no edge one would miss. The shaders of the hull and the leaves take it too.
fn planet_shines_on(n: vec3<f32>) -> vec3<f32> {
    let it = camera.planet_light[0];
    if (it.w <= 0.0) {
        return vec3<f32>(0.0);
    }
    let c = dot(n, it.xyz);
    let over = clamp(c + it.w, 0.0, 2.0 * it.w);
    return camera.planet_light[1].rgb * max(select(over * over / (4.0 * it.w), c, c > it.w), 0.0);
}

// ── THE LIGHT IN THE SHADE ON A RING'S DECK (ship generator rung 3f, 2026-12-22) ──
// What a surface the sunline does not reach is lit by: the sunlit ground from below, the ring's far
// side from overhead (renderer/ring_shade.rs says how, humanity_ship::ring_shade how much). Each by
// how far the surface faces it, the form factor of a half space, times how much of it the surface
// can see (`seen`: x overhead, yzw the ground, by colour: how much of it, times what it sends up over
// the whole floor's average, `ring_ground`), in the unit sky_ambient returns (irradiance over pi).
// Zero outside the ring and under its deck; the slack grows with distance as the drawn deck's own
// error does, and stays short of the hull 5 m under it, which you see from outside.
//
// How much a surface sees where nothing measures it: past the wide view and on Simplified, whatever
// it is; and a plant, whose leaves shade each other, that was not told how much (81-leaves.wgsl) and its far picture
// (plant_impostor.wgsl).
const RING_FAR_SEEN: f32 = 0.7;
const RING_PLANT_SEEN: f32 = 0.6;
// ── THE HALLS UNDER A RING'S DECK (2026-12-31, docs/design/ship-network.md section 4) ──
// 18 m under the homes lies the lowest floor, lit by rows of lamps, thousands to a ring. What a place there gets of all of them together
// is the same everywhere: camera.ring_shade row 3 (engine/ways_look.rs `even_light`) is what a floor sends back of it. A wall
// gets a little over half as much, and a ceiling what the floor gives it. The lamps near you give their own share as any lamp does. None of the
// day gets down there: it is left out by hand, for the deck over it is in no shadow view.
const HALL_UNDER: f32 = 0.3;
fn in_the_halls(t: f32, r: f32) -> bool {
    let hall = camera.ring_shade[3];
    return hall.w > 0.0 && r > hall.w && r < camera.ring_key[1].w && t > camera.ring_shade[2].x && t < camera.ring_shade[2].y;
}
// Along the axis from the point of it nearest the camera, and how far from it.
fn from_the_axis(p: vec3<f32>) -> vec2<f32> {
    let along = normalize(camera.ring_light[1].xyz);
    let to_axis = camera.ring_light[0].xyz - p;
    let t = -dot(to_axis, along);
    return vec2<f32>(t, length(to_axis + along * t));
}
fn under_the_deck(p: vec3<f32>) -> bool {
    if (camera.ring_shade[3].w <= 0.0) {
        return false;
    }
    let at = from_the_axis(p);
    return in_the_halls(at.x, at.y);
}
// How squarely the sunline's light falls on a surface, 0 to 1, where its shade starts to be left
// unmeasured and where it is no more measured at all (frag_tail).
const RING_LIT_FROM: f32 = 0.25;
const RING_LIT_WHOLE: f32 = 0.5;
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

// The light all round at a place aboard: the open deck's, or down in the halls their lamps'.
fn lit_round(p: vec3<f32>, n: vec3<f32>, seen: vec4<f32>) -> vec3<f32> {
    if (under_the_deck(p)) {
        return camera.ring_shade[3].rgb * mix(HALL_UNDER, 1.0, 0.5 + 0.5 * dot(n, ring_up(p).xyz));
    }
    return ring_env(p, n, seen);
}

// ── THE ROOF IS A SKY BY DAY (2026-12-25, data/ship/sunline.ron `sky`) ──
// The panes over a ring's deck are a little milky, so they shine, evenly in every direction, with the part of the
// light from overhead that is theirs (`above` in ring_env holds it too). Seen from under them: from the axis' side
// they are clear, and so the far side's, across the ring, are.
fn ring_sky(p: vec3<f32>, to_eye: vec3<f32>) -> vec3<f32> {
    let packed = u32(camera.ring_shade[1].w);
    if (packed == 0u) {
        return vec3<f32>(0.0);
    }
    let up = ring_up(p);
    if (up.w < 0.5 || dot(to_eye, up.xyz) > 0.0) {
        return vec3<f32>(0.0);
    }
    return camera.ring_shade[0].rgb * vec3<f32>(vec3<u32>(packed >> 16u, (packed >> 8u) & 255u, packed & 255u)) / 255.0;
}

// ── THE STRIP OF LIGHT HAS A LENGTH (2026-12-24) ──
// The key light above is the strip taken as the one point of the axis straight overhead, so a wall that faces
// ALONG the ship got none of the ship's own day: its light was the floor's, green over gardens. A strip that
// shines evenly all round lights such a wall from its whole length before it. What a surface gets of it over what
// that one point gives (irradiance over pi; `key` is the light on the floor): each metre of the strip sends
// sin(angle to it) toward you and falls with the square of the way, so with x the way along in distances from
// the axis, (rise + ahead x) / (1 + x^2)^2 added up over the stretch in front of the surface, over the pi / 2 the
// floor gets. A wall on the floor gets up to 1 / pi, 32%, of the floor's light (18% halfway along the two rings, whose
// strip ends); the disc's face a third of the way out 95%.
// Never less than the one point gives, so a day stays as bright beside a ring's end as in its middle.
// camera.ring_shade row 2 = the strip's ends along the axis, how much of its light goes out this way (0 aims it all
// at the floors), its half width (data/ship/sunline.ron). plant_impostor.wgsl has the same.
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

// What a coated surface shows of those two lights: a tenth to a thirtieth of them face on and far
// more at a grazing angle, by the fitted curve for a rough coat (Karis, "Physically Based Shading on
// Mobile", 2014). It is what gives a dark bronze column its shape in the shade: its paint sends back
// a fiftieth of the light, its coat a thirtieth, and its edges a sixth.
fn ring_gloss(p: vec3<f32>, n: vec3<f32>, v: vec3<f32>, f0: vec3<f32>, roughness: f32, seen: vec4<f32>) -> vec3<f32> {
    let dir = normalize(mix(reflect(-v, n), n, roughness * roughness));
    let r = roughness * vec4<f32>(-1.0, -0.0275, -0.572, 0.022) + vec4<f32>(1.0, 0.0425, 1.04, -0.04);
    let a = min(r.x * r.x, exp2(-9.28 * max(dot(n, v), 0.0))) * r.x + r.y;
    return (lit_round(p, dir, seen) + street_back(p, dir, seen.yzw)) * (f0 * (r.z - 1.04 * a) + vec3<f32>(max(r.w + 1.04 * a, 0.0)));
}

// ── A CLEAR PANE (2026-12-22) ──
// Clear glass has no colour of its own for light to fall on. It shows what is behind it, less the little
// it stops (its alpha); a mirror of what stands before it, 4% of it face on and all of it edge on
// (Schlick's fit of Fresnel's law, for glass of index 1.5); and the lamps' glints. Lit as paint is, it
// only took light away: by day a house of glass was a house of black (the operator, 2026-12-22:
// "near-black glass walls").
// What it mirrors is the broad light the ambient term knows, the sky's, the open air's in a ring or its room's, so no
// picture of a thing in front of it. Which room it stands in its corners say (85-room-gi.wgsl `pane_room`): asked
// for every pixel of a home looked at through its own glass that took 4.8 ms of an RTX 4070's frame.
//
// A FAR GREENHOUSE'S BARS are not drawn (humanity_ship::plot_copies, `Detail::Barless`). Its panes carry
// them instead: their colour as the material's, and the share of the glass they cover, up to a half,
// where a pane has no use for a metal's share.
const PANE_ROUGH: f32 = 0.2;
const PANE_BARS_MOST: f32 = 0.55;
fn is_clear_pane(material_type: f32, alpha: f32, metallic: f32, roughness: f32) -> bool {
    return abs(material_type - 1.0) < 0.5 && alpha < 0.999 && metallic < PANE_BARS_MOST && roughness < PANE_ROUGH;
}
fn pane_mirror(n: vec3<f32>, v: vec3<f32>) -> f32 {
    let c = 1.0 - clamp(dot(n, v), 0.0, 1.0);
    // Both of its faces send some back, and what goes to and fro between them adds up so: 8% straight on, where one has 4.
    let one = 0.04 + 0.96 * c * c * c * c * c;
    return 2.0 * one / (1.0 + one);
}
// Whether a light toward `l` can glint in a pane at all: past some 25 degrees off its mirror angle glass
// this smooth sends back less than a thousandth of it, and nothing about it is looked up.
fn pane_glints(l: vec3<f32>, n: vec3<f32>, v: vec3<f32>) -> bool {
    return dot(n, normalize(v + l)) > 0.9;
}

// 1 where the ring's floor shows its homes' pictures (90-fragment-main.wgsl, type 29's pattern 5),
// which carry their own shade already (`home.sky`), so nothing is taken from them a second time.
var<private> g_pictured: f32 = 0.0;

// A ROUND BAR'S LIGHT (ship generator rung 3h, 2026-12-22). A pane far off carries its bars as painted lines
// (90-fragment-main.wgsl `ship_frame_at`), and a line is a flat strip where a bar is round: lit from
// behind a flat strip is black, a bar has a bright edge. How much of this pixel's colour is bars, 0 to
// 1, and the way they run.
var<private> g_bar: f32 = 0.0;
var<private> g_bar_way: vec3<f32> = vec3<f32>(0.0);
var<private> g_bar_colour: vec3<f32> = vec3<f32>(0.0);
// How much of those bars is deep arches, 0 to 1. An arch is a box: from any slant you see its side, which the light
// from straight over it never touches, so lit as a round bar it was pale where it is all but black (BUG-804). The
// way that side faces, and how much of what you see of an arch it is.
var<private> g_arch: f32 = 0.0;
var<private> g_arch_side: vec4<f32> = vec4<f32>(0.0);
// How rough their coat is: the look they have as themselves (data/ship/looks.ron, dark_bronze_steel).
const SHIP_BAR_ROUGH: f32 = 0.5;

// What the half of a round bar turned to you sends you of a far light, on average, for each unit of its
// strength: its paint by Lambert's cosine over that half (LOCKSTEP with humanity_ship::roof_lines
// `round_bar_lit`), its coat by the integral round the bar of the same GGX curve evaluate_light uses
// (the integral over theta of a2 / (pi (1 - k cos^2 theta)^2) is a2 (1 - k/2) / (1 - k)^1.5).
fn ship_bar_lit(way: vec3<f32>, v: vec3<f32>, l: vec3<f32>, albedo: vec3<f32>, roughness: f32, f0: vec3<f32>) -> vec3<f32> {
    let va = v - way * dot(v, way);
    let la = l - way * dot(l, way);
    let square = length(la);
    let c = clamp(dot(va, la) / max(length(va) * square, 1.0e-4), -1.0, 1.0);
    let diffuse = square * (sqrt(1.0 - c * c) + (PI - acos(c)) * c) * 0.25;
    let h = normalize(v + l);
    let ha = dot(h, way);
    let a2 = roughness * roughness * roughness * roughness;
    let k = (1.0 - a2) * (1.0 - ha * ha);
    let coat = a2 * (1.0 - 0.5 * k) / pow(1.0 - k, 1.5) * 0.125;
    let n = normalize(h - way * ha);
    let shade = geometry_smith(max(dot(n, v), 0.001), max(dot(n, l), 0.0), roughness);
    let f = fresnel_schlick(max(dot(h, v), 0.0), f0);
    return (vec3<f32>(1.0) - f) * albedo / PI * diffuse + f * (coat * shade);
}

// WHAT THE GROUND IN FRONT OF A POINT SENDS UP, over the whole floor's average: paving over two of
// it, a garden about one. The squares of ground round the eye (humanity_ship::ring_ground) follow the
// views in the shadow table, four a row, after two rows of head at `first` (0: none): where the eye is
// among them, a square's side and the largest ratio they hold; and that eye, which is the main
// view's, whatever view (a mirror, a camera screen) is being drawn. Four places are asked, round the
// middle of what the surface faces: as far out as it is high, where a wall's light from the ground
// mostly comes from. Past the squares the floor's average stands.
const RING_GROUND_SIDE: i32 = 64;
const RING_SEES_M: f32 = 24.0;
fn ring_ground_square(first: u32, most: f32, i: vec2<i32>) -> vec3<f32> {
    let c = i & vec2<i32>(RING_GROUND_SIDE - 1);
    let n = u32(c.y * RING_GROUND_SIDE + c.x);
    let v = u32(shadow_table[first + 2u + n / 4u][n % 4u]);
    let s = vec3<f32>(f32(v & 255u), f32((v >> 8u) & 255u), f32(v >> 16u)) / 255.0;
    return s * s * most;
}
fn ring_ground(first: u32, p: vec3<f32>, along: vec3<f32>, around: vec3<f32>, lean: vec3<f32>, high: f32) -> vec3<f32> {
    if (first == 0u) {
        return vec3<f32>(1.0);
    }
    let head = shadow_table[first];
    let out = clamp(high, RING_OUT_M, RING_SEES_M);
    let from_eye = p + lean * out - shadow_table[first + 1u].xyz;
    let middle = vec2<f32>(dot(from_eye, around), dot(from_eye, along));
    let reach = f32(RING_GROUND_SIDE) * 0.5 * head.z;
    let past = smoothstep(reach - 28.0, reach - 16.0, max(abs(middle.x), abs(middle.y)));
    if (past >= 1.0) {
        return vec3<f32>(1.0);
    }
    var sum = vec3<f32>(0.0);
    for (var k = 0u; k < 4u; k = k + 1u) {
        let step = select(-0.5, 0.5, (k & 1u) == 0u) * out;
        let at = head.xy + (middle + select(vec2<f32>(0.0, step), vec2<f32>(step, 0.0), k < 2u)) / head.z;
        let i = vec2<i32>(floor(at));
        let f = at - floor(at);
        sum = sum + mix(
            mix(ring_ground_square(first, head.w, i), ring_ground_square(first, head.w, i + vec2<i32>(1, 0)), f.x),
            mix(ring_ground_square(first, head.w, i + vec2<i32>(0, 1)), ring_ground_square(first, head.w, i + vec2<i32>(1, 1)), f.x),
            f.y);
    }
    return mix(sum * 0.25, vec3<f32>(1.0), past);
}

// How much of the overhead and of the sunlit ground a point of the deck can see, from the wide view
// of the shadow atlas (renderer/local_shadows.rs), which looks down from just under the roof: a spot
// it reaches is open to the air. Eight spots on a 4 m disc over the point for the overhead, eight on
// one 3 m out along the ground for the ground, those behind the surface left out; turned by the
// pixel's own angle under temporal anti-aliasing, which averages them.
const RING_DISC_M: f32 = 4.0;
const RING_OVER_M: f32 = 0.3;
const RING_OUT_M: f32 = 3.0;
// A spot of the ground is open where nothing stands over it this far up from the deck: garden beds
// and low walls do not close it. At 0.6 m the spots round every column were inside the paving, which
// stood up to 1.06 m over the round deck then (2026-12-23), so the columns were told they see none of
// the ground they stand on.
const RING_GROUND_M: f32 = 1.5;
// WHAT HANGS OVER A PLACE SENDS LIGHT DOWN TOO (2027-01-01). A roof without walls, a parasol and a crown take the ring's far side from
// the floor under them, and that is a fifth of what the sunlit ground sends up: with nothing else the market's floor was black at
// noon beside white paving. The same ground lights their undersides, and they send this much of it on (white plaster 0.8, a parasol
// 0.6, boards 0.35, leaves 0.25 with what comes through them). How much of the ground that the thing over the place sees lies in the
// sunline's light is asked at four spots (16 where no frame is laid over the last), spread as it sees the ground from its height:
// as many within that height round the place as further out.
const RING_UNDER: f32 = 0.5;
// What hangs at least this far over a place hides as much of the overhead as it takes up from there, by its height: a parasol a third,
// though it stands over an eighth of the 4 m disc. Under what is lower (a bench) the shade near things says it (near_shade).
const RING_HANGS_M: f32 = 1.0;
// What the place last asked about gets so, for each unit the ground sends up over the whole floor's average.
var<private> g_under: vec3<f32> = vec3<f32>(0.0);
fn from_what_hangs_over(p: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    return camera.ring_shade[1].rgb * g_under * (0.5 + 0.5 * dot(n, ring_up(p).xyz));
}
// The two shares it last found by themselves, overhead and ground, before the ground's own colour: the
// reflections pass brings that colour itself (96-reflect.wgsl).
var<private> g_deck_open: vec2<f32> = vec2<f32>(1.0);
// The wide view's first row in the shadow table, 0 without one (its head's second row names it, renderer/local_shadows.rs). The
// reflections pass asks here too: it had the old place of its own, and mirrored whatever numbers lay there in bright red
// (2026-12-25).
fn ring_wide_view() -> u32 {
    if (!HAS_SHADOW_ATLAS) {
        return 0u;
    }
    if (shadow_table[0].z <= 0.5 || shadow_table[1].x < 0.5) {
        return 0u;
    }
    return u32(shadow_table[0].y + 0.5) + (u32(shadow_table[1].x + 0.5) - 1u) * SHADOW_VIEW_ROWS;
}
// Where the squares of ground under it begin in the table, 0 without them (`ring_ground`).
fn ring_ground_first(v: u32) -> u32 {
    return u32(shadow_table[v + 6u].z + 0.5);
}
// Grass asks two of the eight (`every` 4), others from picture to picture.
fn ring_visibility(p: vec3<f32>, n: vec3<f32>, frag_xy: vec2<f32>, every: u32) -> vec4<f32> {
    let unmeasured = vec4<f32>(RING_FAR_SEEN);
    g_deck_open = unmeasured.xy;
    g_under = vec3<f32>(0.0);
    let v = ring_wide_view();
    if (v == 0u) {
        return unmeasured;
    }
    var rect = shadow_table[v + 4u];
    let layer = shadow_layer(rect);
    rect.x = rect.x - f32(layer);
    let at = shadow_table[v].xyz * p.x + shadow_table[v + 1u].xyz * p.y + shadow_table[v + 2u].xyz * p.z + shadow_table[v + 3u].xyz;
    let past = smoothstep(0.87, 0.97, max(abs(at.x), abs(at.y)));
    if (rect.z <= 0.0 || past >= 1.0) {
        return unmeasured;
    }
    let along = normalize(camera.ring_light[1].xyz);
    let to_axis = camera.ring_light[0].xyz - p;
    let radial = to_axis - along * dot(to_axis, along);
    let r = max(length(radial), 1.0e-3);
    let up = radial / r;
    let across = cross(up, along);
    let faces_up = dot(n, up);
    let lean = n - up * faces_up;
    var turn = 0.0;
    var start = every / 4u;
    if (taa_hashed()) {
        let h = taa_hash_threshold(frag_xy);
        turn = h * 6.2831853;
        start = u32(h * f32(every));
    }
    let border = rect.w + 1.0 / f32(textureDimensions(shadow_atlas).x);
    let lo = rect.xy + vec2<f32>(border);
    let hi = rect.xy + vec2<f32>(rect.z - border);
    // (Grass does not ask; nothing over it, only beside that: as if 3 m up.)
    let hangs = select(-1.0, behind_what(v, p + lean * 0.5, vec2<f32>(0.0)).x, every == 1u);
    let high = select(3.0, min(hangs, 8.0), hangs > RING_HANGS_M);
    var seen = vec2<f32>(0.0);
    for (var side = 0u; side < 2u; side = side + 1u) {
        // A surface facing straight up sees none of the ground, one facing straight down none of
        // the overhead: ring_env gives that half no weight.
        if ((side == 0u && faces_up < -0.96) || (side == 1u && faces_up > 0.96)) {
            continue;
        }
        var centre = lean * 0.5 + up * RING_OVER_M;
        var lift = 0.0;
        if (side == 1u) {
            centre = lean * RING_OUT_M - up * (camera.ring_shade[0].w - r);
            lift = RING_GROUND_M;
        }
        var open = 0.0;
        var spots = 0.0;
        for (var k = start; k < 8u; k = k + every) {
            let a = f32(k) * 2.3999632 + turn;
            let share = (f32(k) + 0.5) / 8.0;
            let d = select(sqrt(share) * RING_DISC_M, high * sqrt(share / (1.0 - share)), side == 0u && hangs > RING_HANGS_M);
            let o = centre + along * (cos(a) * d) + across * (sin(a) * d);
            if (dot(o, n) <= 0.0) {
                continue;
            }
            let q = o + up * lift;
            let c = at + shadow_table[v].xyz * q.x + shadow_table[v + 1u].xyz * q.y + shadow_table[v + 2u].xyz * q.z;
            let uv = rect.xy + vec2<f32>(c.x * 0.5 + 0.5, 0.5 - c.y * 0.5) * rect.z;
            open = open + textureSampleCompareLevel(shadow_atlas, shadow_atlas_samp, clamp(uv, lo, hi), layer, c.z);
            spots = spots + 1.0;
        }
        seen[side] = open / max(spots, 1.0);
    }
    g_deck_open = mix(seen, unmeasured.xy, past);
    var ground = vec3<f32>(seen.y);
    if (faces_up <= 0.96) {
        ground = ground * ring_ground(ring_ground_first(v), p, along, -across, lean, camera.ring_shade[0].w - r);
    }
    let covered = (1.0 - seen.x) * (1.0 - past);
    if (covered > 0.01 && faces_up > -0.96) {
        let deep = camera.ring_shade[0].w - r;
        // (Grass asks nothing more: half of the ground round it, of the average colour.)
        var lit = vec3<f32>(0.5);
        if (every == 1u) {
            let asks = select(16u, 4u, taa_hashed());
            var open = 0.0;
            for (var k = 0u; k < asks; k = k + 1u) {
                let a = f32(k) * 2.3999632 + turn;
                let share = (f32(k) + 0.5) / f32(asks);
                let q = (along * cos(a) + across * sin(a)) * (high * sqrt(share / (1.0 - share))) + up * (RING_GROUND_M - deep);
                let c = at + shadow_table[v].xyz * q.x + shadow_table[v + 1u].xyz * q.y + shadow_table[v + 2u].xyz * q.z;
                let uv = rect.xy + vec2<f32>(c.x * 0.5 + 0.5, 0.5 - c.y * 0.5) * rect.z;
                open = open + textureSampleCompareLevel(shadow_atlas, shadow_atlas_samp, clamp(uv, lo, hi), layer, c.z);
            }
            lit = open / f32(asks) * ring_ground(ring_ground_first(v), p, along, -across, vec3<f32>(0.0), max(deep, 3.0));
        }
        g_under = lit * (covered * RING_UNDER);
    }
    return mix(vec4<f32>(seen.x, ground), unmeasured, past);
}

// The shared PBR lighting tail every surface class ends with. Reads the
// setup as the class entry left it and returns the surface's finished light
// with the output alpha. The locals below carry the fs_main names so the
// moved text is verbatim.
// What a lit fragment writes: its light at this frame's exposure (renderer/exposure.rs). Light in the
// render's units is 51,200 lux or nits to 1; a picture that already is at the exposure (a mirror's, a
// colour chosen for the screen) is multiplied by camera.exposure.y first.
fn light_seen(c: vec3<f32>) -> vec3<f32> {
    return light_out(c * camera.exposure.x);
}

// How bright a screen's white is. A real screen follows the light around it between what its dimmest
// and its brightest setting give, 80 and 2,500 nits, so a page reads the same in a dark room and a lit
// one and is washed out in full sun.
fn screen_white() -> f32 {
    return clamp(camera.exposure.y, 0.0016, 0.05);
}

fn frag_tail(in: VertexOutput, s: FragSetup) -> vec4<f32> {
    let view_dir = s.view_dir;
    let material_type = s.material_type;
    // A clear pane (above) takes none of the light that falls on it.
    let pane = is_clear_pane(material_type, s.out_alpha, s.metallic, s.roughness);
    let base = select(s.albedo, vec3<f32>(0.0), pane);
    let sun_gate = s.sun_gate;
    var ao = s.ao;
    let frag_up = s.frag_up;
    let proc_emissive = s.proc_emissive;
    let screen_emitter = s.screen_emitter;
    var out_alpha = s.out_alpha;
    let emissive_strength = s.emissive_strength;

    // Fresnel reflectance at normal incidence
    // Dielectrics: 0.04, metals: tinted by albedo
    // Skin, cloth, a clear coat or an eye (88-surface-finishes.wgsl) says how it takes light, and an eye how it looks.
    var look = Finished(base, s.normal, s.roughness, 0.04);
    if (HAS_FINISHES && material.finish[0].x > 0.5) {
        // How tightly the surface bends, for light that spreads inside it.
        g_bend = sqrt(g_turns / max(dot(s.wp_dx, s.wp_dx) + dot(s.wp_dy, s.wp_dy), 1.0e-12));
        // (A head's skin and eyes are told what they see of the world: 88-surface-finishes.wgsl, "Light on a face".)
        let own_shade = in.edges.x > 0.25 && skin_told(in.edges - vec4<f32>(2.0));
        look = finish_look(in.uv, s.uv_dx, s.uv_dy, s.wp_dx, s.wp_dy, s.normal, view_dir, base, s.roughness);
        if (own_shade) {
            let open = skin_open(s.normal);
            g_fold = skin_fold(open, look.albedo);
            ao = ao * open;
        }
    }
    var on_it = Covered(look.albedo, look.normal, s.metallic, look.roughness, 1.0, mix(vec3<f32>(look.back), look.albedo, s.metallic));
    let holds = cover_holds(material_type, out_alpha, screen_emitter);
    let footprint = max(length(s.wp_dx), length(s.wp_dy));
    // The stones of a sidewalk (87-path-stones.wgsl), then the stains and prints on it (87-marks.wgsl): not on people, who
    // move over them.
    var path = PathLaid(on_it, vec3<f32>(0.0), vec3<f32>(0.0), 0.0);
    var marked = Marked(on_it, 0.0, vec3<f32>(0.0), vec3<f32>(0.0));
    if (holds > 0.0 && holds < 1.5) {
        // (Nor on what is no ground of a street: HAS_PAVING.)
        if (HAS_PAVING) {
            path = path_stones(in.world_position, normalize(in.world_normal), view_dir, s.wp_dx, s.wp_dy, on_it);
        }
        marked = marks_on(in.world_position, normalize(in.world_normal), s.wp_dx, s.wp_dy, path.on);
        marked.lean = marked.lean + path.lean;
        on_it = marked.on;
    }
    // As the rain and the snow leave it (84-ground-cover.wgsl).
    if ((camera.cover_place.w > 0.5 || g_on_planet.w > 0.0) && dot(frag_up, frag_up) >= 0.5) {
        on_it = ground_cover(in.world_position, normalize(in.world_normal), normalize(frag_up), in.clip_position.xy, footprint, holds, marked.trodden, on_it);
    }
    // A print is pressed into the snow as into the mud, so it leans the surface last.
    if (dot(marked.lean, marked.lean) > 0.0) {
        on_it.normal = normalize(on_it.normal + marked.lean);
    }
    let normal = on_it.normal;
    let albedo = on_it.albedo;
    let metallic = on_it.metallic;
    let roughness = on_it.roughness;
    let f0 = on_it.f0;

    // Evaluate main directional light (from camera uniforms), attenuated
    // by the sun shadow map (v0.899). Only the SUN term is shadowed; fill
    // and ambient stay, so shadows read as shade, not holes.
    // ── TERRAIN TERMINATOR GATE (v0.1052) ──
    // Operator: "some weird lighting at night in the desert... we've had this
    // lighting bug before." They are right that it recurred, and this is why.
    //
    // The celestial pass (which draws planet terrain) stamps a HARDCODED white
    // sun at intensity 2.5 over the camera uniform - unchanged since v0.451 -
    // so the atmosphere-corrected night sun colour that lib.rs computes never
    // reaches the ground. On top of that, the terrain sun term is
    // dot(MESH normal, sun_dir) with no local-horizon test, and the sand normal
    // map tilts that normal by tens of degrees. So after sunset the flat desert
    // correctly falls to ambient, while the band toward the sunset azimuth -
    // where grazing geometry and normal-map facets present the most surfaces
    // tilted at a sun that is BELOW THE HORIZON - still catches ~25x more light
    // than anything else in frame. That is the bright streak.
    //
    // Every other surface in that pass already has this gate: water and foam
    // test dot(RADIAL normal, sun), and the cloud march tests each sample's own
    // sphere normal. Terrain never got one. The window keeps a small negative
    // tail so genuine alpenglow and mountain-top light survive - a fragment
    // above the local sphere really does see the sun a little past geometric
    // sunset - while ruling out light from a sun a degree or more under.
    // The key light's direction HERE: the Sun's one direction, or inside a ring of the world ship
    // this fragment's own up from the ring's axis (key_light_dir above). A body in the sky takes the Sun
    // itself, whoever leads here: the Moon does not light the Moon.
    let key_dir = body_sun_dir();
    let sun_ndl = dot(normal, normalize(key_dir));
    // Where its shade is looked up: itself, but for what takes
    // light in past the edge of its own shade (g_soft_out, 88-surface-finishes.wgsl).
    // (Under the strip of a ring a face knows its own shade: 88-surface-finishes.wgsl, "Light on a face". The Sun's has an edge, and stays a picture's.)
    let on_face = HAS_FINISHES && g_cone.w > 0.0 && ring_up(in.world_position).w > 0.5;
    // (Past the face where all of its shade is told; where that ends, on the chest, from here too, and the two are mixed below.)
    let face_part = select(0.0, g_cone.w, on_face);
    let soft_at = in.world_position + normalize(in.world_normal) * g_soft_out;
    let past_face = soft_at + normalize(key_dir) * max(g_through_out, skin_reach());
    let shade_at = select(soft_at + normalize(key_dir) * g_through_out, past_face, face_part >= 1.0);
    // A body in the sky takes its own sun (body_sun above), never the
    // camera's, which is shut at night.
    let bsun = body_sun();
    let bsun_open = g_key.rgb * sun_shown(g_key.w);
    // A face turned away from it gets none, whatever its shadow says, so it is not looked up there (but
    // for skin, which takes light in past the edge of its own shade: g_soft_low).
    let sun_lit = max(sun_ndl, g_soft_low);
    var sun_seen = 0.0;
    let in_halls = under_the_deck(in.world_position);
    g_shadow_tint = vec3<f32>(1.0);
    if (sun_lit > 0.0 && (!pane || pane_glints(normalize(key_dir), normal, view_dir))) {
        if (!in_halls) {
            sun_seen = sun_shadow_offset(shade_at, sun_lit, normal);
        }
    }
    var lo = vec3<f32>(0.0);
    if (HAS_FINISHES && g_finish) {
        lo = finish_light(in.world_position, normalize(in.world_normal), normalize(key_dir), bsun.rgb, bsun.w,
            normal, view_dir, albedo, metallic, roughness, f0, ao, vec3<f32>(0.0), 1.0, vec4<f32>(0.0));
    } else {
        lo = evaluate_light(key_dir, bsun.rgb, bsun.w, normal, view_dir, albedo, metallic, roughness, f0);
    }
    lo = lo * sun_seen;
    if (HAS_FINISHES && on_face) {
        let untold = lo;
        if (face_part < 1.0 && sun_lit > 0.0) {
            // (Each of the two has the colour of what it came through.)
            let tint = g_shadow_tint;
            sun_seen = sun_shadow_offset(past_face, sun_lit, normal);
            g_shadow_tint = mix(tint, g_shadow_tint, face_part);
        }
        lo = mix(untold, skin_strip(in.world_position, bsun.rgb * bsun.w, normal, view_dir, albedo, roughness, f0) * sun_seen, face_part);
    }
    lo = lo * sun_gate * g_relief_lit;
    if (g_bar > 0.0) {
        var bars = ship_bar_lit(g_bar_way, view_dir, normalize(key_dir), g_bar_colour, SHIP_BAR_ROUGH, f0);
        if (g_arch > 0.0) {
            let top = normal * select(-1.0, 1.0, dot(normal, view_dir) >= 0.0);
            let one = vec3<f32>(1.0);
            let box = mix(evaluate_light(key_dir, one, 1.0, top, view_dir, g_bar_colour, 0.0, SHIP_BAR_ROUGH, f0),
                evaluate_light(key_dir, one, 1.0, g_arch_side.xyz, view_dir, g_bar_colour, 0.0, SHIP_BAR_ROUGH, f0), g_arch_side.w);
            bars = mix(bars, box, g_arch);
        }
        lo = mix(lo, bars * bsun.rgb * (bsun.w * select(1.0, sun_seen, sun_ndl > 0.0) * sun_gate), g_bar);
    }
    // What comes through a leaf from behind (81-leaves.wgsl). Its shade is looked up from there, once for a leaf whichever side is
    // lit; a blade of a lawn, which is lit as the ground is, has it already.
    let leaf = g_leaf_through.g > 0.0;
    if (leaf) {
        let behind = -dot(g_leaf_n, normalize(key_dir));
        if (behind > 0.0) {
            var gets = sun_seen;
            if (sun_lit <= 0.0) {
                gets = sun_shadow_offset(in.world_position, behind, -g_leaf_n);
            }
            lo = lo + thin_transmit(key_dir, bsun.rgb, bsun.w, g_leaf_n, g_leaf_through, 1.0) * gets * sun_gate;
        }
    }
    if (g_blade > 0.0 && sun_seen > 0.0) {
        lo = lo + blade_shine(key_dir, bsun.rgb, bsun.w, view_dir, f0) * sun_seen * sun_gate;
    }
    // What comes through an ear or a finger from behind.
    if (HAS_FINISHES && g_finish && HAS_SHADOW_ATLAS && shadow_table[0].z > 0.5) {
        lo = lo + finish_through(in.world_position, normalize(key_dir), bsun.rgb, bsun.w, normalize(in.world_normal), albedo) * sun_gate;
    }
    // Coloured by the glass or film the near sun view found between (the shadow
    // atlas's partial casters, renderer/shadow_transmit.rs; white otherwise).
    lo = lo * g_shadow_tint;
    // Under the sea there is less of the day the deeper it is, red first, and the waves draw their net of light on
    // what lies shallow (92-clear-water.wgsl).
    let under = day_under(in.world_position, normalize(key_dir));
    lo = lo * under.sun;
    // ── A FROSTED FILM PASSES LIGHT THROUGH (type 27, 2026-11-13) ──
    // The light falling on a tent cover's far side leaves this side scattered
    // (thin_transmit, 50-brdf.wgsl): the noon sun through the glass roof, or the
    // lamp over the racks, lights the far wall of a tent seen from outside. Its
    // shadow is looked up from the far side (the film itself casts no shadow).
    let film_t = film_transmission(material_type);
    if (film_t > 0.0) {
        lo = lo + thin_transmit(key_dir, bsun.rgb, bsun.w, normal, albedo, film_t)
            * sun_shadow_offset(in.world_position, -sun_ndl, -normal)
            * sun_gate * under.sun;
    }

    let sunlit = dot(lo, vec3<f32>(0.2126, 0.7152, 0.0722));
    // The light that lights it most, for its contact shadow (g_near).
    var most = sunlit;
    var most_is = 1u;

    // Point + spot lights, UNCAPPED (v0.782): the storage buffer holds every
    // scene light; light_count bounds the loop. The early range/attenuation
    // rejection keeps far lights nearly free, so the practical ceiling is GPU
    // fill cost, not a software cap.
    let num_lights = i32(camera.light_count.x);
    // Clustering L1b: when tiling is on, loop ONLY this fragment's tile
    // list (bounded by local overlap, not the global count - what lifts
    // the 256 cap to 2048). The light body below is untouched: only the
    // index it evaluates comes from the tile list.
    let tile_w_px = shadow_u.params2.z;
    let use_tiles = tile_w_px > 0.5;
    var tile_base = 0u;
    var loop_n = num_lights;
    if (use_tiles) {
        let tx = min(u32(in.clip_position.x / tile_w_px), TILE_COLS - 1u);
        let ty = min(u32(in.clip_position.y / shadow_u.params2.w), TILE_ROWS - 1u);
        let tile = ty * TILE_COLS + tx;
        tile_base = tile * TILE_CAP;
        loop_n = i32(min(tile_counts[tile], TILE_CAP));
    }
    // THE LAMPS' REACH (2026-12-22): outside the one box round every light's range each light adds
    // exactly nothing (the reject below), so the loop is left out. The world ship's roof, floor and
    // far side are nearly all outside it: asking up to 256 lamps for each of their pixels took 25
    // of a 36 ms frame looking up from the home.
    if (camera.lamp_reach[0].w > 0.5
        && any(abs(in.world_position - camera.lamp_reach[0].xyz) > camera.lamp_reach[1].xyz)) {
        loop_n = 0;
    }
    // WHICH OF THEM CAN REACH THIS PLACE (renderer/lamp_slabs.rs): one bit a lamp in each slice of that
    // box along x, y and z, in the tile lists' buffer while those are off. A lamp not in all three
    // slices this place lies in adds exactly nothing.
    let use_slabs = !use_tiles && loop_n > 0 && camera.lamp_reach[1].w > 0.5;
    var slab_at = vec3<u32>(0u);
    if (use_slabs) {
        let f = (in.world_position - camera.lamp_reach[0].xyz) / camera.lamp_reach[1].xyz * 0.5 + 0.5;
        let s = vec3<u32>(clamp(f * f32(LAMP_SLABS), vec3<f32>(0.0), vec3<f32>(f32(LAMP_SLABS) - 1.0)));
        slab_at = (s + vec3<u32>(0u, LAMP_SLABS, 2u * LAMP_SLABS)) * LAMP_WORDS;
    }
    var slab_word = 0u;
    var slab_bits = 0u;
    // How high over a ring's deck, while its ground shows what its lamps send it (lamp_back, 87-street-lamps.wgsl).
    var over = vec4<f32>(0.0, 0.0, 0.0, -9.0);
    if (HAS_ROOM_GI && loop_n > 0 && camera.street_lamps[0].w > 0.0) {
        over = over_deck(in.world_position);
    }
    for (var j = 0; j < loop_n; j = j + 1) {
        var i = j;
        if (use_slabs) {
            while (slab_bits == 0u && slab_word < LAMP_WORDS) {
                slab_bits = tile_indices[slab_at.x + slab_word] & tile_indices[slab_at.y + slab_word] & tile_indices[slab_at.z + slab_word];
                slab_word = slab_word + 1u;
            }
            if (slab_bits == 0u) {
                break;
            }
            i = i32((slab_word - 1u) * 32u + firstTrailingBit(slab_bits));
            slab_bits = slab_bits & (slab_bits - 1u);
        }
        if (use_tiles) {
            i = i32(tile_indices[tile_base + u32(j)]);
            // Respect THIS pass's declared light count (v0.1155, the
            // tiled-only night glow): the tile lists are built once per
            // frame from the lit interior pass, but the celestial/terrain
            // pass writes its camera uniform without lit_uniform, so its
            // light_count is 0 - the classic loop gives terrain NO point
            // lights, and the tiled path must not smuggle them in through
            // the tile lists. Without this guard, interior lights lit the
            // whole night terrain whenever tiling was on.
            if (i >= num_lights) {
                continue;
            }
        }
        var light_pos = scene_lights[i].pos_intensity.xyz;
        let intensity = scene_lights[i].pos_intensity.w;
        let light_color = scene_lights[i].color_range.xyz;
        let radius = scene_lights[i].color_range.w;
        let sent = scene_lights[i].spot.w;

        // LINE light (v0.786, sentinel cos_outer == -2.0): the whole segment
        // [pos, spot.xyz] emits -- light each fragment from the CLOSEST point
        // on the segment (capsule-light representative point), so a strip
        // washes the full wall instead of pooling at one point. Rust mirror +
        // tests: light::line_light_closest_point.
        if (sent < -1.5) {
            let a = light_pos;
            let b = scene_lights[i].spot.xyz;
            let ab = b - a;
            let t = clamp(dot(in.world_position - a, ab) / max(dot(ab, ab), 1e-6), 0.0, 1.0);
            light_pos = a + ab * t;
        }

        let to_light = light_pos - in.world_position;
        let dist = length(to_light);

        // Cheap reject: outside the light's range, contribution is exactly 0
        // (the linear range window below hits zero at dist == radius).
        if (dist >= radius) { continue; }
        if (pane && !pane_glints(to_light / max(dist, 0.001), normal, view_dir)) { continue; }

        // ── FLOORS BETWEEN STOREYS (ship homes increment 7, lane L) ──
        // A lamp upstairs must not light the room under it through the floor.
        // The light names the run of solid floor slabs its range reaches
        // (cone_inner.y = first row, .z = how many, .w = its one layer's
        // plane; 0 rows for every light no slab is near, which skips this with
        // one compare); if any of them stands between this fragment and the
        // light's point, the light adds nothing here (85-room-gi.wgsl, CPU
        // twins room_probes::run_blocks and, per slab, light_irradiance).
        // After the range reject, so a light out of range costs nothing more.
        // HAS_SLAB_OCCLUSION is live in the surface and vegetation PSOs only.
        if (HAS_SLAB_OCCLUSION && scene_lights[i].cone_inner.z > 0.5) {
            if (slab_blocks_light(in.world_position, light_pos, scene_lights[i].cone_inner)) {
                continue;
            }
        }

        let light_dir = to_light / max(dist, 0.001);

        // Attenuation: inverse square, eased to nothing at the light's reach (light::falloff).
        let reach_x = dist / max(radius, 0.001);
        let reach_left = 1.0 - reach_x * reach_x * reach_x * reach_x;
        var attenuation = intensity / (1.0 + dist * dist) * reach_left * reach_left;

        // Spot cone (v0.639): cos_outer == -1.0 is the Point/Bar sentinel, so this only narrows
        // an actual spot light -- zero extra cost/behavior change for every other light.
        let spot = scene_lights[i].spot;
        let cos_outer = spot.w;
        if (cos_outer > -1.0) {
            // (2 and up is a flat sheet: light.rs `sheet`.)
            let cos_inner = min(scene_lights[i].cone_inner.x, 1.0);
            // spot.xyz is the aim direction in the light-to-fragment sense; -light_dir (which
            // points fragment-to-light) flips to the same sense for the dot product.
            let cos_angle = dot(normalize(spot.xyz), -light_dir);
            attenuation = attenuation * smoothstep(cos_outer, cos_inner, cos_angle);
        }
        // A lamp in the open lights the ground too, and that lights whatever is turned from the lamp.
        if (HAS_ROOM_GI && over.w > -1.0 && fract(scene_lights[i].cone_inner.z) > 0.1) {
            var down = 1.0;
            if (cos_outer > -1.0) {
                down = smoothstep(cos_outer, min(scene_lights[i].cone_inner.x, 1.0), -dot(normalize(spot.xyz), over.xyz));
            }
            lamp_back(to_light, over, light_color * (intensity * down), radius);
        }

        // Under a thousandth of what shows as mid grey it adds nothing anybody could see. Nor does a lamp behind the
        // surface, but for what shines through a film and a glossy thing that shows the lamp's own shape: asking for
        // its shadow cost a room full of lamps 1 to 3 ms a frame (2026-12-23).
        let faces = dot(normal, light_dir) > 0.0 || film_t > 0.0 || leaf || (HAS_ROOM_SPECULAR && g_shiny) || (HAS_FINISHES && g_finish);
        if (faces && attenuation * camera.exposure.x > 1.0e-4) {
            // THE ROOM LIGHT'S SHADOW (2026-11-10, the shadow atlas,
            // docs/design/local-light-shadows.md): a light the budget shadowed
            // this frame looks itself up in the atlas (its cube face or its spot
            // view); every other light reads 1 after one compare. After the
            // attenuation's cheap rejects, so a light out of reach costs nothing.
            // Its light coloured by the glass or film between (the partial casters,
            // renderer/shadow_transmit.rs; the visibility carries how much).
            var shadowed_color = light_color;
            // A leaf with the lamp behind it is asked about from its far side.
            let from_side = select(normal, -normal, leaf && dot(normal, light_dir) < 0.0);
            if (HAS_SHADOW_ATLAS && f32(i) < shadow_table[0].x) {
                let asks = max(dot(from_side, light_dir), g_soft_low);
                let told = select(0.0, g_cone.w, HAS_FINISHES && g_finish);
                var open = 0.0;
                if (told < 1.0) {
                    open = local_light_visibility(u32(i), soft_at + light_dir * min(g_through_out, dist * 0.5), from_side, asks);
                    shadowed_color = light_color * g_shadow_tint;
                }
                if (told > 0.0) {
                    // Skin told its own shade asks past its face, and where that ends both ways (as for the key light above).
                    let past = local_light_visibility(u32(i), soft_at + light_dir * min(max(g_through_out, skin_reach()), dist * 0.5), from_side, asks);
                    shadowed_color = mix(shadowed_color * open, light_color * g_shadow_tint * past * skin_cone(light_dir), told);
                } else {
                    attenuation = attenuation * open;
                }
            } else if (HAS_FINISHES && g_finish) {
                shadowed_color = shadowed_color * skin_sees(light_dir);
            }
            let before = lo;
            // A road's reflector sends a lamp's light back the way it came (87-road-paint.wgsl).
            if (path.gives_back > 0.0) {
                lo = lo + shadowed_color * (attenuation * path.gives_back * road_returns(light_dir, view_dir));
            }
            // The lamp's shape, for what is smooth enough to show it (86-shiny.wgsl): a ceiling panel faces down.
            var panel = vec4<f32>(0.0, -1.0, 0.0, select(0.0, scene_lights[i].cone_inner.x, sent > -1.5 && sent <= -1.0));
            if (sent == 0.0 && scene_lights[i].cone_inner.x >= 2.0) {
                panel = vec4<f32>(scene_lights[i].spot.xyz, scene_lights[i].cone_inner.x);
            }
            if (HAS_ROOM_SPECULAR && g_shiny) {
                // A model with its own metal and gloss sees it.
                lo = lo + shiny_lamp(in.world_position, normalize(in.world_normal), normal, view_dir, albedo, metallic,
                    roughness, f0, ao, light_pos, light_dir, dist, shadowed_color, attenuation, panel);
            } else if (HAS_FINISHES && g_finish) {
                lo = lo + finish_light(in.world_position, normalize(in.world_normal), light_dir, shadowed_color, attenuation,
                    normal, view_dir, albedo, metallic, roughness, f0, ao, light_pos, dist, panel);
            } else {
                lo = lo + evaluate_light(light_dir, shadowed_color, attenuation, normal, view_dir, albedo, metallic, roughness, f0);
            }
            // A frosted film passes on what falls on its far side (the sun's note above).
            if (film_t > 0.0) {
                lo = lo + thin_transmit(light_dir, shadowed_color, attenuation, normal, albedo, film_t);
            }
            if (leaf) {
                lo = lo + thin_transmit(light_dir, shadowed_color, attenuation, g_leaf_n, g_leaf_through, 1.0);
            }
            let adds = dot(lo - before, vec3<f32>(0.2126, 0.7152, 0.0722));
            if (adds > most) {
                most = adds;
                most_is = 2u + u32(i);
            }
        }
    }

    // ── INDIRECT LIGHT (v0.1104) ──
    // Real sky irradiance from the per-frame sky-view table (see sky_ambient
    // at the top of this file), floored at the old constant so ship interiors
    // and deep space - where there is no sky and the pads that carry it are
    // zeroed - keep exactly the silhouette floor they had. With sky = 0 this
    // expression is bit-identical to the pre-v0.1104 line it replaces; the
    // Rust twin renderer::sky_ambient asserts that.
    //
    // AO multiplies ONLY this term. It is occlusion of the HEMISPHERE.
    // ── THE NIGHT-SIDE COAST GLOW (operator reported twice; fixed here) ──
    //
    // AMBIENT_FLOOR is a SILHOUETTE floor, and the comment above says what for:
    // ship interiors and deep space, "where there is no sky and the pads that
    // carry it are zeroed". Applying it through a max() meant it ALSO lit the
    // night side of a planet, where there IS a sky and that sky is correctly
    // almost black. Land survived it because land albedo is dark; bright
    // turquoise shallow-water albedo did not, so every coastline and shallow
    // shelf on the dark half came out traced in cyan. The floor is even
    // slightly BLUE-biased (0.005, 0.005, 0.006), which is where the colour of
    // the trace came from.
    //
    // That max() is also why several earlier attempts failed: zeroing
    // sky_ambient changed nothing, because the floor simply won instead.
    //
    // sky_ambient returns EXACTLY zero in its two no-sky cases and a real (if
    // tiny) value under a night sky, so that sentinel separates them and the
    // floor can be applied only where it was meant to apply.
    // The discriminator is whether this fragment is UNDER A SKY at all, which
    // is the same test sky_ambient uses for its own no-sky case: interiors and
    // deep space have no local up, because the interior passes zero the pad that
    // carries it. Keying off the returned VALUE does not work, since a night sky
    // legitimately returns exactly zero and is then indistinguishable from having
    // no sky at all (measured 2026-09-21: that version changed nothing).
    // In a hall that stands on a planet it is the room's light, as in the rooms aboard (in_a_hall, 85-room-gi.wgsl).
    let on_a_planet = dot(frag_up, frag_up) >= 0.5;
    let under_sky = on_a_planet && !(HAS_ROOM_GI && in_a_hall(in.world_position, normalize(in.world_normal), normal));
    // As much of the sky as this place sees, and what the ground sends back up (83-open-sky.wgsl).
    // The looks are shared among the four pixels shaded together.
    var sees = OPEN_FAR;
    if (under_sky) {
        sees = sees_in_the_open(shade_at, normal, frag_up, in.clip_position.xy, material_type);
    }
    sees = quad_mean(sees, in.clip_position.xy) * g_deep.xyy;
    var sky = vec3<f32>(0.0);
    // The light from everywhere on a leaf's far side, which comes through it. Not on a lawn: its colour is what the whole of it
    // sends back, through its blades too, and it would end in a ring where they do.
    let grass = is_grass(material_type);
    let lets_in = leaf && (!grass || g_planted);
    var behind_it = vec3<f32>(0.0);
    if (under_sky) {
        sky = light_in_the_open(normal, frag_up, sees, material_type);
        if (lets_in) {
            behind_it = light_in_the_open(-g_leaf_n, frag_up, sees, material_type);
        }
    }
    // (The floor is a level on the SCREEN, whatever the exposure: an unlit hull never quite vanishes.)
    let floor_light = AMBIENT_FLOOR * camera.exposure.y;
    var indirect = select(max(sky, floor_light), sky, under_sky);
    // ── ROOM GI, RUNG 1 (2026-09-27, docs/design/room-gi.md) ──
    // Not under a sky means inside something. If that something is one of the
    // ship's rooms, its own irradiance probes say what the room's surfaces
    // bounce onto this fragment: the light the old floor stood in for. Only
    // the fragment's own room is read (85-room-gi.wgsl), so a lamp behind a
    // wall cannot leak through it. Outside every room (space, the hull's
    // outside, room GI switched off) the floor above stands, bit for bit.
    // HAS_ROOM_GI is live in the surface and vegetation PSOs only; everywhere
    // else this block folds away (pipeline.rs, ShaderClass::live_features).
    // Two kinds of fragment keep the floor. A SCREEN, whose colour replaces
    // the lit result below, so the sample would be thrown away. And a
    // clear SEE-THROUGH surface (a pane): its colour here is the tint of an
    // alpha blend, not a diffuse reflectance (clear glass reflects almost
    // nothing diffusely; what shows on it is what is behind and the specular).
    // A FROSTED FILM (type 27, a tent's cover since 2026-11-13) does reflect
    // diffusely: a milky sheet in a lit room is lit by the room, and on the old
    // floor its sides away from the lamp read as dark tinted glass. It reads the
    // probes; with the tents still clear film that was a third of room GI's
    // sampling cost at great-room-face-6 (0.20 of 0.66 ms, docs/design/room-gi.md).
    // ON A RING'S DECK (2026-12-22, ring_env above) the open air is no room, and a garden is one
    // that stands open to it: the first takes the deck's light, the second that and its own
    // lamps'. Off the ring both terms are zero and the floor stands, bit for bit.
    var gloss = vec3<f32>(0.0);
    // The reflections pass adds what a glossy surface mirrors, the deck's shine with it (96-reflect.wgsl).
    // Skin, a coat and an eye leave it their own upper layer (`finish_ambient`); a far roof's painted bars
    // have a shine of their own above.
    let follows = camera.taa_hash.w > 0.5 && out_alpha >= 0.999 && !screen_emitter && !is_sky_body() && !pane && g_blade <= 0.0 && g_bar <= 0.0;
    let by_pass = follows && !(HAS_FINISHES && g_finish);
    var room_row = -1;
    // How much of the overhead (x) and of the sunlit ground (yzw) this spot sees, where that was measured.
    var deck = vec4<f32>(1.0);
    // Whether the day out on a ring's deck lights it: sun, sky and shade, all held back alike (`RingShade::rows`).
    var on_deck = false;
    if (HAS_ROOM_GI && g_bar > 0.0 && camera.ring_shade[0].w >= 1.0) {
        // THE FAR BARS OF A ROOF (g_bar above) hang in the open: the light in the shade, at the two
        // turns of the bar that stand for the half of it you see (Gauss and Legendre's, 0.577 of the
        // way to each edge). Nothing measures how much they see, so what is taken of any surface so far.
        let way = normalize(cross(g_bar_way, view_dir));
        let to = normalize(cross(way, g_bar_way));
        let seen = vec4<f32>(RING_FAR_SEEN);
        for (var k = 0u; k < 2u; k = k + 1u) {
            let n = to * 0.8165 + way * select(-0.57735, 0.57735, k == 0u);
            indirect = select(indirect, vec3<f32>(0.0), k == 0u) + ring_env(in.world_position, n, seen) * 0.5;
            indirect = indirect + ring_along(in.world_position, n, bsun_open) * (seen.x * 0.5);
            gloss = gloss + ring_gloss(in.world_position, n, view_dir, f0, SHIP_BAR_ROUGH, seen) * 0.5;
        }
        if (g_arch > 0.0) {
            // A deep arch's two faces, as above.
            let top = normal * select(-1.0, 1.0, dot(normal, view_dir) >= 0.0);
            let faces = g_arch_side;
            let box = mix(ring_env(in.world_position, top, seen), ring_env(in.world_position, faces.xyz, seen), faces.w);
            let shine = mix(ring_gloss(in.world_position, top, view_dir, f0, SHIP_BAR_ROUGH, seen),
                ring_gloss(in.world_position, faces.xyz, view_dir, f0, SHIP_BAR_ROUGH, seen), faces.w);
            indirect = mix(indirect, box, g_arch);
            gloss = mix(gloss, shine, g_arch);
        }
        indirect = max(indirect, floor_light);
        gloss = gloss * g_bar;
    // A model's clear glass (a shower's panel) mirrors its room too, so it has to know which one.
    } else if (HAS_ROOM_GI && !under_sky && !screen_emitter && (out_alpha >= 0.999 || film_t > 0.0 || (HAS_ROOM_SPECULAR && g_shiny))) {
        let room_light = room_gi_irradiance(in.world_position, normalize(in.world_normal), normal);
        room_row = i32(room_light.a) - 1;
        // Deep in a plant there is less of a room's light, from every side alike.
        var room_rgb = room_light.rgb * (0.5 * (g_deep.x + g_deep.y));
        var open_air = true;
        if (room_light.a > 0.5) {
            // THE ROOM'S AMBIENT COLOUR (2026-10-21, 85-room-gi.wgsl
            // room_gi_ambient): one colour per room from its own lamps and
            // windows. All of a room's light on the Bounced light detail level
            // "Ambient" and while its probes are not resident (probe
            // streaming), the rest of the blend while they fade out, nothing
            // where its probes hold. HAS_ROOM_AMBIENT is live where room GI
            // is; with it off such a room keeps the old floor.
            if (HAS_ROOM_AMBIENT && room_gi_weight(room_light.a) < 1.0) {
                room_rgb = room_rgb + room_gi_ambient(room_light.a);
            }
            open_air = room_gi_open(room_light.a);
        }
        // A room's light is about the same on both sides of a leaf.
        behind_it = room_rgb;
        // The streets' lamps, and what the ground sends back of them: before the deck's shine, which mirrors that ground.
        if (open_air && camera.street_lamps[0].w > 0.0) {
            lo = lo + street_lamps(in.world_position, normalize(in.world_normal), normal, view_dir, albedo, metallic, roughness, f0, ao);
            if (room_light.a < 0.5) {
                g_street_back = g_street_back + g_lamps_back;
            }
        }
        if (open_air && camera.ring_shade[0].w >= 1.0) {
            // A plant's leaves shade each other (81-leaves.wgsl). Grass looks up, a quarter of the looks the ground takes.
            var seen = g_open;
            let plant = material_type >= 18.5 && material_type < 23.5;
            if (!plant || (grass && leaves_have(LEAF_SHADE))) {
                // Nothing is looked up where it could not be told: on the pictures, which bring their
                // own shade, and in the sunline's own light, over ten times all of this together. A
                // spot it reaches has open air over it, and is taken as open.
                let unseen = max(g_pictured, smoothstep(RING_LIT_FROM, RING_LIT_WHOLE, sun_seen * sun_ndl));
                seen = vec4<f32>(1.0);
                if (unseen < 0.999 && !in_halls) {
                    let looks = select(normal, ring_up(in.world_position).xyz, grass);
                    seen = mix(ring_visibility(in.world_position, looks, in.clip_position.xy, select(1u, 4u, grass)), seen, unseen);
                    g_under = g_under * (1.0 - unseen);
                    g_deck_open = mix(g_deck_open, vec2<f32>(1.0), unseen);
                }
                if (g_planted) {
                    // A plant of a bed stands under what the grass round it stands under, and in its own shade.
                    g_open_back.x = g_open_back.x * seen.x;
                    g_under = g_under * g_open.x;
                    seen = vec4<f32>(seen.x * g_open.x, g_open.yzw);
                } else if (grass) {
                    seen = vec4<f32>(seen.x, g_open.yzw);
                    g_open_back = seen;
                }
            } else {
                g_deck_open = seen.xy;
            }
            // A blade of a lawn shines by the way its own face looks, and nothing else of a plant that is no leaf.
            let blade = g_blade > 0.0;
            if (!plant || blade || (leaves_have(LEAF_SHEEN) && dot(g_leaf_n, g_leaf_n) > 0.0)) {
                if (!by_pass) {
                    gloss = ring_gloss(in.world_position, select(normal, g_leaf_n, blade), view_dir, f0, select(roughness, g_blade, blade), seen);
                }
            }
            deck = seen;
            on_deck = true;
            var looks_to = normal;
            var not_yet = 1.0;
            if (HAS_FINISHES && g_cone.w > 0.0) {
                // A face has had the strip's length with its light, and looks past itself.
                looks_to = skin_looks(normal);
                not_yet = 1.0 - g_cone.w;
            }
            room_rgb = room_rgb + from_what_hangs_over(in.world_position, looks_to) + lit_round(in.world_position, looks_to, seen) + ring_along(in.world_position, normal, bsun_open) * (seen.x * not_yet);
            if (lets_in) {
                behind_it = behind_it + lit_round(in.world_position, -g_leaf_n, g_open_back)
                    + ring_along(in.world_position, -g_leaf_n, bsun_open) * g_open_back.x;
            }
        }
        if (open_air && !g_rings) {
            room_rgb = room_rgb + planet_shines_on(normal);
        }
        if (open_air && camera.street_lamps[0].w > 0.0) {
            room_rgb = room_rgb + street_back(in.world_position, normal, deck.yzw);
            if (lets_in) {
                behind_it = behind_it + street_back(in.world_position, -g_leaf_n, g_open_back.yzw);
            }
        }
        indirect = max(room_rgb, floor_light);
    }
    var ambient = mix(albedo, g_bar_colour, g_bar) * indirect * ao;
    if (by_pass) {
        // This leaves the pass the surface, and lights the rest.
        ambient = surf_ambient(in.world_position, normalize(in.world_normal), normal, view_dir, albedo, metallic,
            roughness, f0, ao, indirect, under_sky, room_row, deck);
    } else if (HAS_ROOM_SPECULAR && g_shiny) {
        // Chalk and mirror both, for a model that says which it is where (86-shiny.wgsl).
        ambient = shiny_ambient(in.world_position, normalize(in.world_normal), normal, view_dir, albedo, metallic,
            roughness, f0, ao, indirect, room_row, deck);
        // The deck's shine is in that.
        gloss = vec3<f32>(0.0);
    }
    if (HAS_FINISHES && g_finish) {
        ambient = finish_ambient(ambient, in.world_position, normalize(in.world_normal), normal, view_dir, roughness,
            f0, ao, indirect, under_sky, room_row, deck, follows);
        gloss = vec3<f32>(0.0);
    }

    if (lets_in) {
        ambient = ambient + g_leaf_through * behind_it * ao;
    }

    ambient = ambient * under.sky;
    // What the pass adds reached this place through the same water.
    g_surf_seen = g_surf_seen * dot(under.sky, vec3<f32>(1.0 / 3.0));

    var color = ambient + lo + gloss * ao;
    if (pane) {
        // Its mirror and its glints (all `lo` holds), as the one colour and one alpha that blend so.
        let dir = reflect(-view_dir, normal);
        var before = lit_round(in.world_position, dir, vec4<f32>(RING_FAR_SEEN));
        // A hall's window too: it stands in its wall and mirrors what is outside.
        if (on_a_planet) {
            before = sky_ambient(dir, frag_up);
        }
        // Not on a copy (x over 0): there y is its shade, about 1, and every far home's glass mirrored room 1 (BUG-799).
        if (HAS_ROOM_GI && in.inst_data.x <= 0.0 && in.inst_data.y > 0.5) {
            before = pane_room_light(in.inst_data.y, in.world_position, dir);
        }
        let back = pane_mirror(normal, view_dir);
        var shown = before * back + lo;
        var stops = 1.0 - (1.0 - out_alpha) * (1.0 - back);
        // The bars over it, lit as paint is, but for the shadows on them.
        let bars = metallic;
        if (bars > 0.0) {
            let falls = lit_round(in.world_position, normal, vec4<f32>(1.0)) + ring_along(in.world_position, normal, bsun_open) + bsun.rgb * (bsun.w * max(sun_ndl, 0.0) * sun_gate / PI);
            shown = mix(shown, s.albedo * falls, bars);
            stops = mix(stops, 1.0, bars);
        }
        out_alpha = stops;
        color = shown / stops;
    }

    // Emissive: params.w controls emissive strength (0 = none, 1+ = glow)
    // Emissive objects use base_color as their glow color, bypassing lighting.
    // (Declared as a var at the top; type 12 zeroes it -- see there.)
    // Strength 1 is a lit lamp panel (light::GLOW_NITS). A NEGATIVE strength is a mark drawn for the
    // person building, not a thing in the world: as bright on the screen by day as by night.
    if (emissive_strength > 0.0) {
        color = color + s.albedo * (emissive_strength * camera.exposure.z * on_it.shows);
    } else if (emissive_strength < 0.0) {
        color = color - s.albedo * emissive_strength * camera.exposure.y;
    }

    // What glowing stones send, as much of it as snow or a stain over them lets through, and glowing chalk under the snow.
    color = color + path.sends * on_it.shows + marked.sends * (on_it.shows / max(marked.on.shows, 1.0e-4));

    // Procedural emissive (e.g. lava cracks) -- additive, independent of params.w
    color = color + proc_emissive;

    // Type 24 (in-world screen): the display's own light REPLACES the lit
    // result. Sun, shadow map, sky ambient and room lights above are all
    // discarded for this fragment; a screen showing a dark page reads dark
    // and a bright page reads bright regardless of where the sun is. Aerial
    // haze and underwater extinction below still apply, so a far screen
    // fades into the atmosphere like everything else in the scene.
    if (screen_emitter) {
        color = albedo * max(emissive_strength, 0.0);
    }

    // ── Aerial perspective (v0.916, research roadmap item 2) ──
    // Distant surfaces fade toward the sky's in-scatter color - the single
    // strongest landscape realism cue. Exponential height haze: the CPU
    // pokes sigma (already folded with the camera-altitude density falloff
    // and the Settings strength) into light1_cone_inner.y, the slant cap
    // scale into light1_cone_inner.z, the day/sunset-tinted sky color into [2].yzw, and
    // the camera's radial up into [3].yzw. The SLANT path bound keeps a
    // noon sun and orbit views clear: looking up exits the haze layer in a
    // few km, so only long, flat sightlines accumulate fog. sigma = 0 (off
    // in space, at night the color also darkens) makes this a no-op.
    // NOT on a body in the sky (2026-10-21): the haze is the near scene's
    // air, and the atmosphere dome drawn over a sky body already dims it by
    // the extinction on its own line of sight. With both it was dimmed twice:
    // the haze alone left 0.42 of the Moon 40 degrees up at sea level
    // (sigma 2.2e-5 /m over the 25.5 km cap's 39.7 km slant).
    let at_it = dot(color, vec3<f32>(0.2126, 0.7152, 0.0722));
    if (!is_sky_body()) {
        color = aerial_apply(color, in.world_position);
    }
    // Underwater extinction AFTER aerial haze: above water the aerial term is
    // the atmosphere, below it the water column is what attenuates, and the two
    // are mutually exclusive in practice (aerial sigma is a surface-air value).
    // `false`: everything that reaches the shared tail - terrain, seabed,
    // props, vegetation - is geometry seen THROUGH the water column when it
    // sits below sea level, not the interface itself.
    color = underwater_apply(color, in.world_position, false);
    // What the near shade may dim of it (near_shade.wgsl): the light from everywhere and the strongest lamp's,
    // less what the haze and the water between add of their own.
    if (!is_sky_body() && !screen_emitter && at_it > 0.0) {
        let own = underwater_apply(aerial_apply(vec3<f32>(0.0), in.world_position), in.world_position, false);
        let shown = max(dot(color, vec3<f32>(0.2126, 0.7152, 0.0722)), 1.0e-9);
        let here = clamp(1.0 - dot(own, vec3<f32>(0.2126, 0.7152, 0.0722)) / shown, 0.0, 1.0) / at_it;
        // Flesh carries light in from the lit skin beside: a shade 3 mm wide keeps 31% of it, 6 mm 18%, 10 mm 11%
        // (worked out from skin's own numbers in surface_finishes.ron). Without it closed lips stood over a black gap.
        // The pass takes the hairs beside a hair for a wall. They let light by between them and through them, the more the
        // lighter they are, and a hair deep in its lock is already darker (90, type 26): taken whole, fair hair in the Sun
        // was dark and striped.
        let hair_kept = 0.4 * (1.0 - sqrt(clamp(dot(base, vec3<f32>(0.2126, 0.7152, 0.0722)), 0.0, 1.0)));
        let kept = select(select(1.0, 0.8, g_spread.x > 0.0), hair_kept, g_strand_wide.x > 0.0);
        let parts = vec2<f32>(dot(ambient, vec3<f32>(0.2126, 0.7152, 0.0722)), most) * here * kept;
        let bytes = vec2<u32>(clamp(parts, vec2<f32>(0.0), vec2<f32>(1.0)) * 255.0 + 0.5);
        g_near = vec2<u32>(bytes.x | (bytes.y << 8u), min(most_is, 65535u));
    }

    // A colour chosen for the screen looks the same at any exposure, so it can say nothing about which
    // is right: the ship's zone colours, a glowing mark, a wall screen that follows the light round it
    // (not a mirror's glass, which shows light). The meter leaves such a surface out (frag_out).
    if (emissive_strength < 0.0 || (screen_emitter && !(material_type < 24.5 && material.params2.y > 0.5))) {
        g_mark = 3.0;
    } else if (!in_halls && sun_held() && (on_deck || 2.0 * sunlit > dot(color, vec3<f32>(0.2126, 0.7152, 0.0722)))) {
        // Sunlight held back looks the same at every exposure too, but what it was before is known, and
        // the meter puts it back.
        g_mark = 5.0;
    }
    // Light, not a screen colour: the one tone curve is the present pass's (07-tone-curve.wgsl).
    return vec4<f32>(light_seen(color), out_alpha);
}
