// ── AIR THAT HOLDS LIGHT ── (2026-12-23, renderer/lit_air.rs, docs/design/lit-air.md)
//
// Dust in a sunbeam, fog round a street lamp, smoke over a fire: air is seen when something in it throws
// light aside. The room in front of the eye is cut into cells (narrow near by, deeper far off), and this
// pass works out for each how much light it sends toward the eye per metre, and how much it takes
// (Wronski 2014, "Volumetric Fog"; Hillaire 2015, "Physically Based and Unified Volumetric Rendering in
// Frostbite"). lit_air_through.wgsl then adds the cells up along each line of sight.
//
// The cells are laid out in one flat picture, a tile a layer of depth, so that this is a plain fragment
// shader and asks the surface shader's own functions where the lamps, the Sun and the shadows are: the
// module is that shader with this file after it (lit_air::source).
//
// WHO LIGHTS WHAT. Weather fog and haze already carry the Sun's and the sky's light out to the horizon
// (aerial_apply), so out of doors fog adds only what the LAMPS put into it. Dust and smoke are lit by
// everything.

struct Plume {
    // Where it starts, and how wide it is there, m.
    base: vec4<f32>,
    // Its way up (not turned by the wind), and how high it is followed, m.
    up: vec4<f32>,
    // How far the wind carries it for each metre it rises, and how much wider it grows for each.
    lean: vec4<f32>,
    // What it scatters per metre where it starts; its share of light thrown forward (g); how fast it
    // rises, m/s; the size of its billows there, m.
    look: vec4<f32>,
    // The colour it scatters, and what it takes for each part it scatters (1 or more).
    colour: vec4<f32>,
}
struct Air {
    // The eye's way right, up and ahead: right and up as far as the picture's edge at 1 m ahead.
    right: vec4<f32>, // w = the nearest layer's start, m ahead
    up: vec4<f32>, // w = the last layer's end
    ahead: vec4<f32>, // w = how much of the last frame is kept, 0 to 1
    grid: vec4<f32>, // cells across, down and deep, and how many tiles across the picture is
    jitter: vec4<f32>, // this frame's place inside a cell, -0.5 to 0.5; w = seconds
    dust: vec4<f32>, // a room's dust: what it scatters of each colour per metre, w = what it takes
    ways: vec4<f32>, // how forward dust and fog throw light (g); how many plumes; 1 = lamps cast shadows here
    weather: vec4<f32>, // what fog takes per metre round the eye
    plumes: array<Plume, 16>,
}
@group(1) @binding(3) var<uniform> air: Air;
@group(1) @binding(4) var air_before: texture_2d<f32>;
@group(1) @binding(5) var air_samp: sampler;

// The picture holds light times this, so that a dim room's dust keeps its steps in a half float.
const AIR_SCALE: f32 = 4096.0;
// Clear air scatters a lamp's light far too little to see.
const FOG_LEAST: f32 = 2.0e-4;

// Metres ahead at layer `k` (Rust twin: lit_air::ahead_at) and back.
fn air_ahead(k: f32) -> f32 {
    return air.right.w * pow(air.up.w / air.right.w, k / air.grid.z);
}
fn air_layer(ahead: f32) -> f32 {
    return air.grid.z * log(ahead / air.right.w) / log(air.up.w / air.right.w);
}

// How much of the light turned aside goes `cos_a` from straight on (Henyey and Greenstein 1941), per
// steradian. Rust twin: lit_air::phase.
fn air_phase(cos_a: f32, g: f32) -> f32 {
    let d = 1.0 + g * g - 2.0 * g * cos_a;
    return (1.0 - g * g) / (4.0 * PI * d * sqrt(d));
}

fn air_hash(p: vec3<f32>) -> f32 {
    let q = fract(p * vec3<f32>(0.1031, 0.1030, 0.0973));
    let r = q + dot(q, q.yzx + 33.33);
    return fract((r.x + r.y) * r.z);
}
const NS_TIMES: f32 = 70.148;
fn ns_twice(p: vec3<f32>) -> vec4<f32> {
    let cell = floor(p + dot(p, vec3<f32>(1.0 / 3.0)));
    let x0 = p - cell + dot(cell, vec3<f32>(1.0 / 6.0));
    // Which of the six tetrahedra: the largest of the three first.
    var g = step(x0.yzx, x0.xyz);
    // Three alike: x first, then y, or two of the corners would be wrong.
    g.z = select(0.0, 1.0, x0.z > x0.x);
    let l = 1.0 - g;
    let i1 = min(g, l.zxy);
    let i2 = max(g, l.zxy);
    let c = vec3<i32>(cell);
    let k = vec3<u32>(0x27D4EB2Du, 0x165667B1u, 0x9E3779B1u);
    let base = dot(bitcast<vec3<u32>>(c) * k, vec3<u32>(1u));
    let h1 = base + dot(vec3<u32>(i1) * k, vec3<u32>(1u));
    let h2 = base + dot(vec3<u32>(i2) * k, vec3<u32>(1u));
    var h = vec4<u32>(base, h1, h2, base + k.x + k.y + k.z);
    h = (h ^ (h >> vec4<u32>(15u))) * 0x7FEB352Du;
    h = h ^ (h >> vec4<u32>(16u));
    var sum = vec4<f32>(0.0);
    let from0 = array<vec3<f32>, 4>(x0, x0 - i1 + vec3<f32>(1.0 / 6.0), x0 - i2 + vec3<f32>(1.0 / 3.0), x0 - vec3<f32>(0.5));
    for (var i = 0; i < 4; i = i + 1) {
        let x = from0[i];
        let t = max(0.5 - dot(x, x), 0.0);
        let way = vec3<f32>(vec3<u32>(h[i], h[i] >> 10u, h[i] >> 20u) & vec3<u32>(1023u)) * (2.0 / 1023.0) - 1.0;
        let t2 = t * t;
        let along = dot(way, x);
        sum = sum + vec4<f32>(way * (t2 * t2) - x * (8.0 * t2 * t * along), t2 * t2 * along);
    }
    return sum * NS_TIMES;
}
fn air_noise(p: vec3<f32>) -> f32 {
    if (ns_twice(p).w > 5.0) {
        return 0.5;
    }
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let e = vec2<f32>(0.0, 1.0);
    let a = mix(mix(air_hash(i), air_hash(i + e.yxx), u.x), mix(air_hash(i + e.xyx), air_hash(i + e.yyx), u.x), u.y);
    let b = mix(mix(air_hash(i + e.xxy), air_hash(i + e.yxy), u.x), mix(air_hash(i + e.xyy), air_hash(i + e.yyy), u.x), u.y);
    return mix(a, b, u.z);
}

// What plume `k` scatters per metre at `p` (Rust twin, without the billows: lit_air::plume_at). It
// carries the same smoke through every height, so it thins as it widens.
fn plume_scatters(k: u32, p: vec3<f32>) -> f32 {
    let q = air.plumes[k];
    let d = p - q.base.xyz;
    let h = dot(d, q.up.xyz);
    if (h <= 0.0 || h >= q.up.w) {
        return 0.0;
    }
    let r = q.base.w + q.lean.w * h;
    let off = d - q.up.xyz * h - q.lean.xyz * h;
    let away = dot(off, off) / (r * r);
    if (away > 4.0) {
        return 0.0;
    }
    let thin = q.base.w / r;
    // Billows, carried up with it and growing as it does.
    let size = q.look.w * r / q.base.w;
    let at = (off + q.up.xyz * (h - q.look.z * air.jitter.w)) / size + q.base.xyz;
    let billow = 0.65 * air_noise(at) + 0.35 * air_noise(at * 2.3);
    let ends = smoothstep(0.0, 0.3, h) * (1.0 - smoothstep(0.6 * q.up.w, q.up.w, h));
    // (The billows' mean is 1: smoothstep over an even spread round a half is a half.)
    return q.look.x * thin * thin * exp(-2.0 * away) * ends * 2.0 * smoothstep(0.25, 0.75, billow);
}

// The lamps' light at `p` sent toward the eye, for light thrown forward as `g` says. The loop is the
// surface shader's (frag_tail, 80-fragment-shared.wgsl): the same lamps, reach, cones, floors, shadows.
fn lamps_in_air(p: vec3<f32>, look: vec3<f32>, uv: vec2<f32>, g: f32) -> vec3<f32> {
    let num_lights = i32(camera.light_count.x);
    let use_tiles = shadow_u.params2.z > 0.5;
    var tile_base = 0u;
    var loop_n = num_lights;
    if (use_tiles) {
        let t = vec2<u32>(clamp(uv, vec2<f32>(0.0), vec2<f32>(0.999)) * vec2<f32>(f32(TILE_COLS), f32(TILE_ROWS)));
        let tile = t.y * TILE_COLS + t.x;
        tile_base = tile * TILE_CAP;
        loop_n = i32(min(tile_counts[tile], TILE_CAP));
    }
    let from_middle = p - camera.lamp_reach[0].xyz;
    if (camera.lamp_reach[0].w > 0.5 && any(abs(from_middle) > camera.lamp_reach[1].xyz)) {
        return vec3<f32>(0.0);
    }
    let use_slabs = !use_tiles && loop_n > 0 && camera.lamp_reach[1].w > 0.5;
    var slab_at = vec3<u32>(0u);
    if (use_slabs) {
        let f = from_middle / camera.lamp_reach[1].xyz * 0.5 + 0.5;
        let s = vec3<u32>(clamp(f * f32(LAMP_SLABS), vec3<f32>(0.0), vec3<f32>(f32(LAMP_SLABS) - 1.0)));
        slab_at = (s + vec3<u32>(0u, LAMP_SLABS, 2u * LAMP_SLABS)) * LAMP_WORDS;
    }
    var slab_word = 0u;
    var slab_bits = 0u;
    var got = vec3<f32>(0.0);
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
            if (i >= num_lights) {
                continue;
            }
        }
        let l = scene_lights[i];
        var at = l.pos_intensity.xyz;
        if (l.spot.w < -1.5) {
            let ab = l.spot.xyz - at;
            at = at + ab * clamp(dot(p - at, ab) / max(dot(ab, ab), 1.0e-6), 0.0, 1.0);
        }
        let to_light = at - p;
        let dist = length(to_light);
        if (dist >= l.color_range.w) {
            continue;
        }
        let dir = to_light / max(dist, 0.001);
        let reach = dist / max(l.color_range.w, 0.001);
        let left = 1.0 - reach * reach * reach * reach;
        var e = l.pos_intensity.w / (1.0 + dist * dist) * left * left;
        if (l.spot.w > -1.0) {
            e = e * smoothstep(l.spot.w, min(l.cone_inner.x, 1.0), dot(normalize(l.spot.xyz), -dir));
        }
        if (e * camera.exposure.x <= 1.0e-4) {
            continue;
        }
        if (HAS_SLAB_OCCLUSION && l.cone_inner.z > 0.5 && slab_blocks_light(p, at, l.cone_inner)) {
            continue;
        }
        var colour = l.color_range.xyz;
        if (air.ways.w > 0.5) {
            e = e * local_light_visibility(u32(i), p, vec3<f32>(0.0), 1.0);
            colour = colour * g_shadow_tint;
        }
        got = got + colour * (e * air_phase(dot(dir, look), g));
    }
    return got;
}

// The Sun at `p`, or the Moon or a ring's sunline: how much of it gets there. In a room only as far as
// the near view of its shadows reaches, for past it nobody knows what the walls keep out.
fn sun_in_air(p: vec3<f32>, in_room: bool) -> vec3<f32> {
    // Whose light falls there: a ring's, or the Sun's.
    stand_at(p);
    let light = g_key.rgb * g_key.w;
    if (max(light.r, max(light.g, light.b)) <= 0.0) {
        return vec3<f32>(0.0);
    }
    var known = 1.0;
    if (in_room) {
        if (shadow_table[0].z < 0.5) {
            return vec3<f32>(0.0);
        }
        let near = u32(shadow_table[0].y + 0.5) + (u32(shadow_table[0].z + 0.5) - 1u) * SHADOW_VIEW_ROWS;
        let at = shadow_table[near].xy * p.x + shadow_table[near + 1u].xy * p.y + shadow_table[near + 2u].xy * p.z + shadow_table[near + 3u].xy;
        known = 1.0 - smoothstep(0.7, 0.87, max(abs(at.x), abs(at.y)));
        if (known <= 0.0) {
            return vec3<f32>(0.0);
        }
    }
    let seen = sun_shadow(p, 1.0);
    return light * g_shadow_tint * (seen * known);
}

struct AirOut {
    @builtin(position) at: vec4<f32>,
}
@vertex
fn vs_air(@builtin(vertex_index) i: u32) -> AirOut {
    var o: AirOut;
    o.at = vec4<f32>(f32(i32(i & 1u) * 4 - 1), f32(i32(i >> 1u) * 4 - 1), 0.0, 1.0);
    return o;
}

// The last frame's answer for `p`, or one with a = -1 where it had none.
fn air_kept(p: vec3<f32>) -> vec4<f32> {
    let c = camera.prev_view_proj * vec4<f32>(p, 1.0);
    if (c.w <= air.right.w) {
        return vec4<f32>(-1.0);
    }
    let uv = vec2<f32>(c.x, -c.y) / c.w * 0.5 + 0.5;
    let k = air_layer(c.w) - 0.5;
    if (any(uv < vec2<f32>(0.0)) || any(uv > vec2<f32>(1.0)) || k > air.grid.z - 0.5) {
        return vec4<f32>(-1.0);
    }
    let inside = clamp(uv * air.grid.xy, vec2<f32>(0.5), air.grid.xy - 0.5);
    let size = vec2<f32>(textureDimensions(air_before));
    let k0 = clamp(floor(k), 0.0, air.grid.z - 1.0);
    let k1 = min(k0 + 1.0, air.grid.z - 1.0);
    let t0 = vec2<f32>(k0 % air.grid.w, floor(k0 / air.grid.w)) * air.grid.xy;
    let t1 = vec2<f32>(k1 % air.grid.w, floor(k1 / air.grid.w)) * air.grid.xy;
    return mix(textureSampleLevel(air_before, air_samp, (t0 + inside) / size, 0.0),
        textureSampleLevel(air_before, air_samp, (t1 + inside) / size, 0.0), clamp(k - k0, 0.0, 1.0));
}

// rgb = the light this cell sends toward the eye per metre (times AIR_SCALE), a = what it takes per
// metre. Fog's own taking is aerial_apply's and is not in it.
@fragment
fn fs_air(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let size = vec2<u32>(air.grid.xy);
    let cell = vec2<u32>(frag.xy);
    let tile = cell / size;
    let k = f32(tile.y * u32(air.grid.w) + tile.x);
    if (tile.x >= u32(air.grid.w) || k >= air.grid.z) {
        return vec4<f32>(0.0);
    }
    let in_cell = vec2<f32>(cell % size) + 0.5;
    // Each column starts its steps somewhere else, so that no step shows as a ring.
    let start = fract(52.9829189 * fract(dot(in_cell, vec2<f32>(0.06711056, 0.00583715))) + air.jitter.z) - 0.5;
    let depth_in = select(0.0, start, air.ahead.w > 0.0);
    let uv = (in_cell + air.jitter.xy) / air.grid.xy;
    let ray = air.ahead.xyz + air.right.xyz * (uv.x * 2.0 - 1.0) + air.up.xyz * (1.0 - uv.y * 2.0);
    let p = camera.view_pos.xyz + ray * air_ahead(k + 0.5 + depth_in);
    let look = normalize(ray);

    // What is in the air here.
    let room = room_gi_irradiance(p, -look);
    let in_room = room.a > 0.5;
    let up = camera.light3_cone_inner.yzw;
    let under_sky = dot(up, up) >= 0.5;
    var scatters = vec3<f32>(0.0);
    var takes = 0.0;
    var forward = 0.0;
    if (in_room) {
        scatters = air.dust.rgb;
        takes = air.dust.w;
        forward = air.ways.x * air.dust.g;
    }
    for (var i = 0u; i < u32(air.ways.z); i = i + 1u) {
        let s = plume_scatters(i, p);
        scatters = scatters + air.plumes[i].colour.rgb * s;
        takes = takes + air.plumes[i].colour.w * s;
        forward = forward + air.plumes[i].look.y * air.plumes[i].colour.g * s;
    }
    var fog = 0.0;
    if (!in_room && under_sky) {
        fog = select(0.0, air.weather.x, air.weather.x > FOG_LEAST);
    }

    var light = vec3<f32>(0.0);
    if (scatters.g + fog > 0.0) {
        let g = (forward + air.ways.y * fog) / (scatters.g + fog);
        light = lamps_in_air(p, look, uv, g) * (scatters + vec3<f32>(fog));
    }
    if (scatters.g > 0.0) {
        let g = forward / scatters.g;
        // From every side alike: the room's own light, or half the sky and half the ground.
        var around = room.rgb;
        var sun = sun_in_air(p, in_room);
        if (in_room) {
            around = around + room_gi_ambient(room.a);
        } else if (under_sky) {
            g_shade = cloud_shade(p);
            g_flash = flash_at(p);
            sun = sun * g_shade.x;
            around = 0.5 * (sky_on(up, up) + sky_on(-up, up));
        }
        light = light + scatters * (around + sun * air_phase(dot(normalize(key_light_dir(p)), look), g));
    }

    let now = vec4<f32>(min(light * AIR_SCALE, vec3<f32>(LIGHT_MAX)), takes);
    if (air.ahead.w <= 0.0) {
        return now;
    }
    let kept = air_kept(camera.view_pos.xyz + (air.ahead.xyz + air.right.xyz * (in_cell.x / air.grid.x * 2.0 - 1.0)
        + air.up.xyz * (1.0 - in_cell.y / air.grid.y * 2.0)) * air_ahead(k + 0.5));
    return select(mix(now, kept, air.ahead.w), now, kept.a < 0.0);
}
