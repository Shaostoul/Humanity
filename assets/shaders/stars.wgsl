// Star skybox shader — renders the real star catalog as colored points
// (120k standard / 2.5M extended / 25M ultra tiers, all the same pipeline).
// Stars are at infinity: only camera rotation affects them, not translation.
// The vertex shader multiplies direction by a large radius and uses a
// rotation-only view-projection matrix passed in the camera uniform.
//
// PACKED VERTEX (2026-07-11, 12 B/star; keeps the 25M-star ultra tier at
// ~300 MB of GPU vertex memory instead of ~700 MB):
//   location(0) Snorm16x4: quantized unit direction; w is 1 for a
//     constellation's line, 0 for a star. Renormalized below; max angular error
//     ~0.0015 degrees, far below a pixel (error math: StarVertex in
//     src/renderer/stars.rs).
//   location(1) Unorm8x4: rgb = linear star color; a = the logarithm of its
//     light (FLUX_* below), 1 being a star of magnitude 6.5, the faintest an
//     eye sees. Even steps of a magnitude from Sirius to the 14th.
// Compiled behind pbr/07-tone-curve.wgsl (renderer/tone_curve.rs `with_curve`).

// Must match the Rust-side CameraUniforms struct exactly (672 bytes, v0.639).
struct CameraUniforms {
    view_proj: mat4x4<f32>,
    view_pos: vec4<f32>,
    // Point lights (unused by stars, but must match buffer layout)
    light0: vec4<f32>, light1: vec4<f32>, light2: vec4<f32>, light3: vec4<f32>,
    light4: vec4<f32>, light5: vec4<f32>, light6: vec4<f32>, light7: vec4<f32>,
    light0_color: vec4<f32>, light1_color: vec4<f32>, light2_color: vec4<f32>, light3_color: vec4<f32>,
    light4_color: vec4<f32>, light5_color: vec4<f32>, light6_color: vec4<f32>, light7_color: vec4<f32>,
    // Spot cone data (unused by stars, but must match buffer layout)
    light0_spot: vec4<f32>, light1_spot: vec4<f32>, light2_spot: vec4<f32>, light3_spot: vec4<f32>,
    light4_spot: vec4<f32>, light5_spot: vec4<f32>, light6_spot: vec4<f32>, light7_spot: vec4<f32>,
    light0_cone_inner: vec4<f32>, light1_cone_inner: vec4<f32>, light2_cone_inner: vec4<f32>, light3_cone_inner: vec4<f32>,
    light4_cone_inner: vec4<f32>, light5_cone_inner: vec4<f32>, light6_cone_inner: vec4<f32>, light7_cone_inner: vec4<f32>,
    light_count: vec4<f32>,
    // Directional lights (unused by stars, but must match buffer layout)
    sun_direction: vec4<f32>,
    sun_color: vec4<f32>,
    true_sun: vec4<f32>,
    moonlight: vec4<f32>,
};
@group(0) @binding(0)
var<uniform> camera: CameraUniforms;

// The logarithm (base ten) of the least light a vertex holds, and how much further the most goes. Twins of
// FLUX_LEAST and FLUX_SPAN in src/renderer/stars.rs.
const FLUX_LEAST: f32 = -3.0;
const FLUX_SPAN: f32 = 6.4;

struct StarInput {
    // Packed direction (Snorm16x4; w = 1 for a line). GPU hands us floats in [-1,1].
    @location(0) direction: vec4<f32>,
    // Packed color (Unorm8x4): rgb linear, a = the logarithm of the light.
    @location(1) color_brightness: vec4<f32>,
};

struct StarOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec3<f32>,
    @location(1) brightness: f32,
    @location(2) line: f32,
};

@vertex
fn vs_main(input: StarInput) -> StarOutput {
    var out: StarOutput;

    // Renormalize the quantized direction (unit to within 2.6e-5 before this;
    // exact after), then push the star far away (within the star far plane).
    // The camera uniform for stars has translation stripped,
    // so this only rotates with the camera.
    let dir = normalize(input.direction.xyz);
    let world_pos = dir * 5000.0;
    out.clip_position = camera.view_proj * vec4<f32>(world_pos, 1.0);

    out.color = input.color_brightness.rgb;
    out.brightness = exp2((FLUX_LEAST + FLUX_SPAN * input.color_brightness.a) * 3.3219281);
    out.line = input.direction.w;

    return out;
}

@fragment
fn fs_main(input: StarOutput) -> @location(0) vec4<f32> {
    // camera.sun_color.x is what twilight leaves of a constellation's lines
    // (sky_frame::twilight_fades); a star has its own light to be judged by, below.
    let intensity = min(input.brightness, 1.0) * select(1.0, camera.sun_color.x, input.line > 0.5);
    // The catalogue's brightnesses were chosen by how a star shows on a black sky, which under this
    // pass's straight alpha blend is color * intensity^2: turned back into light, and divided by
    // the alpha the blend multiplies in.
    var light = tone_curve_inverse(input.color * (intensity * intensity));
    // Under a planet's air no star shows more light than it really sends (camera.true_sun.x: what one of
    // magnitude 6.5 gives a pixel, stars::star_light), so a moonlit sky, a dusk or a lamp near by hides the
    // faint ones and leaves the bright. In space it is so large that the line above decides.
    if (input.line < 0.5) {
        light = min(light, input.color * input.brightness * camera.true_sun.x);
    }
    return vec4<f32>(light / max(intensity, 1.0e-6), intensity);
}
