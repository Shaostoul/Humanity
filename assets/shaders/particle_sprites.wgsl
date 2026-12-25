// particle_sprites.wgsl - the pool's particles as pictures that face the camera (2026-12-22,
// docs/design/visual-effects.md, block 2). The places, colours and sizes were written by
// particle_pool.wgsl; this only turns each into four corners and paints it.
//
// ONE WAY OF BLENDING FOR BOTH KINDS. What comes out is light times how solid the particle is, and
// how much of the picture behind stays is a number of its own: smoke covers (1), a spark only adds
// (0), and a flame may be in between. So flames in their own smoke are drawn in one go, in order.
//
// SOFT EDGES. Where a particle nears the thing behind it, it fades over the given metres instead of
// being cut along a straight line, and it fades before it reaches the eye. The scene's depth is
// tested and read in the same pass, so it is bound read-only there.

struct Camera {
    view_proj: mat4x4<f32>,
    view_pos: vec4<f32>,
    // The buffer goes on (lights, sun, fill); nothing here reads the rest.
};
@group(0) @binding(0) var<uniform> camera: Camera;

struct View {
    // The camera's right and up, in the scene's metres
    right: vec4<f32>,
    up: vec4<f32>,
    // x, y: the projection's [2][2] and [3][2] (view depth z = y / (depth + x)); z = 1 with soft edges
    depth: vec4<f32>,
};
@group(1) @binding(0) var<uniform> view: View;
@group(1) @binding(1) var pictures: texture_2d_array<f32>;
@group(1) @binding(2) var smooth_sampler: sampler;
@group(1) @binding(3) var scene_depth: texture_depth_2d;

struct Out {
    @builtin(position) pos: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) @interpolate(flat) page: f32,
    // x = how much it covers, y = the metres it fades over
    @location(3) @interpolate(flat) look: vec2<f32>,
    // 1 = its colour was chosen by how it looks (a spark), 0 = it is light that fell on it (smoke, rain)
    @location(4) @interpolate(flat) glow: f32,
};

@vertex
fn vs_main(
    @builtin(vertex_index) vi: u32,
    @location(0) at: vec3<f32>,
    @location(1) size: f32,
    @location(2) color: vec4<f32>,
    @location(3) streak: vec3<f32>,
    @location(4) angle_glow: vec2<f32>,
    @location(5) page: f32,
    @location(6) look: vec2<f32>,
) -> Out {
    let corner = vec2<f32>(f32(vi & 1u) * 2.0 - 1.0, f32((vi >> 1u) & 1u) * 2.0 - 1.0);
    let half = size * 0.5;
    // Along the way it goes when it streaks, else turned by its own angle.
    let going = vec2<f32>(dot(streak, view.right.xyz), dot(streak, view.up.xyz));
    let long = length(going);
    var up = vec2<f32>(sin(angle_glow.x), cos(angle_glow.x));
    if (long > 1.0e-4) {
        up = going / long;
    }
    let right = vec2<f32>(up.y, -up.x);
    let flat_at = right * (corner.x * half) + up * (corner.y * (half + long * 0.5));
    let world = at + view.right.xyz * flat_at.x + view.up.xyz * flat_at.y;
    var out: Out;
    out.pos = camera.view_proj * vec4<f32>(world, 1.0);
    out.color = color;
    out.uv = vec2<f32>(corner.x * 0.5 + 0.5, 0.5 - corner.y * 0.5);
    out.page = page;
    out.look = look;
    out.glow = angle_glow.y;
    return out;
}

fn metres(depth: f32) -> f32 {
    // Nothing behind at all is as far as can be, never a division by nothing.
    return view.depth.y / max(depth + view.depth.x, 1.0e-7);
}

@fragment
fn fs_main(in: Out) -> @location(0) vec4<f32> {
    let page = floor(in.page);
    let a = textureSample(pictures, smooth_sampler, in.uv, i32(page));
    let b = textureSample(pictures, smooth_sampler, in.uv, i32(page) + 1);
    let picture = mix(a, b, in.page - page);
    let here = metres(in.pos.z);
    var solid = in.color.a * picture.a;
    if (in.look.y > 0.0 && view.depth.z > 0.5) {
        let behind = metres(textureLoad(scene_depth, vec2<i32>(in.pos.xy), 0));
        solid *= clamp((behind - here) / in.look.y, 0.0, 1.0);
        // Before the eye, over the same distance: walking into smoke never slaps a flat card across the view.
        solid *= clamp((here - 0.1) / in.look.y, 0.0, 1.0);
    }
    if (solid < 0.002) {
        discard;
    }
    let color = in.color.rgb * picture.rgb * solid;
    return vec4<f32>(mix(light_out(color), light_shown(color), in.glow), solid * in.look.x);
}
