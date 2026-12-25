// The picture of everything that is not see-through (renderer/scene_copy.rs): its light, and how far ahead of
// the eye it is, metres, in alpha. The sea bends and mirrors it (pbr/92-clear-water.wgsl).

@group(0) @binding(0) var scene: texture_2d<f32>;
@group(0) @binding(1) var far: texture_2d<f32>;

// The most a half float says; open sky says it too.
const FARTHEST: f32 = 6.5e4;

@vertex
fn vs_copy(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let at = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(at * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fs_copy(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let px = vec2<i32>(at.xy);
    return vec4<f32>(textureLoad(scene, px, 0).rgb, min(textureLoad(far, px, 0).x, FARTHEST));
}
