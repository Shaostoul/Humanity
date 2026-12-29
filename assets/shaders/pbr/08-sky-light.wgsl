// ── THE SKY'S LIGHT ── (2026-12-22, BUG-141; the table: sky_view_lut.wgsl, renderer/sky_view.rs,
// CPU twin renderer/atmo_luts.rs). One table says how bright the sky is in each direction from the
// camera, and everything that needs it asks here: the drawn sky, the sea's mirror, the light on a
// surface under the open sky, and the haze and fog in front of far things. All of them are light in the
// scene's units, so a sky that dims dims what it lights by the same step. Until this file each had an
// exposure of its own (15 for the drawn sky, 3.6 for its light, a fixed colour for the haze).

// The Sun's light above the air (atmo_luts::SUN_UNITS, 128,000 lux): the table is for a Sun of 1.
const SUN_UNITS: f32 = 2.5;
// The night's own glow in the high air, 0.0002 nits (atmo_luts::NIGHT_SKY).
const NIGHT_SKY: f32 = 3.9e-9;

// ── ONE LEADING LIGHT ── (2026-12-22, key_lights::leading_moon). camera.sun_direction and sun_color are
// the light everything is lit and shaded by: the Sun, and once nothing in sight is sunlit any more, the
// Moon. So shadows, clouds, the sea's glitter and light through leaves follow the Moon by night without
// knowing it. What must know where the SUN is asks true_sun: the sky's own light, the bodies in it, the
// aurora.
fn moon_leads() -> bool {
    return camera.true_sun.w > 0.5;
}
fn true_sun() -> vec3<f32> {
    return normalize(select(camera.sun_direction.xyz, camera.true_sun.xyz, moon_leads()));
}

// Is there a sky this frame? (shadow_u.params2.y: the table was drawn.)
fn has_sky() -> bool {
    return shadow_u.params2.y > 0.5;
}

// Across the table: how far round from `light` (the Sun or the Moon) `dir` is, 0 to 1 for half a turn.
// Straight up, where round has no meaning, a quarter turn.
fn sky_u(dir: vec3<f32>, up: vec3<f32>, light: vec3<f32>) -> f32 {
    let s = light - up * dot(light, up);
    let d = dir - up * dot(dir, up);
    let sl = length(s);
    let dl = length(d);
    if (sl < 1.0e-4 || dl < 1.0e-4) {
        return 0.5;
    }
    return acos(clamp(dot(s / sl, d / dl), -1.0, 1.0)) / PI;
}

// Up the table: the height `l` above the horizon, radians (Hillaire's packing at the horizon).
fn sky_v(l: f32) -> f32 {
    return clamp(0.5 + 0.5 * sign(l) * sqrt(abs(l) / (PI * 0.5)), 0.0, 1.0);
}

// The table's light there for a light of 1. It holds the fourth root (atmo_luts::to_table). The row under
// it is not sky but the sky's light added up (sky_term). Under that, while the Moon leads, the same again
// as the Moon lights the air (from MOON_ROW); and right of both is the clouds' shade (cloud_map).
const SKY_COLS: f32 = 200.0;
const SKY_ROWS: f32 = 100.0;
const SKY_PICTURE: vec2<f32> = vec2<f32>(456.0, 256.0);
const MOON_ROW: f32 = 101.0;
fn sky_table(u: f32, v: f32, first_row: f32) -> vec3<f32> {
    let at = clamp(vec2<f32>(u * SKY_COLS, v * SKY_ROWS), vec2<f32>(0.5), vec2<f32>(SKY_COLS - 0.5, SKY_ROWS - 0.5));
    let t = textureSampleLevel(sky_view_tex, albedo_sampler, (at + vec2<f32>(0.0, first_row)) / SKY_PICTURE, 0.0).rgb;
    let s = t * t;
    return s * s;
}

// How bright the sky is in direction `dir`, at the height `v` up the table (sky_v): the Sun's part, the
// Moon's while it leads, and the air's own glow.
fn sky_at(dir: vec3<f32>, up: vec3<f32>, v: f32) -> vec3<f32> {
    var light = sky_table(sky_u(dir, up, true_sun()), v, 0.0) * SUN_UNITS + NIGHT_SKY;
    if (moon_leads()) {
        light = light + sky_table(sky_u(dir, up, normalize(camera.sun_direction.xyz)), v, MOON_ROW) * camera.moonlight.rgb;
    }
    return light;
}

// One of the seven sums of the whole sky's light (fs_light in sky_view_lut.wgsl), for a light of 1.
fn sky_term(i: i32, first_row: f32) -> vec3<f32> {
    let t = textureLoad(sky_view_tex, vec2<i32>(i, i32(first_row + SKY_ROWS)), 0).rgb;
    let s = t * t;
    return s * s * sign(t);
}

// The light of the whole open sky on a level surface, over pi: what a white one shows. Nothing where
// there is no sky. Rust twin: atmo_luts::AirParams::sky_light.
fn sky_level() -> vec3<f32> {
    if (!has_sky()) {
        return vec3<f32>(0.0);
    }
    var light = sky_term(0, 0.0) * SUN_UNITS + NIGHT_SKY;
    if (moon_leads()) {
        light = light + sky_term(0, MOON_ROW) * camera.moonlight.rgb;
    }
    return light;
}

// ── THE CLOUDS' SHADE ── (2026-12-22, renderer/cloud_shade.rs). A cloud keeps the Sun off what is under
// it, hides its part of the blue sky, and shines grey itself with the light that finds its way through
// it. One small map says how much of each, in a square of land round the camera at the height where the
// clouds begin; fs_cloud_shade (45-cloud-temporal.wgsl) draws it every frame from the clouds that are
// drawn, so a shadow has the shape of its cloud and moves with it.
const CLOUD_MAP: f32 = 256.0;
// The map's texels are NEAR / 128 = 150 m across at its middle and widen outward (BEND) to reach 48 km.
const CLOUD_MAP_NEAR_M: f32 = 19200.0;
const CLOUD_MAP_BEND: f32 = 0.6;
// A place this far up among the clouds is out of their shade: a peak over them, a ship.
const CLOUD_MAP_TOP_M: f32 = 1500.0;

// Metres across the map from its middle to where the map is `s` (-1 to 1), and back.
fn cloud_map_metres(s: vec2<f32>) -> vec2<f32> {
    return CLOUD_MAP_NEAR_M * s / (vec2<f32>(1.0) - CLOUD_MAP_BEND * abs(s));
}
fn cloud_map_at(m: vec2<f32>) -> vec2<f32> {
    return m / (vec2<f32>(CLOUD_MAP_NEAR_M) + CLOUD_MAP_BEND * abs(m));
}

// The map where straight up from the planet's centre is `q` (metres): x = the share of the Sun's light
// stopped, y = the share of the sky that is cloud, z = how much of the daylight over them the clouds
// give a level place under them. w = 1 on the map, falling to 0 at its rim.
fn cloud_map(q: vec3<f32>) -> vec4<f32> {
    let east = shadow_u.clouds[1].xyz;
    let s = cloud_map_at(vec2<f32>(dot(q, east), dot(q, cross(shadow_u.clouds[0].xyz, east))));
    let rim = max(abs(s.x), abs(s.y));
    if (rim >= 1.0) {
        return vec4<f32>(0.0);
    }
    let texel = clamp((s * 0.5 + 0.5) * CLOUD_MAP, vec2<f32>(0.5), vec2<f32>(CLOUD_MAP - 0.5));
    let t = textureSampleLevel(sky_view_tex, albedo_sampler, (texel + vec2<f32>(SKY_COLS, 0.0)) / SKY_PICTURE, 0.0);
    return vec4<f32>(t.xyz, 1.0 - smoothstep(0.9, 1.0, rim));
}

// What the clouds do to the light at `p`: x = the share of the Sun's light that reaches it, y and z as
// in the map, w = how far the map knows (0 = nothing known here, and x = 1, y = z = 0).
fn cloud_shade(p: vec3<f32>) -> vec4<f32> {
    let clear = vec4<f32>(1.0, 0.0, 0.0, 0.0);
    if (shadow_u.clouds[0].w < 0.5) {
        return clear;
    }
    let q = p - shadow_u.clouds[2].xyz;
    let base = shadow_u.clouds[2].w;
    // From high up the far view draws other clouds than these (42-cloud-far.wgsl), and the ground takes its shade from those
    // (90-fragment-main.wgsl): this map gives way as they do, or it leaves shadows with no cloud above (2026-12-26).
    let seen = 1.0 - cloud_far_share(0.001 * distance(p, camera.view_pos.xyz));
    let under = seen * (1.0 - smoothstep(base, base + CLOUD_MAP_TOP_M, length(q)));
    if (under <= 0.0) {
        return clear;
    }
    // Where the Sun's ray to here came through the height at which they begin.
    let sun = normalize(camera.sun_direction.xyz);
    let b = dot(q, sun);
    let t = max(sqrt(max(b * b - dot(q, q) + base * base, 0.0)) - b, 0.0);
    let ray = cloud_map(q + sun * t);
    let over = cloud_map(q);
    let known = over.w * under;
    return vec4<f32>(1.0 - ray.x * ray.w * under, over.y * known, over.z * known, known);
}

// The clouds' shade on this fragment, set once at its start (frag_prologue). A shell of air or cloud
// has none.
var<private> g_shade: vec4<f32> = vec4<f32>(1.0, 0.0, 0.0, 0.0);

// ── A FLASH OF LIGHTNING ── (2026-12-23, renderer/lightning.rs, docs/design/lightning.md). For a moment a storm's
// channel is a lamp in the sky. Every surface that takes the sky's light takes this with it, here and nowhere else, so
// a roof and a wall keep it out as they do the sky.
const FLASH_COLOR: vec3<f32> = vec3<f32>(0.88, 0.96, 1.2);
const FLASH_NEAREST_M: f32 = 60.0;
// The flash on this fragment, set with g_shade: xyz = the way to it, w = its light on a place facing it, over pi.
var<private> g_flash: vec4<f32> = vec4<f32>(0.0);

fn flash_at(p: vec3<f32>) -> vec4<f32> {
    if (shadow_u.flash.w <= 0.0) {
        return vec4<f32>(0.0);
    }
    let to = shadow_u.flash.xyz - p;
    let far = dot(to, to);
    return vec4<f32>(to / sqrt(max(far, 1.0e-4)), shadow_u.flash.w / max(far, FLASH_NEAREST_M * FLASH_NEAREST_M));
}

// Its light on a surface facing `n` where straight up is `up`: half straight from it, half from the clouds it lights,
// all over the sky.
fn flash_on(n: vec3<f32>, up: vec3<f32>) -> vec3<f32> {
    return FLASH_COLOR * (g_flash.w * 0.5 * (max(dot(n, g_flash.xyz), 0.0) + 0.5 + 0.5 * dot(n, up)));
}

// A clear sky's light with the clouds in it: what they leave of it, and their own. Everything is light
// on a level place over pi; straight up is `up`, and `shade` is cloud_shade's.
fn under_clouds(clear: vec3<f32>, up: vec3<f32>, shade: vec4<f32>) -> vec3<f32> {
    return between_clouds(clear, up, shade) + flash_on(up, up);
}
fn between_clouds(clear: vec3<f32>, up: vec3<f32>, shade: vec4<f32>) -> vec3<f32> {
    if (shade.y <= 0.0) {
        return clear;
    }
    let mu = max(dot(up, normalize(camera.sun_direction.xyz)), 0.0);
    // Held back as the sunlight beside them is (`sun_shown`): without it the sea under a cloud shone cyan to an eye that had opened up.
    let over_them = camera.sun_color.rgb * (sun_shown(camera.sun_direction.w) * mu / PI) + sky_level();
    return clear * (1.0 - shade.y) + over_them * shade.z;
}

// The same on a surface facing `n` where straight up is `up`: the sky it faces and the ground under it
// (Ramamoorthi and Hanrahan 2001, the terms that differ on the two sides of the Sun left out, because
// the sky is the same on both). A wall that faces a sunset is lit orange, its other side blue. Rust
// twin: atmo_luts::SkyLight::on.
fn sky_part_on(n: vec3<f32>, up: vec3<f32>, light: vec3<f32>, first_row: f32) -> vec3<f32> {
    let round = light - up * dot(light, up);
    let y = dot(n, up);
    // The light straight overhead: every way round is the same, and the terms that ask are nothing.
    let x = dot(n, round / max(length(round), 1.0e-4));
    let zz = max(1.0 - x * x - y * y, 0.0);
    return max(sky_term(1, first_row) + sky_term(2, first_row) * y + sky_term(3, first_row) * x
        + sky_term(4, first_row) * (x * y) + sky_term(5, first_row) * (3.0 * y * y - 1.0)
        + sky_term(6, first_row) * (x * x - zz), vec3<f32>(0.0));
}
fn sky_on(n: vec3<f32>, up: vec3<f32>) -> vec3<f32> {
    if (!has_sky()) {
        return vec3<f32>(0.0);
    }
    let y = dot(n, up);
    var clear = sky_part_on(n, up, true_sun(), 0.0) * SUN_UNITS + NIGHT_SKY * (0.5 + 0.5 * y);
    if (moon_leads()) {
        clear = clear + sky_part_on(n, up, normalize(camera.sun_direction.xyz), MOON_ROW) * camera.moonlight.rgb;
    }
    if (g_shade.y <= 0.0) {
        return clear + flash_on(n, up);
    }
    // Clouds light it evenly from above, and the ground under them gives back its share.
    let grey = between_clouds(vec3<f32>(0.0), up, g_shade);
    return clear * (1.0 - g_shade.y) + grey * (0.5 + 0.5 * y + CLOUDY_GROUND * (0.5 - 0.5 * y)) + flash_on(n, up);
}
// How far the camera's sky is also the sky over a place where straight up is `up`: the table is one sky,
// and from a height the dark side of the globe is in sight under a lit one. All of it by day and where
// the Sun stands about as high as at the camera, none where it is far lower.
fn camera_sky_here(up: vec3<f32>) -> f32 {
    let sun = true_sun();
    let lower = dot(camera.light3_cone_inner.yzw - up, sun);
    return max(smoothstep(-0.18, 0.02, dot(up, sun)), 1.0 - smoothstep(0.02, 0.2, lower));
}

// How light the ground is that sends the clouds' light back up (atmo_luts::GROUND_ALBEDO).
const CLOUDY_GROUND: f32 = 0.22;

// The same on level ground with the Sun's own light on it, where straight up is `up`.
fn open_air(up: vec3<f32>, shade: vec4<f32>) -> vec3<f32> {
    let ndl = max(dot(up, normalize(camera.sun_direction.xyz)), 0.0);
    return camera.sun_color.rgb * (sun_shown(camera.sun_direction.w) * ndl / PI * shade.x) + under_clouds(sky_level(), up, shade);
}
fn open_air_level(up: vec3<f32>) -> vec3<f32> {
    return open_air(up, g_shade);
}

// The light of the haze or fog in front of something in direction `dir`. Clear air far off shows the
// sky's own light just over the horizon that way, so a far ridge fades into the sky behind it. The
// weather's fog (its share of the layer, camera.light1_spot.z) is lit by the Sun and the whole sky,
// and shows its own colour (camera.light2_cone_inner.yzw). Both under the clouds over the CAMERA: one
// air for the sky and for every surface seen through it, or the two part at the horizon.
const HAZE_V: f32 = 0.5745; // sky_v(2 degrees)
const FOG_WHITENESS: f32 = 0.85;
fn haze_light(dir: vec3<f32>, up: vec3<f32>) -> vec3<f32> {
    let w = clamp(camera.light1_spot.z, 0.0, 1.0);
    let here = cloud_shade(camera.view_pos.xyz);
    var clear = vec3<f32>(0.0);
    if (has_sky()) {
        clear = under_clouds(sky_at(dir, up, HAZE_V), up, here);
        // After sunset the low air lies in the Earth's shadow, and only the sky's light reaches it: the glow over the horizon is
        // the high air's alone.
        let shadowed = 1.0 - smoothstep(-0.07, -0.005, dot(up, true_sun()));
        if (shadowed > 0.0) {
            let from_all = under_clouds(sky_level(), up, here);
            let lum = vec3<f32>(0.2126, 0.7152, 0.0722);
            clear = mix(clear, from_all * min(1.0, dot(clear, lum) / max(dot(from_all, lum), 1.0e-12)), shadowed);
        }
    }
    if (w <= 0.0) {
        return clear;
    }
    return mix(clear, camera.light2_cone_inner.yzw * open_air(up, here) * FOG_WHITENESS, w);
}
