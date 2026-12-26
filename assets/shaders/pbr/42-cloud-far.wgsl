// ── Clouds from far away ──
//
// From hundreds of kilometres most clouds are smaller than a pixel or two. What is seen then is how thick the cover is from place to place: veils,
// bands and swirls, thin at their edges. Marching the clouds' noise from there showed its largest cells instead, white balls 45 km
// wide with hard edges (2026-12-26). So from 170 km on the cover is worked out for one place a ray and lit as the thin sheet it
// is; from there down to 50 km it gives way to the march. Both read one weather (`cloud_weather_wound`), so nothing moves on the way down.
// Published methods: curl noise (Bridson, Hourihan and Nordenstam 2007) and the two-stream law of how much a cloud sends back.
// The drawing was tried out on the processor first; twins of the flow: clouds::cloud_flow.

// Kilometres from the eye to the clouds: from the first on, the far view comes in, and from the second on it is alone.
const CLOUD_FAR_FROM_KM: f32 = 50.0;
const CLOUD_FAR_ALONE_KM: f32 = 170.0;
// How thick the cover is where the weather is even, and how fast that grows with the weather, in optical depth.
const CLOUD_FAR_TAU: f32 = 6.0;
const CLOUD_FAR_GROWS: f32 = 1.2;
// How much the small grain adds to the weather.
const CLOUD_FAR_GRAIN: f32 = 5.0;
// A picture point this wide, in km, and finer sees the clumps the near clouds stand in; at 2.4 times it none of them. What the cover is
// where they stand not at all, and how much more where they stand thickest (as `x` in `cloud_far_at`).
const CLOUD_FAR_CLUMPS_KM: f32 = 0.45;
const CLOUD_FAR_CLUMP: vec2<f32> = vec2<f32>(-1.9, 3.3);
// Of light that has gone through one unit of optical depth many times over, the share that turns back: 0.75 (1 - g), g = 0.85.
const CLOUD_FAR_TURNS: f32 = 0.1125;
// The way of the Sun's light through the air over the clouds, straight down: optical depth in red, green and blue.
const CLOUD_FAR_AIR: vec3<f32> = vec3<f32>(0.018, 0.036, 0.080);

struct CloudFar {
    // How thick the cover is, in optical depth, and how high its top stands over the clouds' lowest place, in km.
    tau: f32,
    top_km: f32,
};

// One size of the grain: gone where a pixel is wider than about half of it.
fn cloud_far_grain(d: vec3<f32>, freq: f32, share: f32, seed: f32, foot_km: f32, planet_km: f32) -> f32 {
    let seen = 1.0 - smoothstep(0.35, 0.80, foot_km * freq / planet_km);
    if (seen <= 0.0) {
        return 0.0;
    }
    return seen * share * (cloud_noise(d, freq, seed) - 0.5);
}

// The cover over one place of the planet, as a pixel `foot_km` wide sees it.
fn cloud_far_at(dir: vec3<f32>, t: f32, seed: f32, coverage: f32, foot_km: f32, planet_km: f32) -> CloudFar {
    let ang = cloud_place_ang(t);
    let turned = cloud_rot_y(cloud_storms(dir, ang, seed, 1.0), ang);
    let wound = cloud_flow(turned, seed);
    let w = cloud_weather_wound(dir, cloud_rot_y(wound, -ang), t, seed, ang, max(log2(max(foot_km / 27.8, 1.0)), 0.0));
    let reg = cloud_regime(cloud_type_wound(wound, seed));
    let c = clamp(coverage, 0.0, 1.0);
    let here = mix(w.x - mix(1.0, -CLOUD_WEATHER_EDGE, c), 0.8 * w.y, w.z) + 0.8 * reg.cover_bias;
    // The grain follows the flow: streaks in high thin cloud, broken in low cloud, and less wound than the bands are, or it
    // would become grooves in the storms.
    let d = normalize(cloud_rot_y(cloud_storms(dir, ang, seed, 0.3), ang) + (wound - turned) * mix(0.35, 1.0, reg.filament));
    let grain = cloud_far_grain(d, 97.0, 0.30, seed + 611.0, foot_km, planet_km)
        + cloud_far_grain(d, 210.0, 0.25, seed + 633.0, foot_km, planet_km)
        + cloud_far_grain(d, 450.0, 0.20, seed + 655.0, foot_km, planet_km)
        + cloud_far_grain(d, 930.0, 0.15, seed + 677.0, foot_km, planet_km)
        + cloud_far_grain(d, 1900.0, 0.11, seed + 699.0, foot_km, planet_km)
        + cloud_far_grain(d, 3900.0, 0.09, seed + 721.0, foot_km, planet_km)
        + cloud_far_grain(d, 8100.0, 0.08, seed + 743.0, foot_km, planet_km)
        + cloud_far_grain(d, 17000.0, 0.07, seed + 765.0, foot_km, planet_km);
    var x = min((here - 0.57) / 0.36 + grain * CLOUD_FAR_GRAIN * mix(0.7, 1.25, reg.fine), 2.6);
    // Nearer, the clumps are the ones the near clouds stand in, and only the finest grain is left of its own: what a ray sees from
    // here is what it finds on the way down.
    let close = 1.0 - smoothstep(CLOUD_FAR_CLUMPS_KM, 2.4 * CLOUD_FAR_CLUMPS_KM, foot_km);
    if (close > 0.0) {
        g_cv2_stretch = reg.stretch;
        g_cv2_reg_mid = 0.5 * (reg.h_lo + reg.h_hi);
        let wa = clamp(mix(cloud_weather_window(w.x, c), cloud_alpha_from_field(w.y, c), w.z) + reg.cover_bias, 0.0, 1.0);
        let fine = cloud_far_grain(d, 1900.0, 0.30, seed + 699.0, foot_km, planet_km) + cloud_far_grain(d, 3900.0, 0.24, seed + 721.0, foot_km, planet_km)
            + cloud_far_grain(d, 8100.0, 0.18, seed + 743.0, foot_km, planet_km);
        x = mix(x, CLOUD_FAR_CLUMP.x + CLOUD_FAR_CLUMP.y * cv2_cover(cloud_rot_y(dir, ang), wa) + fine * CLOUD_FAR_GRAIN, close);
    }
    let tau = CLOUD_FAR_TAU * exp(CLOUD_FAR_GROWS * x) * smoothstep(-1.7, 0.1, x) * mix(0.35, 1.10, reg.opacity)
        * smoothstep(0.0, 0.08, c);
    return CloudFar(tau, 6.6 * reg.h_hi * clamp(0.35 + 0.28 * x, 0.0, 1.0));
}

// How much of the light falling on it such a cover sends back, 0 to 1; as much of what lies under it is hidden.
fn cloud_far_white(tau: f32) -> f32 {
    let turned = CLOUD_FAR_TURNS * tau;
    return turned / (1.0 + turned);
}

// The cover over far ground: how much of the Sun it takes there. The Sun comes in at a slant, so the shadow lies beside its cloud.
fn cloud_far_shade(dir: vec3<f32>, sun_local: vec3<f32>, t: f32, seed: f32, coverage: f32, foot_km: f32, planet_km: f32) -> f32 {
    let up = dot(dir, sun_local);
    let away = (sun_local - dir * up) * (min(5.0 / max(up, 0.08), 40.0) / planet_km);
    return cloud_far_white(cloud_far_at(normalize(dir + away), t, seed, coverage, foot_km, planet_km).tau);
}

// The cover at one place as the eye sees it: its light (rgb) and how much it hides (a). `mu`: how steeply the eye looks down on it.
fn cloud_far_look(dir: vec3<f32>, mu: f32, t: f32, seed: f32, coverage: f32, foot_km: f32, planet_km: f32, sun_local: vec3<f32>) -> vec4<f32> {
    let here = cloud_far_at(dir, t, seed, coverage, foot_km, planet_km);
    let a = cloud_far_white(here.tau / sqrt(clamp(mu, 0.06, 1.0)));
    if (a <= 0.003) {
        return vec4<f32>(0.0);
    }
    // Its tops lean towards the Sun or away from it, by how their height changes on the way to the Sun.
    let up = dot(dir, sun_local);
    let along = sun_local - dir * up;
    let flat_sun = length(along);
    var lean = 0.0;
    if (flat_sun > 0.02 && up > -0.08) {
        let reach_km = max(foot_km, 9.0);
        let next = cloud_far_at(normalize(dir + along * (reach_km / (planet_km * flat_sun))), t, seed, coverage, foot_km, planet_km);
        lean = (here.top_km - next.top_km) / reach_km * flat_sun;
    }
    // The tops stand kilometres over the ground: the Sun leaves them a little later.
    let level = 0.5 * (up + 0.02 + sqrt((up + 0.02) * (up + 0.02) + 0.0016));
    let faces = clamp(level + lean, 0.35 * level, 1.5 * level);
    let air = exp(-CLOUD_FAR_AIR / (max(up, 0.0) + 0.03));
    let sun_energy = layer_sun_energy();
    let light = sun_energy * air * (0.3183 * faces) + vec3<f32>(CLOUD_NIGHT_FLOOR * camera.exposure.y);
    return vec4<f32>(material.base_color.rgb * light, a);
}

// How much of a ray's clouds the far view draws, by how far they are.
fn cloud_far_share(km: f32) -> f32 {
    return smoothstep(CLOUD_FAR_FROM_KM, CLOUD_FAR_ALONE_KM, km);
}

// One ray of the far view. rgb: light as the target holds it, a: how much is hidden; `share`: how much of the ray's clouds are its.
struct CloudFarRay {
    look: vec4<f32>,
    share: f32,
    first_t: f32,
};
fn cloud_far_ray(rd_w: vec3<f32>, shell_r: f32, pix_ang: f32) -> CloudFarRay {
    let inv_model = transpose(obj_normal_matrix());
    let ro = (inv_model * vec4<f32>(camera.view_pos.xyz, 1.0)).xyz;
    let rd = normalize((inv_model * vec4<f32>(rd_w, 0.0)).xyz);
    let tca = -dot(ro, rd);
    let perp = ro + rd * tca;
    let d2 = dot(perp, perp);
    let rt2 = g_cloud_rt * g_cloud_rt;
    if (d2 >= rt2) {
        return CloudFarRay(vec4<f32>(0.0), 1.0, 0.0);
    }
    let share = cloud_far_share(max(tca - sqrt(rt2 - d2), 0.0) / g_cloud_upkm);
    if (share <= 0.0) {
        return CloudFarRay(vec4<f32>(0.0), 0.0, 0.0);
    }
    // The cover stands at one height; past the planet's edge a ray meets only what is higher.
    let r_c = mix(g_cloud_rb, g_cloud_rt, 0.4);
    let at = tca - sqrt(max(r_c * r_c - d2, 0.0));
    let place = ro + rd * at;
    let dir = normalize(place);
    let foot_km = at * pix_ang / g_cloud_upkm;
    let sun_local = normalize((inv_model * vec4<f32>(layer_sun_dir(), 0.0)).xyz);
    cloud_env_resolve(dir);
    let coverage = max(material.base_color.a, g_env_cover);
    var look = cloud_far_look(dir, -dot(rd, dir), camera.sun_color.w, material.params.x, coverage, foot_km, 1.0 / g_cloud_upkm, sun_local);
    look.a = look.a * (1.0 - smoothstep(r_c, g_cloud_rt, sqrt(d2)));
    if (look.a <= 0.003) {
        return CloudFarRay(vec4<f32>(0.0), share, 0.0);
    }
    let world = camera.view_pos.xyz + rd_w * (at * shell_r);
    let through = aerial_transmittance(world);
    return CloudFarRay(vec4<f32>(light_seen(aerial_apply(look.rgb, world)), clamp(1.0 - (1.0 - look.a * CLOUD_HI_MAX_ALPHA) * through, 0.0, 1.0)), share, at * shell_r);
}

// The far view and the march of one ray, each by its share.
fn cloud_far_over(far: CloudFarRay, near: vec4<f32>) -> vec4<f32> {
    if (far.share <= 0.0) {
        return near;
    }
    let a = mix(near.a, far.look.a, far.share);
    return vec4<f32>(mix(near.rgb * near.a, far.look.rgb * far.look.a, far.share) / max(a, 1.0e-4), a);
}
