// HOW MOVING WATER LOOKS (docs/design/water-effects.md, section 3). The skin of the thrown water, the pool, and the lone
// drops, each lit by the place it is in. Compiled after the surface shader, whose light, shadows and picture of the scene it
// reads (92-clear-water.wgsl `sea_on_screen`, `sea_far_at`, `sea_light_at`, `sea_mirrors`), and after 41-place.wgsl,
// which says what light the place has (`water_place`).
//
// WHAT MAKES WATER WATER. It has no colour of its own to speak of: all one sees is what stands behind it, bent, and what
// stands before it, mirrored, and which of the two changes with the slant (`sea_turns_back`). So a sheet is
// nearly clear in its middle and bright along its rim, a drop holds the whole street upside down, and only where
// it is full of air, a skin behind a skin behind a skin, does it turn white.

struct Bit {
    at: vec4<f32>,
    goes: vec4<f32>,
}

@group(1) @binding(1) var<uniform> water: Water;
@group(1) @binding(2) var skin_far: texture_2d<f32>;
@group(1) @binding(3) var skin_much: texture_2d<f32>;
@group(1) @binding(4) var pool_shown: texture_2d<f32>;
@group(1) @binding(5) var water_smooth: sampler;
@group(1) @binding(6) var<storage, read> water_drops: array<Bit>;

const WATER_BENDS: f32 = 1.333;
// What clear water takes of each colour a metre.
const WATER_TAKES: vec3<f32> = vec3<f32>(0.30, 0.06, 0.03);

// The light a place has: straight up there, the way to the Sun or the ring's own light and what of it arrives, and what
// is seen overhead and underfoot.
struct WaterPlace {
    up: vec3<f32>,
    key_way: vec3<f32>,
    key: vec3<f32>,
    over: vec3<f32>,
    under: vec3<f32>,
}

// How much of a light is thrown on at an angle whose cosine is `c`, by water full of drops and bubbles: most of it
// straight on (Henyey and Greenstein 1941), some to all sides.
fn water_throws(c: f32) -> f32 {
    let g = 0.75;
    let d = 1.0 + g * g - 2.0 * g * c;
    return 0.7 * (1.0 - g * g) / (4.0 * PI * d * sqrt(d)) + 0.3 / (4.0 * PI);
}

// The mirror of a light on skin that is not quite smooth: how bright, for one unit falling straight on it (the GGX lobe,
// Walter and others 2007, with its shadowing taken as that of smooth water).
fn water_glint(n: vec3<f32>, v: vec3<f32>, l: vec3<f32>, rough: f32) -> f32 {
    let nl = dot(n, l);
    if (nl <= 0.0) { return 0.0; }
    let h = normalize(v + l);
    let nh = max(dot(n, h), 0.0);
    let a2 = rough * rough * rough * rough;
    let d = nh * nh * (a2 - 1.0) + 1.0;
    return a2 / (PI * d * d) * sea_turns_back(max(dot(v, h), 0.0)) * 0.25 / max(dot(n, v), 0.15);
}

// What every light gives at `p`: xyz = mirrored on the skin, and white water's own light.
struct WaterLit {
    glint: vec3<f32>,
    white: vec3<f32>,
}

fn water_lit(place: WaterPlace, p: vec3<f32>, n: vec3<f32>, v: vec3<f32>, rough: f32) -> WaterLit {
    var out: WaterLit;
    // White water: light goes round in it and comes out nearly everywhere, most on the side it fell on.
    let soft = 0.5 + 0.5 * dot(n, place.key_way);
    out.white = place.key * (0.55 * soft * soft / PI + 0.6 * water_throws(-dot(v, place.key_way)))
        + mix(place.under, place.over, 0.5 + 0.5 * dot(n, place.up)) * 0.85;
    out.glint = place.key * water_glint(n, v, place.key_way, rough);
    for (var i = 0u; i < min(water.count.y, 8u); i = i + 1u) {
        let to = water.lamps[i].at.xyz - p;
        let far = max(length(to), 0.05);
        let l = to / far;
        let x = min(far / water.lamps[i].at.w, 1.0);
        let left = 1.0 - x * x * x * x;
        let light = water.lamps[i].light.rgb / (1.0 + far * far) * left * left;
        let side = 0.5 + 0.5 * dot(n, l);
        out.white = out.white + light * (0.55 * side * side / PI + 0.6 * water_throws(-dot(v, l)));
        // A lamp is no point: never a sharper mirror than its own size.
        out.glint = out.glint + light * water_glint(n, v, l, max(rough, 0.16));
    }
    return out;
}

fn water_random(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2<f32>(0.1031, 0.1030));
    let r = q + dot(q, q.yx + 33.33);
    return fract((r.x + r.y) * r.x);
}

fn water_grain(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = p - i;
    let s = f * f * (3.0 - 2.0 * f);
    let a = mix(water_random(i), water_random(i + vec2<f32>(1.0, 0.0)), s.x);
    let b = mix(water_random(i + vec2<f32>(0.0, 1.0)), water_random(i + vec2<f32>(1.0, 1.0)), s.x);
    return mix(a, b, s.y);
}

// ── THE SKIN OF THE THROWN WATER ──
@vertex
fn vs_whole(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0);
}

struct SkinLight {
    @location(0) color: vec4<f32>,
    @location(1) motion: vec4<f32>,
    @location(2) near: vec2<u32>,
    @location(3) surf: vec2<u32>,
    @builtin(frag_depth) depth: f32,
}

struct WaterLight {
    @location(0) color: vec4<f32>,
    @location(1) motion: vec4<f32>,
    @location(2) near: vec2<u32>,
    @location(3) surf: vec2<u32>,
}

// Where the dot at `xy` of the picture is, `z` metres ahead.
fn water_dot(xy: vec2<f32>, z: f32) -> vec3<f32> {
    let size = vec2<f32>(textureDimensions(skin_far));
    let s = vec2<f32>(xy.x / size.x * 2.0 - 1.0, 1.0 - xy.y / size.y * 2.0) - vec2<f32>(water.right.w, water.up.w);
    return water.eye.xyz + (water.ahead.xyz + water.right.xyz * s.x + water.up.xyz * s.y) * z;
}

// The way the skin faces: from its neighbour on the side where it goes on.
fn water_slope(xy: vec2<f32>, here: vec3<f32>, z: f32, way: vec2<f32>) -> vec3<f32> {
    let a = textureLoad(skin_far, vec2<i32>(xy + way), 0).r;
    let b = textureLoad(skin_far, vec2<i32>(xy - way), 0).r;
    let on = select(1.0e6, abs(a - z), a > 0.0);
    let back = select(1.0e6, abs(b - z), b > 0.0);
    if (min(on, back) > 1.0e5) { return water_dot(xy + way, z) - here; }
    // Both close: over the two of them, which is smoother.
    if (max(on, back) < 3.0 * min(on, back) + 0.002) { return 0.5 * (water_dot(xy + way, a) - water_dot(xy - way, b)); }
    if (on < back) { return water_dot(xy + way, a) - here; }
    return here - water_dot(xy - way, b);
}

// What is seen through the water along `way` from `p`: the picture, where it shows it, else what the place has that way.
fn water_behind(p: vec3<f32>, way: vec3<f32>, z: f32, xy: vec2<f32>, place: WaterPlace) -> vec3<f32> {
    let size = vec2<f32>(textureDimensions(skin_far));
    let there = sea_far_at(xy / size);
    // As far on as what stands straight behind, and not farther than the picture can be trusted for a thing this near.
    let on = clamp(there - z, 0.03, 4.0);
    let s = sea_on_screen(p + way * on);
    if (s.z > 0.05 && sea_inside(s.xy) && sea_far_at(s.xy) > z) {
        let edge = min(min(s.x, 1.0 - s.x), min(s.y, 1.0 - s.y));
        // Turned far aside it looks at what the picture may not hold: there the place answers.
        let sure = smoothstep(0.0, 0.05, edge) * smoothstep(0.35, 0.75, dot(way, normalize(p - water.eye.xyz)));
        return mix(light_seen(water_round(p, way, place)), sea_light_at(s.xy), sure);
    }
    return light_seen(water_round(p, way, place));
}

// The light of the skin at `p`, `z` ahead of the eye and facing `n`: `through` is what is seen through it there, `much` what the
// picture of how much water there is holds, `loose` how much of it is loose drops, 0 to 1.
fn skin_light(p: vec3<f32>, v: vec3<f32>, n: vec3<f32>, z: f32, through: vec3<f32>, mirrored: vec3<f32>, much: vec4<f32>, loose: f32, place: WaterPlace) -> SkinLight {
    let back = sea_turns_back(dot(n, v));
    let lit = water_lit(place, p, n, v, water.more.y);
    // Full of air it is white: so many skins one behind the other.
    let white = max(1.0 - exp(-much.g), 0.55 * loose);
    let c = (through * (1.0 - white) + light_seen(lit.white) * white) * (1.0 - back) + mirrored * back + light_seen(lit.glint);
    var out: SkinLight;
    out.color = vec4<f32>(c, 1.0);
    // Where it was a frame ago, for the resolve.
    let side = much.ba / max(much.r, 1.0e-6);
    let was = p - (normalize(water.right.xyz) * side.x + normalize(water.up.xyz) * side.y) * water.depth.w;
    let c0 = camera.view_proj * vec4<f32>(p, 1.0);
    let c1 = camera.prev_view_proj * vec4<f32>(was, 1.0);
    out.motion = vec4<f32>(taa_motion(c0.xyw, c1.xyw), 0.6, 1.0);
    out.near = vec2<u32>(0u);
    out.surf = vec2<u32>(0u);
    out.depth = clamp(water.depth.y / z - water.depth.x, 0.0, 1.0);
    return out;
}

// Of thrown water, at the dot `xy`. Where it is `loose`, a crowd of drops too small to be seen one by one, no single one of
// them shows the street upside down: one sees past them, and all of them together as a pale veil.
fn skin_of_bits(xy: vec2<f32>, z: f32, much: vec4<f32>, loose: f32) -> SkinLight {
    let p = water_dot(xy, z);
    let v = normalize(water.eye.xyz - p);
    let across = water_slope(xy, p, z, vec2<f32>(1.0, 0.0));
    let down = water_slope(xy, p, z, vec2<f32>(0.0, 1.0));
    var n = normalize(cross(down, across));
    if (dot(n, v) < 0.0) { n = -n; }
    // Never quite edge on: a ball's rim is seen at a slant, not along it.
    n = normalize(n + v * max(0.06 - dot(n, v), 0.0));
    n = normalize(mix(n, v, 0.75 * loose));
    let place = water_place(p);
    let ray = -v;
    let bent = refract(ray, n, 1.0 / WATER_BENDS);
    // A sheet sends the light on as it came; a lump, bent in and bent out, throws it far aside.
    let lump = water.more.w * smoothstep(0.0015, 0.018, much.r) * (1.0 - loose);
    let way = normalize(ray + (bent - ray) * (2.0 * lump + 0.15));
    let through = water_behind(p, way, z, xy, place) * exp(-WATER_TAKES * much.r * 1.5);
    return skin_light(p, v, n, z, through, light_seen(water_round(p, reflect(ray, n), place)), much, loose, place);
}

@fragment
fn fs_skin(@builtin(position) pos: vec4<f32>) -> SkinLight {
    let z = textureLoad(skin_far, vec2<i32>(pos.xy), 0).r;
    if (z <= 0.0) { discard; }
    return skin_of_bits(pos.xy, z, textureSampleLevel(skin_much, water_smooth, pos.xy / vec2<f32>(textureDimensions(skin_far)), 0.0), 0.0);
}

// ── THE POOL ──
struct PoolOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) at: vec3<f32>,
    // Where on the pool's grid, 0 to 1
    @location(1) on: vec2<f32>,
}

@vertex
fn vs_pool(@builtin(vertex_index) i: u32) -> PoolOut {
    let wide = vec2<u32>(water.grid.xy);
    let square = i / 6u;
    let c = vec2<u32>(square % wide.x, square / wide.x);
    var corners = array<vec2<u32>, 6>(vec2<u32>(0u, 0u), vec2<u32>(0u, 1u), vec2<u32>(1u, 0u), vec2<u32>(1u, 0u), vec2<u32>(0u, 1u), vec2<u32>(1u, 1u));
    let g = vec2<f32>(c + corners[i % 6u]);
    var out: PoolOut;
    out.on = g / water.grid.xy;
    let t = textureSampleLevel(pool_shown, water_smooth, out.on, 0.0);
    let xz = water.corner.xy + g * water.grid.z;
    out.at = into_scene(vec3<f32>(xz.x, water.grid.w + t.x + t.y, xz.y));
    out.pos = taa_jitter(camera.view_proj * vec4<f32>(out.at, 1.0));
    return out;
}

// The pool's picture between its cells, smooth to the second degree (a cubic B-spline from four looks: Sigg and Hadwiger,
// "Fast Third-Order Texture Filtering", GPU Gems 2, 2005): its mirror shows no grid.
fn pool_smooth(on: vec2<f32>) -> vec4<f32> {
    let g = on * water.grid.xy - 0.5;
    let i = floor(g);
    let f = g - i;
    let w0 = (1.0 - f) * (1.0 - f) * (1.0 - f) / 6.0;
    let w1 = (4.0 - 6.0 * f * f + 3.0 * f * f * f) / 6.0;
    let w3 = f * f * f / 6.0;
    let w2 = 1.0 - w0 - w1 - w3;
    let a = w0 + w1;
    let b = w2 + w3;
    let lo = (i - 0.5 + w1 / a) * water.corner.zw;
    let hi = (i + 1.5 + w3 / b) * water.corner.zw;
    let t00 = textureSampleLevel(pool_shown, water_smooth, lo, 0.0);
    let t10 = textureSampleLevel(pool_shown, water_smooth, vec2<f32>(hi.x, lo.y), 0.0);
    let t01 = textureSampleLevel(pool_shown, water_smooth, vec2<f32>(lo.x, hi.y), 0.0);
    let t11 = textureSampleLevel(pool_shown, water_smooth, hi, 0.0);
    return (t00 * a.x + t10 * b.x) * a.y + (t01 * a.x + t11 * b.x) * b.y;
}

fn pool_top(on: vec2<f32>) -> f32 {
    let t = pool_smooth(on);
    return t.x + t.y;
}

// How steep the pool is there, along x and z.
fn pool_slope(on: vec2<f32>) -> vec2<f32> {
    let e = water.corner.zw * 0.75;
    let k = 1.0 / (1.5 * water.grid.z);
    return vec2<f32>(pool_top(on + vec2<f32>(e.x, 0.0)) - pool_top(on - vec2<f32>(e.x, 0.0)),
        pool_top(on + vec2<f32>(0.0, e.y)) - pool_top(on - vec2<f32>(0.0, e.y))) * k;
}

// The bright net on the pool's bottom: how much brighter the light from straight above lands at `on`, `deep` under waves
// that bend it. Every wave is a lens; where it squeezes a patch of light to half its size it is twice as bright.
fn pool_net(on: vec2<f32>, deep: f32) -> f32 {
    let bend = 0.25 * deep;
    let to = water.corner.zw / water.grid.z;
    let at = on + pool_slope(on) * bend * to;
    let e = 1.2 * water.grid.z;
    let x = vec2<f32>(e, 0.0) * to;
    let z = vec2<f32>(0.0, e) * to;
    let gx = (pool_slope(at + x) - pool_slope(at - x)) / (2.0 * e);
    let gz = (pool_slope(at + z) - pool_slope(at - z)) / (2.0 * e);
    let det = (1.0 - bend * gx.x) * (1.0 - bend * gz.y) - bend * bend * gx.y * gz.x;
    return clamp(1.0 / max(abs(det), 0.22), 0.3, 4.5);
}

// Foam as it lies: patches with holes in them, of bubbles too small to see singly. 0 to 1.
fn pool_foam(much: f32, at: vec2<f32>, way: vec2<f32>) -> f32 {
    if (much < 0.004) { return 0.0; }
    let n = 0.55 * water_grain(at * 38.0 + way) + 0.30 * water_grain(at * 95.0 - way) + 0.15 * water_grain(at * 240.0);
    return smoothstep(n - 0.12, n + 0.22, much);
}

// What of the thrown water the mirrored ray from `p` along `way` meets: its light, and how much of it. The pool is drawn
// before that water, so it is not in the picture yet: white water stands for it.
fn pool_mirrors_thrown(p: vec3<f32>, way: vec3<f32>, grain: f32, place: WaterPlace) -> vec4<f32> {
    let size = vec2<f32>(textureDimensions(skin_far));
    if (size.x < 2.0) { return vec4<f32>(0.0); }
    var t = 0.02 * (0.6 + 0.8 * grain);
    for (var i = 0; i < 18; i = i + 1) {
        let q = p + way * t;
        let at = sea_on_screen(q);
        if (at.z <= 0.05 || !sea_inside(at.xy)) { break; }
        let z = textureLoad(skin_far, vec2<i32>(at.xy * size), 0).r;
        if (z > 0.0 && at.z > z - 0.01 && at.z < z + 0.05 + 0.25 * t) {
            let much = textureSampleLevel(skin_much, water_smooth, at.xy, 0.0);
            let white = 1.0 - exp(-much.g);
            let lit = water_lit(place, q, -way, -way, 0.3);
            return vec4<f32>(light_seen(lit.white), white);
        }
        t = t * 1.38;
    }
    return vec4<f32>(0.0);
}

// How much of the mirrored ray from `on` along `way` ends on the pool's own rim: for where the picture does not show it.
fn pool_mirrors_rim(on: vec2<f32>, way: vec3<f32>) -> f32 {
    let high = water.look.z;
    if (high <= 0.0) { return 0.0; }
    let own = vec3<f32>(dot(water.into[0].xyz, way), dot(water.into[1].xyz, way), dot(water.into[2].xyz, way));
    let along = max(length(own.xz), 1.0e-3);
    let to = own.xz / along * water.corner.zw / water.grid.z;
    // As far as it is still lower than the rim, and no farther than the pool is wide.
    let most = min(high * along / max(own.y, 1.0e-3), max(water.grid.x, water.grid.y) * water.grid.z);
    for (var i = 1; i <= 14; i = i + 1) {
        let s = most * f32(i) / 14.0;
        let q = on + to * s;
        if (textureSampleLevel(pool_shown, water_smooth, clamp(q, vec2<f32>(0.0), vec2<f32>(1.0)), 0.0).w < 1.0e-3) {
            return 1.0 - smoothstep(0.8, 1.0, s * own.y / (along * high));
        }
    }
    return 0.0;
}

@fragment
fn fs_pool(in: PoolOut) -> WaterLight {
    let t = pool_smooth(in.on);
    if (t.w < 0.0015) { discard; }
    let p = in.at;
    let up = normalize(turned_into_scene(vec3<f32>(0.0, 1.0, 0.0)));
    let v = normalize(water.eye.xyz - p);
    let slope = pool_slope(in.on);
    var n = normalize(turned_into_scene(vec3<f32>(-slope.x, 1.0, -slope.y)));
    if (dot(n, v) < 0.02) { n = normalize(n + v * (0.02 - dot(n, v))); }
    let place = water_place(p);
    let ray = -v;
    let here = sea_on_screen(p);
    let bent = refract(ray, n, 1.0 / WATER_BENDS);
    let behind = sea_behind(p, ray, bent, here);
    // How far the light comes up through the water: never more than there is.
    let sink = max(-dot(bent, up), 0.2);
    let deep = min(t.w, behind.wet);
    let wet = deep / sink;
    // The net of light lies on the bottom, where the bent look ends.
    let foot = in.on + (slope * 0.25 * deep) * water.corner.zw / water.grid.z;
    let key = dot(place.key, vec3<f32>(0.33));
    let sky = dot(place.over + place.under, vec3<f32>(0.5)) * PI;
    let net = mix(1.0, pool_net(foot, deep), water.look.w * key / max(key + sky, 1.0e-6));
    let bottom = behind.light * exp(-WATER_TAKES * (wet + deep)) * net;
    let back = sea_turns_back(dot(n, v));
    let way = reflect(ray, n);
    let grain = sea_grain(in.pos.xy);
    let met = sea_mirrors_above(p, way, up, grain);
    let thrown = pool_mirrors_thrown(p, way, grain, place);
    var round_it = water_round(p, way, place);
    if (met.a < 0.99) { round_it = mix(round_it, place.under, pool_mirrors_rim(in.on, way)); }
    let mirrored = mix(mix(light_seen(round_it), met.rgb, met.a), thrown.rgb, thrown.a);
    let lit = water_lit(place, p, n, v, 0.05);
    let xz = in.on * water.grid.xy * water.grid.z;
    let foam = pool_foam(t.z * water.more.x, xz, slope);
    // Water full of small bubbles under the foam: milky.
    let milk = 0.6 * (1.0 - exp(-t.z * water.more.x * 2.0));
    let clear = mix(bottom, light_seen(lit.white) * 0.55, milk);
    let clean = clear * (1.0 - back) + mirrored * back + light_seen(lit.glint);
    var out: WaterLight;
    out.color = vec4<f32>(mix(clean, light_seen(lit.white) * 0.9, foam), 1.0);
    let c0 = camera.view_proj * vec4<f32>(p, 1.0);
    let c1 = camera.prev_view_proj * vec4<f32>(p, 1.0);
    out.motion = vec4<f32>(taa_motion(c0.xyw, c1.xyw), 0.5, 1.0);
    out.near = vec2<u32>(0u);
    out.surf = vec2<u32>(0u);
    return out;
}

// ── THE LONE DROPS ──
struct DropOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) on: vec2<f32>,
    // How far ahead, how far it is drawn out (in its size), how much of the light it catches
    @location(1) @interpolate(flat) drop: vec3<f32>,
    @location(2) @interpolate(flat) at: vec3<f32>,
}

@vertex
fn vs_drop(@builtin(vertex_index) corner: u32, @builtin(instance_index) n: u32) -> DropOut {
    var out: DropOut;
    out.pos = vec4<f32>(2.0, 2.0, 0.0, 1.0);
    if (n >= arrayLength(&water_drops)) { return out; }
    let b = water_drops[n];
    let to = b.at.xyz - water.eye.xyz;
    let z = dot(to, water.ahead.xyz);
    if (z < 0.1 || b.at.w <= 0.0) { return out; }
    // One dot wide at least; a drop smaller than that covers a part of it.
    let size = max(b.at.w, 0.6 * z / water.depth.z);
    let right = normalize(water.right.xyz);
    let up = normalize(water.up.xyz);
    let goes = vec2<f32>(dot(b.goes.xyz, right), dot(b.goes.xyz, up));
    let fast = length(goes);
    let way = select(vec2<f32>(1.0, 0.0), goes / max(fast, 1.0e-4), fast > 1.0e-4);
    let long = 0.5 * fast * water.look.x / size;
    let c = vec2<f32>(f32(corner & 1u) * 2.0 - 1.0, f32(corner >> 1u) * 2.0 - 1.0);
    out.on = vec2<f32>(c.x * (1.0 + long), c.y);
    let flat_at = way * (out.on.x * size) + vec2<f32>(-way.y, way.x) * (out.on.y * size);
    let s = vec2<f32>(dot(to, right) + flat_at.x, dot(to, up) + flat_at.y) / (z * vec2<f32>(length(water.right.xyz), length(water.up.xyz)));
    out.pos = vec4<f32>(s + vec2<f32>(water.right.w, water.up.w), clamp(water.depth.y / z - water.depth.x, 0.0, 1.0), 1.0);
    // While the shutter is open it covers each place it passes for a part of the time.
    let part = b.at.w / size;
    out.drop = vec3<f32>(z, long, part * part / (1.0 + 1.273 * long));
    out.at = b.at.xyz;
    return out;
}

@fragment
fn fs_drop(in: DropOut) -> WaterLight {
    let x = max(abs(in.on.x) - in.drop.y, 0.0);
    let d2 = x * x + in.on.y * in.on.y;
    if (d2 >= 1.0) { discard; }
    // Behind the skin of the thrown water it is not seen.
    let skin = textureLoad(skin_far, vec2<i32>(in.pos.xy), 0).r;
    if (skin > 0.0 && in.drop.x > skin + 0.004) { discard; }
    let place = water_place(in.at);
    let v = normalize(water.eye.xyz - in.at);
    // A drop holds all that is round it, small and upside down: from afar one sees the mean of that, and of a light the
    // more the closer it stands behind the drop.
    let size = vec2<f32>(textureDimensions(skin_far));
    var light = place.over * 0.42 + place.under * 0.22 + place.key * water_throws(-dot(v, place.key_way));
    for (var i = 0u; i < min(water.count.y, 8u); i = i + 1u) {
        let to = water.lamps[i].at.xyz - in.at;
        let far = max(length(to), 0.05);
        let r = min(far / water.lamps[i].at.w, 1.0);
        let left = 1.0 - r * r * r * r;
        light = light + water.lamps[i].light.rgb / (1.0 + far * far) * left * left * water_throws(-dot(v, to / far));
    }
    let c = light_seen(light) + sea_light_at(in.pos.xy / size) * 0.30;
    let covers = min(in.drop.z * 1.5 * (1.0 - d2) + 0.5 * in.drop.z, 1.0);
    var out: WaterLight;
    out.color = vec4<f32>(c * covers, covers);
    out.motion = vec4<f32>(0.0, 0.0, covers, 0.0);
    out.near = vec2<u32>(0u);
    out.surf = vec2<u32>(0u);
    return out;
}
