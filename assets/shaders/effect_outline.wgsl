// effect_outline.wgsl - the line round what you can use (2026-12-22, docs/design/visual-effects.md, block 6;
// src/renderer/effect_looks.rs). First the chosen things are drawn into a mask, only where they are seen;
// then every dot beside the mask and not in it is part of the line.

struct Line {
    view_proj: mat4x4<f32>,
    // Its colour as the screen stores it, and how strong it is.
    color: vec4<f32>,
    // x: how wide, in dots; the rest spare
    how: vec4<f32>,
};
@group(0) @binding(0) var<uniform> line: Line;
@group(0) @binding(1) var mask: texture_2d<f32>;

@vertex
fn vs_mask(@location(0) at: vec3<f32>, @location(1) row0: vec4<f32>, @location(2) row1: vec4<f32>, @location(3) row2: vec4<f32>) -> @builtin(position) vec4<f32> {
    let p = vec4<f32>(at, 1.0);
    return line.view_proj * vec4<f32>(dot(row0, p), dot(row1, p), dot(row2, p), 1.0);
}

@fragment
fn fs_mask() -> @location(0) vec4<f32> {
    return vec4<f32>(1.0);
}

@vertex
fn vs_whole(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32((i << 1u) & 2u) * 2.0 - 1.0, f32(i & 2u) * 2.0 - 1.0, 0.0, 1.0);
}

fn masked(at: vec2<i32>) -> f32 {
    let last = vec2<i32>(textureDimensions(mask)) - vec2<i32>(1);
    return textureLoad(mask, clamp(at, vec2<i32>(0), last), 0).r;
}

@fragment
fn fs_line(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let at = vec2<i32>(pos.xy);
    if (masked(at) > 0.5) {
        discard;
    }
    // Two rings of eight: the outer one alone is the soft edge.
    var near = 0.0;
    var far = 0.0;
    for (var i = 0; i < 8; i = i + 1) {
        let turn = f32(i) * 0.7853982;
        let way = vec2<f32>(cos(turn), sin(turn));
        near = max(near, masked(at + vec2<i32>(round(way * line.how.x * 0.6))));
        far = max(far, masked(at + vec2<i32>(round(way * line.how.x))));
    }
    let much = max(near, far * 0.6) * line.color.a;
    if (much < 0.01) {
        discard;
    }
    return vec4<f32>(line.color.rgb, much);
}
