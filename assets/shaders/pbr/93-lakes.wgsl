// ── LAKES, PONDS AND RIVERS (2026-12-23, src/engine/map_lakes.rs; docs/design/water-rendering.md section 2.8) ──
//
// A lake is a flat sheet at its own height, drawn with the sea (renderer/clear_water.rs) and shaded with what the
// sea has: it bends what lies under it, mirrors its far shore, and glitters. Three things are its own. Its waves
// are as long as the wind can raise over that much water, so a pond ripples where the sea rolls. It is as clear
// as that lake is, from how deep a white disc can be seen in it. And nothing else in the picture knows of it
// (the sea's laws work from the height over the sea), so what the water takes of the light, on its way down to
// the bottom and back up to the eye, is worked out here.
//
// The sheet's uv says which lake: x = how many times finer its waves are than the sea's (a whole number), y = how
// deep a white disc can be seen, metres (the Secchi depth). `material.base_color` = the light deep water of it
// sends back, a share of what falls on it, by colour. A lake is of the sea's type, 16, with `material.params.w` 1.

// What the water takes of each colour a metre. Daylight fails by `1.7 / Secchi depth` a metre (Poole and Atkins
// 1929; Idso and Gilbert 1974 found it holds in lakes and ponds too). Which colours go first is the water's own
// share, red (pure water: 0.3 a metre, next to nothing of green and blue), and what is in it: brown stuff from
// leaves and soil, and algae, which take blue most and green least. These shares are judged, not measured.
fn lake_takes(seen_m: f32) -> vec3<f32> {
    let k = 1.7 / max(seen_m, 0.1);
    return vec3<f32>(0.28, 0.035, 0.01) + k * vec3<f32>(0.75, 0.80, 1.45);
}

// The lake's light at `p`, at this frame's exposure: `up` straight up there, `n` the way its waves lean the
// surface, `sun_down` the Sun's way down there (turned at the surface), `parts` from water_parts
// (20-surface-detail.wgsl), `afar` the lake as it is drawn from afar.
fn lake_near(p: vec3<f32>, frag: vec2<f32>, up: vec3<f32>, n: vec3<f32>, view_dir: vec3<f32>, parts: WaterParts,
    seen_m: f32, sunlit: f32, sun_l: vec3<f32>, afar: vec3<f32>) -> vec3<f32> {
    let here = sea_on_screen(p);
    let ray = -view_dir;
    let from_eye = length(p - camera.view_pos.xyz);
    let bent = refract(ray, n, 1.0 / SEA_INDEX);
    let behind = sea_behind(p, ray, bent, here);
    // How far the light comes up through the water, along the bent line, and how deep the bottom lies there: from
    // how much farther ahead of the eye the picture says it is.
    let farther = behind.wet * here.z / max(from_eye, 1.0e-3);
    let wet = farther / max(sea_on_screen(p + bent).z - here.z, 0.1);
    let depth = wet * abs(dot(bent, up));
    // Down it came from the Sun and from all of the sky: a fifth farther than straight down, as in the sea.
    var left = exp(-lake_takes(seen_m) * (wet + depth * 1.2));
    if (behind.found < 0.5) {
        left = vec3<f32>(0.0); // no bottom in the picture: water all the way
    }
    // The haze between belongs to the lake as well as to what the picture shows through it: count it once.
    let haze = light_seen(aerial_apply(vec3<f32>(0.0), p));
    // The waves' net of light on a shallow bottom, on the Sun's share of what lights it.
    var net = 1.0;
    let rise = dot(sun_l, up);
    if (sunlit > 0.01 && rise > 0.05 && depth < 14.0 / g_ripple && from_eye < 90.0) {
        let down = refract(-sun_l, up, 1.0 / SEA_INDEX);
        net = mix(1.0, sea_net(p + bent * wet, down, up, depth), 0.8 * sunlit);
    }
    let bottom = max(behind.light - haze, vec3<f32>(0.0)) * left * net;
    // No water, no shine: at its edge it goes in the last few centimetres.
    let edge = smoothstep(0.0, 0.05, depth);
    let back = parts.turns_back * edge;
    let reach = (1.0 - smoothstep(3000.0, 6000.0, from_eye)) * (1.0 - smoothstep(1200.0, 1900.0, dot(camera.view_pos.xyz - p, up)));
    let seen = sea_mirrors_above(p, parts.mirrored, up, sea_grain(frag)) * vec4<f32>(1.0, 1.0, 1.0, reach);
    let added = parts.body * (1.0 - left) * (1.0 - back) + parts.sky * (back * (1.0 - seen.a)) + parts.glint * edge;
    let near = light_seen(aerial_apply(added, p)) + bottom * (1.0 - back) + max(seen.rgb - haze, vec3<f32>(0.0)) * (back * seen.a);
    return mix(near, afar, smoothstep(SEA_CLEAR_FROM, SEA_CLEAR_TO, from_eye));
}

// The lake from under its surface: the world above in one circle, the bottom mirrored outside it. The water
// between is not drawn (only the sea's is: underwater_apply).
fn lake_from_below(p: vec3<f32>, frag: vec2<f32>, n: vec3<f32>, view_dir: vec3<f32>, own: vec3<f32>) -> vec3<f32> {
    let ray = -view_dir;
    let c = clamp(dot(-n, view_dir), 0.0, 1.0);
    let sin2 = SEA_INDEX * SEA_INDEX * (1.0 - c * c);
    var back = 1.0;
    var above = vec3<f32>(0.0);
    if (sin2 < 1.0) {
        back = sea_turns_back(sqrt(1.0 - sin2));
        above = sea_behind(p, ray, refract(ray, -n, SEA_INDEX), sea_on_screen(p)).light;
    }
    let seen = sea_mirrors(p, reflect(ray, -n), sea_grain(frag));
    return above * (1.0 - back) + mix(light_seen(own), seen.rgb, seen.a) * back;
}

fn lake_shell(in: VertexOutput) -> vec4<f32> {
    let p = in.world_position;
    let up = normalize(in.world_normal);
    let to_eye = camera.view_pos.xyz - p;
    let view_dir = normalize(to_eye);
    let from_eye = max(length(to_eye), 0.1);
    let from_below = dot(up, view_dir) < 0.0;
    let pictured = sea_has_picture();
    if (pictured) {
        // Something stands in front of this piece of the lake: the shore, a boat, a swimmer.
        let here = sea_on_screen(p);
        if (sea_far_at(here.xy) < here.z) { discard; }
    }
    // The waves, in the planet's own frame (as ocean_shell's: every 64 m the same), `g_ripple` times as fine as
    // the sea's. They run as fast as waves that long do: the square root of their length.
    g_ripple = max(round(in.uv.x), 1.0);
    let turn = obj_normal_matrix();
    let into = transpose(turn);
    let flat_n = normalize((into * vec4<f32>(up, 0.0)).xyz);
    let at = camera.light0_cone_inner.yzw - (into * vec4<f32>(to_eye, 0.0)).xyz;
    let footprint = water_footprint(from_eye, flat_n, (into * vec4<f32>(view_dir, 0.0)).xyz) * g_ripple;
    g_water_fp_across = g_water_fp_across * g_ripple;
    let reads = 1.0 - smoothstep(4.0, 14.0, footprint);
    var n = up;
    if (reads > 0.003) {
        let wave = ocean_tex_gradient(at * g_ripple, flat_n, camera.sun_color.w * sqrt(g_ripple), footprint).xyz;
        // Still air leaves a lake a mirror; no swell comes in from elsewhere.
        let lean = wave * ((0.015 + 0.185 * water_sea_state01()) * reads);
        n = normalize((turn * vec4<f32>(flat_n - lean, 0.0)).xyz);
    }
    let sun_l = normalize(body_sun_dir());
    let sunlit = sun_shadow(p, dot(up, sun_l));
    let parts = water_parts(material.base_color.rgb, up, n, view_dir, reads, sunlit);
    if (from_below) {
        if (!pictured) { return vec4<f32>(light_seen(aerial_apply(parts.body, p)), 1.0); }
        return vec4<f32>(lake_from_below(p, in.clip_position.xy, n, view_dir, parts.body), 1.0);
    }
    let afar = light_seen(aerial_apply(water_together(parts), p));
    if (!pictured) { return vec4<f32>(afar, 1.0); }
    return vec4<f32>(lake_near(p, in.clip_position.xy, up, n, view_dir, parts, in.uv.y, sunlit, sun_l, afar), 1.0);
}
