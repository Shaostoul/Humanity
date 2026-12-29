// THE LIGHT WHERE THE WATER IS, from the surface shader's own functions: the Sun, the Moon or a ring's sunline with its shadow,
// and what is overhead and underfoot. (The tests of 40-look.wgsl have a plain room in this file's place.)

// What is seen from `p` along `way` where the picture does not show it.
fn water_round(p: vec3<f32>, way: vec3<f32>, place: WaterPlace) -> vec3<f32> {
    if (camera.ring_shade[0].w >= 1.0 && ring_on_deck(p)) { return ring_seen(p, way, 0.08, vec4<f32>(1.0)); }
    let sky = water_sky_along(way, place.up, vec4<f32>(g_key.rgb, g_key.w), place.key_way, clamp(dot(place.up, place.key_way), 0.0, 1.0));
    return mix(place.under, sky, smoothstep(-0.05, 0.05, dot(way, place.up)));
}

fn water_place(p: vec3<f32>) -> WaterPlace {
    stand_at(p);
    var out: WaterPlace;
    out.up = normalize(turned_into_scene(vec3<f32>(0.0, 1.0, 0.0)));
    out.key_way = normalize(key_light_dir(p));
    let rise = clamp(dot(out.up, out.key_way), 0.0, 1.0);
    let straight = g_key.rgb * (g_key.w * smoothstep(0.0, 0.05, rise));
    out.key = straight * sun_shadow(p, 1.0);
    if (camera.ring_shade[0].w >= 1.0 && ring_on_deck(p)) {
        out.over = ring_seen(p, out.up, 0.3, vec4<f32>(1.0));
        out.under = ring_seen(p, -out.up, 0.3, vec4<f32>(1.0));
    } else {
        out.over = water_sky_along(out.up, out.up, vec4<f32>(g_key.rgb, g_key.w), out.key_way, rise);
        // Stone, grey, in all the light that falls there.
        out.under = 0.25 * (out.over + straight * rise / PI);
    }
    return out;
}
