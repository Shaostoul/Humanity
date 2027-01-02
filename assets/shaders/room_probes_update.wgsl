// ── ROOM GI: THE PROBE UPDATE (docs/design/room-gi.md) ──
//
// Five compute entries in one pass, in this order (renderer::room_probes_gpu,
// `RoomGi::encode`):
//
//   cs_ambient          one workgroup per room: the room's AMBIENT COLOUR
//                       (room_probes::room_ambient) into the scratch's last
//                       row, every frame.
//                       And what each of the six faces of the first rooms
//                       sends back, 8 x 8 spots a face, into the tiles above
//                       that row (gi_face_at), which RoomGi::encode copies
//                       into the atlas: what a shiny thing sees of its room.
//   cs_ambient_resolve  copies that row into the atlas's last row, where the
//                       fragments read it (room_gi_ambient in 85-room-gi.wgsl).
//   cs_seed             one workgroup per probe of each room that came into
//                       the atlas this frame (probe streaming,
//                       room_probes::Residency): its tiles set to the room's
//                       ambient colour, so it starts exactly where the room
//                       already stood (room_probes::Twin::seed).
//   cs_trace, cs_resolve  one workgroup per probe being updated this frame
//                       (the camera's room every frame, the other resident
//                       rooms round-robin under a budget), below.
//
//   cs_trace    64 threads, one ray each. The ray set is a spherical Fibonacci
//               set turned by this update's random rotation, traced against
//               the ROOM'S OWN BOX analytically, and through the blocks of
//               what stands in it (room_blocks.wgsl). Each hit is shaded
//               as a Lambert surface lit by the room's own lights (the
//               fragment loop's attenuation exactly), the sun if the way to it
//               leaves through a glass lid, and the previous update's probes
//               for every bounce after the first. Then each thread folds the 64
//               rays into its irradiance texel and four depth texels, blends
//               them into the probe's previous values with hysteresis, and
//               writes the tile (with its octahedral border) to the SCRATCH
//               texture.
//   cs_resolve  copies each updated probe's two tiles from the scratch into
//               the atlas. Two passes because a probe's bounce reads its
//               NEIGHBOURS' previous values while they are being rewritten;
//               the atlas is read-only in the trace and write-only here.
//
// This file is compiled with 85-room-gi.wgsl in front of it (the structs, the
// octahedral map and gi_sample_room, shared with the megashader) and
// room_blocks.wgsl after that. The CPU twin
// is src/renderer/room_probes.rs (`Twin::update_probe`, `ray_radiance`),
// which is what the tests run. LOCKSTEP.

const GI_PI: f32 = 3.14159265;
const GI_RAYS: u32 = 64u;
const GI_DEPTH_SHARPNESS: f32 = 50.0;
const GI_DEPTH_MIN_COS: f32 = 0.9;
const GI_MAX_COUNT: f32 = 255.0;

// One scene light, the renderer's GpuLight packing (light::gpu_packed):
// pos_intensity = [pos, intensity], color_range = [rgb, range],
// spot = [aim or line end B, cos_outer (-1 point, -2 line)], cone_inner.x.
struct GiLight {
    pos_intensity: vec4<f32>,
    color_range: vec4<f32>,
    spot: vec4<f32>,
    cone_inner: vec4<f32>,
};

// room_probes::GiParamsGpu, 224 bytes.
struct GiParams {
    rot0: vec4<f32>,
    rot1: vec4<f32>,
    rot2: vec4<f32>,
    // xyz = toward the leading light (the Sun, or by night the Moon), w = its strength.
    sun_dir: vec4<f32>,
    // rgb = sun colour, w = 1 when the sky-view table was rendered this frame.
    sun_color: vec4<f32>,
    // xyz = local up for the sky table, w = the sky's lighting exposure.
    sky_up: vec4<f32>,
    // x = settled hysteresis, z = normal bias (unused here; the shared part
    // carries it as a constant), y and w unused.
    misc: vec4<f32>,
    // x = probes traced in this dispatch (gi_updates' first x entries; the
    // probes cs_seed seeds follow them), y = scratch irradiance tiles per row,
    // z = scratch depth tiles per row, w = first row of the scratch depth region.
    counts: vec4<u32>,
    // xyz = toward the Sun itself, w = 1 while the Moon leads.
    true_sun: vec4<f32>,
    // rgb = the Moon's light above the air, for the sky it lights.
    moonlight: vec4<f32>,
    // On a ring's deck the light outdoors: rgb from overhead, w = 1 there.
    outside_above: vec4<f32>,
    // rgb from the ground there; w = what a planet's ground sends back of its light.
    outside_below: vec4<f32>,
    // The blocks of what stands in the rooms (room_blocks.wgsl): xyz = their corner, w = 1 while there are any.
    blocks: vec4<f32>,
    // x = how near a room's own walls a block is taken for the wall, metres; y = how near a lamp for the lamp's own
    // body; z = this frame's number, for the rays' draws.
    things: vec4<f32>,
    // rgb = the lamps' even light in the halls under a ring's deck, for the glass and the doors down there.
    halls: vec4<f32>,
};

@group(0) @binding(0) var<uniform> gi_params: GiParams;
@group(0) @binding(1) var<storage, read> room_gi: GiRooms;
@group(0) @binding(2) var<storage, read> gi_lights: array<GiLight>;
// (global probe index, room index) per workgroup.
@group(0) @binding(3) var<storage, read> gi_updates: array<vec2<u32>>;
@group(0) @binding(4) var room_gi_atlas: texture_2d<f32>;
@group(0) @binding(5) var room_gi_samp: sampler;
@group(0) @binding(6) var gi_scratch_out: texture_storage_2d<rgba16float, write>;
@group(0) @binding(7) var gi_sky_tex: texture_2d<f32>;
@group(0) @binding(8) var gi_sky_samp: sampler;
// The windows and doorways (room_openings::pack_openings): a row per room by its own index, x = its
// first opening's row and y = how many; then two rows an opening, xyz = its corners, w = how much it
// passes and what is beyond it, the own index of another room, -1 the open air or -2 the halls under a ring's deck.
@group(0) @binding(12) var<storage, read> gi_openings: array<vec4<f32>>;
// cs_resolve's pair: the scratch read back, the atlas written.
@group(0) @binding(10) var gi_scratch_in: texture_2d<f32>;
@group(0) @binding(11) var gi_atlas_out: texture_storage_2d<rgba16float, write>;

var<workgroup> wg_dir: array<vec3<f32>, 64>;
var<workgroup> wg_rad: array<vec3<f32>, 64>;
var<workgroup> wg_dist: array<f32, 64>;
// 1 for a ray that gets anywhere: past where the walls of a closed thing round the probe would stand.
var<workgroup> wg_free: array<f32, 64>;
const GI_FREE_THING_M: f32 = 1.2;
const GI_FREE_WALL_M: f32 = 0.6;

// Ray i of the 64-ray spherical Fibonacci set (room_probes::fibonacci_ray).
fn gi_fibonacci_ray(i: u32) -> vec3<f32> {
    let phi = 2.0 * GI_PI * fract(f32(i) * 0.618034);
    let cos_t = 1.0 - (2.0 * f32(i) + 1.0) / f32(GI_RAYS);
    let sin_t = sqrt(max(1.0 - cos_t * cos_t, 0.0));
    return vec3<f32>(cos(phi) * sin_t, sin(phi) * sin_t, cos_t);
}

// Inward normal of face f (room_probes::face_normal): -x, +x, floor, lid, -z, +z.
fn gi_face_normal(f: u32) -> vec3<f32> {
    switch (f) {
        case 0u: { return vec3<f32>(1.0, 0.0, 0.0); }
        case 1u: { return vec3<f32>(-1.0, 0.0, 0.0); }
        case 2u: { return vec3<f32>(0.0, 1.0, 0.0); }
        case 3u: { return vec3<f32>(0.0, -1.0, 0.0); }
        case 4u: { return vec3<f32>(0.0, 0.0, 1.0); }
        default: { return vec3<f32>(0.0, 0.0, -1.0); }
    }
}

// Irradiance the room's own lights deliver at h facing n: the fragment loop
// in 80-fragment-shared.wgsl without the BRDF (room_probes::light_irradiance).
fn gi_lights_irradiance(ri: u32, h: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    return gi_lights_run(room_gi.rooms[ri].lights.x, room_gi.rooms[ri].lights.y, h, n);
}

// How many of the LAST lights of a room's run the fragment loop does not light
// (a neighbour's lamps, 2026-11-14): bits 8 and up of the room's flags
// (room_probes::ROOM_UNLIT_SHIFT). cs_ambient adds their first arrival.
const GI_UNLIT_SHIFT: u32 = 8u;

// The same for `count` lights of the list from `first` (a room's run, or the
// unlit part at its end).
fn gi_lights_run(first: u32, count: u32, h: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    var e = vec3<f32>(0.0);
    for (var k = 0u; k < count; k = k + 1u) {
        e = e + gi_one_light(first + k, h, n).e;
    }
    return e;
}

// What one light of the list gives h, and the place on it the light comes from.
struct GiLit {
    e: vec3<f32>,
    at: vec3<f32>,
};
fn gi_one_light(k: u32, h: vec3<f32>, n: vec3<f32>) -> GiLit {
    var lit: GiLit;
    {
        let l = gi_lights[k];
        var pos = l.pos_intensity.xyz;
        let sent = l.spot.w;
        if (sent < -1.5) {
            let ab = l.spot.xyz - pos;
            let t = clamp(dot(h - pos, ab) / max(dot(ab, ab), 1.0e-6), 0.0, 1.0);
            pos = pos + ab * t;
        }
        lit.at = pos;
        let to_light = pos - h;
        let dist = length(to_light);
        let radius = l.color_range.w;
        if (dist >= radius) {
            return lit;
        }
        let ldir = to_light / max(dist, 0.001);
        let x = dist / max(radius, 0.001);
        let left = 1.0 - x * x * x * x;
        var att = l.pos_intensity.w / (1.0 + dist * dist) * left * left;
        if (sent > -1.0) {
            let cos_angle = dot(normalize(l.spot.xyz), -ldir);
            att = att * smoothstep(sent, min(l.cone_inner.x, 1.0), cos_angle);
        }
        if (att > 0.001) {
            lit.e = l.color_range.xyz * att * max(dot(n, ldir), 0.0);
        }
    }
    return lit;
}

// The same as gi_lights_irradiance where things stand in the way: ONE light is drawn, as often as its share of the
// light here, and asked about with one ray; what it gives is divided by that share, so the mean over many rays is the
// light of them all with every shadow in it. `luck` and `luck2` are this place's draws.
fn gi_lights_past_things(ri: u32, h: vec3<f32>, n: vec3<f32>, luck: f32, luck2: f32) -> vec3<f32> {
    let run = room_gi.rooms[ri].lights;
    var sum = 0.0;
    var left = luck;
    var drawn: GiLit;
    var weight = 0.0;
    for (var k = 0u; k < run.y; k = k + 1u) {
        let lit = gi_one_light(run.x + k, h, n);
        let w = dot(lit.e, vec3<f32>(0.2126, 0.7152, 0.0722));
        if (w <= 0.0) {
            continue;
        }
        sum = sum + w;
        let share = w / sum;
        if (left < share) {
            drawn = lit;
            weight = w;
            left = left / share;
        } else {
            left = (left - share) / (1.0 - share);
        }
    }
    if (weight <= 0.0) {
        return vec3<f32>(0.0);
    }
    let out = h + n * gi_params.things.x;
    let to = drawn.at - out;
    let far = length(to);
    if (gi_first_thing(out, to / max(far, 1.0e-4), far - gi_params.things.y, luck2).t >= 0.0) {
        return vec3<f32>(0.0);
    }
    return drawn.e * (sum / weight);
}

// ── WINDOWS AND DOORWAYS (renderer/room_openings.rs says why and how; LOCKSTEP) ──
const GI_OPENING_TOL: f32 = 0.005;

// The opening of room ri that holds h, a point of its walls: x = how much it passes (0 = there is
// none, the wall itself), y = what is beyond it.
fn gi_opening_at(ri: u32, h: vec3<f32>) -> vec2<f32> {
    let run = vec2<u32>(gi_openings[room_gi.rooms[ri].lights.w].xy);
    for (var k = 0u; k < run.y; k = k + 1u) {
        let lo = gi_openings[run.x + k * 2u];
        let hi = gi_openings[run.x + k * 2u + 1u];
        if (all(h >= lo.xyz - vec3<f32>(GI_OPENING_TOL)) && all(h <= hi.xyz + vec3<f32>(GI_OPENING_TOL))) {
            return vec2<f32>(lo.w, hi.w);
        }
    }
    return vec2<f32>(0.0, -1.0);
}

// How much of the sun reaches h (facing n): x = through a glass lid (room_probes::sun_path), y =
// through a window or an open door onto the open air (room_openings::sun_by_opening).
fn gi_sun_ways(ri: u32, h: vec3<f32>, n: vec3<f32>) -> vec2<f32> {
    let s = gi_params.sun_dir.xyz;
    let tr = room_gi.rooms[ri].bmax.w;
    let holes = gi_openings[room_gi.rooms[ri].lights.w].y;
    if ((tr <= 0.0 && holes < 0.5) || dot(n, s) <= 0.0) {
        return vec2<f32>(0.0);
    }
    let p = h + n * 1.0e-3;
    let hit = gi_trace_box(p, s, room_gi.rooms[ri].bmin.xyz, room_gi.rooms[ri].bmax.xyz);
    let face = u32(hit.y);
    if (face == 3u) {
        return vec2<f32>(tr, 0.0);
    }
    if (face == 2u) {
        return vec2<f32>(0.0);
    }
    let way = gi_opening_at(ri, p + s * hit.x);
    return vec2<f32>(0.0, select(0.0, way.x, way.y < -0.5 && way.y > -1.5));
}

// The light outdoors along d: a ring's deck's own two halves, or over a planet the sky's table above
// the horizon and the lit ground under it. In space none.
fn gi_outside(d: vec3<f32>) -> vec3<f32> {
    if (gi_params.outside_above.w > 0.5) {
        return select(gi_params.outside_below.rgb, gi_params.outside_above.rgb, d.y > 0.0);
    }
    if (gi_params.sun_color.w < 0.5) {
        return vec3<f32>(0.0);
    }
    let up = gi_params.sky_up.xyz;
    if (dot(d, up) > 0.0) {
        return gi_sky(d);
    }
    // The ground's light: the sun on it, and the sky, read halfway up and side on to the sun.
    let sun = gi_params.sun_dir;
    var side = cross(up, sun.xyz);
    if (dot(side, side) < 1.0e-6) {
        side = cross(up, vec3<f32>(0.0, 0.0, 1.0)) + cross(up, vec3<f32>(1.0, 0.0, 0.0));
    }
    let e = gi_params.sun_color.rgb * sun.w * max(dot(up, sun.xyz), 0.0) / GI_PI + gi_sky(normalize(up + normalize(side)));
    return gi_params.outside_below.w * e;
}

// What is beyond an opening, along d: the open air, the halls under the deck (lit from above, and less off their floors:
// LOCKSTEP with lit_round and HALL_UNDER in 80-fragment-shared.wgsl), or another room's own colour (the mean light
// leaving its walls is the mean arriving), last frame's as every bounce is.
const GI_HALL_UNDER: f32 = 0.3;
fn gi_beyond(what: f32, d: vec3<f32>) -> vec3<f32> {
    if (what < -1.5) {
        return gi_params.halls.rgb * mix(GI_HALL_UNDER, 1.0, 0.5 + 0.5 * d.y);
    }
    if (what < -0.5) {
        return gi_outside(d);
    }
    let row = i32(textureDimensions(room_gi_atlas).y) - 1;
    return textureLoad(room_gi_atlas, vec2<i32>(i32(what + 0.5), row), 0).rgb;
}

// The sky's light along d from this frame's sky table, or 0 when there is none (no air near the
// camera, e.g. a station in orbit, whose lid looks out at space). LOCKSTEP with 08-sky-light.wgsl's
// sky_u, sky_v, sky_table and sky_at and with sky_view_lut.wgsl.
const GI_SKY_COLS: f32 = 200.0;
const GI_SKY_ROWS: f32 = 100.0;
const GI_SKY_PICTURE: vec2<f32> = vec2<f32>(456.0, 256.0);
const GI_MOON_ROW: f32 = 101.0;
fn gi_sky(d: vec3<f32>) -> vec3<f32> {
    if (gi_params.sun_color.w < 0.5) {
        return vec3<f32>(0.0);
    }
    if (gi_params.true_sun.w < 0.5) {
        return gi_sky_part(d, gi_params.sun_dir.xyz, 0.0) * gi_params.sky_up.w;
    }
    return gi_sky_part(d, gi_params.true_sun.xyz, 0.0) * gi_params.sky_up.w
        + gi_sky_part(d, gi_params.sun_dir.xyz, GI_MOON_ROW) * gi_params.moonlight.rgb;
}
// The sky as a light of 1 toward `light` makes it, from the picture's rows at `first_row`.
fn gi_sky_part(d: vec3<f32>, light: vec3<f32>, first_row: f32) -> vec3<f32> {
    let up = gi_params.sky_up.xyz;
    let l = asin(clamp(dot(d, up), -1.0, 1.0));
    let v = 0.5 + 0.5 * sign(l) * sqrt(abs(l) / (GI_PI * 0.5));
    let s = normalize(light);
    let sun_h = s - up * dot(s, up);
    let view_h = d - up * dot(d, up);
    var u = 0.5;
    if (length(sun_h) > 1.0e-4 && length(view_h) > 1.0e-4) {
        u = acos(clamp(dot(normalize(sun_h), normalize(view_h)), -1.0, 1.0)) / GI_PI;
    }
    let at = clamp(vec2<f32>(u * GI_SKY_COLS, v * GI_SKY_ROWS), vec2<f32>(0.5), vec2<f32>(GI_SKY_COLS - 0.5, GI_SKY_ROWS - 0.5));
    let root = textureSampleLevel(gi_sky_tex, gi_sky_samp, (at + vec2<f32>(0.0, first_row)) / GI_SKY_PICTURE, 0.0).rgb;
    return root * root * root * root;
}

// Where update slot `slot`'s tiles live in the scratch texture.
fn gi_scratch_irr(slot: u32) -> vec2<u32> {
    let per = gi_params.counts.y;
    return vec2<u32>(slot % per, slot / per) * GI_IRR_TILE;
}
fn gi_scratch_depth(slot: u32) -> vec2<u32> {
    let per = gi_params.counts.z;
    return vec2<u32>(slot % per, slot / per) * GI_DEPTH_TILE + vec2<u32>(0u, gi_params.counts.w);
}

// Write interior texel (x, y) of an n x n tile, and every border texel that
// mirrors it (room_probes::border_source, inverted): a texel on an edge is
// also shown across the octahedral seam, a corner texel at the opposite corner.
fn gi_write_tile_texel(origin: vec2<u32>, n: u32, x: u32, y: u32, v: vec4<f32>) {
    let o = vec2<i32>(origin);
    let xi = i32(x);
    let yi = i32(y);
    let ni = i32(n);
    textureStore(gi_scratch_out, o + vec2<i32>(xi + 1, yi + 1), v);
    if (y == 0u) { textureStore(gi_scratch_out, o + vec2<i32>(ni - xi, 0), v); }
    if (y == n - 1u) { textureStore(gi_scratch_out, o + vec2<i32>(ni - xi, ni + 1), v); }
    if (x == 0u) { textureStore(gi_scratch_out, o + vec2<i32>(0, ni - yi), v); }
    if (x == n - 1u) { textureStore(gi_scratch_out, o + vec2<i32>(ni + 1, ni - yi), v); }
    if (x == 0u && y == 0u) { textureStore(gi_scratch_out, o + vec2<i32>(ni + 1, ni + 1), v); }
    if (x == n - 1u && y == 0u) { textureStore(gi_scratch_out, o + vec2<i32>(0, ni + 1), v); }
    if (x == 0u && y == n - 1u) { textureStore(gi_scratch_out, o + vec2<i32>(ni + 1, 0), v); }
    if (x == n - 1u && y == n - 1u) { textureStore(gi_scratch_out, o + vec2<i32>(0, 0), v); }
}

@compute @workgroup_size(64)
fn cs_trace(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) li: u32) {
    let slot = wg.x;
    // Uniform per workgroup (slot and the count both are), so the barrier
    // below stays in uniform control flow.
    if (slot >= gi_params.counts.x) {
        return;
    }
    let entry = gi_updates[slot];
    let probe = entry.x;
    let ri = entry.y;
    let bmin = room_gi.rooms[ri].bmin.xyz;
    let bmax = room_gi.rooms[ri].bmax.xyz;
    let counts = room_gi.rooms[ri].counts;
    let local = probe - counts.w;
    let grid = vec3<u32>(local % counts.x, (local / counts.x) % counts.y, local / (counts.x * counts.y));
    let cell = (bmax - bmin) / vec3<f32>(counts.xyz);
    let ppos = bmin + (vec3<f32>(grid) + vec3<f32>(0.5)) * cell;

    // ── One ray per thread ──
    let rot = mat3x3<f32>(gi_params.rot0.xyz, gi_params.rot1.xyz, gi_params.rot2.xyz);
    // The rows were uploaded, so multiply as row-vector-times-matrix
    // (transpose of the column-major product) to get rot * v.
    let d = normalize(gi_fibonacci_ray(li) * rot);
    let hit = gi_trace_box(ppos, d, bmin, bmax);
    let face = u32(hit.y);
    // Something in the room may stand before the wall (room_blocks.wgsl). A block at the wall is the wall.
    let things = gi_params.blocks.w > 0.5;
    let frame = u32(gi_params.things.z);
    let ray = probe * GI_RAYS + li;
    let met = gi_first_thing(ppos, d, hit.x - gi_params.things.x, gi_draw(ray, frame, 1u));
    let thing = met.t >= 0.0;
    let t = select(hit.x, met.t, thing);
    let h = ppos + d * t;
    let nrm = select(gi_face_normal(face), met.n, thing);
    let refl = select(room_gi.rooms[ri].refl[face].rgb, met.refl, thing);
    var e = vec3<f32>(0.0);
    if (things) {
        e = gi_lights_past_things(ri, h, nrm, gi_draw(ray, frame, 2u), gi_draw(ray, frame, 3u));
    } else {
        e = gi_lights_irradiance(ri, h, nrm);
    }
    let ways = gi_sun_ways(ri, h, nrm);
    var sun = max(dot(nrm, gi_params.sun_dir.xyz), 0.0) * (ways.x + ways.y);
    if (sun > 0.0 && things) {
        let out = h + nrm * gi_params.things.x;
        let far = gi_trace_box(out, gi_params.sun_dir.xyz, bmin, bmax).x - gi_params.things.x;
        if (gi_first_thing(out, gi_params.sun_dir.xyz, far, gi_draw(ray, frame, 4u)).t >= 0.0) {
            sun = 0.0;
        }
    }
    e = e + gi_params.sun_color.rgb * gi_params.sun_dir.w * sun;
    var rad = refl / GI_PI * e + refl * gi_sample_room(ri, h, nrm);
    // A ray that meets a glass lid also brings back the sky through it.
    if (thing) {
        // Neither the lid nor a window.
    } else if (face == 3u) {
        rad = rad + room_gi.rooms[ri].bmax.w * gi_sky(d);
    } else if (face != 2u) {
        // One that meets a window or an open doorway brings back what is beyond it.
        let way = gi_opening_at(ri, h);
        if (way.x > 0.0) {
            rad = mix(rad, gi_beyond(way.y, d), way.x);
        }
    }
    wg_dir[li] = d;
    wg_rad[li] = rad;
    // The thing is somewhere in its block: taken to be near the far side, or it would keep the light off itself.
    wg_dist[li] = select(t, min(t + 0.8 * GI_BLOCK_M, hit.x), thing);
    wg_free[li] = select(0.0, 1.0, t > select(GI_FREE_WALL_M, GI_FREE_THING_M, thing));
    workgroupBarrier();

    // The probe's update count rides in the alpha of its irradiance texels.
    let io = gi_irr_origin(probe);
    let count = textureLoad(room_gi_atlas, vec2<i32>(io) + vec2<i32>(1, 1), 0).a;
    // Running mean for a fresh probe, then the settled hysteresis
    // (room_probes::blend_weight_h).
    let a = 1.0 - min(count / (count + 1.0), gi_params.misc.x);
    let next_count = min(count + 1.0, GI_MAX_COUNT);

    // ── Irradiance: this thread's texel of the 8 x 8 interior ──
    {
        let tx = li % 8u;
        let ty = li / 8u;
        let td = gi_oct_decode((vec2<f32>(f32(tx), f32(ty)) + vec2<f32>(0.5)) / GI_IRR_N * 2.0 - vec2<f32>(1.0));
        var acc = vec3<f32>(0.0);
        var ws = 0.0;
        for (var r = 0u; r < GI_RAYS; r = r + 1u) {
            let w = max(dot(td, wg_dir[r]), 0.0);
            acc = acc + wg_rad[r] * w;
            ws = ws + w;
        }
        let prev = textureLoad(room_gi_atlas, vec2<i32>(io) + vec2<i32>(i32(tx) + 1, i32(ty) + 1), 0).rgb;
        var est = prev;
        if (ws > 1.0e-6) {
            est = acc / ws;
        }
        let v = prev + (est - prev) * a;
        gi_write_tile_texel(gi_scratch_irr(slot), 8u, tx, ty, vec4<f32>(v, next_count));
    }

    // ── Depth moments: four texels of the 16 x 16 interior per thread ──
    let dg = gi_depth_origin(probe);
    for (var j = 0u; j < 4u; j = j + 1u) {
        let k = li + j * 64u;
        let tx = k % 16u;
        let ty = k / 16u;
        let td = gi_oct_decode((vec2<f32>(f32(tx), f32(ty)) + vec2<f32>(0.5)) / GI_DEPTH_N * 2.0 - vec2<f32>(1.0));
        var acc = vec2<f32>(0.0);
        var ws = 0.0;
        var free = 0.0;
        for (var r = 0u; r < GI_RAYS; r = r + 1u) {
            free = free + wg_free[r];
            let c = dot(td, wg_dir[r]);
            if (c < GI_DEPTH_MIN_COS) {
                continue;
            }
            let w = pow(c, GI_DEPTH_SHARPNESS);
            let dr = wg_dist[r];
            acc = acc + vec2<f32>(dr, dr * dr) * w;
            ws = ws + w;
        }
        let prev = textureLoad(room_gi_atlas, vec2<i32>(dg) + vec2<i32>(i32(tx) + 1, i32(ty) + 1), 0).xyz;
        // z: how shut in the probe is. Fewer than one ray in ten gets out of a cupboard it stands in, one in
        // three out of any place a person could look into.
        let shut = select(0.0, 1.0 - smoothstep(0.1, 0.3, free / f32(GI_RAYS)), things);
        var est = vec3<f32>(prev.xy, shut);
        if (ws > 1.0e-6) {
            est = vec3<f32>(acc / ws, shut);
        }
        let v = prev + (est - prev) * a;
        gi_write_tile_texel(gi_scratch_depth(slot), 16u, tx, ty, vec4<f32>(v, 0.0));
    }
}

// ── THE ROOM'S AMBIENT COLOUR (room_probes::room_ambient, its section
//    comment says why and how) ──
//
// LOCKSTEP with room_probes.rs: AMBIENT_GRID, AMBIENT_SKY_DIRS, SEED_COUNT,
// face_area, face_cell_point, sky_dir, ambient_closed_form
// (room_probes_gpu::tests checks the constants).
const GI_AMB_GRID: u32 = 8u;
const GI_AMB_CELLS: u32 = 64u;
const GI_AMB_SKY_DIRS: u32 = 64u;
const GI_SEED_COUNT: f32 = 8.0;

// Area of face f of the box (room_probes::face_area).
fn gi_face_area(bmin: vec3<f32>, bmax: vec3<f32>, f: u32) -> f32 {
    let s = bmax - bmin;
    if (f < 2u) {
        return s.y * s.z;
    }
    if (f < 4u) {
        return s.x * s.z;
    }
    return s.x * s.y;
}

// Centre of cell `cell` (x fastest) of face f's GI_AMB_GRID x GI_AMB_GRID grid
// (room_probes::face_cell_point).
fn gi_amb_cell_point(bmin: vec3<f32>, bmax: vec3<f32>, f: u32, cell: u32) -> vec3<f32> {
    let u = (f32(cell % GI_AMB_GRID) + 0.5) / f32(GI_AMB_GRID);
    let v = (f32(cell / GI_AMB_GRID) + 0.5) / f32(GI_AMB_GRID);
    let d = bmax - bmin;
    switch (f) {
        case 0u: { return vec3<f32>(bmin.x, bmin.y + d.y * u, bmin.z + d.z * v); }
        case 1u: { return vec3<f32>(bmax.x, bmin.y + d.y * u, bmin.z + d.z * v); }
        case 2u: { return vec3<f32>(bmin.x + d.x * u, bmin.y, bmin.z + d.z * v); }
        case 3u: { return vec3<f32>(bmin.x + d.x * u, bmax.y, bmin.z + d.z * v); }
        case 4u: { return vec3<f32>(bmin.x + d.x * u, bmin.y + d.y * v, bmin.z); }
        default: { return vec3<f32>(bmin.x + d.x * u, bmin.y + d.y * v, bmax.z); }
    }
}

// Sky direction i: the cosine-weighted Fibonacci spiral over the upper
// hemisphere, +y up (room_probes::sky_dir).
fn gi_amb_sky_dir(i: u32) -> vec3<f32> {
    let s2 = (f32(i) + 0.5) / f32(GI_AMB_SKY_DIRS);
    let s = sqrt(s2);
    let phi = 2.0 * GI_PI * fract(f32(i) * 0.618034);
    return vec3<f32>(cos(phi) * s, sqrt(max(1.0 - s2, 0.0)), sin(phi) * s);
}

// Howell's catalogue C-11: equal, directly opposed parallel rectangles a x b,
// c apart (room_probes::ff_parallel).
fn gi_ff_parallel(a: f32, b: f32, c: f32) -> f32 {
    let x = a / max(c, 1.0e-6);
    let y = b / max(c, 1.0e-6);
    let x2 = x * x;
    let y2 = y * y;
    let sx = sqrt(1.0 + x2);
    let sy = sqrt(1.0 + y2);
    let t = 0.5 * log((1.0 + x2) * (1.0 + y2) / (1.0 + x2 + y2)) + x * sy * atan(x / sy) + y * sx * atan(y / sx)
        - x * atan(x) - y * atan(y);
    return max(2.0 / (GI_PI * x * y) * t, 0.0);
}

// Howell's catalogue C-14: from a rectangle l x w to a perpendicular one l x h
// sharing its edge l (room_probes::ff_perpendicular).
fn gi_ff_perpendicular(l_in: f32, w: f32, h: f32) -> f32 {
    let l = max(l_in, 1.0e-6);
    let ww = w / l;
    let hh = h / l;
    let w2 = ww * ww;
    let h2 = hh * hh;
    let r = sqrt(w2 + h2);
    let atans = ww * atan(1.0 / ww) + hh * atan(1.0 / hh) - r * atan(1.0 / r);
    let logs = log((1.0 + w2) * (1.0 + h2) / (1.0 + w2 + h2))
        + w2 * log(w2 * (1.0 + w2 + h2) / ((1.0 + w2) * (w2 + h2)))
        + h2 * log(h2 * (1.0 + w2 + h2) / ((1.0 + h2) * (w2 + h2)));
    return max((atans + 0.25 * logs) / (GI_PI * ww), 0.0);
}

// The form factor from face i to face j of a box of `size`, before the row is
// held to sum to 1 (room_probes::box_form_factor).
fn gi_box_form_factor(size: vec3<f32>, i: u32, j: u32) -> f32 {
    let ki = i / 2u;
    let kj = j / 2u;
    if (i == j) {
        return 0.0;
    }
    if (ki == kj) {
        return gi_ff_parallel(size[(ki + 1u) % 3u], size[(ki + 2u) % 3u], size[ki]);
    }
    return gi_ff_perpendicular(size[3u - ki - kj], size[kj], size[ki]);
}

// The six faces' direct flux and the sky's mean radiance, summed by the
// workgroup: wg_amb[k * 64] for face k, wg_amb[6 * 64] for the sky, and
// wg_amb[7 * 64] the unlit lamps' first arrival over the counted faces,
// wg_amb[(8 + k) * 64] the light outdoors before wall k (-x, +x, -z, +z), by its cosine.
var<workgroup> wg_amb: array<vec3<f32>, 768>;

// Which of those a wall's face is (0 to 3), and back.
fn gi_wall_of(face: u32) -> u32 {
    return select(face, face - 2u, face > 3u);
}
fn gi_wall_face(wall: u32) -> u32 {
    return select(wall, wall + 2u, wall > 1u);
}
// The face an opening is on: the side of the box its rectangle lies in.
fn gi_opening_face(ri: u32, lo: vec3<f32>, hi: vec3<f32>) -> u32 {
    let mid = (room_gi.rooms[ri].bmin.xyz + room_gi.rooms[ri].bmax.xyz) * 0.5;
    if (hi.x - lo.x < hi.z - lo.z) {
        return select(0u, 1u, lo.x > mid.x);
    }
    return select(4u, 5u, lo.z > mid.z);
}

// Whether the room's lid is no surface a fragment can stand on: glass, or none at all.
fn gi_no_ceiling(ri: u32) -> bool {
    return room_gi.rooms[ri].bmax.w > 0.0 || (room_gi.rooms[ri].lights.z & GI_ROOM_OPEN) != 0u;
}

// THE ROOM'S AMBIENT COLOUR from the summed flux (room_probes::ambient_from_faces):
// the six-face radiosity solve, then the area-weighted mean over the opaque
// faces of the light arriving indirectly, as E / pi. Thread 0 only.
fn gi_ambient_from_faces(ri: u32, sky_mean: vec3<f32>) -> vec3<f32> {
    let bmin = room_gi.rooms[ri].bmin.xyz;
    let bmax = room_gi.rooms[ri].bmax.xyz;
    let size = bmax - bmin;
    let lid_t = room_gi.rooms[ri].bmax.w;
    var ff: array<array<f32, 6>, 6>;
    for (var i = 0u; i < 6u; i = i + 1u) {
        var sum = 0.0;
        for (var j = 0u; j < 6u; j = j + 1u) {
            ff[i][j] = gi_box_form_factor(size, i, j);
            sum = sum + ff[i][j];
        }
        if (sum > 0.0) {
            for (var j = 0u; j < 6u; j = j + 1u) {
                ff[i][j] = ff[i][j] / sum;
            }
        }
    }
    // The windows and doorways (room_openings::faces_with_openings): the light entering at each face
    // over the whole of it, and the share of it that is wall.
    var entering: array<vec3<f32>, 6>;
    var wall = array<f32, 6>(1.0, 1.0, 1.0, 1.0, 1.0, 1.0);
    let run = vec2<u32>(gi_openings[room_gi.rooms[ri].lights.w].xy);
    for (var k = 0u; k < run.y; k = k + 1u) {
        let lo = gi_openings[run.x + k * 2u];
        let hi = gi_openings[run.x + k * 2u + 1u];
        let f = gi_opening_face(ri, lo.xyz, hi.xyz);
        let s = hi.xyz - lo.xyz;
        let share = lo.w * s.y * (s.x + s.z) / max(gi_face_area(bmin, bmax, f), 1.0e-6);
        var light = wg_amb[(8u + gi_wall_of(f)) * 64u] / f32(GI_AMB_SKY_DIRS);
        if (hi.w > -0.5 || hi.w < -1.5) {
            // Level: over the half before a wall the halls' light is on average what comes from straight ahead.
            light = gi_beyond(hi.w, vec3<f32>(s.x, 0.0, s.z));
        }
        entering[f] = entering[f] + light * share * GI_PI;
        wall[f] = max(wall[f] - share, 0.0);
    }
    var m: array<array<vec3<f32>, 6>, 6>;
    var rhs: array<vec3<f32>, 6>;
    for (var i = 0u; i < 6u; i = i + 1u) {
        let rho = room_gi.rooms[ri].refl[i].rgb * wall[i];
        let area = max(gi_face_area(bmin, bmax, i), 1.0e-6);
        for (var j = 0u; j < 6u; j = j + 1u) {
            m[i][j] = select(vec3<f32>(0.0), vec3<f32>(1.0), i == j) - rho * ff[i][j];
        }
        var sky = vec3<f32>(0.0);
        if (i == 3u) {
            sky = sky_mean * GI_PI * lid_t;
        }
        rhs[i] = sky + entering[i] + rho * wg_amb[i * 64u] / area;
    }
    for (var k = 0u; k < 6u; k = k + 1u) {
        for (var i = k + 1u; i < 6u; i = i + 1u) {
            let q = m[i][k] / m[k][k];
            for (var j = k; j < 6u; j = j + 1u) {
                m[i][j] = m[i][j] - q * m[k][j];
            }
            rhs[i] = rhs[i] - q * rhs[k];
        }
    }
    var b: array<vec3<f32>, 6>;
    for (var ii = 0u; ii < 6u; ii = ii + 1u) {
        let i = 5u - ii;
        var s = rhs[i];
        for (var j = i + 1u; j < 6u; j = j + 1u) {
            s = s - m[i][j] * b[j];
        }
        b[i] = s / m[i][i];
    }
    var sum = vec3<f32>(0.0);
    var area = 0.0;
    for (var i = 0u; i < 6u; i = i + 1u) {
        if (i == 3u && gi_no_ceiling(ri)) {
            continue;
        }
        var incident = vec3<f32>(0.0);
        for (var j = 0u; j < 6u; j = j + 1u) {
            incident = incident + b[j] * ff[i][j];
        }
        let a = gi_face_area(bmin, bmax, i);
        sum = sum + incident * a;
        area = area + a;
    }
    if (area <= 1.0e-6) {
        return vec3<f32>(0.0);
    }
    return sum / (area * GI_PI);
}

// One workgroup per room (the dispatch is exactly the room count, so no bound
// test, and the barriers stay in uniform control flow): thread li takes cell
// li of each of the six faces and sky direction li, the workgroup sums them
// face by face, and thread 0 solves the six faces' radiosity and writes the
// room's colour into the scratch's last row at the room's own index. The
// direct light at a cell is exactly cs_trace's at a hit (the room's own
// lights, the sun through a glass lid). A room with UNLIT lamps (a neighbour's,
// the last of its run, their count in its flags) also takes their first
// arrival: their flux over every face but a glass lid, per unit of that area,
// as E / pi (room_probes::room_ambient_with_unlit).
@compute @workgroup_size(64)
fn cs_ambient(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) li: u32) {
    let ri = wg.x;
    let bmin = room_gi.rooms[ri].bmin.xyz;
    let bmax = room_gi.rooms[ri].bmax.xyz;
    let sun = gi_params.sun_dir.xyz;
    let sun_e = gi_params.sun_color.rgb * gi_params.sun_dir.w;
    let run = room_gi.rooms[ri].lights;
    let unlit = run.z >> GI_UNLIT_SHIFT;
    let glass = room_gi.rooms[ri].bmax.w > 0.0;
    let bare = gi_no_ceiling(ri);
    var first = vec3<f32>(0.0);
    // What this thread's spot of each face sends into the room, as radiance
    // (cs_trace's own sum at a hit, the bounce from the last frame's atlas),
    // for the rooms whose faces are kept.
    let kept = run.w < GI_FACE_ROOMS;
    var sent: array<vec3<f32>, 6>;
    for (var f = 0u; f < 6u; f = f + 1u) {
        let h = gi_amb_cell_point(bmin, bmax, f, li);
        let n = gi_face_normal(f);
        let cell_area = gi_face_area(bmin, bmax, f) / f32(GI_AMB_CELLS);
        var e = gi_lights_irradiance(ri, h, n);
        let ways = gi_sun_ways(ri, h, n);
        let sun_here = sun_e * max(dot(n, sun), 0.0);
        e = e + sun_here * ways.x;
        // The sun by the windows is followed in below, not asked for here: a small window's beam would
        // jump from cell to cell as the sun moves.
        wg_amb[f * 64u + li] = e * cell_area;
        if (kept) {
            sent[f] = room_gi.rooms[ri].refl[f].rgb * ((e + sun_here * ways.y) / GI_PI + gi_room_light(ri, h, n));
            if (f != 2u && f != 3u) {
                let way = gi_opening_at(ri, h);
                if (way.x > 0.0) {
                    sent[f] = mix(sent[f], gi_beyond(way.y, -n), way.x);
                }
            }
        }
        if (unlit > 0u && !(f == 3u && bare)) {
            first = first + gi_lights_run(run.x + run.y - unlit, unlit, h, n) * cell_area;
        }
    }
    var sky = vec3<f32>(0.0);
    if (glass) {
        sky = gi_sky(gi_amb_sky_dir(li));
    }
    wg_amb[384u + li] = sky;
    wg_amb[448u + li] = first;
    let holes = vec2<u32>(gi_openings[room_gi.rooms[ri].lights.w].xy);
    if (holes.y > 0u) {
        // Along direction li of each wall's outward half: the light outdoors there.
        let d = gi_amb_sky_dir(li);
        for (var w = 0u; w < 4u; w = w + 1u) {
            let out = -gi_face_normal(gi_wall_face(w));
            wg_amb[(8u + w) * 64u + li] = gi_outside(out * d.y + cross(vec3<f32>(0.0, 1.0, 0.0), out) * d.x + vec3<f32>(0.0, d.z, 0.0));
        }
        // Spot li of each opening onto the open air: the sun's beam followed in to the face it meets
        // (room_openings::sun_flux).
        for (var k = 0u; k < holes.y; k = k + 1u) {
            let lo = gi_openings[holes.x + k * 2u];
            let hi = gi_openings[holes.x + k * 2u + 1u];
            let inward = gi_face_normal(gi_opening_face(ri, lo.xyz, hi.xyz));
            let faces_it = -dot(inward, sun);
            if (hi.w > -0.5 || hi.w < -1.5 || faces_it <= 0.0) {
                continue;
            }
            let u = (f32(li % GI_AMB_GRID) + 0.5) / f32(GI_AMB_GRID);
            let v = (f32(li / GI_AMB_GRID) + 0.5) / f32(GI_AMB_GRID);
            let s = hi.xyz - lo.xyz;
            let at = lo.xyz + s * vec3<f32>(u, v, u) + inward * 1.0e-3;
            let hit = gi_trace_box(at, -sun, bmin, bmax);
            let f = u32(hit.y);
            wg_amb[f * 64u + li] = wg_amb[f * 64u + li] + sun_e * faces_it * s.y * (s.x + s.z) * lo.w / f32(GI_AMB_CELLS);
        }
    }
    // The four walls' rows are only written, and only read, for a room with openings.
    let rows = select(8u, 12u, holes.y > 0u);
    workgroupBarrier();
    for (var s = 32u; s > 0u; s = s >> 1u) {
        if (li < s) {
            for (var k = 0u; k < rows; k = k + 1u) {
                wg_amb[k * 64u + li] = wg_amb[k * 64u + li] + wg_amb[k * 64u + li + s];
            }
        }
        workgroupBarrier();
    }
    if (kept) {
        // A glass lid also shows the sky through it (its mean colour).
        sent[3] = sent[3] + room_gi.rooms[ri].bmax.w * wg_amb[384] / f32(GI_AMB_SKY_DIRS);
        let c = vec2<i32>(i32(li % GI_AMB_GRID), i32(li / GI_AMB_GRID));
        let last = i32(GI_AMB_GRID) - 1;
        // The spot itself, and out over the tile's border when it lies on an edge.
        let lo = vec2<i32>(select(c.x, -1, c.x == 0), select(c.y, -1, c.y == 0));
        let hi = vec2<i32>(select(c.x, last + 1, c.x == last), select(c.y, last + 1, c.y == last));
        for (var f = 0u; f < 6u; f = f + 1u) {
            let at = vec2<i32>(gi_face_at(run.w, f, textureDimensions(gi_scratch_out).y)) + vec2<i32>(1);
            for (var y = lo.y; y <= hi.y; y = y + 1) {
                for (var x = lo.x; x <= hi.x; x = x + 1) {
                    textureStore(gi_scratch_out, at + vec2<i32>(x, y), vec4<f32>(sent[f], 1.0));
                }
            }
        }
    }
    if (li == 0u) {
        var amb = gi_ambient_from_faces(ri, wg_amb[384] / f32(GI_AMB_SKY_DIRS));
        if (unlit > 0u) {
            var area = 0.0;
            for (var f = 0u; f < 6u; f = f + 1u) {
                if (!(f == 3u && bare)) {
                    area = area + gi_face_area(bmin, bmax, f);
                }
            }
            if (area > 1.0e-6) {
                amb = amb + wg_amb[448] / (area * GI_PI);
            }
        }
        let row = i32(textureDimensions(gi_scratch_out).y) - 1;
        textureStore(gi_scratch_out, vec2<i32>(i32(room_gi.rooms[ri].lights.w), row), vec4<f32>(amb, 1.0));
    }
}

// The scratch's ambient row into the atlas's (texel x = the room's index, for
// every room). Its own pass because the atlas is read in cs_ambient's bind
// group and can only be written in this one's.
@compute @workgroup_size(64)
fn cs_ambient_resolve(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x >= room_gi.header.info.x) {
        return;
    }
    let src = vec2<i32>(i32(id.x), i32(textureDimensions(gi_scratch_in).y) - 1);
    let dst = vec2<i32>(i32(id.x), i32(textureDimensions(gi_atlas_out).y) - 1);
    textureStore(gi_atlas_out, dst, textureLoad(gi_scratch_in, src, 0));
}

// Which interior texel tile texel (bx, by), border included, shows: itself
// inside, across the octahedral seam on the border (room_probes::border_source).
fn gi_border_source(n: u32, bx: u32, by: u32) -> vec2<u32> {
    let last = n + 1u;
    if (bx == 0u && by == 0u) { return vec2<u32>(n - 1u, n - 1u); }
    if (bx == last && by == 0u) { return vec2<u32>(0u, n - 1u); }
    if (bx == 0u && by == last) { return vec2<u32>(n - 1u, 0u); }
    if (bx == last && by == last) { return vec2<u32>(0u, 0u); }
    if (by == 0u) { return vec2<u32>(n - bx, 0u); }
    if (by == last) { return vec2<u32>(n - bx, n - 1u); }
    if (bx == 0u) { return vec2<u32>(0u, n - by); }
    if (bx == last) { return vec2<u32>(n - 1u, n - by); }
    return vec2<u32>(bx - 1u, by - 1u);
}

// SEED one probe of a room that came into the atlas this frame
// (room_probes::Twin::seed): every irradiance texel (border included) the
// room's ambient colour, with GI_SEED_COUNT as its update count, and every
// depth texel the exact distance to the room's box along its direction and
// its square (a box-only room's depth moments). The entry is gi_updates'
// (counts.x + workgroup)th: the traced probes come first in the list. The
// room's colour is read from the scratch's ambient row, written by cs_ambient
// earlier in this same pass, so the seed is this frame's colour exactly.
@compute @workgroup_size(64)
fn cs_seed(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) li: u32) {
    let entry = gi_updates[gi_params.counts.x + wg.x];
    let probe = entry.x;
    let ri = entry.y;
    let bmin = room_gi.rooms[ri].bmin.xyz;
    let bmax = room_gi.rooms[ri].bmax.xyz;
    let counts = room_gi.rooms[ri].counts;
    let local = probe - counts.w;
    let grid = vec3<u32>(local % counts.x, (local / counts.x) % counts.y, local / (counts.x * counts.y));
    let cell = (bmax - bmin) / vec3<f32>(counts.xyz);
    let ppos = bmin + (vec3<f32>(grid) + vec3<f32>(0.5)) * cell;
    let amb_at = vec2<i32>(i32(room_gi.rooms[ri].lights.w), i32(textureDimensions(gi_scratch_in).y) - 1);
    let amb = textureLoad(gi_scratch_in, amb_at, 0).rgb;
    let ai = vec2<i32>(gi_irr_origin(probe));
    let ad = vec2<i32>(gi_depth_origin(probe));
    let irr_texels = GI_IRR_TILE * GI_IRR_TILE;
    let total = irr_texels + GI_DEPTH_TILE * GI_DEPTH_TILE;
    for (var k = li; k < total; k = k + 64u) {
        if (k < irr_texels) {
            let c = vec2<i32>(i32(k % GI_IRR_TILE), i32(k / GI_IRR_TILE));
            textureStore(gi_atlas_out, ai + c, vec4<f32>(amb, GI_SEED_COUNT));
        } else {
            let kd = k - irr_texels;
            let b = vec2<u32>(kd % GI_DEPTH_TILE, kd / GI_DEPTH_TILE);
            let s = gi_border_source(16u, b.x, b.y);
            let td = gi_oct_decode((vec2<f32>(s) + vec2<f32>(0.5)) / GI_DEPTH_N * 2.0 - vec2<f32>(1.0));
            let t = gi_trace_box(ppos, td, bmin, bmax).x;
            textureStore(gi_atlas_out, ad + vec2<i32>(b), vec4<f32>(t, t * t, 0.0, 0.0));
        }
    }
}

@compute @workgroup_size(64)
fn cs_resolve(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) li: u32) {
    let slot = wg.x;
    if (slot >= gi_params.counts.x) {
        return;
    }
    let probe = gi_updates[slot].x;
    let si = vec2<i32>(gi_scratch_irr(slot));
    let sd = vec2<i32>(gi_scratch_depth(slot));
    let ai = vec2<i32>(gi_irr_origin(probe));
    let ad = vec2<i32>(gi_depth_origin(probe));
    let irr_texels = GI_IRR_TILE * GI_IRR_TILE;
    let total = irr_texels + GI_DEPTH_TILE * GI_DEPTH_TILE;
    for (var k = li; k < total; k = k + 64u) {
        if (k < irr_texels) {
            let c = vec2<i32>(i32(k % GI_IRR_TILE), i32(k / GI_IRR_TILE));
            textureStore(gi_atlas_out, ai + c, textureLoad(gi_scratch_in, si + c, 0));
        } else {
            let kd = k - irr_texels;
            let c = vec2<i32>(i32(kd % GI_DEPTH_TILE), i32(kd / GI_DEPTH_TILE));
            textureStore(gi_atlas_out, ad + c, textureLoad(gi_scratch_in, sd + c, 0));
        }
    }
}
