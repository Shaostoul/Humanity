// WHAT A SCREEN SENDS OUT (2026-12-23, src/renderer/screen_light.rs): the mean colour of the picture on it, asked at
// 1,296 places spread evenly over it, for the lamp it is to the room.

@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var smooth_samp: sampler;
@group(0) @binding(2) var<storage, read_write> mean: vec4<f32>;

const ACROSS: u32 = 16u;
const DOWN: u32 = 9u;
const EACH: u32 = 3u;

var<workgroup> parts: array<vec4<f32>, 144>;

@compute @workgroup_size(16, 9)
fn cs_mean(@builtin(local_invocation_id) id: vec3<u32>, @builtin(local_invocation_index) here: u32) {
    var sum = vec3<f32>(0.0);
    for (var k = 0u; k < EACH * EACH; k = k + 1u) {
        let at = vec2<f32>(id.xy * EACH + vec2<u32>(k % EACH, k / EACH)) + vec2<f32>(0.5);
        let c = textureSampleLevel(picture, smooth_samp, at / vec2<f32>(f32(ACROSS * EACH), f32(DOWN * EACH)), 0.0).rgb;
        sum = sum + max(c, vec3<f32>(0.0));
    }
    parts[here] = vec4<f32>(sum, f32(EACH * EACH));
    workgroupBarrier();
    if (here == 0u) {
        var all = vec4<f32>(0.0);
        for (var k = 0u; k < ACROSS * DOWN; k = k + 1u) {
            all = all + parts[k];
        }
        mean = vec4<f32>(all.rgb / all.w, 1.0);
    }
}
