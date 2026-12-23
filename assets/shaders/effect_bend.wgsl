// effect_bend.wgsl - what bends the picture behind it: a shockwave, hot air over a fire, a heavy thing's
// pull on the light (2026-12-22, docs/design/visual-effects.md, block 5; src/renderer/effect_bend.rs).
//
// Two passes. The first writes, for every dot of a half-size picture, how far the scene there is pushed
// aside (a share of the screen), each bend adding its own. The second reads a copy of the scene from
// where it was pushed and writes it back, only where anything was pushed at all.

struct Camera {
    view_proj: mat4x4<f32>,
    view_pos: vec4<f32>,
    // The buffer goes on (lights, sun, fill); nothing here reads the rest.
};
@group(0) @binding(0) var<uniform> camera: Camera;

// The particles' own group (particle_sprites.wgsl): the same view, the same depth.
struct View {
    right: vec4<f32>,
    up: vec4<f32>,
    // x, y: the projection's [2][2] and [3][2] (view depth z = y / (depth + x)); z = 1 with soft edges
    depth: vec4<f32>,
};
@group(1) @binding(0) var<uniform> view: View;
@group(1) @binding(3) var scene_depth: texture_depth_2d;

struct Out {
    @builtin(position) pos: vec4<f32>,
    // Across it, -1 to 1 each way.
    @location(0) q: vec2<f32>,
    // Which kind, how hard it pushes, how long it has been there, spare.
    @location(1) @interpolate(flat) how: vec4<f32>,
    // Half its size on the screen, as a share of it; how far away its middle is; half its size in metres.
    @location(2) @interpolate(flat) seen: vec4<f32>,
};

@vertex
fn vs_push(@builtin(vertex_index) i: u32, @location(0) at: vec4<f32>, @location(1) how: vec4<f32>) -> Out {
    var corners = array<vec2<f32>, 6>(vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, -1.0), vec2<f32>(-1.0, 1.0), vec2<f32>(-1.0, 1.0), vec2<f32>(1.0, -1.0), vec2<f32>(1.0, 1.0));
    let q = corners[i];
    let right = view.right.xyz * at.w;
    let up = view.up.xyz * at.w;
    let middle = camera.view_proj * vec4<f32>(at.xyz, 1.0);
    let side = camera.view_proj * vec4<f32>(at.xyz + right, 1.0);
    let top = camera.view_proj * vec4<f32>(at.xyz + up, 1.0);
    let w = max(middle.w, 0.05);
    let wide = abs(side.x / max(side.w, 0.05) - middle.x / w) * 0.5;
    let tall = abs(top.y / max(top.w, 0.05) - middle.y / w) * 0.5;
    var out: Out;
    out.pos = camera.view_proj * vec4<f32>(at.xyz + right * q.x + up * q.y, 1.0);
    out.q = q;
    out.how = how;
    // Standing inside it, it fills the screen and no more.
    out.seen = vec4<f32>(min(wide, 1.0), min(tall, 1.0), middle.w, at.w);
    return out;
}

fn hash(p: vec2<f32>) -> vec2<f32> {
    let q = vec2<f32>(dot(p, vec2<f32>(127.1, 311.7)), dot(p, vec2<f32>(269.5, 183.3)));
    return fract(sin(q) * 43758.547) * 2.0 - 1.0;
}

// Smooth noise, two numbers of it, each -1 to 1.
fn noise(p: vec2<f32>) -> vec2<f32> {
    let i = floor(p);
    let f = p - i;
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), u.x), mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}

@fragment
fn fs_push(in: Out) -> @location(0) vec2<f32> {
    // What is behind it bends; what is in front of it does not. This picture is half the scene's size.
    let last = vec2<i32>(textureDimensions(scene_depth)) - vec2<i32>(1);
    let stored = textureLoad(scene_depth, min(vec2<i32>(in.pos.xy * 2.0), last), 0);
    let behind = view.depth.y / max(stored + view.depth.x, 1.0e-6) - in.seen.z;
    let far = length(in.q);
    let out_from = in.q / max(far, 1.0e-3);
    var push = vec2<f32>(0.0);
    var there = clamp(behind / max(in.seen.w * 0.25, 0.05) + 1.0, 0.0, 1.0);
    if (in.how.x < 0.5) {
        // A shockwave: a ring that pushes outward, strongest at its front.
        let from_front = (far - 0.84) / 0.10;
        push = out_from * exp(-from_front * from_front);
    } else if (in.how.x < 1.5) {
        // Hot air: it wavers, rising, over a column that widens and thins out toward its top.
        let up = in.q.y * 0.5 + 0.5;
        let side = abs(in.q.x) / (0.45 + 0.45 * up);
        let much = smoothstep(1.0, 0.25, side) * smoothstep(0.0, 0.12, up) * smoothstep(1.0, 0.35, up);
        let at = in.q * vec2<f32>(1.0, 1.0) * in.seen.w * 5.0;
        let t = in.how.z * 2.6;
        push = (noise(at - vec2<f32>(0.0, t)) + 0.5 * noise(at * 2.3 - vec2<f32>(3.1, t * 1.7))) * much * 0.66;
        there = clamp(behind / 0.4, 0.0, 1.0);
    } else {
        // A heavy thing bends the light that goes past it, so what is behind it is seen spread outward round
        // it. In its very middle it only looks larger: a dark ball there stays, and light curves round it.
        push = in.q * smoothstep(1.0, 0.55, far) * 0.125 / (far * far + 0.0784);
    }
    // Up on the screen is down in a picture.
    return push * vec2<f32>(1.0, -1.0) * in.seen.xy * in.how.y * there;
}

// ── The second pass: the scene, from where it was pushed. ──
@group(0) @binding(0) var scene: texture_2d<f32>;
@group(0) @binding(1) var smooth_edge: sampler;
@group(0) @binding(2) var pushed: texture_2d<f32>;

@vertex
fn vs_whole(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32((i << 1u) & 2u) * 2.0 - 1.0, f32(i & 2u) * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fs_bent(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(scene));
    let at = pos.xy / size;
    let push = textureSampleLevel(pushed, smooth_edge, at, 0.0).xy;
    // Under a fifth of a dot nothing moves.
    if (dot(push * size, push * size) < 0.04) {
        discard;
    }
    // Red is bent a little less than blue, as glass and hot air bend it.
    let green = textureSampleLevel(scene, smooth_edge, at - push, 0.0);
    let red = textureSampleLevel(scene, smooth_edge, at - push * 0.96, 0.0).r;
    let blue = textureSampleLevel(scene, smooth_edge, at - push * 1.04, 0.0).b;
    return vec4<f32>(red, green.g, blue, green.a);
}
