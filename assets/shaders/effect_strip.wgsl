// effect_strip.wgsl - an effect's strips: beams, lightning and trails, always turned to face you
// (2026-12-22, docs/design/visual-effects.md, block 3; src/renderer/effect_shapes.rs).

struct Camera {
    view_proj: mat4x4<f32>,
    view_pos: vec4<f32>,
    // The buffer goes on (lights, sun, fill); nothing here reads the rest.
};
@group(0) @binding(0) var<uniform> camera: Camera;

// The particles' own group (particle_sprites.wgsl): the same view, the same depth.
struct View {
    // w: how many metres one pixel is, a metre away
    right: vec4<f32>,
    up: vec4<f32>,
    // x, y: the projection's [2][2] and [3][2] (view depth z = y / (depth + x)); z = 1 with soft edges
    depth: vec4<f32>,
};
@group(1) @binding(0) var<uniform> view: View;
@group(1) @binding(3) var scene_depth: texture_depth_2d;

struct Out {
    @builtin(position) pos: vec4<f32>,
    @location(0) side: f32,
    @location(1) color: vec4<f32>,
    @location(2) run: vec4<f32>,
    @location(3) half_m: f32,
};

@vertex
fn vs_main(
    @location(0) at: vec3<f32>,
    @location(1) side: f32,
    @location(2) way: vec3<f32>,
    @location(3) half_m: f32,
    @location(4) color: vec4<f32>,
    @location(5) run: vec4<f32>,
) -> Out {
    let to_eye = camera.view_pos.xyz - at;
    let away = max(length(to_eye), 1.0e-3);
    // Seen straight along it a strip has no side of its own: the camera's will do.
    let across = cross(way, to_eye / away);
    let far = length(across);
    let right = select(view.right.xyz, across / max(far, 1.0e-6), far > 1.0e-3);
    // Never thinner than a pixel and a half: a far one is dimmer instead, and does not break up.
    let least = view.right.w * away * 0.75;
    let half_now = max(half_m, least);
    var out: Out;
    out.pos = camera.view_proj * vec4<f32>(at + right * side * half_now, 1.0);
    out.side = side;
    out.color = color * (half_m / max(half_now, 1.0e-6));
    out.run = run;
    out.half_m = half_now;
    return out;
}

fn metres(depth: f32) -> f32 {
    return view.depth.y / max(depth + view.depth.x, 1.0e-7);
}

@fragment
fn fs_main(in: Out) -> @location(0) vec4<f32> {
    let off = abs(in.side);
    // A hot middle in a soft glow of its own colour.
    let core = smoothstep(0.4, 0.05, off);
    let glow = (1.0 - off) * (1.0 - off);
    var much = glow * 0.6 + core;
    if (in.run.y > 0.0) {
        let bead = 0.5 + 0.5 * sin(6.2831853 * in.run.y * (in.run.x - in.run.z));
        much *= 0.45 + 0.9 * bead * bead;
    }
    if (view.depth.z > 0.5) {
        let here = metres(in.pos.z);
        let behind = metres(textureLoad(scene_depth, vec2<i32>(in.pos.xy), 0));
        much *= clamp((behind - here) / max(in.half_m, 0.01), 0.0, 1.0) * clamp((here - 0.1) / 0.4, 0.0, 1.0);
    }
    let brightest = max(in.color.r, max(in.color.g, in.color.b));
    let color = mix(in.color.rgb, vec3<f32>(brightest), core * 0.65);
    return vec4<f32>(light_shown(color * much), in.color.a * clamp(much, 0.0, 1.0));
}
