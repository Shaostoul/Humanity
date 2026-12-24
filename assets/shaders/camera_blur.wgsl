// WHAT A CAMERA BLURS (2026-12-23, renderer/camera_blur.rs, docs/design/camera-blur.md): what is out of focus,
// and what moved while the shutter was open. Both are off until a person turns them on.
//
// 1. cs_half     a half-size picture: how far each place moved on the screen while the shutter was open, and how
//                far ahead it is.
// 2. cs_focus    how far away the thing in focus is, eased as a lens turns.
// Motion (McGuire, Hennessy, Bukowski, Osman 2012, "A Reconstruction Filter for Plausible Motion Blur", I3D;
// Guertin, McGuire, Nowrouzezahrai 2014, "A Fast and Stable Feature-Aware Motion Blur Filter", HPG):
// 3. cs_tiles, cs_around   the longest motion in each tile of 64 pixels, then in the nine tiles round each.
// 4. fs_motion   each pixel gathers along that motion: what came over it, for the share of the time it lay there,
//                then its own surface, then what stands behind that.
// Focus (after Jimenez 2014, "Next Generation Post Processing in Call of Duty: Advanced Warfare", SIGGRAPH):
// 5. cs_circles, cs_near_tiles   a half-size picture of the light, with how wide each place's circle of confusion
//                is in alpha (below 0: nearer than the focus), and the widest near one of each tile.
// 6. cs_gather   the light of every circle that reaches this pixel, what is behind the focus and what is before
//                it kept apart, since only the near blurs over its own edge.
// 7. fs_focus    laid over the picture, by how wide the pixel's own circle is.

struct Blur {
    // xy = the picture's size in pixels, zw = one over it.
    size: vec4<f32>,
    // What turns a surface's motion since the last frame into pixels either side: x, y; z = the most, pixels;
    // w = 1: only what moves in the world, 2: everything.
    motion: vec4<f32>,
    // x = the width in pixels of a circle of confusion for a thing endlessly far away, times the focus distance
    // less the focal length; y = the focal length, metres; z = the widest radius, pixels; w = the gather's rings.
    lens: vec4<f32>,
    // xy = the place in the picture that is in focus, z = the distance asked for in metres (0: what is there),
    // w = how much of the way to it the lens turns this frame.
    focus: vec4<f32>,
    // Where a place (x, y in clip units times metres ahead, metres ahead, 1) that stands still was on the last
    // frame's screen: in the home's frame, and in the planet's.
    then_home: mat4x4<f32>,
    then_planet: mat4x4<f32>,
};

@group(0) @binding(0) var<uniform> blur: Blur;
@group(0) @binding(1) var scene: texture_2d<f32>;
@group(0) @binding(2) var motion_tex: texture_2d<f32>;
@group(0) @binding(3) var far_tex: texture_2d<f32>;
@group(0) @binding(4) var smooth_samp: sampler;
// xy = the motion in pixels either side, z = metres ahead.
@group(0) @binding(5) var half_tex: texture_2d<f32>;
@group(0) @binding(6) var tiles_tex: texture_2d<f32>;
@group(0) @binding(7) var circles_tex: texture_2d<f32>;
@group(0) @binding(8) var to_picture: texture_storage_2d<rgba16float, write>;
// x = one over the distance in focus, y = the distance wanted, z = 1 once there is one.
@group(0) @binding(9) var<storage, read_write> lens_now: array<vec4<f32>, 1>;
@group(0) @binding(10) var<uniform> lens_seen: vec4<f32>;

// What the distances say of open sky.
const SKY: f32 = 6.0e4;
// A tile, in half-size texels.
const TILE: i32 = 32;

fn at_half(p: vec2<i32>) -> vec2<i32> {
    return clamp(p, vec2<i32>(0), vec2<i32>(textureDimensions(half_tex)) - 1);
}

// A grain of this pixel, 0..1 (Jimenez 2014, interleaved gradient noise): turns the bands of a few samples into
// a fine grain.
fn grain(p: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(p, vec2<f32>(0.06711056, 0.00583715))));
}

// ── 1. MOTION AND DISTANCE ──
// How far a place that stands still in the frame `before` belongs to seems to have moved, in UV.
fn still_motion(before: mat4x4<f32>, uv: vec2<f32>, far: f32) -> vec2<f32> {
    let ndc = vec2<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0);
    var c = before * vec4<f32>(ndc * far, far, 1.0);
    if (far >= SKY) { c = before * vec4<f32>(ndc, 1.0, 0.0); }
    if (c.w <= 1.0e-6) { return vec2<f32>(0.0); }
    return uv - vec2<f32>(c.x / c.w * 0.5 + 0.5, 0.5 - c.y / c.w * 0.5);
}

@compute @workgroup_size(8, 8)
fn cs_half(@builtin(global_invocation_id) id: vec3<u32>) {
    let size = vec2<i32>(textureDimensions(to_picture));
    let p = vec2<i32>(id.xy);
    if (any(p >= size)) { return; }
    let full = vec2<i32>(blur.size.xy);
    // The nearest of the four: an edge belongs to what stands in front.
    var best = vec2<i32>(0);
    var far = 1.0e9;
    for (var i = 0; i < 4; i = i + 1) {
        let q = min(p * 2 + vec2<i32>(i & 1, i >> 1), full - 1);
        let d = textureLoad(far_tex, q, 0).x;
        if (d < far) { far = d; best = q; }
    }
    let uv = (vec2<f32>(best) + 0.5) * blur.size.zw;
    let m = textureLoad(motion_tex, best, 0);
    var moved = m.xy;
    let home = still_motion(blur.then_home, uv, far);
    let planet = still_motion(blur.then_planet, uv, far);
    // The sky writes no motion: it turns with the camera alone.
    if (m.w <= 0.0) { moved = planet; }
    if (blur.motion.w < 1.5) {
        // Only what moves in the world: less what the camera's own way makes of a thing standing still, in
        // the home or on the planet, whichever explains more.
        let a = moved - home;
        let b = moved - planet;
        moved = select(b, a, dot(a, a) < dot(b, b));
        if (m.w <= 0.0) { moved = vec2<f32>(0.0); }
    }
    var v = moved * blur.motion.xy;
    let long = length(v);
    // Less than a pixel is the picture's own rounding.
    if (blur.motion.w < 1.5) { v = v * smoothstep(0.3, 1.0, long); }
    v = v * min(1.0, blur.motion.z / max(long, 1.0e-4));
    textureStore(to_picture, p, vec4<f32>(v, min(far, 6.5e4), 0.0));
}

// ── 2. THE FOCUS ──
@compute @workgroup_size(1)
fn cs_focus() {
    let was = lens_now[0];
    var want = blur.focus.z;
    if (want <= 0.0) {
        // The middle one of 25 distances round the place: a wire or a leaf across it does not pull the focus.
        var d: array<f32, 25>;
        for (var i = 0; i < 25; i = i + 1) {
            let off = vec2<f32>(f32(i % 5) - 2.0, f32(i / 5) - 2.0) * 0.004 * vec2<f32>(blur.size.y * blur.size.z, 1.0);
            let q = vec2<i32>(clamp(blur.focus.xy + off, vec2<f32>(0.0), vec2<f32>(0.9999)) * blur.size.xy);
            var x = min(textureLoad(far_tex, q, 0).x, SKY);
            for (var j = 0; j < i; j = j + 1) {
                if (d[j] > x) { let t = d[j]; d[j] = x; x = t; }
            }
            d[i] = x;
        }
        want = d[12];
    }
    want = max(want, 0.05);
    // A lens turns evenly in one over the distance: from 1 m to 2 m is as far as from 2 m to endless.
    let to = 1.0 / want;
    let now = select(mix(was.x, to, blur.focus.w), to, was.z < 0.5);
    lens_now[0] = vec4<f32>(now, want, 1.0, 0.0);
}

// ── 3. TILES ──
@compute @workgroup_size(8, 8)
fn cs_tiles(@builtin(global_invocation_id) id: vec3<u32>) {
    if (any(id.xy >= textureDimensions(to_picture))) { return; }
    var longest = vec2<f32>(0.0);
    for (var y = 0; y < TILE; y = y + 1) {
        for (var x = 0; x < TILE; x = x + 1) {
            let v = textureLoad(half_tex, at_half(vec2<i32>(id.xy) * TILE + vec2<i32>(x, y)), 0).xy;
            if (dot(v, v) > dot(longest, longest)) { longest = v; }
        }
    }
    textureStore(to_picture, id.xy, vec4<f32>(longest, 0.0, 0.0));
}

// Of a tile and the eight round it: the longest motion that reaches it, and the widest near circle.
@compute @workgroup_size(8, 8)
fn cs_around(@builtin(global_invocation_id) id: vec3<u32>) {
    let size = vec2<i32>(textureDimensions(to_picture));
    if (any(vec2<i32>(id.xy) >= size)) { return; }
    var longest = vec2<f32>(0.0);
    var nearest = 0.0;
    for (var y = -1; y <= 1; y = y + 1) {
        for (var x = -1; x <= 1; x = x + 1) {
            let t = textureLoad(tiles_tex, clamp(vec2<i32>(id.xy) + vec2<i32>(x, y), vec2<i32>(0), size - 1), 0);
            // A corner tile reaches this one only if it moves this way.
            var reaches = x == 0 || y == 0;
            if (!reaches) { reaches = abs(dot(vec2<f32>(f32(x), f32(y)), t.xy)) > length(t.xy); }
            if (reaches && dot(t.xy, t.xy) > dot(longest, longest)) { longest = t.xy; }
            nearest = max(nearest, t.z);
        }
    }
    textureStore(to_picture, id.xy, vec4<f32>(longest, nearest, 0.0));
}

// ── 4. ALONG THE MOTION ──
@vertex
fn vs_whole(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let at = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(at * 2.0 - 1.0, 0.0, 1.0);
}

// 1 where `other` is not nearer than `mine`, going over within a twentieth of the distance.
fn not_nearer(mine: f32, other: f32) -> f32 {
    return clamp(1.0 + (other - mine) / (0.05 * min(mine, other) + 0.01), 0.0, 1.0);
}

// Each place that moved spreads its light evenly over the way it went, so a tap that stands for `step` pixels of
// that way covers this pixel for step / (twice how far it moved) of the time the shutter was open. What came over
// this pixel lies on top for that share of the time; under it is this pixel's own surface, for as long as it was
// here, and what stands behind it for the rest.
@fragment
fn fs_motion(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let p = at.xy;
    let here = textureLoad(scene, vec2<i32>(p), 0).rgb;
    let g = grain(p);
    // Which tile, moved by a grain, so no tile's edge shows (Guertin 2014).
    let moved = (vec2<f32>(g, grain(p + vec2<f32>(47.0, 17.0))) - 0.5) * 16.0;
    let last_tile = vec2<i32>(textureDimensions(tiles_tex)) - 1;
    let way = textureLoad(tiles_tex, clamp(vec2<i32>((p + moved) / f32(TILE * 2)), vec2<i32>(0), last_tile), 0).xy;
    let long = length(way);
    if (long < 0.5) { return vec4<f32>(here, 1.0); }
    let mine = textureLoad(half_tex, at_half(vec2<i32>(p * 0.5)), 0);
    let my_long = length(mine.xy);
    let moves = my_long > 0.75;
    // This pixel may go another way than the fastest thing round it: half of the taps for each then (Guertin 2014).
    let alike = moves && distance(way, mine.xy) < 0.1 * long + 0.5;
    let two = moves && !alike;
    let taps = 2 * i32(clamp(0.5 * long, 4.0, 16.0));
    let each_way = f32(select(taps, taps / 2, two));
    var over = vec4<f32>(0.0);
    var own = vec4<f32>(0.0);
    var back = vec4<f32>(0.0);
    for (var i = 0; i < taps; i = i + 1) {
        let on_own = two && (i & 1) == 1;
        let along = select(way, mine.xy, on_own);
        let k = f32(select(i, i / 2, two));
        let t = 2.0 * (k + g) / each_way - 1.0;
        let q = p + along * t;
        if (any(q < vec2<f32>(0.0)) || any(q >= blur.size.xy)) { continue; }
        let s = textureLoad(half_tex, at_half(vec2<i32>(q * 0.5)), 0);
        let light = vec4<f32>(textureSampleLevel(scene, smooth_samp, q * blur.size.zw, 0.0).rgb, 1.0);
        let s_long = max(length(s.xy), 1.0e-3);
        let away = length(along) * abs(t);
        // It moved, this way, and far enough to have been here.
        let came = smoothstep(0.5, 1.0, s_long)
            * smoothstep(0.7, 0.95, abs(dot(s.xy, along)) / (s_long * length(along)))
            * (1.0 - smoothstep(0.95 * s_long, 1.05 * s_long, away));
        let covers = came * length(along) / (each_way * s_long);
        let nearer = 1.0 - not_nearer(mine.z, s.z);
        let deeper = 1.0 - not_nearer(s.z, mine.z);
        if (alike || on_own) {
            own = own + light * (1.0 - nearer - deeper) * covers;
            back = back + light * deeper;
            if (alike) { over = over + light * nearer * covers; }
        } else {
            over = over + light * (1.0 - deeper) * covers;
        }
    }
    var under = here;
    if (moves) {
        let mean = own.rgb / max(own.a, 1.0e-4);
        if (own.a > 0.0) { under = mean; }
        if (back.a > 0.0) { under = mix(back.rgb / back.a, under, clamp(own.a, 0.0, 1.0)); }
        under = mix(here, under, smoothstep(0.75, 1.25, my_long));
    }
    return vec4<f32>(mix(under, over.rgb / max(over.a, 1.0e-4), clamp(over.a, 0.0, 1.0)), 1.0);
}

// ── 5. CIRCLES OF CONFUSION ──
// How far a place's light spreads, a radius in pixels: below 0 nearer than the focus, above 0 farther.
fn circle(far: f32, focus: f32) -> f32 {
    let wide = blur.lens.x / max(focus - blur.lens.y, 0.02) * (1.0 - focus / max(far, 0.01));
    return clamp(0.5 * wide, -blur.lens.z, blur.lens.z);
}

fn in_focus() -> f32 {
    return 1.0 / max(lens_seen.x, 1.0e-5);
}

@compute @workgroup_size(8, 8)
fn cs_circles(@builtin(global_invocation_id) id: vec3<u32>) {
    let size = vec2<i32>(textureDimensions(to_picture));
    let p = vec2<i32>(id.xy);
    if (any(p >= size)) { return; }
    let full = vec2<i32>(blur.size.xy);
    let focus = in_focus();
    var sum = vec3<f32>(0.0);
    var weight = 0.0;
    var near = 1.0e9;
    var wide = -1.0e9;
    for (var i = 0; i < 4; i = i + 1) {
        let q = min(p * 2 + vec2<i32>(i & 1, i >> 1), full - 1);
        let c = circle(textureLoad(far_tex, q, 0).x, focus);
        let l = textureLoad(scene, q, 0).rgb;
        // One spark does not fill its whole circle (Karis 2013).
        let w = max(abs(c), 0.1) / (1.0 + max(l.r, max(l.g, l.b)));
        sum = sum + l * w;
        weight = weight + w;
        near = min(near, c);
        wide = max(wide, c);
    }
    textureStore(to_picture, p, vec4<f32>(sum / weight, select(wide, near, -near > wide)));
}

// The widest near circle of each tile, in the tiles' third channel: how far this tile's near things reach.
@compute @workgroup_size(8, 8)
fn cs_near_tiles(@builtin(global_invocation_id) id: vec3<u32>) {
    if (any(id.xy >= textureDimensions(to_picture))) { return; }
    let last = vec2<i32>(textureDimensions(circles_tex)) - 1;
    var near = 0.0;
    for (var y = 0; y < TILE; y = y + 1) {
        for (var x = 0; x < TILE; x = x + 1) {
            near = max(near, -textureLoad(circles_tex, min(vec2<i32>(id.xy) * TILE + vec2<i32>(x, y), last), 0).a);
        }
    }
    textureStore(to_picture, id.xy, vec4<f32>(0.0, 0.0, near, 0.0));
}

// ── 6. THE GATHER ──
@compute @workgroup_size(8, 8)
fn cs_gather(@builtin(global_invocation_id) id: vec3<u32>) {
    let size = vec2<i32>(textureDimensions(to_picture));
    let p = vec2<i32>(id.xy);
    if (any(p >= size)) { return; }
    let mine = textureLoad(circles_tex, p, 0);
    let near = textureLoad(tiles_tex, min(p / TILE, vec2<i32>(textureDimensions(tiles_tex)) - 1), 0).z;
    // In half-size texels.
    let reach = 0.5 * max(max(mine.a, 0.0), near);
    if (reach < 0.5) {
        textureStore(to_picture, p, vec4<f32>(mine.rgb, 0.0));
        return;
    }
    let inv = 1.0 / vec2<f32>(size);
    let turn = grain(vec2<f32>(p)) * 6.2831853;
    // What spreads from behind the focus, from before it, and how much of the ground looked at the near covers.
    var back = vec4<f32>(mine.rgb, 1.0) * select(0.0, 1.0, mine.a >= 0.0);
    var front = vec4<f32>(0.0);
    var cover = 0.0;
    var ground = 0.0;
    let rings = i32(blur.lens.w);
    for (var r = 0; r <= rings; r = r + 1) {
        let n = max(8 * r, 1);
        let away = reach * f32(r) / f32(rings);
        for (var i = 0; i < n; i = i + 1) {
            let a = turn / f32(max(r, 1)) + 6.2831853 * f32(i) / f32(n);
            let q = (vec2<f32>(p) + 0.5 + vec2<f32>(cos(a), sin(a)) * away) * inv;
            let s = textureSampleLevel(circles_tex, smooth_samp, q, 0.0);
            // Behind the focus a circle reaches here if it is as wide as it is far off, and never wider than this
            // place's own: neither the sharp nor the far spreads over what stands in front of it.
            let far = 0.5 * min(s.a, mine.a);
            if (r > 0 && far > 0.0) { back = back + vec4<f32>(s.rgb, 1.0) * clamp(far - away + 1.0, 0.0, 1.0); }
            // Before the focus it spreads over everything behind it, thinner the wider it spreads.
            let close = 0.5 * max(-s.a, 0.0);
            if (close > 0.25) {
                let w = clamp(close - away + 1.0, 0.0, 1.0) / (close * close);
                front = front + vec4<f32>(s.rgb, 1.0) * w;
                cover = cover + w;
            }
            ground = ground + 1.0;
        }
    }
    // A place wholly under near circles of one width gets 1: as many of them reach it as its own is wide.
    let share = clamp(cover * reach * reach / ground, 0.0, 1.0);
    let far_light = back.rgb / max(back.a, 1.0e-4);
    let near_light = front.rgb / max(front.a, 1.0e-4);
    let light = select(near_light, mix(far_light, near_light, share), back.a > 0.0);
    textureStore(to_picture, p, vec4<f32>(light, share));
}

// ── 7. LAID OVER ──
// Mixed over the sharp picture by its own alpha, so no copy of that is needed.
@fragment
fn fs_focus(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = at.xy * blur.size.zw;
    // A small tent smooths the grain of the gather.
    var soft = vec4<f32>(0.0);
    for (var i = 0; i < 4; i = i + 1) {
        let off = (vec2<f32>(f32(i & 1), f32(i >> 1)) - 0.5) * 2.0 * blur.size.zw;
        soft = soft + 0.25 * textureSampleLevel(circles_tex, smooth_samp, uv + off, 0.0);
    }
    let own = circle(textureLoad(far_tex, vec2<i32>(at.xy), 0).x, in_focus());
    return vec4<f32>(soft.rgb, max(smoothstep(0.7, 2.0, abs(own)), soft.a));
}
