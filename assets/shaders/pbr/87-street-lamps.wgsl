// ── THE STREETS' LAMPS (ship generator rung 3g, 2026-12-23; docs/design/ship-generator.md section 9,
//    crates/humanity-ship/src/street_lamps.rs) ──
//
// A ring's streets have about 55,000 lamps, on a regular lattice. So there is no list to walk: the spot
// itself says which lamps stand near it, for every street of the ring at once, the one underfoot and the
// one overhead. `camera.street_lamps`: row 0 = the light (colour times strength), w = its reach (0 by day
// and off the ring, when none of this runs); row 1 = straight down at the camera, w = the lamps' height
// over the deck; then one row to each line of lamps, two along the streets round the ring and two along the avenues:
// from the camera to one of its lamps along the ring, where they stand round it, and how far apart along and round
// (0: no such line). Round the ring is counted EVENED (sizing.rs `WaysRound::evened`): the town centres' avenues are wider
// than the others, and with that taken out of their middles every block is as long as the next. Row 6 = how far round
// the camera is from the middle of the nearest town's avenue, from one of them to the next, and half of what they are wider,
// w = what the ring's floor sends back of the light on it over all, 8 bits a colour as its square root; row 7 = how much farther
// round each of the avenues' two lines stands in a town's, z = half a side of a lamp's light, taken as a square.
//
// They cast no shadows yet, and light nothing in a closed room (frag_tail asks).
//
// WHAT THE LIT GROUND SENDS BACK UP (2026-12-25). Under a lamp the paving is by far the brightest thing about, and at night
// it is all that lights a chin, the underside of a table or the side of a face turned from the lamp: without it those
// were black. A lamp's light on the ground, sent back as chalk sends it and added up over the whole pool, falls on a level
// patch facing down `over` metres above as the lamp's own light would fall on the floor from STREET_BACK_UP of that height
// higher, times STREET_BACK: on average within 5% of the most there is at that height, from 0.3 m to 7 m up, and
// within 16% at worst (renderer/street_light.rs adds the pool up and compares). That sum is left in g_street_back, irradiance over pi for a
// floor that sent back everything; `street_back` gives a surface its part.
const STREET_BACK: f32 = 1.15;
const STREET_BACK_UP: f32 = 0.6;
var<private> g_street_back: vec3<f32> = vec3<f32>(0.0);
// What of it falls on a surface at `p` facing `n`, which sees so much of the ground, by colour over the floor's average
// (`seen`, ring_visibility): as ring_env weighs a day's.
fn street_back(p: vec3<f32>, n: vec3<f32>, seen: vec3<f32>) -> vec3<f32> {
    let packed = u32(camera.street_lamps[6].w);
    let root = vec3<f32>(vec3<u32>(packed >> 16u, (packed >> 8u) & 255u, packed & 255u)) / 255.0;
    return g_street_back * root * root * seen * (0.5 - 0.5 * dot(n, ring_up(p).xyz));
}
// The same where a mirror sees it: along `d` from `p`, by a lobe whose edge between ground and sky is `soft` wide (ring_seen, 86-shiny.wgsl).
fn street_seen(d_up: f32, soft: f32, seen: vec3<f32>) -> vec3<f32> {
    let packed = u32(camera.street_lamps[6].w);
    let root = vec3<f32>(vec3<u32>(packed >> 16u, (packed >> 8u) & 255u, packed & 255u)) / 255.0;
    return g_street_back * root * root * seen * (1.0 - smoothstep(-soft, soft, d_up));
}
// THE LAMPS THAT ARE NO STREET'S (2026-12-26): a square's own, a garden's. They are lamps like a room's, one by one in the light loop
// (frag_tail), and what they lit sent nothing back: whoever stood between them had black hair and a black face on the side turned
// away. Each that hangs in the open (light.rs `in_the_open`) adds its pool here by the same sum, in g_lamps_back, and frag_tail puts the two
// together where no room's own light has them already.
var<private> g_lamps_back: vec3<f32> = vec3<f32>(0.0);
// Straight up from `p` and how high over a ring's deck it is, metres; w under -1 for what is on none.
fn over_deck(p: vec3<f32>) -> vec4<f32> {
    let up = ring_up(p);
    if (up.w < 0.5) {
        return vec4<f32>(0.0, 0.0, 0.0, -9.0);
    }
    return vec4<f32>(up.xyz, camera.ring_shade[0].w - dot(camera.ring_light[0].xyz - p, up.xyz));
}
// `to` = from the spot to the lamp, `deck` = over_deck's answer for the spot, `light` = the lamp's colour times its strength toward the ground.
fn lamp_back(to: vec3<f32>, deck: vec4<f32>, light: vec3<f32>, reach: f32) {
    let above = dot(to, deck.xyz);
    let high = above + deck.w;
    if (high < 0.3 || deck.w < -0.3) {
        return;
    }
    let rise = high + STREET_BACK_UP * max(deck.w, 0.0);
    let far2 = max(dot(to, to) - above * above, 0.0) + rise * rise;
    let x = far2 / (reach * reach);
    let left = max(1.0 - x * x, 0.0);
    g_lamps_back = g_lamps_back + light * (left * left / (1.0 + far2) * rise * inverseSqrt(far2) * STREET_BACK / PI);
}
fn street_lamps(p: vec3<f32>, flat_n: vec3<f32>, n: vec3<f32>, v: vec3<f32>, albedo: vec3<f32>, metallic: f32, roughness: f32, f0: vec3<f32>, ao: f32) -> vec3<f32> {
    let lamp = camera.street_lamps[0];
    let down = camera.street_lamps[1];
    let along = normalize(camera.ring_light[1].xyz);
    let from_axis = p - camera.ring_light[0].xyz;
    let a = dot(from_axis, along);
    let out_there = from_axis - along * a;
    let r = max(length(out_there), 1.0e-3);
    let over = camera.ring_shade[0].w - r;
    let ends = camera.ring_shade[2].xy;
    // Off the deck, under it (the drawn deck's own error far away allowed for, as in ring_env), or so high that
    // not even what the ground sends back gets there; the lamps' shades let nothing up.
    if (a < ends.x || a > ends.y || over > lamp.w || over < -min(0.3 + 0.002 * length(p - camera.view_pos.xyz), 4.0)) {
        return vec3<f32>(0.0);
    }
    let fall = out_there / r;
    let side = cross(fall, along);
    let round = camera.ring_shade[0].w * atan2(dot(fall, cross(down.xyz, along)), dot(fall, down.xyz));
    // Where the spot is among the avenues, then evened.
    let evens = camera.street_lamps[6];
    var u = evens.x + round;
    u = u - floor(u / evens.y + 0.5) * evens.y;
    let v_even = u - clamp(u, -evens.z, evens.z);
    var lit = vec3<f32>(0.0);
    var back = 0.0;
    let rise = down.w + STREET_BACK_UP * max(over, 0.0);
    for (var i = 2; i < 6; i = i + 1) {
        let row = camera.street_lamps[i];
        if (row.z <= 0.0) {
            continue;
        }
        let apart = row.zw;
        let to = row.xy - vec2<f32>(a, v_even);
        var near = to - floor(to / apart + 0.5) * apart;
        // The lamps follow one another along the shorter of the two: the nearest, and the next past the spot.
        let next = select(vec2<f32>(apart.x, 0.0), vec2<f32>(0.0, apart.y), apart.y < apart.x);
        for (var k = 0; k < 2; k = k + 1) {
            // Its own place round the ring, a town's avenue's lamps where they stand there, and the width put back.
            var at = v_even + near.y;
            if (i > 3 && abs(at) < 0.5 * apart.y) {
                at = at + camera.street_lamps[7][i - 4];
            }
            let is = vec2<f32>(near.x, at + sign(at) * evens.z - u);
            if (dot(is, is) < lamp.w * lamp.w) {
                let to_lamp = along * is.x + side * is.y - fall * (down.w - over);
                let dist = max(length(to_lamp), 1.0e-3);
                let dir = to_lamp / dist;
                // The shade: all of its light well under it, none level with it.
                let shaded = smoothstep(0.0, 0.25, -dot(dir, fall));
                // Eased to nothing at its reach as every lamp is (light::falloff).
                let reach_x = dist / lamp.w;
                let left = max(1.0 - reach_x * reach_x * reach_x * reach_x, 0.0);
                let falls = left * left / (1.0 + dist * dist) * shaded;
                if (falls > 0.0) {
                    if (HAS_FINISHES && g_finish) {
                        // Skin takes light past the edge of its shade, cloth shines along its fibres, and an eye shows the
                        // lamp itself, as under every lamp of a room (88-surface-finishes.wgsl).
                        lit = lit + finish_light(p, flat_n, dir, lamp.rgb * skin_sees(dir), falls, n, v, albedo, metallic, roughness, f0, ao,
                            p + to_lamp, dist, vec4<f32>(fall, camera.street_lamps[7].z));
                    } else {
                        lit = lit + evaluate_light(dir, lamp.rgb, falls, n, v, albedo, metallic, roughness, f0);
                    }
                    // Through a leaf from behind, and the shine of a lawn's blade (81-leaves.wgsl).
                    if (g_leaf_through.g > 0.0) {
                        lit = lit + thin_transmit(dir, lamp.rgb, falls, g_leaf_n, g_leaf_through, 1.0);
                    }
                    if (g_blade > 0.0) {
                        lit = lit + blade_shine(dir, lamp.rgb, falls, v, f0);
                    }
                }
                let far2 = dot(is, is) + rise * rise;
                let back_x = far2 / (lamp.w * lamp.w);
                let back_left = max(1.0 - back_x * back_x, 0.0);
                back = back + back_left * back_left / (1.0 + far2) * rise * inverseSqrt(far2);
            }
            near = near - next * select(-1.0, 1.0, dot(near, next) > 0.0);
        }
    }
    g_street_back = lamp.rgb * (back * STREET_BACK / PI);
    return lit;
}
