// A ROOM'S PICTURE, FILTERED FOR EVERY ROUGHNESS (renderer roadmap rung 3b, 2026-12-22;
// renderer/room_capture.rs). The six faces of a room are drawn into a small cube; here its mips are
// made, and from them the picture's own: a mirror first, a surface that scatters all round last.
//
// Each texel of mip m is the mean of what the GGX lobe of that roughness reaches, the view, the normal
// and the mirror direction taken as one (Karis 2013, "Real Shading in Unreal Engine 4"), each direction
// read from the source mip as wide as the ground it speaks for (Krivanek and Colbert 2008, "Real-time
// Shading with Filtered Importance Sampling"), so 32 are enough and a small bright thing does not sparkle.
//
// Alpha is how much of the lobe ended on something drawn: where it did not, the reflections pass puts
// the sky or the ship's far side (96-reflect.wgsl).

struct FilterUniforms {
    // x = this mip's side in texels, y = its roughness, z = the source cube's side.
    mip: vec4<f32>,
}

@group(0) @binding(0) var<uniform> u: FilterUniforms;
@group(0) @binding(1) var source: texture_cube<f32>;
@group(0) @binding(2) var samp: sampler;
@group(0) @binding(3) var made: texture_storage_2d_array<rgba16float, write>;
@group(0) @binding(4) var above: texture_2d_array<f32>;

const PI: f32 = 3.14159265359;
const TAPS: u32 = 32u;

// The source's next mip: each texel the mean of the four under it.
@compute @workgroup_size(8, 8, 6)
fn cs_half(@builtin(global_invocation_id) id: vec3<u32>) {
    let size = textureDimensions(made);
    if (id.x >= size.x || id.y >= size.y || id.z >= 6u) {
        return;
    }
    let at = vec2<i32>(id.xy) * 2;
    let f = i32(id.z);
    let sum = textureLoad(above, at, f, 0) + textureLoad(above, at + vec2<i32>(1, 0), f, 0)
        + textureLoad(above, at + vec2<i32>(0, 1), f, 0) + textureLoad(above, at + vec2<i32>(1, 1), f, 0);
    textureStore(made, vec2<i32>(id.xy), f, sum * 0.25);
}

// The direction through a texel of a cube's face, in the order and turn WebGPU gives a cube texture's
// six layers: +x, -x, +y, -y, +z, -z (sky_cube.wgsl has the same).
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
fn cs_filter(@builtin(global_invocation_id) id: vec3<u32>) {
    let side = u32(u.mip.x);
    if (id.x >= side || id.y >= side || id.z >= 6u) {
        return;
    }
    let n = face_dir(id.z, (vec2<f32>(id.xy) + 0.5) / u.mip.x);
    let a = max(u.mip.y * u.mip.y, 1.0e-3);
    let side_of = normalize(cross(select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), abs(n.y) > 0.9), n));
    let other = cross(n, side_of);
    // The solid angle of one source texel.
    let texel = 4.0 * PI / (6.0 * u.mip.z * u.mip.z);
    var sum = vec4<f32>(0.0);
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
            // How likely this direction was: D / 4 with the view along the normal.
            let k = cos_h * cos_h * (a * a - 1.0) + 1.0;
            let likely = a * a / (PI * k * k) * 0.25;
            let lod = max(0.5 * log2(1.0 / (f32(TAPS) * likely) / texel) + 1.0, 0.0);
            sum = sum + textureSampleLevel(source, samp, l, lod) * nl;
            weight = weight + nl;
        }
    }
    textureStore(made, vec2<i32>(id.xy), i32(id.z), sum / max(weight, 1.0e-4));
}
