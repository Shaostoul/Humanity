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
// the camera is from the middle of the nearest town's avenue, from one of them to the next, and half of what they are wider;
// row 7 = how much farther round each of the avenues' two lines stands in a town's.
//
// They cast no shadows yet, and light nothing in a closed room (frag_tail asks).
fn street_lamps(p: vec3<f32>, n: vec3<f32>, v: vec3<f32>, albedo: vec3<f32>, metallic: f32, roughness: f32, f0: vec3<f32>) -> vec3<f32> {
    let lamp = camera.street_lamps[0];
    let down = camera.street_lamps[1];
    let along = normalize(camera.ring_light[1].xyz);
    let from_axis = p - camera.ring_light[0].xyz;
    let a = dot(from_axis, along);
    let out_there = from_axis - along * a;
    let r = max(length(out_there), 1.0e-3);
    let over = camera.ring_shade[0].w - r;
    let ends = camera.ring_shade[2].xy;
    // Off the deck, under it (the drawn deck's own error far away allowed for, as in ring_env), or higher
    // than the lamps, whose shades let nothing up.
    if (a < ends.x || a > ends.y || over > down.w || over < -min(0.3 + 0.002 * length(p - camera.view_pos.xyz), 4.0)) {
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
                    lit = lit + evaluate_light(dir, lamp.rgb, falls, n, v, albedo, metallic, roughness, f0);
                    // Through a leaf from behind, and the shine of a lawn's blade (81-leaves.wgsl).
                    if (g_through.g > 0.0) {
                        lit = lit + thin_transmit(dir, lamp.rgb, falls, g_leaf_n, g_through, 1.0);
                    }
                    if (g_blade > 0.0) {
                        lit = lit + blade_shine(dir, lamp.rgb, falls, v, f0);
                    }
                }
            }
            near = near - next * select(-1.0, 1.0, dot(near, next) > 0.0);
        }
    }
    return lit;
}
