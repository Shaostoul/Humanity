// SMOKE WITH A BODY, AND STARS IN IT (2026-12-26, docs/design/visual-effects.md, "Smoke with a body"; src/renderer/smoke.rs, which says
// where it is). Dense and nearly black inside, lit at its edges, curling, shading itself.
//
// HOW. The smoke is up to 96 soft puffs that a moving point left behind (engine side). Every frame, in a box laid round them:
//   1. cs_thick: how thick it is in each cell. The puffs together, looked up through a flow that turns in on itself (curl noise:
//      Bridson, Hourihan and Nordenstam 2007, "Curl-Noise for Procedural Fluid Flow"), so that they roll up, with billows cut out of
//      them. The flow and the billows stand still in the air, so the smoke does not slide through its own pattern as it streams off.
//   2. cs_light: how much of the strongest light and of the nearest lamp reaches each cell through the smoke, and how open it lies to
//      all sides. Edges lie open; the inside does not, and stays dark.
//   3. fs_smoke: along each ray through the box, front to back, with finer billows eating the edges. A ray for every second pixel each
//      way; half_up.wgsl brings them up to the picture's size, and keeps the edges of what stands in the smoke or before it.
//   4. vs_star: tiny lights that belong to the puffs, each as hidden as the smoke before it is thick.
// THE WAVE is a shell that grows (`wave_at_edge`): one number from 0 to 1 for any place, and src/renderer/smoke.rs has the same one.

/// The noise comes again after so many metres.
const PERIOD: f32 = 6.0;
const STEPS: i32 = 96;

struct Puff {
    at: vec3<f32>,
    r: f32,
    /// How thick, how much of its life is over, its own number 0 to 1, and how fast its stars go round it.
    thick: f32,
    age: f32,
    seed: f32,
    spin: f32,
}

struct Smoke {
    // Places are metres from the point that leaves the smoke.
    view_proj: mat4x4<f32>,
    eye: vec4<f32>,        // w: how near the picture begins
    right: vec4<f32>,      // half the picture's width at 1 m; w: its dots across
    up: vec4<f32>,         // w: its dots down
    ahead: vec4<f32>,      // w: seconds
    box_at: vec4<f32>,     // the box's lowest corner; w: how many puffs
    axis_x: vec4<f32>,     // its sides; w: how long each is
    axis_y: vec4<f32>,
    axis_z: vec4<f32>,
    air: vec4<f32>,        // how far that point has come through the air; w: what a metre of the middle hides
    color: vec4<f32>,      // what color it scatters; w: how much it curls
    edge: vec4<f32>,       // its edges' own light; w: how many stars
    star: vec4<f32>,       // w: how wide the widest is, m
    key_way: vec4<f32>,    // toward the strongest light; w: how far its light is thrown forward, 0 to 1
    key: vec4<f32>,        // its light; w: how surely who sees it is who it comes from
    lamp_at: vec4<f32>,    // w: how wide the lamp is, m
    lamp: vec4<f32>,       // its light at 1 m; w: how much of their view it may hide from them, at most
    around: vec4<f32>,     // the light from everywhere; w: how far round the eye it stays clear, m
    wave_at: vec4<f32>,    // where the wave began; w: how far it has come, m
    wave: vec4<f32>,       // how wide its edge fades ahead and behind, m; how strong; how many ripples follow
    wave_light: vec4<f32>, // the light behind it; w: how many times finer the smoke is than a body's (a whole number: its air goes round)
    behind_way: vec4<f32>, // toward the light from behind it and below, and that light
    behind: vec4<f32>,
    spun_x: vec4<f32>,     // how its air has turned: the three columns of what turns a place back
    spun_y: vec4<f32>,
    spun_z: vec4<f32>,
    low: vec4<f32>,        // up; w: how much it lies round the feet, 0 to 1
    own: vec4<f32>,        // A SHAPED SMOKE: 0 none, 1 a body, 2 a ball round a star; how far its billows bulge, m; how much of it is there; how many points
    form_at: vec4<f32>,    // the lowest corner of the body's cells; w: how long their cube's sides are, m. Of a hollow: its up
    form_air: vec4<f32>,   // how far its billows have drifted; w: how far its streams have run
    heart: vec4<f32>,      // the middle of the ball; w: how wide it is from there, m; of a body: how much further out than its skin it is
    inner: vec4<f32>,      // the light of the stars in it; w: how many times longer the ball is behind
    lamps_u: array<vec4<f32>, 2>, // how far along its stream each gathering of stars is, 0 to 1
    lamps: array<vec4<f32>, 8>,   // where it is; w: how bright beside the others
    door: vec4<f32>,       // of a hollow (own.x 3): the middle of its doorway; w: half how wide
    door_way: vec4<f32>,   // out of it toward the eye; w: half how high
    more: vec4<f32>,       // how far the light of its stars tells, m; how many steady stars; how bright its heart or its door; how thick what it leaves behind is
    tuned: vec4<f32>,      // how many times bigger its billows are
}

@group(0) @binding(0) var<uniform> s: Smoke;
@group(0) @binding(1) var<storage, read> puffs: array<Puff>;
@group(0) @binding(2) var noise: texture_3d<f32>;
@group(0) @binding(3) var again: sampler;
@group(0) @binding(4) var smooth_in: sampler;
/// How far outside the body each of its cells is: 0.5 on its skin, 0 at `FORM_DEEP` inside, 1 so far outside.
@group(0) @binding(5) var form: texture_3d<f32>;
/// Its streams' nodes, then the points of its skin: each a place (w: how much is there) and the way out.
@group(0) @binding(6) var<storage, read> spots: array<vec4<f32>>;
@group(1) @binding(0) var thick_out: texture_storage_3d<rgba16float, write>;
@group(1) @binding(1) var thick_in: texture_3d<f32>;
@group(1) @binding(2) var light_out: texture_storage_3d<rgba16float, write>;
@group(1) @binding(3) var light_in: texture_3d<f32>;
@group(1) @binding(4) var depth: texture_depth_2d;

// ---- The wave ----

/// 1 at the shell's edge, falling softly to 0 over its two widths.
fn wave_shell(off: f32) -> f32 {
    let x = select(-off / max(s.wave.y, 1.0e-3), off / max(s.wave.x, 1.0e-3), off > 0.0);
    let k = clamp(1.0 - x, 0.0, 1.0);
    return k * k * (3.0 - 2.0 * k);
}

/// How strongly the wave is at `p`, 0 to 1, with its softer ripples behind it.
fn wave_at_edge(p: vec3<f32>) -> f32 {
    if (s.wave.z <= 0.0) {
        return 0.0;
    }
    let off = distance(p, s.wave_at.xyz) - s.wave_at.w;
    var w = wave_shell(off);
    var soft = 0.35;
    for (var i = 1; i <= i32(s.wave.w); i = i + 1) {
        w = max(w, soft * wave_shell(off + f32(i) * 1.6 * (s.wave.x + s.wave.y * 0.5)));
        soft = soft * 0.45;
    }
    return w * step(0.001, s.wave_at.w);
}

/// How much of a place lies behind the wave, 0 to 1.
fn wave_passed(p: vec3<f32>) -> f32 {
    if (s.wave.z <= 0.0) {
        return 0.0;
    }
    let behind = s.wave_at.w - distance(p, s.wave_at.xyz);
    return smoothstep(0.0, max(s.wave.y, 1.0e-3), behind);
}

// ---- A shaped smoke: a body of it, or a ball of it round a star ----

/// LOCKSTEP: smoke.rs FORM_DEEP_M, STREAMS and NODES.
const FORM_DEEP: f32 = 0.16;
const STREAMS: u32 = 24u;
const NODES: u32 = 16u;
const STEADY: u32 = 12u;
/// How many times thicker than its trail it is a finger deep.
const DENSE: f32 = 6.0;

/// So many times finer, for how big its billows are to be: a whole number, or the noise would not fit together where it begins again.
fn finer_by(times: f32) -> f32 {
    return max(round(times / s.tuned.x), 1.0);
}

/// The noise its billows are made of: it drifts with the body, not with the air.
fn form_noise(p: vec3<f32>, finer: f32) -> vec4<f32> {
    let v = textureSampleLevel(noise, again, (p + s.form_air.xyz) * (finer_by(finer) / PERIOD), 0.0);
    return vec4<f32>(v.xyz * 2.0 - 1.0, v.w);
}

/// How far outside the doorway a place is, across it, metres (its corners are round), and how far before it.
fn from_door(p: vec3<f32>) -> vec2<f32> {
    let d = p - s.door.xyz;
    let side = normalize(cross(s.form_at.xyz, s.door_way.xyz));
    let q = abs(vec2<f32>(dot(d, side), dot(d, cross(s.door_way.xyz, side)))) - vec2<f32>(s.door.w, s.door_way.w) + 0.12;
    return vec2<f32>(length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - 0.12, dot(d, s.door_way.xyz));
}

/// How far outside the shape's great billows a place is, metres.
fn form_far(p0: vec3<f32>) -> f32 {
    let bulge = s.own.y;
    let p = p0 + (form_noise(p0, 2.0).xyz * 0.6 + form_noise(p0, 5.0).xyz * 0.35) * bulge;
    var far = FORM_DEEP;
    if (s.own.x > 2.5) {
        // A hollow: its smoke begins at the walls, and the light of the door holds it off all the way in, though it licks at that.
        far = s.heart.w - length(p - s.heart.xyz);
        let lumps = form_noise(p, 2.0).w * 0.68 + form_noise(p, 5.0).w * 0.32;
        far = far - bulge * (lumps * 1.6 - 0.45);
        let door = from_door(p0 + form_noise(p0, 5.0).xyz * 0.10);
        let held = 0.20 + 0.16 * max(door.y, 0.0) + 0.03 * sin(s.ahead.w * 0.9) - 0.42 * form_noise(p, 5.0).w;
        return max(far, held - door.x) + (1.0 - s.own.z) * FORM_DEEP;
    }
    if (s.own.x > 1.5) {
        var v = p - s.heart.xyz;
        let behind = max(dot(v, s.axis_x.xyz), 0.0);
        v = v - s.axis_x.xyz * (behind * (1.0 - 1.0 / s.inner.w));
        far = length(v) - s.heart.w;
    } else {
        let k = (p - s.form_at.xyz) / s.form_at.w;
        if (all(k > vec3<f32>(0.0)) && all(k < vec3<f32>(1.0))) {
            far = (textureSampleLevel(form, smooth_in, k, 0.0).r * 2.0 - 1.0) * FORM_DEEP - s.heart.w;
        }
    }
    let big = max(round(0.3 / bulge), 2.0);
    let lumps = form_noise(p, big).w * 0.68 + form_noise(p, big * 2.0 + 1.0).w * 0.32;
    far = far - bulge * (lumps * 1.6 - 0.45);
    if (s.own.x > 1.5) {
        // Its star keeps a little room clear.
        far = max(far, 0.075 - length(p0 - s.heart.xyz));
    }
    return far + (1.0 - s.own.z) * FORM_DEEP;
}

/// How thick it is so far outside or inside it.
fn form_thick(far: f32) -> f32 {
    return (1.0 - smoothstep(-0.014, 0.010, far)) * mix(1.6, DENSE, clamp(-far / 0.045, 0.0, 1.0));
}

// ---- 1. How thick ----

// Along its first side the cells lie closest where the smoke leaves its point, and further and further apart behind.
fn cell_place(cell: vec3<u32>, cells: vec3<u32>) -> vec3<f32> {
    var k = (vec3<f32>(cell) + 0.5) / vec3<f32>(cells);
    k.x = k.x * k.x;
    return s.box_at.xyz + s.axis_x.xyz * (k.x * s.axis_x.w) + s.axis_y.xyz * (k.y * s.axis_y.w) + s.axis_z.xyz * (k.z * s.axis_z.w);
}

fn in_box(p: vec3<f32>) -> vec3<f32> {
    let d = p - s.box_at.xyz;
    return vec3<f32>(dot(d, s.axis_x.xyz) / s.axis_x.w, dot(d, s.axis_y.xyz) / s.axis_y.w, dot(d, s.axis_z.xyz) / s.axis_z.w);
}

/// Where the cells of a place in the box are.
fn cell_at(k: vec3<f32>) -> vec3<f32> {
    let c = clamp(k, vec3<f32>(0.0), vec3<f32>(1.0));
    return vec3<f32>(sqrt(c.x), c.yz);
}

/// The flow (xyz, -1 to 1) and the billows (w, 0 to 1) at a place in the air, so many times finer than the noise is.
fn flow(p: vec3<f32>, finer: f32) -> vec4<f32> {
    let spun = mat3x3<f32>(s.spun_x.xyz, s.spun_y.xyz, s.spun_z.xyz);
    let v = textureSampleLevel(noise, again, (spun * p + s.air.xyz) * (finer * s.wave_light.w / PERIOD), 0.0);
    return vec4<f32>((v.xyz * 2.0 - 1.0) * spun, v.w);
}

/// `v` with so much taken from how far it goes up or down, where the smoke lies.
fn lower(v: vec3<f32>, much: f32) -> vec3<f32> {
    return v - s.low.xyz * (dot(v, s.low.xyz) * much * s.low.w);
}

@compute @workgroup_size(4, 4, 4)
fn cs_thick(@builtin(global_invocation_id) cell: vec3<u32>) {
    let cells = textureDimensions(thick_out);
    if (any(cell >= cells)) {
        return;
    }
    let p = cell_place(cell, cells);
    // The wave shoves what it meets outward: what is here now stood further in.
    let edge = wave_at_edge(p);
    let from_wave = p - s.wave_at.xyz;
    var q = p - from_wave / max(length(from_wave), 1.0e-3) * edge * s.wave.z * 0.35;
    // It turns in on itself: large turns, then small ones where the large ones took it. More so where the wave rolls it up.
    let small = 1.0 / s.wave_light.w;
    let curls = s.color.w * (1.0 + 1.5 * edge) * small;
    let slow = vec3<f32>(0.0, s.ahead.w * 0.05, 0.0);
    q = q + lower(flow(q + slow, 1.0).xyz, 0.8) * 0.42 * curls;
    q = q + lower(flow(q - slow, 3.0).xyz, 0.4) * 0.17 * curls;
    q = q + flow(q + slow, 8.0).xyz * 0.055 * curls;
    var empty = 1.0;
    for (var i = 0u; i < u32(s.box_at.w); i = i + 1u) {
        // Lying, each is half as high as it is wide.
        let d = lower(q - puffs[i].at, -1.0);
        let x = dot(d, d) / (puffs[i].r * puffs[i].r);
        if (x < 1.0) {
            let k = 1.0 - x;
            empty = empty * (1.0 - puffs[i].thick * k * k);
        }
    }
    let body = 1.0 - empty;
    let billows = flow(q, 2.0).w * 0.5 + flow(q, 5.0).w * 0.32 + flow(q, 11.0).w * 0.18;
    var here = clamp((body * 1.35 - (1.0 - billows) * 0.95) / 0.6, 0.0, 1.0) * smoothstep(0.0, 0.12, body);
    // Behind the wave it tears open, first where the billows are thin.
    let gone = wave_passed(p) * clamp(s.wave.z, 0.0, 1.0);
    here = clamp(here * (1.0 + edge * s.wave.z) - gone * (1.4 - billows * 0.6), 0.0, 1.5);
    // It is thin where its box ends: no wall of it is ever cut flat.
    let k = in_box(p);
    let inside = min(k, 1.0 - k) * vec3<f32>(s.axis_x.w, s.axis_y.w, s.axis_z.w);
    let whole = smoothstep(0.0, 0.3 * small, min(min(inside.x, inside.y), inside.z));
    here = here * whole;
    if (s.own.x > 0.0) {
        let far = form_far(p) + gone * 0.3 + (1.0 - whole) * 0.2;
        here = here * min(s.more.w, 1.0);
        textureStore(thick_out, cell, vec4<f32>(max(here, form_thick(far - 0.25 * s.own.y)), here, 0.0, far));
        return;
    }
    textureStore(thick_out, cell, vec4<f32>(here, body, gone, 0.0));
}

// ---- 2. What light gets there ----

fn thick_at(p: vec3<f32>) -> f32 {
    let k = in_box(p);
    if (any(k < vec3<f32>(0.0)) || any(k > vec3<f32>(1.0))) {
        return 0.0;
    }
    return textureSampleLevel(thick_in, smooth_in, cell_at(k), 0.0).r;
}

/// How much gets through from `p` along `way`, over so many metres in so many steps that grow.
fn gets_through(p: vec3<f32>, way: vec3<f32>, far: f32, steps: i32) -> f32 {
    var sum = 0.0;
    var before = 0.0;
    for (var i = 1; i <= steps; i = i + 1) {
        let k = f32(i) / f32(steps);
        let t = far * k * k;
        sum = sum + thick_at(p + way * 0.5 * (before + t)) * (t - before);
        before = t;
    }
    return exp(-sum * s.air.w);
}

@compute @workgroup_size(4, 4, 4)
fn cs_light(@builtin(global_invocation_id) cell: vec3<u32>) {
    let cells = textureDimensions(light_out);
    if (any(cell >= cells)) {
        return;
    }
    let p = cell_place(cell, cells);
    let key = gets_through(p, s.key_way.xyz, 2.2, 10);
    let to_lamp = s.lamp_at.xyz - p;
    let away = length(to_lamp);
    let lamp = gets_through(p, to_lamp / max(away, 1.0e-3), min(away, 2.2), 8);
    // The eight corners of a cube and its six sides.
    var open = 0.0;
    for (var i = 0; i < 14; i = i + 1) {
        var way = vec3<f32>(f32(i & 1), f32((i >> 1u) & 1), f32((i >> 2u) & 1)) * 2.0 - 1.0;
        if (i >= 8) {
            let n = i - 8;
            way = vec3<f32>(0.0);
            way[n / 2] = select(-1.0, 1.0, (n & 1) == 0);
        }
        open = open + gets_through(p, normalize(way), 0.7, 4);
    }
    if (s.own.x > 0.0) {
        // What its own stars send there. Light thrown about many times gets further than one straight look tells.
        var inner = 0.0;
        for (var i = 0; i < 8; i = i + 1) {
            let v = s.lamps[i].xyz - p;
            let off = length(v);
            if (s.lamps[i].w > 0.0 && off < s.more.x) {
                let near = 1.0 - off / s.more.x;
                // (In a hollow the others are far from most of its walls.)
                inner = inner + s.lamps[i].w * select(1.0, 16.0, s.own.x > 2.5 && i > 0) * pow(gets_through(p, v / max(off, 1.0e-3), off, 5), 0.4) * near * near / (off * off + 0.05);
            }
        }
        textureStore(light_out, cell, vec4<f32>(key, lamp, open / 14.0, inner));
        return;
    }
    textureStore(light_out, cell, vec4<f32>(key, lamp, open / 14.0, gets_through(p, s.behind_way.xyz, 1.6, 6)));
}

// ---- 3. What the eye sees ----

struct Over {
    @builtin(position) at: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

@vertex
fn vs_over(@builtin(vertex_index) i: u32) -> Over {
    let uv = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return Over(vec4<f32>(uv * 2.0 - 1.0, 0.0, 1.0), uv * 2.0 - 1.0);
}

/// Henyey and Greenstein 1941, with a little thrown back.
fn thrown(cos_a: f32, g: f32) -> f32 {
    let one = (1.0 - g * g) / pow(1.0 + g * g - 2.0 * g * cos_a, 1.5);
    let back = (1.0 - 0.09) / pow(1.0 + 0.09 + 0.6 * cos_a, 1.5);
    return (0.75 * one + 0.25 * back) / (4.0 * PI);
}
const PI: f32 = 3.14159265;

/// How thick it is at a place for the eye: finer billows eat its edges, and hardly its middle.
fn thick_fine(p: vec3<f32>) -> f32 {
    // Most of the box is clear air: one look tells.
    if (textureSampleLevel(thick_in, smooth_in, cell_at(in_box(p)), 0.0).r < 0.002) {
        return 0.0;
    }
    let fine = flow(p, 7.0);
    // Looked up a little askew, so that no layer of cells shows as a step.
    let d = textureSampleLevel(thick_in, smooth_in, cell_at(in_box(p + fine.xyz * (0.05 / s.wave_light.w))), 0.0).r;
    if (d < 0.004) {
        return 0.0;
    }
    let finer = flow(p + fine.xyz * (0.05 / s.wave_light.w), 16.0);
    let finest = flow(p + finer.xyz * (0.02 / s.wave_light.w), 37.0).w;
    let cut = (1.0 - fine.w * 0.5 - finer.w * 0.32 - finest * 0.18) * mix(0.95, 0.12, min(d * 1.3, 1.0));
    return clamp((d - cut) / (1.0 - cut), 0.0, 1.5);
}

// How much of the view behind it the smoke hides: from others what it does, and from the one whose own it is never more than `most`,
// its thin wisps as they are.
fn hides_from(hidden: f32, own: f32, most: f32) -> f32 {
    return mix(hidden, most * (1.0 - exp(-hidden / max(most, 1.0e-3))), own);
}

/// Its small billows at a place, 0 in a fold to 1 on top.
fn small_billows(p: vec3<f32>) -> f32 {
    let a = form_noise(p, 13.0);
    return a.w * 0.66 + form_noise(p + a.xyz * 0.012, 31.0).w * 0.34;
}

/// A shaped smoke for the eye, where the cells say `c`: how thick, and how much of a ridge it is there, 0 in a fold to 1 on top.
fn shaped_thick(p: vec3<f32>, c: vec4<f32>) -> vec2<f32> {
    let bulge = s.own.y;
    let lump = small_billows(p);
    var thick = form_thick(c.a - bulge * (lump * 1.1 - 0.35));
    if (c.g > 0.004) {
        // What it leaves behind, in its own air.
        let fine = flow(p, finer_by(7.0));
        let finer = flow(p + fine.xyz * 0.05, finer_by(16.0));
        let d = textureSampleLevel(thick_in, smooth_in, cell_at(in_box(p + fine.xyz * 0.05)), 0.0).g;
        let cut = (1.0 - fine.w * 0.58 - finer.w * 0.42) * mix(0.95, 0.12, min(d * 1.3, 1.0));
        thick = max(thick, clamp((d - cut) / (1.0 - cut), 0.0, 1.5));
    }
    return vec2<f32>(thick, lump);
}

/// The light a place of a shaped smoke throws to the eye, before its color: only what faces a light has any, and the folds are black.
fn shaped_light(p: vec3<f32>, way: vec3<f32>, phase: f32, c: vec4<f32>, lump: f32) -> vec3<f32> {
    let gets = textureSampleLevel(light_in, smooth_in, cell_at(in_box(p)), 0.0);
    // Toward its own stars, the nearest first.
    var to_stars = vec3<f32>(1.0e-5);
    for (var i = 0; i < 8; i = i + 1) {
        let v = s.lamps[i].xyz - p;
        let d2 = max(dot(v, v), 0.004);
        to_stars = to_stars + v * (s.lamps[i].w / (d2 * sqrt(d2)));
    }
    let to_lamp = s.lamp_at.xyz - p;
    let toward = normalize(mix(normalize(to_lamp), s.key_way.xyz, step(0.001, s.key.g)));
    let step_m = 0.045;
    let stars_face = clamp(0.5 + 0.5 * (textureSampleLevel(thick_in, smooth_in, cell_at(in_box(p + normalize(to_stars) * step_m)), 0.0).a - c.a) / step_m, 0.0, 1.0);
    let light_face = clamp(0.5 + 0.5 * (textureSampleLevel(thick_in, smooth_in, cell_at(in_box(p + toward * step_m)), 0.0).a - c.a) / step_m, 0.0, 1.0);
    let ridge = mix(0.035, 1.5, smoothstep(0.34, 0.80, lump));
    // All its stars together are a soft light from above and a little from the eye's side: that shows its relief, great billows and small.
    let above = normalize(normalize(to_stars) * 0.45 + s.low.xyz * 0.75 - way * 0.40);
    let great = clamp(0.35 + 0.65 * (textureSampleLevel(thick_in, smooth_in, cell_at(in_box(p + above * step_m)), 0.0).a - c.a) / step_m, 0.0, 1.0);
    let small = clamp(0.40 + 3.2 * (lump - small_billows(p + above * 0.016)), 0.0, 1.0);
    let relief = great * small;
    let away2 = max(dot(to_lamp, to_lamp), s.lamp_at.w * s.lamp_at.w);
    var lit = s.key.rgb * ((gets.r + 0.3 * sqrt(gets.r)) * phase);
    lit = lit + s.lamp.rgb * ((gets.g + 0.3 * sqrt(gets.g)) * thrown(dot(to_lamp, way) / sqrt(away2), s.key_way.w * 0.6) / away2);
    lit = lit * (light_face * light_face * 1.6) + s.around.rgb * (gets.b * 0.32);
    lit = lit + s.wave_light.rgb * wave_passed(p) * gets.b * 0.32;
    // (The nearest billows do not burn out: twice the light is not twice as bright there.)
    let own_light = gets.a / (1.0 + gets.a * select(0.10, 0.0, s.own.x > 2.5));
    lit = lit + s.inner.rgb * (own_light * 0.02 * (0.05 + 1.6 * stars_face * stars_face));
    lit = lit * mix(0.45, 1.6, small) + s.inner.rgb * (0.11 * relief * (0.25 + 0.75 * gets.b));
    let rim = smoothstep(0.30, 0.9, gets.b);
    return lit * ridge * s.color.rgb + s.edge.rgb * (rim * rim * ridge);
}

/// The thin lit line round a body in smoke: 1 where the ray only just touches it, 0 a finger's width off and well within it.
/// `thick_in.a` is how far a place is from the body, so the least of it along the ray says how near the ray came.
fn outline(way: vec3<f32>, t0: f32, t1: f32) -> f32 {
    var least = 1.0;
    var t = t0;
    for (var i = 0; i < 72; i = i + 1) {
        if (t >= t1 || least < -0.03) {
            break;
        }
        let off = textureSampleLevel(thick_in, smooth_in, cell_at(in_box(s.eye.xyz + way * t)), 0.0).a;
        least = min(least, off);
        t = t + clamp(abs(off) * 0.7, 0.012, 0.10);
    }
    let wide = max(0.005, 0.0016 * t);
    let from_it = (least - 0.004) / wide;
    return exp(-from_it * from_it);
}

@fragment
fn fs_smoke(in: Over) -> @location(0) vec4<f32> {
    // Where in the picture it is, from its upper left corner; and the pixel whose depth it goes by. LOCKSTEP: half_up.wgsl `stands`.
    let size = vec2<f32>(s.right.w, s.up.w);
    let part = in.at.xy / ceil(size * 0.5);
    let goes_by = clamp(vec2<i32>(part * size + 0.25), vec2<i32>(0), vec2<i32>(size) - 1);
    let ray = s.ahead.xyz + s.right.xyz * (part.x * 2.0 - 1.0) + s.up.xyz * (1.0 - part.y * 2.0);
    let long = length(ray);
    let way = ray / long;
    // Where the ray is in the box, and before what stands there.
    let start = in_box(s.eye.xyz);
    let slope = vec3<f32>(dot(way, s.axis_x.xyz) / s.axis_x.w, dot(way, s.axis_y.xyz) / s.axis_y.w, dot(way, s.axis_z.xyz) / s.axis_z.w);
    let safe = select(slope, vec3<f32>(1.0e-6), abs(slope) < vec3<f32>(1.0e-6));
    let a = (vec3<f32>(0.0) - start) / safe;
    let b = (vec3<f32>(1.0) - start) / safe;
    let near = min(a, b);
    let off = max(a, b);
    let t0 = max(max(max(near.x, near.y), near.z), 0.02);
    var t1 = min(min(off.x, off.y), off.z);
    let stands = textureLoad(depth, goes_by, 0);
    if (stands > 0.0 && s.own.x < 2.5) {
        t1 = min(t1, s.eye.w / stands * long);
    }
    // The doorway of a hollow: nothing is behind it.
    var door_light = vec3<f32>(0.0);
    if (s.own.x > 2.5) {
        let toward = -dot(way, s.door_way.xyz);
        let t = dot(s.eye.xyz - s.door.xyz, s.door_way.xyz) / max(toward, 1.0e-4);
        if (toward > 0.0 && t < t1) {
            let at = s.eye.xyz + way * t;
            let wind = form_noise(at + s.door_way.xyz * (s.ahead.w * 0.12), 9.0);
            let off_it = from_door(at + wind.xyz * 0.02).x;
            t1 = select(t1, t, off_it < 0.0);
            let within = 1.0 - smoothstep(-0.05, 0.02, off_it);
            door_light = vec3<f32>(1.0, 0.98, 1.06) * (s.more.z * 0.10 * s.own.z) * (within * (0.45 + 1.6 * wind.w * wind.w) + 0.16 * exp(-max(off_it, 0.0) * 7.0));
        }
    }
    if (t1 <= t0) {
        discard;
    }
    let dt = (t1 - t0) / f32(STEPS);
    let shift = fract(52.9829189 * fract(dot(in.at.xy, vec2<f32>(0.06711056, 0.00583715))));
    let phase = thrown(dot(s.key_way.xyz, way), s.key_way.w);
    // Red and blue go further through it than green: a light behind its edge shines violet.
    let hides = vec3<f32>(0.80, 1.18, 0.62) * s.air.w;
    var light = vec3<f32>(0.0);
    var left = vec3<f32>(1.0);
    if (s.own.x > 0.0) {
        // Long steps where there is nothing, short ones along its billows.
        var t = t0 + shift * 0.02;
        for (var i = 0; i < 170; i = i + 1) {
            if (t >= t1 || left.b < 0.006) {
                break;
            }
            let p = s.eye.xyz + way * t;
            let c = textureSampleLevel(thick_in, smooth_in, cell_at(in_box(p)), 0.0);
            let off = c.a - 0.8 * s.own.y - 0.01;
            if (c.g < 0.002 && off > 0.0) {
                t = t + clamp(off * 0.75, 0.012, 0.06);
                continue;
            }
            let goes = min(select(0.022, 0.008 + 0.0012 * t, off < 0.0), t1 - t);
            let d = shaped_thick(p, c) * vec2<f32>(smoothstep(0.4 * s.around.w, s.around.w, t), 1.0);
            if (d.x > 0.001) {
                let sends = shaped_light(p, way, phase, c, d.y) * d.x * s.air.w;
                let through = exp(-hides * d.x * goes);
                light = light + left * sends * (1.0 - through) / max(hides * d.x, vec3<f32>(1.0e-4));
                left = left * through;
            }
            t = t + goes;
        }
        if (s.own.x > 2.5) {
            return vec4<f32>(light + left * door_light, 1.0);
        }
        let hidden = 1.0 - dot(left, vec3<f32>(0.3, 0.4, 0.3));
        let shown = hides_from(hidden, s.key.w, s.lamp.w);
        // Its outline, so that a person is seen at a glance in the dark: through the smoke before it, softer where that is thick.
        var line = 0.0;
        if (s.own.x < 1.5) {
            line = outline(way, t0, t1) * s.own.z;
        }
        return vec4<f32>(light * (shown / max(hidden, 1.0e-4)) + (s.edge.rgb * 5.5 + 0.05) * line, shown);
    }
    for (var i = 0; i < STEPS; i = i + 1) {
        let t = t0 + (f32(i) + shift) * dt;
        let p = s.eye.xyz + way * t;
        let d = thick_fine(p) * smoothstep(0.4 * s.around.w, s.around.w, t);
        if (d <= 0.0) {
            continue;
        }
        var gets = textureSampleLevel(light_in, smooth_in, cell_at(in_box(p)), 0.0);
        // The cells are too coarse for the shade of one small billow on the next: that is looked up a hand's breadth toward the light.
        let lamp_way = normalize(s.lamp_at.xyz - p);
        let toward = normalize(mix(lamp_way, s.key_way.xyz, step(0.001, s.key.g)));
        let q = p + toward * (0.07 / s.wave_light.w);
        let shade = exp(-thick_fine(q) * s.air.w * (0.16 / s.wave_light.w));
        gets = vec4<f32>(gets.rg * shade * 1.35, gets.b * mix(0.55, 1.0, shade), gets.a);
        // Light that was thrown about several times gets deeper and comes from everywhere (Wrenninge, Kulla and Lundqvist 2013,
        // "Oz: The Great and Volumetric").
        var lit = s.key.rgb * (gets.r * phase + 0.35 * sqrt(gets.r) * mix(phase, 1.0 / (4.0 * PI), 0.6));
        let to_lamp = s.lamp_at.xyz - p;
        let away2 = max(dot(to_lamp, to_lamp), s.lamp_at.w * s.lamp_at.w);
        lit = lit + s.lamp.rgb * ((gets.g + 0.35 * sqrt(gets.g)) * thrown(dot(to_lamp, way) / sqrt(away2), s.key_way.w * 0.6) / away2);
        lit = lit + s.behind.rgb * ((gets.a + 0.35 * sqrt(gets.a)) * thrown(dot(s.behind_way.xyz, way), 0.35));
        lit = lit + (s.around.rgb + s.wave_light.rgb * wave_passed(p)) * (gets.b * 0.25 / PI * 4.0);
        // Its edges' own light: only where it lies open to most sides.
        let rim = smoothstep(0.35, 0.95, gets.b);
        let sends = (lit * s.color.rgb + s.edge.rgb * rim * rim) * d * s.air.w;
        let through = exp(-hides * d * dt);
        light = light + left * sends * (1.0 - through) / max(hides * d, vec3<f32>(1.0e-4));
        left = left * through;
        if (left.b < 0.006) {
            break;
        }
    }
    let hidden = 1.0 - dot(left, vec3<f32>(0.3, 0.4, 0.3));
    let shown = hides_from(hidden, s.key.w, s.lamp.w);
    return vec4<f32>(light * (shown / max(hidden, 1.0e-4)), shown);
}

// ---- 4. The stars ----

struct Star {
    @builtin(position) at: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) sends: vec3<f32>,
    @location(2) away: f32,
    /// How much of a cross of fine rays it has.
    @location(3) spikes: f32,
}

fn chance(n: u32, k: u32) -> f32 {
    var h = n * 747796405u + k * 2891336453u + 1u;
    h = ((h >> ((h >> 28u) + 4u)) ^ h) * 277803737u;
    h = (h >> 22u) ^ h;
    return f32(h >> 8u) / 16777216.0;
}

/// A place on a stream so far along it, 0 to 1 (w: how much is there), and the way out of the smoke (Catmull and Rom's curve).
fn on_stream(which: u32, along: f32) -> array<vec4<f32>, 2> {
    let x = clamp(along, 0.0, 1.0) * f32(NODES - 1u);
    let i = min(u32(x), NODES - 2u);
    let f = x - f32(i);
    let at = which * NODES * 2u;
    let a = spots[at + 2u * max(i, 1u) - 2u];
    let b = spots[at + 2u * i];
    let c = spots[at + 2u * i + 2u];
    let d = spots[at + 2u * min(i + 2u, NODES - 1u)];
    let p = 0.5 * ((2.0 * b) + (c - a) * f + (2.0 * a - 5.0 * b + 4.0 * c - d) * (f * f) + (3.0 * b - a - 3.0 * c + d) * (f * f * f));
    return array<vec4<f32>, 2>(vec4<f32>(p.xyz, min(b.w, c.w)), mix(spots[at + 2u * i + 1u], spots[at + 2u * i + 3u], f));
}

struct Placed {
    at: vec3<f32>,
    /// How much of its light is there.
    shows: f32,
}

/// A star of a shaped smoke: nine of twenty trace its outline, seven run in its streams.
fn shaped_star(star: u32) -> Placed {
    let shake = vec3<f32>(chance(star, 24u), chance(star, 25u), chance(star, 26u)) * 2.0 - 1.0;
    let time = s.ahead.w;
    if (star % 20u < 9u) {
        // It comes, drifts a hand's breadth along the skin, and goes; then it is another one somewhere else.
        let lives = 0.09 + 0.09 * chance(star, 21u);
        let turn = time * lives + chance(star, 22u);
        let age = fract(turn);
        let n = star * 31u + u32(turn) * 7919u;
        let k = (STREAMS * NODES + STEADY) * 2u + 2u * min(u32(chance(n, 27u) * s.own.w), u32(s.own.w) - 1u);
        let at = spots[k];
        let out = spots[k + 1u].xyz;
        let along = normalize(s.low.xyz - out * dot(s.low.xyz, out) + shake * 0.35);
        let p = at.xyz + out * s.own.y * (0.55 + 0.75 * chance(n, 28u)) + along * ((age - 0.5) * 0.16) + shake * 0.012;
        // Seen from the side it is on the outline; what faces the eye has only a few faint ones.
        let edge = select(1.0 - abs(dot(out, normalize(s.eye.xyz - p))), 0.8, s.own.x > 2.5);
        return Placed(p, at.w * (0.07 + 1.1 * edge * edge * edge) * sin(PI * age));
    }
    let which = star % STREAMS;
    var along = fract(chance(star, 21u) + s.form_air.w * (0.85 + 0.3 * chance(star, 22u)));
    if (which < 8u && chance(star, 23u) < 0.4) {
        // Gathered: these are the light it throws on the walls.
        along = s.lamps_u[which / 4u][which % 4u] + (chance(star, 21u) + chance(star, 22u) - 1.0) * 0.09;
    }
    let on = on_stream(which, along);
    let wide = 0.010 + 0.035 * chance(star, 29u) * chance(star, 30u);
    let p = on[0].xyz + shake * wide + on[1].xyz * (0.012 * sin(time * 0.7 + 6.0 * along + 6.28 * chance(star, 32u)));
    let edge = 1.0 - abs(dot(normalize(on[1].xyz + vec3<f32>(1.0e-4)), normalize(s.eye.xyz - p)));
    return Placed(p, on[0].w * (0.35 + 0.65 * edge) * smoothstep(0.0, 0.1, along) * (1.0 - smoothstep(0.9, 1.0, along)));
}

@vertex
fn vs_star(@builtin(vertex_index) corner: u32, @builtin(instance_index) star: u32) -> Star {
    let many = max(u32(s.box_at.w), 1u);
    let puff = puffs[star % many];
    // It is the puff's own: the same one for as long as that lives.
    var n = u32(puff.seed * 16777216.0) + (star / many) * 7919u;
    // Somewhere in its puff, now and then just outside, and slowly round it.
    let up_to = chance(n, 1u) * 2.0 - 1.0;
    let turn = chance(n, 2u) * 2.0 * PI + puff.spin * puff.age;
    let flat_r = sqrt(1.0 - up_to * up_to);
    let out = pow(chance(n, 3u), 0.45) * puff.r * 1.02;
    var p = puff.at + lower(vec3<f32>(cos(turn) * flat_r, up_to, sin(turn) * flat_r), 0.5) * out;
    // The same large turns as the smoke's, the other way round: those say where what is here came from.
    p = p - lower(flow(p + vec3<f32>(0.0, s.ahead.w * 0.05, 0.0), 1.0).xyz, 0.8) * (0.42 * s.color.w / s.wave_light.w);
    // The wave throws them like sparks.
    let edge = wave_at_edge(p);
    let from_wave = p - s.wave_at.xyz;
    p = p + from_wave / max(length(from_wave), 1.0e-3) * (edge * (0.2 + 0.8 * chance(n, 6u)) + wave_passed(p) * chance(n, 7u) * 1.2) * s.wave.z;
    var life = smoothstep(0.0, 0.2, puff.age) * (1.0 - smoothstep(0.65, 1.0, puff.age));
    let is_heart = s.own.x > 1.5 && s.own.x < 2.5 && star == 0u;
    let steady = s.own.x > 0.0 && star >= 1u && star <= u32(s.more.y);
    if (s.own.x > 0.0 && star % 20u < 16u) {
        let one = shaped_star(star);
        p = one.at;
        life = one.shows * s.own.z * (1.0 - wave_passed(p));
        n = star * 13u + 5u;
    }
    if (is_heart) {
        p = s.heart.xyz;
        life = s.own.z;
    }
    let kept = (STREAMS * NODES + star - 1u) * 2u;
    if (steady) {
        p = spots[kept].xyz;
        life = s.own.z;
    }

    // How hidden it is.
    let to_eye = s.eye.xyz - p;
    let away = length(to_eye);
    let look = to_eye / max(away, 1.0e-3);
    var sum = 0.0;
    var before = 0.0;
    for (var i = 1; i <= 12; i = i + 1) {
        let k = f32(i) / 12.0;
        let t = min(away, 2.5) * k * k;
        sum = sum + thick_at(p + look * 0.5 * (before + t)) * (t - before);
        before = t;
    }
    let seen = max(exp(-sum * s.air.w * 0.8), select(select(0.0, 0.12, is_heart), 0.45, steady));
    // Each shimmers in its own time, once in two to six seconds, and never goes out: slower than anything that could harm.
    var shimmer = 0.68 + 0.32 * sin(s.ahead.w * 2.0 * PI * (0.17 + 0.33 * chance(n, 4u)) + 2.0 * PI * chance(n, 5u));
    // A few are bright, most are faint.
    var bright = 0.06 + pow(chance(n, 8u), 6.0);
    var times = 1.0;
    if (s.own.x > 0.0) {
        // As in a true sky: for every bright one there are ever so many fainter.
        bright = 0.035 / pow(1.0 - 0.99 * chance(n, 8u), 0.85);
        times = 0.8 + bright * 0.9;
    }
    if (steady) {
        bright = 2.6;
        times = 2.6 * spots[kept].w;
        shimmer = 1.0;
    }
    if (is_heart) {
        bright = 6.0;
        times = 7.0;
    }
    var out_star: Star;
    let q = vec2<f32>(f32(corner & 1u), f32(corner >> 1u)) * 2.0 - 1.0;
    let clip = s.view_proj * vec4<f32>(p, 1.0);
    // As wide as it is, but never under a dot and a half, and as much dimmer.
    let wide = s.star.w * (0.35 + 0.65 * min(bright, 1.0)) * times;
    let dots = wide * 0.5 * s.up.w / length(s.up.xyz) / max(clip.w, 1.0e-3);
    let shown = max(dots, 1.1);
    // The glow round it reaches five times as far.
    out_star.at = clip + vec4<f32>(q * shown * 5.0 * 2.0 / vec2<f32>(s.right.w, s.up.w) * clip.w, 0.0, 0.0);
    out_star.uv = q * 5.0;
    // Most have the file's color; some lean to gold, some to blue, as real ones do.
    let lean = chance(n, 9u);
    var tint = mix(vec3<f32>(1.0), select(vec3<f32>(0.55, 0.85, 1.45), vec3<f32>(1.45, 0.95, 0.45), lean > 0.82), smoothstep(0.55, 0.75, abs(lean - 0.5) * 2.0));
    if (s.own.x > 0.0) {
        // Every color a star has, from embers to blue ones, and now and then one that is violet.
        let u = chance(n, 9u);
        tint = mix(vec3<f32>(1.6, 0.48, 0.18), vec3<f32>(1.45, 0.92, 0.42), smoothstep(0.0, 0.16, u));
        tint = mix(tint, vec3<f32>(1.0), smoothstep(0.16, 0.34, u));
        tint = mix(tint, vec3<f32>(0.62, 0.88, 1.35), smoothstep(0.48, 0.68, u));
        tint = mix(tint, vec3<f32>(0.32, 0.55, 1.75), smoothstep(0.70, 0.90, u));
        tint = mix(tint, vec3<f32>(1.05, 0.40, 1.60), step(0.93, u));
    }
    if (steady) {
        tint = spots[kept + 1u].xyz;
    }
    out_star.spikes = select(0.0, 1.0, steady || is_heart);
    out_star.sends = s.star.rgb * tint
        * bright * shimmer * seen * life * smoothstep(0.5 * s.around.w, s.around.w, away) * clamp(dots * dots / (shown * shown), 0.12, 1.0);
    out_star.away = clip.w;
    if (star >= u32(s.edge.w) || clip.w < s.eye.w) {
        out_star.at = vec4<f32>(2.0, 2.0, 2.0, 1.0);
    }
    return out_star;
}

@fragment
fn fs_star(in: Star) -> @location(0) vec4<f32> {
    let stands = textureLoad(depth, vec2<i32>(in.at.xy), 0);
    if (stands > 0.0 && s.eye.w / stands < in.away && s.own.x < 2.5) {
        discard;
    }
    let r = length(in.uv);
    let core = exp(-r * r * 1.4);
    let glow = 0.035 * pow(clamp(1.0 - r / 5.0, 0.0, 1.0), 2.0);
    let q = abs(in.uv);
    let fades = clamp(1.0 - r / 5.0, 0.0, 1.0);
    let rays = 0.12 * in.spikes * fades * fades * (exp(-q.y * 5.0) + exp(-q.x * 5.0));
    // A big one has a glow that thins out like a true one's, not a disc.
    let halo = 0.05 * in.spikes * fades * fades / (0.25 + r * r);
    return vec4<f32>(in.sends * (core + glow * (1.0 - 0.8 * in.spikes) + halo + rays), 0.0);
}
