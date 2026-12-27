// ── CLEAR WATER (2026-12-23, renderer/clear_water.rs; docs/design/water-rendering.md section 2.7) ──
//
// The sea near you is drawn after everything that is not see-through, with a picture of all that at hand
// (its colour, and in alpha how far ahead of the eye it is, metres). So it bends what lies under it, by
// Snell's law; mirrors what stands over it, by following the mirrored ray across that picture, with the sky
// where the ray leaves it; from below it shows the world above in one bright circle and mirrors the bottom
// outside it. What the water itself takes out of the light, and the light it scatters back, is
// `underwater_apply`'s, already in the picture. Elsewhere (a mirror's picture, a camera screen, from high up)
// there is no such picture and the sea is drawn as it was: `sea_has_picture`.
//
// camera.sea: xyz = straight up at the camera, w = how high the eye is over the calm sea, metres (worked out
// in 64 bits: two lengths of 6,400 km taken from each other in 32 bits are half a metre out, and would draw
// steps on the seabed). camera.sea_more: x = how strong the net of light on the bottom is, y = the steps the
// mirrored ray may take, z = 1 while there is a sea, w free.

// How much slower light is in sea water.
const SEA_INDEX: f32 = 1.333;
// The light goes on under the water this far at most for the bend, metres: past it the water is all there is.
const SEA_BEND_MAX_M: f32 = 30.0;
// From here to here the sea turns into the sea seen from afar, metres.
const SEA_CLEAR_FROM: f32 = 1000.0;
const SEA_CLEAR_TO: f32 = 1900.0;
// What the picture says of open sky.
const SEA_SKY: f32 = 6.0e4;

fn sea_has_picture() -> bool {
    return textureDimensions(albedo_texture).x > 1u;
}

// Where a place is in the picture, and how far ahead of the eye it is.
fn sea_on_screen(p: vec3<f32>) -> vec3<f32> {
    let c = camera.view_proj * vec4<f32>(p, 1.0);
    // With this frame's jitter, as everything in the picture was drawn (vs_main).
    let at = c.xy / max(c.w, 1.0e-4) + camera.taa.xy;
    return vec3<f32>(at.x * 0.5 + 0.5, 0.5 - at.y * 0.5, c.w);
}

fn sea_inside(uv: vec2<f32>) -> bool {
    return all(uv > vec2<f32>(0.0)) && all(uv < vec2<f32>(1.0));
}

fn sea_far_at(uv: vec2<f32>) -> f32 {
    let size = vec2<f32>(textureDimensions(albedo_texture));
    return textureLoad(albedo_texture, vec2<i32>(clamp(uv * size, vec2<f32>(0.0), size - 1.0)), 0).a;
}

fn sea_light_at(uv: vec2<f32>) -> vec3<f32> {
    let size = vec2<f32>(textureDimensions(albedo_texture));
    let at = clamp(uv, 0.5 / size, 1.0 - 0.5 / size);
    return textureSampleLevel(albedo_texture, albedo_sampler, at, 0.0).rgb;
}

// How deep a place is under the calm sea, metres (below 0: over it). Good to a few centimetres near the eye.
fn sea_depth(p: vec3<f32>) -> f32 {
    let d = p - camera.view_pos.xyz;
    let rise = dot(d, camera.sea.xyz);
    let side2 = max(dot(d, d) - rise * rise, 0.0);
    let r = max(camera.light6_cone_inner.w + camera.sea.w + rise, 1.0);
    return -(camera.sea.w + rise + side2 / (2.0 * r));
}

// Where a look aside ends on the picture, which it never leaves: the farther out it would go the more it is drawn in, so
// that the bent bottom runs on without a break to the picture's edge.
fn sea_kept(here: vec2<f32>, there: vec2<f32>) -> vec2<f32> {
    let d = there - here;
    let room = select(here, 1.0 - here, d > vec2<f32>(0.0)) / max(abs(d), vec2<f32>(1.0e-6));
    let f = clamp(min(room.x, room.y), 0.0, 100.0);
    return here + d * f / sqrt(sqrt(1.0 + f * f * f * f));
}

struct SeaBehind {
    // The light, already at this frame's exposure.
    light: vec3<f32>,
    // How far it came through the water (from below: 0), metres.
    wet: f32,
    // 1 where the picture shows it.
    found: f32,
}

// What is seen through the surface at `p` along `bent`: `ray` goes from the eye to `p`, `here` is
// `sea_on_screen(p)`. The bend moves a thing by how far behind the surface it is, which is not known before it
// is found: first as if the bottom straight behind went on level, then with what that finds.
fn sea_behind(p: vec3<f32>, ray: vec3<f32>, bent: vec3<f32>, here: vec3<f32>) -> SeaBehind {
    var out: SeaBehind;
    let ahead = max(here.z / max(length(p - camera.view_pos.xyz), 1.0e-3), 0.05);
    let straight = sea_far_at(here.xy);
    out.wet = max(straight - here.z, 0.0) / ahead;
    var uv = here.xy;
    var far = straight;
    let level = clamp(abs(dot(ray, camera.sea.xyz)) / max(abs(dot(bent, camera.sea.xyz)), 0.05), 0.0, 1.0);
    var goes = min(out.wet * level, SEA_BEND_MAX_M);
    for (var i = 0; i < 3; i = i + 1) {
        let at = sea_on_screen(p + bent * goes);
        if (at.z <= 0.0) { goes = goes * 0.4; continue; }
        let seen = sea_kept(here.xy, at.xy);
        let there = sea_far_at(seen);
        // Nothing in front of the water may be drawn in it.
        if (there < here.z) { goes = goes * 0.4; continue; }
        uv = seen;
        far = there;
        // A metre along the bent light is this far ahead of the eye.
        let bent_ahead = max((at.z - here.z) / max(goes, 1.0e-3), 0.15);
        goes = min(max(there - here.z, 0.0) / bent_ahead, SEA_BEND_MAX_M);
    }
    out.light = sea_light_at(uv);
    out.wet = max(far - here.z, 0.0) / ahead;
    out.found = select(0.0, 1.0, far < SEA_SKY);
    return out;
}

// What the mirrored ray from `p` along `way` meets in the picture: its light (at this frame's exposure), and
// in alpha how sure that is. The steps grow with the distance; the first is moved by a grain the resolve
// averages away.
fn sea_mirrors(p: vec3<f32>, way: vec3<f32>, grain: f32) -> vec4<f32> {
    let steps = i32(camera.sea_more.y);
    let from_eye = length(p - camera.view_pos.xyz);
    var t = (0.04 + 0.012 * from_eye) * (0.6 + 0.8 * grain);
    var last = 0.0;
    // From arm's length to a hill a few kilometres off in the steps there are.
    let grows = pow(4000.0 / max(0.04 + 0.012 * from_eye, 0.05), 1.0 / max(f32(steps), 1.0));
    for (var i = 0; i < steps; i = i + 1) {
        let at = sea_on_screen(p + way * t);
        if (at.z <= 0.05 || !sea_inside(at.xy)) { break; }
        let there = sea_far_at(at.xy);
        if (at.z > there) {
            // Between the last step and this one it went behind something: find where.
            var lo = last;
            var hi = t;
            for (var k = 0; k < 5; k = k + 1) {
                let mid = 0.5 * (lo + hi);
                let m = sea_on_screen(p + way * mid);
                if (m.z > sea_far_at(m.xy)) { hi = mid; } else { lo = mid; }
            }
            let m = sea_on_screen(p + way * hi);
            let over = m.z - sea_far_at(m.xy);
            // Went behind it from in front, or passed far behind a thing that stands nearer?
            if (over < 0.15 + 0.04 * hi) {
                let edge = min(min(m.x, 1.0 - m.x), min(m.y, 1.0 - m.y));
                return vec4<f32>(sea_light_at(m.xy), smoothstep(0.0, 0.06, edge));
            }
            // A post in front of the ray: go on past it.
        }
        last = t;
        t = t * grows;
    }
    return vec4<f32>(0.0);
}

// The same for the surface seen from the air, straight up being `up`. A ray thrown under the horizon by a wave meets
// the next wave (water_sky_lut), never the sea's floor, which is what the picture holds there.
fn sea_mirrors_above(p: vec3<f32>, way: vec3<f32>, up: vec3<f32>, grain: f32) -> vec4<f32> {
    let rises = smoothstep(0.0, 0.01, dot(way, up));
    if (rises <= 0.0) { return vec4<f32>(0.0); }
    return sea_mirrors(p, way, grain) * vec4<f32>(1.0, 1.0, 1.0, rises);
}

// How much of the light turns back at the surface, for an angle whose cosine on the airy side is `c`
// (Schlick 1994, "An Inexpensive BRDF Model for Physically-based Rendering").
fn sea_turns_back(c: f32) -> f32 {
    let t = 1.0 - clamp(c, 0.0, 1.0);
    let t2 = t * t;
    return WATER_F0 + (1.0 - WATER_F0) * t2 * t2 * t;
}

// The light deep water sends back up where straight up is `up`, before the way to the eye.
fn sea_own_light(up: vec3<f32>) -> vec3<f32> {
    return sea_hue(vec3<f32>(0.010, 0.0375, 0.069), vec3<f32>(0.012, 0.034, 0.026)) * open_air_level(up) * camera_sky_here(up);
}

// ── HOW CLEAR THE SEA IS HERE ── (2026-12-27, data/water/seas.ron, src/renderer/sea_clearness.rs)
// The open ocean is clear and blue; a bay with rivers and algae is green, and its bottom is gone after a few metres.
// camera.sea_more.w = how deep a white disc can be seen in the sea the eye is at, metres; 0 = as in the open ocean.
// What it takes of each colour a metre, by the lakes' law (lake_takes, 93-lakes.wgsl) from the open ocean's on.
fn sea_loss() -> vec3<f32> {
    let stuff = select(0.0, max(1.7 / max(camera.sea_more.w, 0.1) - WATER_EXT_G, 0.0), camera.sea_more.w > 0.0);
    return vec3<f32>(WATER_EXT_R, WATER_EXT_G, WATER_EXT_B) + stuff * vec3<f32>(0.75, 0.80, 1.45);
}

// Its colour: `ocean` with nothing in it, `bay` where nearly all of the light is lost to what is in it.
fn sea_hue(ocean: vec3<f32>, bay: vec3<f32>) -> vec3<f32> {
    return mix(bay, ocean, WATER_EXT_G / sea_loss().g);
}

// What the water takes of each colour a metre, at the clearness asked for.
fn sea_takes() -> vec3<f32> {
    return sea_loss() * camera.light5_cone_inner.y;
}

// ── DAYLIGHT UNDER WATER ──
struct DayUnder {
    // What is left of the Sun's (or the Moon's) light, and of the sky's.
    sun: vec3<f32>,
    sky: vec3<f32>,
}

// Where the light's net is drawn: how a wave bends the light that comes through it, metres of shift for a
// metre of depth and a slope of 1 (1 - 1 / 1.333).
const SEA_NET_BEND: f32 = 0.25;
// Deeper than this the net is as sharp as here and only grows fainter: past the depth where the waves' light
// first crosses itself one place is lit by several waves, which one lookup cannot say.
const SEA_NET_DEEPEST_M: f32 = 2.2;

// How many times finer the waves are here than the sea's: more than 1 on a lake (93-lakes.wgsl).
var<private> g_ripple: f32 = 1.0;

// The slope of the water at `at` (metres on the wave texture's own 16 m plane), as 20-surface-detail.wgsl moves
// it, smoothed to `lod`.
fn sea_net_slope(at: vec2<f32>, t: f32, lod: f32) -> vec2<f32> {
    let on = t * sqrt(g_ripple);
    return textureSampleLevel(ground_tex, ground_samp, at * g_ripple / 16.0 + vec2<f32>(on * 0.021, on * 0.009), GROUND_LAYER_OCEAN, lod).rg * 2.0 - 1.0;
}

// The bright net on the bottom of clear shallow water: each wave is a lens. The light that lands at a place
// came through the surface at the point that solves x = place - bend * slope(x); how many times brighter it is
// there is how much the bend has squeezed a small patch of the surface: 1 / |det(1 + bend * d slope / d x)|.
fn sea_net(p: vec3<f32>, down: vec3<f32>, up: vec3<f32>, depth: f32) -> f32 {
    let strength = camera.sea_more.x;
    // Finer waves bring their light together nearer the surface.
    let faint = exp(-depth * g_ripple / 14.0) * smoothstep(0.02, 0.25, depth) * strength;
    let c = max(-dot(down, up), 0.25);
    let from_eye = length(p - camera.view_pos.xyz);
    let shown = faint * (1.0 - smoothstep(40.0, 90.0, from_eye));
    if (shown < 0.01) { return 1.0; }
    // The planet's own frame, as the waves are (frame_ground_cover.rs): the light's way back to the surface.
    let q = camera.cover_turn;
    let n = cover_turned(q, up);
    let s = camera.cover_place.xyz + cover_turned(q, p - camera.view_pos.xyz) - cover_turned(q, down) * (depth / c);
    let up_ref = select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), abs(n.y) > 0.94);
    let t1 = normalize(cross(n, up_ref));
    let t2 = cross(n, t1);
    let place = vec2<f32>(dot(s, t1), dot(s, t2));
    let clock = camera.sun_color.w;
    // The Sun is half a degree wide, so a wave's edge is a blur by the time it is down here; and never finer
    // than a pixel sees.
    let texel = 16.0 / (g_ripple * f32(textureDimensions(ground_tex).x));
    let soft = max(max(0.012 * depth / c, from_eye * 0.0012), 0.045);
    let lod = log2(soft / texel);
    let steep = 0.06 + 0.19 * water_sea_state01();
    let bend = SEA_NET_BEND * min(depth / c, SEA_NET_DEEPEST_M / g_ripple) * steep * 0.8;
    var x = place - bend * sea_net_slope(place, clock, lod);
    x = place - bend * sea_net_slope(x, clock, lod);
    let e = soft;
    let g0 = sea_net_slope(x, clock, lod);
    let gx = (sea_net_slope(x + vec2<f32>(e, 0.0), clock, lod) - g0) / e;
    let gy = (sea_net_slope(x + vec2<f32>(0.0, e), clock, lod) - g0) / e;
    let det = (1.0 + bend * gx.x) * (1.0 + bend * gy.y) - bend * bend * gx.y * gy.x;
    let bright = clamp(1.0 / max(abs(det), 0.2), 0.0, 5.0);
    return mix(1.0, bright, clamp(shown, 0.0, 1.0));
}

// What is left of the daylight at `p`: 1 over the water.
fn day_under(p: vec3<f32>, light_dir: vec3<f32>) -> DayUnder {
    var out: DayUnder;
    out.sun = vec3<f32>(1.0);
    out.sky = vec3<f32>(1.0);
    if (camera.sea_more.z < 0.5) { return out; }
    let depth = sea_depth(p);
    if (depth <= 0.0) { return out; }
    let up = normalize(p - camera.light6_cone_inner.xyz);
    let rise = max(dot(light_dir, up), 0.0);
    // The light goes in through the surface, steeper than it came.
    let down = refract(-light_dir, up, 1.0 / SEA_INDEX);
    let c = max(-dot(down, up), 0.6);
    let takes = sea_takes();
    // The first hand's breadth: from dry to under, no hard line where a wave runs up the sand.
    let under = smoothstep(0.0, 0.1, depth);
    out.sun = exp(-takes * (depth / c)) * mix(1.0, 1.0 - sea_turns_back(rise), under) * sea_net(p, down, up, depth);
    // The sky's light comes from all sides, a fifth farther through the water, and 7 of 100 turn back.
    out.sky = exp(-takes * (depth * 1.2)) * mix(1.0, 0.93, under);
    return out;
}

// ── THE SEA'S FLOOR ──
// `seen` is the Earth's colour from space, which over the sea is the water's: near the eye, under the waterline,
// it becomes sand on the shelf, with dark beds of weed where there is light enough for them, and grey mud
// deeper. Judged by eye; from afar the picture stays.
fn sea_floor(seen: vec3<f32>, p: vec3<f32>, at: vec3<f32>, ground: vec3<f32>, footprint: f32) -> vec3<f32> {
    if (camera.sea_more.z < 0.5 || camera.sea.w > 20000.0) { return seen; }
    let depth = sea_depth(p);
    let under = smoothstep(-0.4, 0.8, depth) * (1.0 - smoothstep(4.0, 12.0, footprint));
    if (under <= 0.0) { return seen; }
    let weed = sea_weed(at, ground, footprint) * smoothstep(1.2, 3.0, depth) * (1.0 - smoothstep(18.0, 30.0, depth));
    var floor = mix(vec3<f32>(0.42, 0.35, 0.25), vec3<f32>(0.20, 0.19, 0.16), smoothstep(15.0, 90.0, depth));
    floor = mix(floor, vec3<f32>(0.045, 0.060, 0.022), weed * 0.85);
    return mix(seen, floor, under);
}

// THE BEDS OF WEED, 0..1: meadows some 90 m wide, ragged at their edges near the eye. `at` comes round every 64 m, `ground` is the place
// on the planet itself, metres, fine enough for the meadows only. Nothing finer than a pixel is drawn: each size of the pattern goes to
// its middle as a pixel (`footprint`, metres) nears it, and a bed's edge is never sharper than a pixel. Without that every bed ended
// from one pixel to the next, and a bay from 500 m up was full of dark blocks.
fn sea_weed(at: vec3<f32>, ground: vec3<f32>, footprint: f32) -> f32 {
    let tufts = mix(micro_noise(at / 4.0, 16.0), 0.5, smoothstep(0.8, 2.5, footprint));
    let clumps = mix(micro_noise(at / 16.0, 4.0), 0.5, smoothstep(3.0, 9.0, footprint));
    let meadows = micro_noise(ground / 90.0, 256.0);
    let rolls = meadows * 0.55 + clumps * 0.28 + tufts * 0.17;
    let soft = 0.07 + footprint * 0.012;
    return smoothstep(0.56 - soft, 0.56 + soft, rolls);
}

// The planet's own frame at `p`, every 64 m the same (frame_ground_cover.rs).
fn pt_far(p: vec3<f32>) -> vec3<f32> {
    return camera.cover_place.xyz + cover_turned(camera.cover_turn, p - camera.view_pos.xyz);
}

// ── THE SURFACE ITSELF ──
// A grain of this pixel and frame, 0..1 (Jimenez 2014, interleaved gradient noise), for the resolve to average.
fn sea_grain(frag: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(frag + camera.taa_hash.x * 5.588238, vec2<f32>(0.06711056, 0.00583715))));
}

// The parts are `water_parts`' (20-surface-detail.wgsl), before the way to the eye, and `clearer` what makes the
// body's colour the open sea's; `foam` 0..1 with its light; `afar` is the sea as it is drawn from afar, at this
// frame's exposure, and `veil` how much of it covers what is behind.
fn sea_surface(p: vec3<f32>, frag: vec2<f32>, n_geo: vec3<f32>, n_pert: vec3<f32>, view_dir: vec3<f32>,
    parts: WaterParts, clearer: vec3<f32>, foam: f32, foam_light: vec3<f32>, afar: vec3<f32>, veil: f32) -> vec3<f32> {
    let here = sea_on_screen(p);
    let ray = -view_dir;
    let from_eye = length(p - camera.view_pos.xyz);
    let grain = sea_grain(frag);
    let bent = refract(ray, n_pert, 1.0 / SEA_INDEX);
    let body = parts.body * clearer;
    let behind = sea_behind(p, ray, bent, here);
    // The picture already holds the water between, by the law of underwater_apply. What it cannot know is this
    // stretch of sea's own colour, and with the water asked to be clearer than any (Settings), the least there
    // must be to see a sea at all.
    let takes = sea_loss();
    let asked = camera.light5_cone_inner.y;
    let wet = min(behind.wet, max(sea_depth(p + ray * behind.wet), 0.0) * WATER_REFRACTED_PATH_MAX);
    let left = exp(-takes * max(0.2 - asked, 0.0) * wet);
    let own = 1.0 - exp(-takes * max(asked, 0.2) * wet);
    // Where there is no floor in the picture (the sea runs to the horizon) it holds the sky: the water's own light
    // stands there instead.
    let through = select(light_seen(sea_own_light(n_geo)), behind.light, behind.found > 0.5);
    let clear = max(through * left + light_seen(body * (1.0 - left) + (body - sea_own_light(n_geo)) * own * step(0.2, asked)), vec3<f32>(0.0));
    // No water, no shine: where the sea runs out on the sand it goes in the last few centimetres.
    let edge = smoothstep(0.0, 0.05, behind.wet * abs(dot(ray, n_geo)));
    let back = parts.turns_back * edge;
    let seen = sea_mirrors_above(p, parts.mirrored, n_geo, grain) * vec4<f32>(1.0, 1.0, 1.0, sea_mirror_reach(from_eye));
    let froth = foam * edge;
    let clean = 1.0 - froth;
    // The haze between belongs to what is added here; what comes from the picture has its own.
    let haze = aerial_apply(vec3<f32>(0.0), p);
    let held = (1.0 - back) * clean + back * seen.a * clean;
    let added = aerial_apply((parts.sky * (back * (1.0 - seen.a)) + parts.glint * edge) * clean + foam_light * froth, p) - haze * held;
    let near = clear * ((1.0 - back) * clean) + seen.rgb * (back * seen.a * clean) + light_seen(max(added, vec3<f32>(0.0)));
    // From afar it is the sea it was.
    let far_off = smoothstep(SEA_CLEAR_FROM, SEA_CLEAR_TO, from_eye);
    if (far_off <= 0.0) { return near; }
    return mix(near, mix(sea_light_at(here.xy), afar, veil), far_off);
}

// The mirrored ray is followed near the water only: from a mountain or an aircraft the sky's own mirror is all
// one can tell.
fn sea_mirror_reach(from_eye: f32) -> f32 {
    return (1.0 - smoothstep(3000.0, 6000.0, from_eye)) * (1.0 - smoothstep(1200.0, 1900.0, camera.sea.w));
}

// The surface from below: within 48.6 degrees of straight up the whole world above stands in one circle;
// outside it no light gets out and the surface is a mirror of the deep.
fn sea_from_below(p: vec3<f32>, frag: vec2<f32>, n_geo: vec3<f32>, n_pert: vec3<f32>, view_dir: vec3<f32>) -> vec3<f32> {
    let here = sea_on_screen(p);
    let ray = -view_dir;
    let n = -n_pert; // toward the eye
    let c = clamp(dot(n, view_dir), 0.0, 1.0);
    let sin2 = SEA_INDEX * SEA_INDEX * (1.0 - c * c);
    var back = 1.0;
    var above = vec3<f32>(0.0);
    // What the water between the eye and the surface leaves of a light, and adds.
    let adds = underwater_apply(vec3<f32>(0.0), p, true);
    let leaves = underwater_apply(vec3<f32>(1.0), p, true) - adds;
    if (sin2 < 1.0) {
        let out_c = sqrt(1.0 - sin2);
        back = sea_turns_back(out_c);
        let bent = refract(ray, n, SEA_INDEX);
        // The sky that way, and the Sun as wide as the water's own small waves make it.
        let sun_l = normalize(body_sun_dir());
        let sun = body_sun();
        let disc = 700.0;
        let sky = water_sky_along(bent, n_geo, sun, sun_l, clamp(dot(n_geo, sun_l), 0.0, 1.0))
            + sun.rgb * (sun.w * (disc + 2.0) / (2.0 * PI) * pow(max(dot(bent, sun_l), 0.0), disc) * sun_shadow(p, dot(n_geo, sun_l)));
        above = light_seen(sky * leaves + adds);
        // What the picture shows of it: a pier, a boat, the shore, the clouds.
        let at = sea_on_screen(p + bent * 400.0);
        if (at.z > 0.0 && sea_inside(at.xy)) {
            let b = sea_behind(p, ray, bent, here);
            // Things over the water have the water to the eye in them already; the sky and its clouds have not.
            above = select(max(above, b.light * leaves + light_seen(adds)), b.light, b.found > 0.5);
        }
    }
    let way = reflect(ray, n);
    let seen = sea_mirrors(p, way, sea_grain(frag));
    let deep = light_seen(underwater_apply(sea_own_light(n_geo) * exp(-sea_takes() * 2.0), p, true));
    return above * (1.0 - back) + mix(deep, seen.rgb, seen.a) * back;
}
