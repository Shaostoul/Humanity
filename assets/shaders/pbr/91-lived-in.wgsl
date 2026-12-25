// ── LIVED IN, BY RULE ── (2026-12-24, humanity_core::surface_fineness `Lived`, docs/design/surface-relief.md)
// What time leaves on a surface, worked out at the pixel from what is known there: which way it faces, how high it
// stands over the ground beside it, whether the sky is open over it, and how far its edges are. Nothing is placed by hand.
//   moss       cushions in joints, at the foot, in hollows and where little sky comes; from there over tops. On a floor in its joints alone
//   lichen     round colonies on bare stone in the open
//   splash     soil the rain throws up, on the lowest 20 cm
//   streaks    where rain runs down from an upper edge
//   worn       paint gone from the edges people touch, and what is under it
//   dust       indoors, on tops and along inner corners
// material.relief[3] and [4] say how much of each a look has.

fn lived_on() -> bool {
    return camera.relief[2].z > 1.5 && (dot(material.relief[3], vec4<f32>(1.0)) > 0.0 || material.relief[4].x + material.relief[4].y > 0.0);
}

// How wide a cushion of moss is, metres.
const TUFT_M: f32 = 0.011;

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

// Colonies of lichen about `size` metres apart: x how far inside one (1 its middle, 0 outside), y which kind it is. Each
// keeps inside its own cell, so one cell is all there is to ask; two such grids, one askew, and nobody sees either.
fn lichen_spots(p: vec3<f32>, size: f32, share: f32) -> vec2<f32> {
    let q = p / size;
    let cell = floor(q);
    // Whole numbers in a float's lowest bits, as in `simplex_at`.
    let k = bitcast<vec3<u32>>(cell + 12582912.0);
    var h = k.x * 0x27D4EB2Du + k.y * 0x165667B1u + k.z * 0x9E3779B1u;
    h = (h ^ (h >> 15u)) * 0x7FEB352Du;
    h = h ^ (h >> 16u);
    let at = three_of(h);
    // Whether there is one here, and how wide it is: another mix of the same bits.
    let more = three_of((h * 0x846CA68Bu) >> 2u);
    if (more.z > share) {
        return vec2<f32>(0.0);
    }
    // Many small ones and a few large; where they thrive, more large ones.
    let wide = 0.12 + 0.37 * mix(more.x * more.x, more.x, share);
    return vec2<f32>(1.0 - length(q - cell - wide - (1.0 - 2.0 * wide) * at) / wide, at.y);
}

// `up`: away from the ground here; `over`: metres above it; `sky`: the share of the open sky seen, 0 indoors.
// `most` = moss, lichen, splash, streaks; `rest` = worn, dust, and how high the fine bumps are here (-1 to 1).
fn lived_in(at: Near, n: vec3<f32>, up: vec3<f32>, over: f32, sky: f32, most: vec4<f32>, rest: vec3<f32>, under: vec3<f32>, look: NearLook) -> NearLook {
    var out = look;
    let wide = max(length(at.own_dx), length(at.own_dy));
    // Two sizes of patches break every border up, the smaller one the surface's own bumps where it has any that size; the
    // finest bumps roughen it.
    let broad = simplex(at.own / 0.34) * (1.0 - smoothstep(0.1, 0.25, wide));
    var fine = look.told.x;
    if (wide >= 0.03) {
        fine = 0.0;
    } else if (fine == NOT_TOLD) {
        fine = simplex(at.own / 0.045 + vec3<f32>(9.1)) * (1.0 - smoothstep(0.012, 0.03, wide));
    }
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
    // How near the nearest joint is, 1 in it: between two stones, or two plates of one face.
    let joint = exp(-g_joint.x / 0.010) * g_joint.y;
    let seam = max(exp(-outer / 0.016), joint);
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
        let run = simplex((at.own - rise * high) / 0.035 + rise * (high / 1.2));
        let share = smoothstep(0.05, 0.75, run + 0.25 * broad) * exp(-below / 0.45) * most.w;
        out.albedo = out.albedo * mix(vec3<f32>(1.0), vec3<f32>(0.42, 0.40, 0.36), share);
    }
    // Lichen, pale and dry, on what the sky sees.
    if (most.y > 0.0 && sky > 0.0) {
        var ragged = look.told.y;
        if (wide >= 0.012) {
            ragged = 0.0;
        } else if (ragged == NOT_TOLD) {
            ragged = simplex(at.own / 0.018 + vec3<f32>(4.3)) * (1.0 - smoothstep(0.004, 0.012, wide));
        }
        // Lobed, never round.
        let spread = at.own + 0.014 * vec3<f32>(fine, broad, -fine) + 0.006 * ragged;
        // More of it where the sky is open and the stone is dry, in patches; each on one stone, for it does not grow over a joint.
        let dry = smoothstep(0.004, 0.022, outer + 0.006 * ragged) * (1.0 - joint);
        let much = clamp(most.y * (0.55 + 0.55 * broad + 0.45 * faces_up) * smoothstep(0.05, 0.45, sky), 0.0, 0.9);
        let small = lichen_spots(spread, 0.055, much);
        let askew = vec3<f32>(0.8 * spread.x + 0.6 * spread.y, 0.48 * spread.x - 0.64 * spread.y + 0.6 * spread.z, 0.36 * spread.x - 0.48 * spread.y - 0.8 * spread.z);
        let large = lichen_spots(askew + vec3<f32>(3.7), 0.095, much);
        let spot = select(small, large, large.x > small.x);
        // A colony is thin in its middle, where it has died, and thickest at its rim.
        let share = smoothstep(0.0, 0.10, spot.x + 0.06 * ragged) * step(0.004, spot.x) * (1.0 - 0.45 * smoothstep(0.35, 0.9, spot.x)) * (0.62 + 0.38 * ragged) * dry;
        let kind = select(select(vec3<f32>(0.44, 0.46, 0.38), vec3<f32>(0.30, 0.32, 0.27), spot.y > 0.45), vec3<f32>(0.42, 0.31, 0.07), spot.y > 0.82);
        out.albedo = mix(out.albedo, kind, clamp(share, 0.0, 1.0) * 0.7);
        out.roughness = mix(out.roughness, 0.95, clamp(share, 0.0, 1.0));
    }
    // Moss (2026-12-25: it was a thin green wash over the middles of tops, and lay over whole squares).
    if (most.x > 0.0 && sky > 0.0) {
        // It begins where water stays and no foot comes: in joints, at the foot of things, in hollows, and more in a corner that sees
        // less sky than its way of facing would in the open; what stands proud goes without. It grows out from there over tops.
        // The open middle of a floor has none.
        let top = max(faces_up, 0.0);
        let trodden = smoothstep(0.85, 0.97, faces_up) * (1.0 - smoothstep(0.06, 0.25, over));
        let shade = clamp(1.0 - sky / (0.55 + 0.45 * top), 0.0, 1.0);
        let damp = 0.50 * top * (1.0 - trodden) + 0.40 * shade + 0.45 * exp(-below / 0.04) + 0.50 * seam + 0.4 * exp(-over / 0.12) * (1.0 - top) + 0.45 * g_relief_low.x * g_relief_low.y - 0.55 * trodden * (1.0 - seam);
        // Its cushions: noise folded at its middle, round tops with creases between them.
        var tuft = 0.5;
        var slope = vec3<f32>(0.0);
        if (wide < TUFT_M * 0.6) {
            let told = simplex_slope(at.own / TUFT_M);
            let seen = 1.0 - smoothstep(TUFT_M * 0.2, TUFT_M * 0.6, wide);
            tuft = mix(0.5, min(abs(told.w) * 2.4, 1.0), seen);
            slope = told.xyz * (sign(told.w) * seen * 0.45);
        }
        // Whole up to a ragged edge, tuft by tuft; from afar as soft as a pixel is wide.
        let share = smoothstep(1.0, 1.05 + min(wide * 12.0, 0.25), damp + broad * 0.7 - fine * 0.22 - rest.z * 0.16 + (tuft - 0.5) * 0.2 + most.x * 1.56 - 0.505);
        let green = mix(vec3<f32>(0.018, 0.030, 0.005), vec3<f32>(0.075, 0.110, 0.018), tuft) + vec3<f32>(0.045, 0.040, 0.004) * max(broad + fine * 0.5, 0.0);
        out.albedo = mix(out.albedo, green, share);
        out.roughness = mix(out.roughness, 1.0, share);
        // Soft over what it lies on, with its own cushions.
        var turned = n;
        if (abs(area) > 1.0e-20) {
            turned = normalize(n - (a * dot(slope, at.own_dx) + b * dot(slope, at.own_dy)) / area);
        }
        out.normal = normalize(mix(out.normal, turned, 0.85 * share));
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
