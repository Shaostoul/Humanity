// ── LIVED IN, BY RULE ── (2026-12-24, humanity_core::surface_fineness `Lived`, docs/design/surface-relief.md)
// What time leaves on a surface, worked out at the pixel from what is known there: which way it faces, how high it
// stands over the ground beside it, whether the sky is open over it, and how far its edges are. Nothing is placed by hand.
//   moss       on tops, over their edges, in joints and at the foot
//   lichen     round colonies on bare stone in the open
//   splash     soil the rain throws up, on the lowest 20 cm
//   streaks    where rain runs down from an upper edge
//   worn       paint gone from the edges people touch, and what is under it
//   dust       indoors, on tops and along inner corners
// material.relief[3] and [4] say how much of each a look has.

fn lived_on() -> bool {
    return camera.relief[2].z > 1.5 && (dot(material.relief[3], vec4<f32>(1.0)) > 0.0 || material.relief[4].x + material.relief[4].y > 0.0);
}

// How far beside a wall its ground is looked for, metres.
const FOOT_M: f32 = 0.45;

// The look of the place `p`, facing `flat_n`, with what time has left on it.
fn lived_here(at: Near, p: vec3<f32>, flat_n: vec3<f32>, frag_up: vec3<f32>, frag_xy: vec2<f32>, look: NearLook) -> NearLook {
    let deck = ring_up(p);
    var up = frag_up;
    if (deck.w > 0.5) {
        up = deck.xyz;
    }
    if (dot(up, up) < 0.5) {
        return look;
    }
    up = normalize(up);
    var there = vec2<f32>(1.0e3, 0.0);
    if (HAS_SHADOW_ATLAS && shadow_table[1].x > 0.5) {
        // Each pixel a little to its own side, so no edge of the view's squares shows.
        var chance = 0.5;
        if (taa_hashed()) {
            chance = taa_hash_threshold(frag_xy);
        }
        let side = normalize(cross(up, select(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), abs(up.x) > 0.9)));
        let slant = (side * cos(chance * 6.2831853) + cross(up, side) * sin(chance * 6.2831853)) * 0.25 * sqrt(fract(chance * 7.0));
        let lean = flat_n - up * dot(flat_n, up);
        there = stands_over(p, lean * FOOT_M + slant * 0.6, flat_n * 0.15 + up * 0.1 + slant);
    }
    // What stands higher beside it (a bed, a step) is no ground of its own to be splashed from.
    let over = select(there.x, 1.0e3, there.x < -0.15);
    let sky = there.y * (0.55 + 0.45 * max(dot(flat_n, up), 0.0));
    let paint = u32(material.relief[4].z + 0.5);
    let under = pow(vec3<f32>(f32(paint >> 16u), f32((paint >> 8u) & 255u), f32(paint & 255u)) / 255.0, vec3<f32>(2.2));
    return lived_in(at, flat_n, up, max(over, 0.0), sky, material.relief[3], vec3<f32>(material.relief[4].xy, look.high), under, look);
}

// Colonies of lichen about `size` metres apart: x how far inside one (1 its middle, 0 outside), y which kind it is. Their
// edges are as ragged as `rough` (metres of it) makes them.
fn lichen_spots(p: vec3<f32>, size: f32, share: f32) -> vec2<f32> {
    let q = p / size;
    let cell = floor(q - vec3<f32>(0.5));
    var best = vec2<f32>(0.0);
    for (var i = 0; i < 8; i = i + 1) {
        let c = cell + vec3<f32>(f32(i & 1), f32((i >> 1u) & 1), f32(i >> 2u));
        let k = vec3<i32>(c);
        let a = lattice_hash(vec2<i32>(k.x + k.z * 57, k.y));
        let b = lattice_hash(vec2<i32>(k.x + k.z * 57 + 311, k.y + 71));
        let d = lattice_hash(vec2<i32>(k.x - k.z * 57 + 997, k.y + 23));
        if (a > share) {
            continue;
        }
        let wide = 0.16 + 0.42 * d * d;
        let inside = 1.0 - length(q - c - vec3<f32>(0.2) - 0.6 * vec3<f32>(fract(a * 37.0), b, d)) / wide;
        best = select(best, vec2<f32>(inside, b), inside > best.x);
    }
    return best;
}

// `up`: away from the ground here; `over`: metres above it; `sky`: the share of the open sky seen, 0 indoors.
// `most` = moss, lichen, splash, streaks; `rest` = worn, dust, and how high the fine bumps are here (-1 to 1).
fn lived_in(at: Near, n: vec3<f32>, up: vec3<f32>, over: f32, sky: f32, most: vec4<f32>, rest: vec3<f32>, under: vec3<f32>, look: NearLook) -> NearLook {
    var out = look;
    let wide = max(length(at.own_dx), length(at.own_dy));
    // Two sizes of patches break every border up; the finest bumps roughen it.
    let broad = simplex_slope(at.own / 0.34).w * (1.0 - smoothstep(0.1, 0.25, wide));
    let fine = simplex_slope(at.own / 0.045 + vec3<f32>(9.1)).w * (1.0 - smoothstep(0.012, 0.03, wide));
    let edgy = broad * 0.6 + fine * 0.35 + rest.z * 0.25;
    let faces_up = dot(n, up);
    // How far the nearest outer edge is, how far below an upper one this is, how far an inner one is: metres.
    var outer = 1000.0;
    var below = 1000.0;
    var inner = 1000.0;
    let a = cross(at.p_dy, n);
    let b = cross(n, at.p_dx);
    let area = dot(at.p_dx, a);
    if (abs(area) > 1.0e-20) {
        for (var i = 0; i < 4; i = i + 1) {
            let told = at.edges[i];
            if (told == 0.0 || abs(told) > 400.0) {
                continue;
            }
            let grows = (a * at.edges_dx[i] + b * at.edges_dy[i]) / area;
            let fast = max(length(grows), 1.0e-6);
            let far = abs(told) / fast;
            if (told < 0.0) {
                inner = min(inner, far);
                continue;
            }
            outer = min(outer, far);
            if (dot(grows, up) / fast < -0.6) {
                below = min(below, far);
            }
        }
    }
    // Paint worn through, from the edge inwards.
    if (rest.x > 0.0) {
        let bare = 1.0 - smoothstep(0.0, 1.0, outer / (0.018 * rest.x) - edgy * 1.6);
        out.albedo = mix(out.albedo, under, bare * 0.9);
        out.roughness = mix(out.roughness, 0.85, bare);
    }
    // Streaks: thin across, long down, from an upper edge.
    if (most.w > 0.0 && sky > 0.0 && faces_up < 0.5 && below < 900.0) {
        // Up along the surface, as the mesh itself lies.
        let rise = normalize(at.own_dx * (dot(a, up) / area) + at.own_dy * (dot(b, up) / area) + vec3<f32>(1.0e-9));
        let high = dot(at.own, rise);
        let run = simplex_slope((at.own - rise * high) / 0.035 + rise * (high / 1.2)).w;
        let share = smoothstep(0.05, 0.75, run + 0.25 * broad) * exp(-below / 0.45) * most.w;
        out.albedo = out.albedo * mix(vec3<f32>(1.0), vec3<f32>(0.42, 0.40, 0.36), share);
    }
    // Lichen, pale and dry, on what the sky sees.
    if (most.y > 0.0 && sky > 0.0) {
        let ragged = simplex_slope(at.own / 0.018 + vec3<f32>(4.3)).w * (1.0 - smoothstep(0.004, 0.012, wide));
        let spread = at.own + 0.007 * vec3<f32>(fine, broad, -fine) + 0.0035 * ragged;
        // More of it where the sky is open and the stone is dry, in patches.
        let much = clamp(most.y * (0.42 + 0.45 * broad + 0.35 * faces_up) * smoothstep(0.05, 0.45, sky), 0.0, 0.9);
        let small = lichen_spots(spread, 0.05, much);
        let large = lichen_spots(spread * 0.9 + vec3<f32>(3.7), 0.14, much * 0.75);
        let spot = select(small, large, large.x > small.x);
        // A colony is thin in its middle, where it has died, and thickest at its rim.
        let share = smoothstep(0.0, 0.10, spot.x + 0.06 * ragged) * step(0.004, spot.x) * (1.0 - 0.45 * smoothstep(0.35, 0.9, spot.x)) * (0.75 + 0.25 * ragged);
        let kind = select(select(vec3<f32>(0.44, 0.46, 0.38), vec3<f32>(0.30, 0.32, 0.27), spot.y > 0.45), vec3<f32>(0.42, 0.31, 0.07), spot.y > 0.82);
        out.albedo = mix(out.albedo, kind, clamp(share, 0.0, 1.0) * 0.8);
        out.roughness = mix(out.roughness, 0.95, clamp(share, 0.0, 1.0));
    }
    // Moss: on tops first, then down the sides that little sky reaches; hollows before ridges.
    if (most.x > 0.0 && sky > 0.0) {
        // Water stands on tops, runs over their edges and stays in the joints and by the ground.
        let damp = max(faces_up, 0.0) * 0.75 + (1.0 - sky) * 0.25 + 0.55 * exp(-below / 0.045) + 0.35 * exp(-outer / 0.012) + 0.4 * exp(-over / 0.12) + 0.45 * g_relief_low.x * g_relief_low.y;
        let share = smoothstep(1.0, 1.3, damp + edgy * 0.75 + broad * 0.35 - rest.z * 0.35 + most.x * 0.55);
        out.albedo = mix(out.albedo, mix(vec3<f32>(0.045, 0.062, 0.014), vec3<f32>(0.13, 0.16, 0.035), clamp(0.5 + fine * 0.6, 0.0, 1.0)), share * 0.92);
        out.roughness = mix(out.roughness, 1.0, share);
        // A cushion: softer than what it lies on.
        out.normal = normalize(mix(out.normal, n, 0.5 * share));
    }
    // Soil thrown up by rain.
    if (most.z > 0.0 && sky > 0.0) {
        let share = (1.0 - smoothstep(0.02, 0.20, over + edgy * 0.09)) * (1.0 - smoothstep(0.5, 0.9, faces_up)) * most.z;
        out.albedo = mix(out.albedo, vec3<f32>(0.105, 0.075, 0.048), share * 0.7);
        out.roughness = mix(out.roughness, 0.97, share);
    }
    // Dust: a film on tops indoors, thicker into inner corners.
    if (rest.y > 0.0) {
        let share = max(smoothstep(0.6, 0.95, faces_up) * (1.0 - sky) * (0.30 + 0.25 * broad), exp(-inner / 0.03) * (0.6 + 0.4 * edgy)) * rest.y;
        out.albedo = mix(out.albedo, vec3<f32>(0.33, 0.30, 0.26), clamp(share, 0.0, 1.0) * 0.7);
        out.roughness = mix(out.roughness, 0.95, clamp(share, 0.0, 1.0));
    }
    return out;
}
