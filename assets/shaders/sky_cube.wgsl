// THE SKY CUBE (renderer roadmap rung 3a, 2026-12-22; renderer/sky_cube.rs): the sky round a person on
// a planet, and the ground under it, as a small cube with a mip for each roughness, made every frame
// from the sky's picture (sky_view_lut.wgsl; Hillaire 2020). What a glossy surface outdoors mirrors.
//
// THE FRAME: +y is the local up and +x the level direction toward the Sun, so the cube is the same
// however the camera turns. The light is what 08-sky-light.wgsl reads from the same picture (the Sun's
// sky, by night the Moon's with it, the clouds over the camera, a flash of lightning), times this frame's
// exposure: a moonless sky is less than a half float can hold.
//
// PREFILTERED BY ROUGHNESS (Karis 2013, "Real Shading in Unreal Engine 4"): each texel of mip m is the
// mean of the sky over the GGX lobe a surface of that roughness mirrors it with, the view, the normal
// and the mirror direction taken as one. The picture is smooth, so 32 directions are enough.

struct SkyCubeUniforms {
    // x = the mip's side in texels, y = its roughness, z = the exposure, w = 1 where the clouds over the
    // camera are known (less as it rises through them).
    mip: vec4<f32>,
    // The sky's columns and rows in the picture, and the picture's size (renderer/sky_view.rs).
    table: vec4<f32>,
    // x = the light the table's 1 stands for, y = the night air's own glow, z = the row the Moon's sky begins at.
    units: vec4<f32>,
    // rgb = the leading light's (the Sun's or the Moon's) on level ground over the clouds, over pi.
    day: vec4<f32>,
    // rgb = the Moon's light above the air while it leads, w = 1 then.
    moon: vec4<f32>,
    // xy = the level direction toward the Moon in the cube's frame (its x and z).
    moon_at: vec4<f32>,
    // rgb = a flash of lightning on level ground, over pi.
    flash: vec4<f32>,
    // rgb = the ground's colour.
    ground: vec4<f32>,
}

@group(0) @binding(0) var<uniform> u: SkyCubeUniforms;
@group(0) @binding(1) var sky_table: texture_2d<f32>;
@group(0) @binding(2) var table_samp: sampler;
@group(0) @binding(3) var face_out: texture_storage_2d_array<rgba16float, write>;

const PI: f32 = 3.14159265359;
const TAPS: u32 = 32u;
// The largest number the cube holds, with room to blend (07-tone-curve.wgsl LIGHT_MAX).
const MOST: f32 = 60000.0;

// The picture holds the fourth root of the light.
fn root(t: vec3<f32>) -> vec3<f32> {
    let s = t * t;
    return s * s;
}

// The sky a light that stands `turn` of half a turn round from here makes at the height `v` (08-sky-light.wgsl
// `sky_table`), for a light of 1.
fn table_at(turn: f32, v: f32, first_row: f32) -> vec3<f32> {
    let at = clamp(vec2<f32>(turn, v) * u.table.xy, vec2<f32>(0.5), u.table.xy - 0.5);
    return root(textureSampleLevel(sky_table, table_samp, (at + vec2<f32>(0.0, first_row)) / u.table.zw, 0.0).rgb);
}

// How far round `d` stands from the level direction `mark`, of half a turn; straight up, a quarter turn.
fn turned(d: vec3<f32>, mark: vec2<f32>) -> f32 {
    let l = length(d.xz);
    if (l < 1.0e-4) {
        return 0.5;
    }
    return acos(clamp(dot(d.xz / l, mark), -1.0, 1.0)) / PI;
}

// The clear sky along `d` (this cube's frame).
fn clear_at(d: vec3<f32>) -> vec3<f32> {
    let l = asin(clamp(d.y, -1.0, 1.0));
    let v = 0.5 + 0.5 * sign(l) * sqrt(abs(l) / (PI * 0.5));
    var light = table_at(turned(d, vec2<f32>(1.0, 0.0)), v, 0.0) * u.units.x + u.units.y;
    if (u.moon.w > 0.5) {
        light = light + table_at(turned(d, u.moon_at.xy), v, u.units.z) * u.moon.rgb;
    }
    return light;
}

// All of the clear sky's light on level ground, over pi: the first of the sums under each sky (`sky_level`).
fn clear_level() -> vec3<f32> {
    let row = i32(u.table.y);
    var light = root(textureLoad(sky_table, vec2<i32>(0, row), 0).rgb) * u.units.x + u.units.y;
    if (u.moon.w > 0.5) {
        light = light + root(textureLoad(sky_table, vec2<i32>(0, row + i32(u.units.z)), 0).rgb) * u.moon.rgb;
    }
    return light;
}

// The clouds over the camera: the middle of their map, right of the sky (`cloud_map`). x = the share of the
// leading light they stop, y = the share of the sky they are, z = how much of the daylight over them they give.
fn clouds_over() -> vec3<f32> {
    let half_map = u.table.w * 0.5;
    return textureLoad(sky_table, vec2<i32>(vec2<f32>(u.table.x + half_map, half_map)), 0).xyz * u.mip.w;
}

// The clouds' own light, and a flash in them (`under_clouds`).
fn between(shade: vec3<f32>) -> vec3<f32> {
    return (u.day.rgb + clear_level()) * shade.z + u.flash.rgb;
}

fn sky_at(d: vec3<f32>, shade: vec3<f32>) -> vec3<f32> {
    return clear_at(d) * (1.0 - shade.y) + between(shade);
}

// The ground, lit by that sky and by the light that leads.
fn ground_light(shade: vec3<f32>) -> vec3<f32> {
    return u.ground.rgb * (u.day.rgb * (1.0 - shade.x) + clear_level() * (1.0 - shade.y) + between(shade));
}

// Sky above the horizon and ground below it, going over into each other across a degree so the edge
// is no staircase in the sharpest mip.
fn world_at(d: vec3<f32>, ground: vec3<f32>, shade: vec3<f32>) -> vec3<f32> {
    let above = smoothstep(-0.01, 0.01, d.y);
    if (above <= 0.0) {
        return ground;
    }
    return mix(ground, sky_at(normalize(vec3<f32>(d.x, max(d.y, 0.002), d.z)), shade), above);
}

// The direction through a texel of a cube's face, in the order and turn WebGPU gives a cube texture's
// six layers: +x, -x, +y, -y, +z, -z.
fn face_dir(face: u32, uv: vec2<f32>) -> vec3<f32> {
    let c = uv * 2.0 - 1.0;
    switch (face) {
        case 0u: { return normalize(vec3<f32>(1.0, -c.y, -c.x)); }
        case 1u: { return normalize(vec3<f32>(-1.0, -c.y, c.x)); }
        case 2u: { return normalize(vec3<f32>(c.x, 1.0, c.y)); }
        case 3u: { return normalize(vec3<f32>(c.x, -1.0, -c.y)); }
        case 4u: { return normalize(vec3<f32>(c.x, -c.y, 1.0)); }
        default: { return normalize(vec3<f32>(-c.x, -c.y, -1.0)); }
    }
}

fn radical_inverse(i: u32) -> f32 {
    return f32(reverseBits(i)) * 2.3283064365386963e-10;
}

@compute @workgroup_size(8, 8, 6)
fn cs_sky_cube(@builtin(global_invocation_id) id: vec3<u32>) {
    let side = u32(u.mip.x);
    if (id.x >= side || id.y >= side || id.z >= 6u) {
        return;
    }
    let n = face_dir(id.z, (vec2<f32>(id.xy) + 0.5) / u.mip.x);
    let shade = clouds_over();
    let ground = ground_light(shade);
    var light = vec3<f32>(0.0);
    if (u.mip.y <= 0.0) {
        light = world_at(n, ground, shade);
    } else {
        let a = u.mip.y * u.mip.y;
        let side_of = normalize(cross(select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), abs(n.y) > 0.9), n));
        let other = cross(n, side_of);
        var weight = 0.0;
        for (var i = 0u; i < TAPS; i = i + 1u) {
            let x = (f32(i) + 0.5) / f32(TAPS);
            let turn = 2.0 * PI * radical_inverse(i);
            let cos_h = sqrt((1.0 - x) / (1.0 + (a * a - 1.0) * x));
            let sin_h = sqrt(max(1.0 - cos_h * cos_h, 0.0));
            let h = side_of * (sin_h * cos(turn)) + other * (sin_h * sin(turn)) + n * cos_h;
            let l = 2.0 * dot(n, h) * h - n;
            let nl = dot(n, l);
            if (nl > 0.0) {
                light = light + world_at(l, ground, shade) * nl;
                weight = weight + nl;
            }
        }
        light = light / max(weight, 1.0e-4);
    }
    textureStore(face_out, vec2<i32>(id.xy), i32(id.z), vec4<f32>(min(light * u.mip.z, vec3<f32>(MOST)), 1.0));
}
