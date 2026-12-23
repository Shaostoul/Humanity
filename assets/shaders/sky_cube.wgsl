// THE SKY CUBE (renderer roadmap rung 3a, 2026-12-22; renderer/sky_cube.rs): the sky round a person on
// a planet, and the ground under it, as a small cube with a mip for each roughness, made every frame
// from the sky-view table (sky_view_lut.wgsl; Hillaire 2020). What a glossy surface outdoors mirrors.
//
// THE FRAME: +y is the local up and +x the level direction toward the Sun, so the cube is the same
// however the camera turns. The brightness is the one the sky LIGHTS with (sky_ambient's); how much
// brighter it is drawn is the reader's to add (96-reflect.wgsl `sky_seen`).
//
// PREFILTERED BY ROUGHNESS (Karis 2013, "Real Shading in Unreal Engine 4"): each texel of mip m is the
// mean of the sky over the GGX lobe a surface of that roughness mirrors it with, the view, the normal
// and the mirror direction taken as one. The table is smooth, so 32 directions are enough.

struct SkyCubeUniforms {
    // x = the mip's side in texels, y = its roughness, z = the scale from the table to light, w = 1 / pi
    // of the light the Sun leaves on level ground (0 at night).
    mip: vec4<f32>,
    // rgb = the ground's colour (a land mean), w unused.
    ground: vec4<f32>,
    // rgb = the Sun's colour.
    sun: vec4<f32>,
}

@group(0) @binding(0) var<uniform> u: SkyCubeUniforms;
@group(0) @binding(1) var sky_table: texture_2d<f32>;
@group(0) @binding(2) var table_samp: sampler;
@group(0) @binding(3) var face_out: texture_storage_2d_array<rgba16float, write>;

const PI: f32 = 3.14159265359;
const TAPS: u32 = 32u;

// The table along `d` (this cube's frame). Its mapping is sky_view_lut.wgsl's: the azimuth from the
// Sun, and the height with its texels gathered at the horizon.
fn sky_at(d: vec3<f32>) -> vec3<f32> {
    let l = asin(clamp(d.y, -1.0, 1.0));
    // atan2 gives -pi to pi and the sky is the same on both sides of the Sun, so half the table serves
    // and nothing is read across its seam.
    let phi = abs(atan2(d.z, d.x));
    let v = 0.5 + 0.5 * sign(l) * sqrt(abs(l) / (PI * 0.5));
    return textureSampleLevel(sky_table, table_samp, vec2<f32>(phi / (2.0 * PI), v), 0.0).rgb * u.mip.z;
}

// The ground, lit by the sky (the mean `sky_ambient` takes, 90-fragment-main.wgsl) and the Sun.
fn ground_light() -> vec3<f32> {
    let zenith = sky_at(vec3<f32>(0.0, 1.0, 0.0));
    let level = sky_at(normalize(vec3<f32>(0.0, 0.02, 1.0)));
    return u.ground.rgb * (zenith * 0.65 + level * 0.35 + u.sun.rgb * u.mip.w);
}

// Sky above the horizon and ground below it, going over into each other across a degree so the edge
// is no staircase in the sharpest mip.
fn world_at(d: vec3<f32>, ground: vec3<f32>) -> vec3<f32> {
    let above = smoothstep(-0.01, 0.01, d.y);
    if (above <= 0.0) {
        return ground;
    }
    return mix(ground, sky_at(normalize(vec3<f32>(d.x, max(d.y, 0.002), d.z))), above);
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
    let ground = ground_light();
    var light = vec3<f32>(0.0);
    if (u.mip.y <= 0.0) {
        light = world_at(n, ground);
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
                light = light + world_at(l, ground) * nl;
                weight = weight + nl;
            }
        }
        light = light / max(weight, 1.0e-4);
    }
    textureStore(face_out, vec2<i32>(id.xy), i32(id.z), vec4<f32>(light, 1.0));
}
