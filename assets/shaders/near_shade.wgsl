// THE NEAR SHADE (renderer/near_shade.rs, docs/design/near-shade.md): what the things a hand's breadth away
// keep off each place. Compiled after the whole surface shader, whose lamps and key light it asks.
//
// Two answers for each pixel, from the picture of how far off everything is (view_distance.wgsl):
// - how much of the open half round it is free of things nearer than `reach.x`, for the light that comes
//   from everywhere;
// - whether something stands within a hand or two on the way to the lamp, or the Sun, that lights it most.
// The surface shader said how much of the pixel's light was the one and how much the other (g_near), so
// each dims its own share and nothing else.

struct NearShade {
    // Which way the picture's right edge, its top and the middle are; w = steps to each side of a pixel, lines
    // through it, and where the grain starts this frame.
    right: vec4<f32>,
    up: vec4<f32>,
    ahead: vec4<f32>,
    // How far things shade, m; how thick a thing is taken to be, m; how far a contact shadow goes, m, and
    // in how many steps.
    reach: vec4<f32>,
    // Half the picture's width and height at 1 m; one over its size in pixels.
    slope: vec4<f32>,
    // Pixels a metre is wide at 1 m; how thick a thing is for a contact shadow, m; how pale what stands round
    // is taken to be; pixels each way the answer is smoothed over.
    more: vec4<f32>,
}
@group(1) @binding(0) var<uniform> ns: NearShade;
@group(1) @binding(1) var ns_far: texture_2d<f32>;
@group(1) @binding(2) var ns_share: texture_2d<u32>;
@group(1) @binding(3) var ns_shade: texture_2d<f32>;

@vertex
fn vs_near(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32(i32(i & 1u) * 4 - 1), f32(i32(i >> 1u) * 4 - 1), 0.0, 1.0);
}

// Beside the eye: x right, y up, z back towards it.
fn ns_place(at: vec2<f32>, far: f32) -> vec3<f32> {
    let edge = (at * ns.slope.zw * 2.0 - 1.0) * vec2<f32>(ns.slope.x, -ns.slope.y);
    return vec3<f32>(edge * far, -far);
}
fn ns_pixel(p: vec3<f32>) -> vec2<f32> {
    return (vec2<f32>(p.x / ns.slope.x, -p.y / ns.slope.y) / -p.z * 0.5 + 0.5) / ns.slope.zw;
}
fn ns_beside_eye(d: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(dot(d, ns.right.xyz), dot(d, ns.up.xyz), -dot(d, ns.ahead.xyz));
}
fn ns_far_at(px: vec2<i32>) -> f32 {
    return textureLoad(ns_far, clamp(px, vec2<i32>(0), vec2<i32>(textureDimensions(ns_far)) - 1), 0).x;
}

// Which way the surface faces, from the pixels beside it: on each axis from the side whose step is the smaller,
// for the other may be another thing's.
fn ns_facing(at: vec2<f32>, p: vec3<f32>) -> vec3<f32> {
    let px = vec2<i32>(at);
    let r = ns_far_at(px + vec2<i32>(1, 0));
    let l = ns_far_at(px - vec2<i32>(1, 0));
    let d = ns_far_at(px + vec2<i32>(0, 1));
    let u = ns_far_at(px - vec2<i32>(0, 1));
    let x = select(p - ns_place(at - vec2<f32>(1.0, 0.0), l), ns_place(at + vec2<f32>(1.0, 0.0), r) - p, abs(r + p.z) <= abs(l + p.z));
    let y = select(p - ns_place(at - vec2<f32>(0.0, 1.0), u), ns_place(at + vec2<f32>(0.0, 1.0), d) - p, abs(d + p.z) <= abs(u + p.z));
    let n = normalize(cross(y, x));
    return select(n, -n, dot(n, p) > 0.0);
}

// The arc cosine, to 0.009 (Lagarde 2014, "Inverse trigonometric functions GPU optimization for AMD GCN
// architecture").
fn ns_acos(x: f32) -> f32 {
    let a = abs(x);
    let r = (1.5707963 - 0.156583 * a) * sqrt(max(1.0 - a, 0.0));
    return select(3.1415927 - r, r, x >= 0.0);
}

// How much light from everywhere a flat strip through the place takes between the eye's direction and `t`
// from it, when the surface faces `n` from it: the inner integral of Jimenez et al. 2016 ("Practical
// Realtime Strategies for Accurate Indirect Occlusion", equation 7).
fn ns_strip(t: f32, n: f32) -> f32 {
    return 0.25 * (cos(n) - cos(2.0 * t - n) + 2.0 * t * sin(n));
}

// The strip cut into 32 parts that take the same light each: a bit a part, set where something stands
// before it. A thing hides only what is behind its own thickness, so light passes under a table and
// between the legs of a chair (Therrien, Levesque and Gilet 2023, "Screen Space Indirect Lighting with
// Visibility Bitmask"). Rust twin: near_shade_tests.rs `strip`.
fn ns_free(at: vec2<f32>, p: vec3<f32>, n: vec3<f32>, turn: f32, grain: f32) -> f32 {
    let v = normalize(-p);
    let wide = ns.reach.x * ns.more.x / -p.z;
    if (wide < 1.5) {
        return 1.0;
    }
    let lines = i32(ns.up.w);
    // Seen from close, what shades a place is small and beside it: a lock of hair on a forehead, a lid, a collar.
    // The steps crowd towards the place then and there are up to two thirds more of them, or all but one would
    // pass over it (within two metres only, so a room costs what it did).
    let steps = i32(ns.right.w + clamp(floor(log2(wide / 320.0) * 1.5), 0.0, floor(ns.right.w * 0.7)));
    let crowd = 2.0 + 0.8 * clamp(log2(wide / 128.0), 0.0, 4.0);
    var free = 0.0;
    var all = 0.0;
    for (var l = 0; l < lines; l = l + 1) {
        let a = (f32(l) + turn) / f32(lines) * 3.1415927;
        let way = vec2<f32>(cos(a), sin(a));
        let along = vec3<f32>(way.x, -way.y, 0.0);
        let side = normalize(along - v * dot(along, v));
        let across = cross(side, v);
        let flat_n = n - across * dot(n, across);
        let len = max(length(flat_n), 1.0e-4);
        let lean = sign(dot(side, flat_n)) * ns_acos(clamp(dot(flat_n, v) / len, 0.0, 1.0));
        let first = lean - 1.5707963;
        let last = lean + 1.5707963;
        let below = ns_strip(first, lean);
        let whole = below + ns_strip(last, lean);
        var bits = 0u;
        for (var k = 0; k < steps; k = k + 1) {
            let t = (f32(k) + grain) / f32(steps);
            let off = pow(t, crowd) * wide + 1.0;
            let level = clamp(i32(log2(off) - 3.3), 0, i32(textureNumLevels(ns_far)) - 1);
            for (var s = -1.0; s < 1.5; s = s + 2.0) {
                let to = at + way * (off * s);
                if (any(to < vec2<f32>(0.0)) || any(to * ns.slope.zw >= vec2<f32>(1.0))) {
                    continue;
                }
                var q = min(vec2<i32>(to) >> vec2<u32>(u32(level)), vec2<i32>(textureDimensions(ns_far, level)) - 1);
                let far = textureLoad(ns_far, q, level).x;
                // Each of a smaller copy is one pixel of the whole picture (view_distance.wgsl cs_smaller): where
                // that one is, or a floor seen at a slant would shade itself.
                for (var up = 0; up < level; up = up + 1) {
                    q = q * 2 + vec2<i32>(q.y & 1, q.x & 1);
                }
                let to_it = ns_place(vec2<f32>(q) + 0.5, far) - p;
                let d = length(to_it);
                // Past its reach it shades nothing; the last third of the way fades by the grain. Nor does what
                // lies in the surface's own flat: near the horizon the pixel beside is metres of the same floor.
                if (d > ns.reach.x * (1.0 - 0.35 * grain) || dot(to_it, n) < 0.03 * d) {
                    continue;
                }
                let front = s * ns_acos(clamp(dot(to_it / d, v), -1.0, 1.0));
                let back = s * ns_acos(clamp(dot(normalize(to_it - v * ns.reach.y), v), -1.0, 1.0));
                let near_end = clamp(min(front, back), first, last);
                let far_end = clamp(max(front, back), first, last);
                let x = (below + sign(near_end) * ns_strip(near_end, lean)) / whole;
                let y = (below + sign(far_end) * ns_strip(far_end, lean)) / whole;
                let i = u32(clamp(x * 32.0 + turn, 0.0, 32.0));
                let j = u32(clamp(y * 32.0 + turn, 0.0, 32.0));
                if (j > i) {
                    let ones = select((1u << (j - i)) - 1u, 0xffffffffu, j - i > 31u);
                    bits = bits | (ones << min(i, 31u));
                }
            }
        }
        free = free + len * whole * (1.0 - f32(countOneBits(bits)) / 32.0);
        all = all + len * whole;
    }
    return free / max(all, 1.0e-4);
}

// Whether something stands on the way from here to the light, within a hand or two: the gap the shadow
// maps leave between a thing and its shadow. 1 = nothing.
fn ns_contact(p: vec3<f32>, n: vec3<f32>, l: vec3<f32>, far: f32, grain: f32) -> f32 {
    let one_px = -p.z / ns.more.x;
    let len = min(ns.reach.z, far);
    let steps = i32(ns.reach.w);
    // Off the surface by a pixel's width, or it would shade itself where it is seen at a slant.
    let start = p + n * (one_px + 0.0002);
    for (var k = 0; k < steps; k = k + 1) {
        let t = (f32(k) + grain) / f32(steps);
        // Short steps first: a lid stands two millimetres off the eye.
        let q = start + l * (pow(t, 2.2) * len);
        if (q.z > -0.02) {
            break;
        }
        let at = ns_pixel(q);
        if (any(at < vec2<f32>(0.0)) || any(at * ns.slope.zw >= vec2<f32>(1.0))) {
            break;
        }
        let under = -q.z - ns_far_at(vec2<i32>(at));
        if (under > one_px && under < ns.more.y + one_px) {
            // Towards its end it lets go to the shadow map's.
            return t * t;
        }
    }
    return 1.0;
}

// Where the light that lights this pixel most stands: 1 is the key light, 2 and on the lamps in their
// order. xyz the way there beside the eye, w how far.
fn ns_light(which: u32, world: vec3<f32>) -> vec4<f32> {
    if (which < 2u) {
        return vec4<f32>(ns_beside_eye(normalize(key_light_dir(world))), 1.0e6);
    }
    let i = which - 2u;
    var to = scene_lights[i].pos_intensity.xyz;
    if (scene_lights[i].spot.w < -1.5) {
        // A strip: its nearest place (light::line_light_closest_point).
        let ab = scene_lights[i].spot.xyz - to;
        to = to + ab * clamp(dot(world - to, ab) / max(dot(ab, ab), 1.0e-6), 0.0, 1.0);
    }
    let d = to - world;
    return vec4<f32>(ns_beside_eye(d / max(length(d), 1.0e-4)), length(d));
}

// A grain that no two neighbours share, moved on each frame (Jimenez 2014, "Next Generation Post Processing in
// Call of Duty: Advanced Warfare").
fn ns_grain(at: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(at + 5.588238 * ns.ahead.w, vec2<f32>(0.06711056, 0.00583715))));
}

// x how much of what comes from everywhere is left, y of the light that lights it most; zw which way it
// faces, for the smoothing.
@fragment
fn fs_near(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let share = textureLoad(ns_share, vec2<i32>(at.xy), 0).xy;
    let far = ns_far_at(vec2<i32>(at.xy));
    if (share.x == 0u || far > 5.0e4) {
        return vec4<f32>(1.0, 1.0, 0.5, 0.5);
    }
    let p = ns_place(at.xy, far);
    let n = ns_facing(at.xy, p);
    let turn = ns_grain(at.xy);
    let grain = ns_grain(at.yx + 47.0);
    var free = 1.0;
    if ((share.x & 255u) > 2u) {
        free = ns_free(at.xy, p, n, turn, grain);
    }
    var lit = 1.0;
    if ((share.x >> 8u) > 5u && share.y > 0u && ns.reach.w > 0.5) {
        let world = camera.view_pos.xyz + (ns.right.xyz * p.x + ns.up.xyz * p.y - ns.ahead.xyz * p.z);
        let light = ns_light(share.y, world);
        // `n` is the flat triangle's, and a smooth face is lit on triangles turned a little away from the light
        // too. The way to the light rises from the triangle by 0.15 at least: so one that lies along the light, or
        // just past it, asks what stands over it as its neighbours do, and neither shades itself nor stands out
        // bright among them. One turned well away is lit through, as a leaf is, and asks nothing.
        let turned = dot(light.xyz, n);
        if (turned > -0.45) {
            let way = normalize(light.xyz + n * max(0.15 - turned, 0.0));
            lit = mix(1.0, ns_contact(p, n, way, light.w, grain), smoothstep(-0.45, -0.25, turned));
            // A head close by has the Sun's shadows to a millimetre already (renderer/head_shade.rs).
            if (share.y < 2u && HAS_SHADOW_ATLAS && shadow_table[0].z > 1.5) {
                lit = mix(lit, 1.0, head_view_at(world).y);
            }
        }
    }
    return vec4<f32>(free, lit, gi_oct_encode(n) * 0.5 + 0.5);
}

// Smoothed over the pixels on the same surface, each answer dims its own share of the light. The blend
// multiplies.
@fragment
fn fs_near_over(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let px = vec2<i32>(at.xy);
    let share = textureLoad(ns_share, px, 0).xy;
    let from_all = f32(share.x & 255u) / 255.0;
    let from_one = f32(share.x >> 8u) / 255.0;
    if (from_all + from_one < 0.01) {
        discard;
    }
    let here = textureLoad(ns_shade, px, 0);
    let far = ns_far_at(px);
    let p = ns_place(at.xy, far);
    let n = gi_oct_decode(here.zw * 2.0 - 1.0);
    let r = i32(ns.more.w);
    let last = vec2<i32>(textureDimensions(ns_shade)) - 1;
    var sum = here.xy;
    var weight = 1.0;
    for (var y = -r; y <= r; y = y + 1) {
        for (var x = -r; x <= r; x = x + 1) {
            let q = px + vec2<i32>(x, y);
            if ((x == 0 && y == 0) || any(q < vec2<i32>(0)) || any(q > last)) {
                continue;
            }
            let s = textureLoad(ns_shade, q, 0);
            // On the same flat: off it by less than a part in two hundred of the way here, and facing alike.
            let off = abs(dot(ns_place(vec2<f32>(q) + 0.5, ns_far_at(q)) - p, n)) / far;
            let w = max(1.0 - off * 200.0, 0.0) * max(dot(gi_oct_decode(s.zw * 2.0 - 1.0), n), 0.0);
            sum = sum + s.xy * w;
            weight = weight + w;
        }
    }
    let left = sum / weight;
    // What stands round is lit too, and lights the corner between: a pale one goes less dark (the fit of
    // Jimenez et al. 2016, equation 10).
    let c = ns.more.z;
    let all = max(left.x, ((left.x * (2.0404 * c - 0.3324) + (0.6417 - 4.7951 * c)) * left.x + (2.7552 * c + 0.6903)) * left.x);
    let shade = 1.0 - from_all * (1.0 - all) - from_one * (1.0 - left.y);
    return vec4<f32>(vec3<f32>(max(shade, 0.0)), 1.0);
}
