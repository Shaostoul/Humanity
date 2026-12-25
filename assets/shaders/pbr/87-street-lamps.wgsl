// ── THE STREETS' LAMPS (ship generator rung 3g, 2026-12-23; docs/design/ship-generator.md section 9,
//    crates/humanity-ship/src/street_lamps.rs) ──
//
// A ring's streets have about 55,000 lamps, on a regular lattice. So there is no list to walk: the spot
// itself says which lamps stand near it, for every street of the ring at once, the one underfoot and the
// one overhead. `camera.street_lamps`: row 0 = the light (colour times strength), w = its reach (0 by day
// and off the ring, when none of this runs); row 1 = straight down at the camera, w = the lamps' height
// over the deck; then one row to each line of lamps: from the camera to one of its lamps along the ring
// and round it, and how far apart they stand each way (0: no such line).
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
    var lit = vec3<f32>(0.0);
    for (var i = 2; i < 6; i = i + 1) {
        let row = camera.street_lamps[i];
        if (row.z <= 0.0) {
            continue;
        }
        let apart = row.zw;
        let to = row.xy - vec2<f32>(a, round);
        var near = to - floor(to / apart + 0.5) * apart;
        // The lamps follow one another along the shorter of the two: the nearest, and the next past the spot.
        let next = select(vec2<f32>(apart.x, 0.0), vec2<f32>(0.0, apart.y), apart.y < apart.x);
        for (var k = 0; k < 2; k = k + 1) {
            if (dot(near, near) < lamp.w * lamp.w) {
                let to_lamp = along * near.x + side * near.y - fall * (down.w - over);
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
                }
            }
            near = near - next * select(-1.0, 1.0, dot(near, next) > 0.0);
        }
    }
    return lit;
}
