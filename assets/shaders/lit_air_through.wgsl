// The cells of lit_air.wgsl added up along each line of sight, and laid over the picture
// (renderer/lit_air.rs, docs/design/lit-air.md).

struct Through {
    // Cells across, down and deep, and the tiles across the flat picture.
    grid: vec4<f32>,
    // The nearest layer's start and the last one's end, m ahead; how far the picture's edge is to the
    // side and up at 1 m ahead.
    view: vec4<f32>,
    // The scene's projection (m22, m32), and the celestial one's.
    proj: vec4<f32>,
    // The exposure; what fog takes per metre round the eye; 1 = there is ground to look for.
    more: vec4<f32>,
}
@group(0) @binding(0) var<uniform> u: Through;
@group(0) @binding(1) var cells: texture_2d<f32>;
@group(0) @binding(2) var to_sums: texture_storage_3d<rgba16float, write>;
@group(0) @binding(3) var sums: texture_3d<f32>;
@group(0) @binding(4) var samp: sampler;
@group(0) @binding(5) var depth: texture_depth_2d;
@group(0) @binding(6) var to_ground: texture_storage_2d<r32float, write>;
@group(0) @binding(7) var ground: texture_2d<f32>;

const AIR_SCALE: f32 = 4096.0;
const FAR_AWAY: f32 = 1.0e8;

fn ahead_at(k: f32) -> f32 {
    return u.view.x * pow(u.view.y / u.view.x, k / u.grid.z);
}
fn metres(d: f32, m22: f32, m32: f32) -> f32 {
    return select(FAR_AWAY, min(m32 / max(d + m22, 1.0e-12), FAR_AWAY), d > 0.0);
}

// How far off a planet's ground is, kept before the scene pass clears its depth: the nearest of the four
// pixels each of these stands for.
@compute @workgroup_size(8, 8)
fn cs_ground(@builtin(global_invocation_id) id: vec3<u32>) {
    if (any(id.xy >= textureDimensions(to_ground))) {
        return;
    }
    let last = vec2<i32>(textureDimensions(depth)) - 1;
    let at = vec2<i32>(id.xy) * 2;
    let a = max(textureLoad(depth, min(at, last), 0), textureLoad(depth, min(at + vec2<i32>(1, 0), last), 0));
    let b = max(textureLoad(depth, min(at + vec2<i32>(0, 1), last), 0), textureLoad(depth, min(at + vec2<i32>(1, 1), last), 0));
    textureStore(to_ground, vec2<i32>(id.xy), vec4<f32>(metres(max(a, b), u.proj.z, u.proj.w)));
}

// Front to back, each layer's light dimmed by the air before it and by its own (Hillaire 2015, slide 28:
// the light a layer adds is worked out exactly, so a thick one never adds more than it can hold). Rust
// twin: lit_air::through.
@compute @workgroup_size(8, 8)
fn cs_through(@builtin(global_invocation_id) id: vec3<u32>) {
    let grid = vec3<u32>(u.grid.xyz);
    if (any(id.xy >= grid.xy)) {
        return;
    }
    let side = ((vec2<f32>(id.xy) + 0.5) / u.grid.xy * 2.0 - 1.0) * u.view.zw;
    let slant = length(vec3<f32>(side, 1.0));
    var sum = vec3<f32>(0.0);
    var left = 1.0;
    var near = u.view.x * slant;
    for (var k = 0u; k < grid.z; k = k + 1u) {
        let tile = vec2<u32>(k % u32(u.grid.w), k / u32(u.grid.w));
        let c = textureLoad(cells, vec2<i32>(tile * grid.xy + id.xy), 0);
        let far = ahead_at(f32(k) + 1.0) * slant;
        let thick = far - near;
        let passes = exp(-c.a * thick);
        let adds = select(c.rgb * thick, c.rgb * ((1.0 - passes) / max(c.a, 1.0e-9)), c.a * thick > 1.0e-4);
        sum = sum + adds * (left * exp(-u.more.y * 0.5 * (near + far)));
        left = left * passes;
        textureStore(to_sums, vec3<i32>(vec3<u32>(id.xy, k)), vec4<f32>(sum, left));
        near = far;
    }
}

@vertex
fn vs_over(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32(i32(i & 1u) * 4 - 1), f32(i32(i >> 1u) * 4 - 1), 0.0, 1.0);
}

// Blended as light + picture * alpha: what the air sends, and what it lets through.
@fragment
fn fs_over(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let px = vec2<i32>(at.xy);
    var far = metres(textureLoad(depth, px, 0), u.proj.x, u.proj.y);
    if (u.more.z > 0.5) {
        far = min(far, textureLoad(ground, min(px / 2, vec2<i32>(textureDimensions(ground)) - 1), 0).x);
    }
    // A layer's sum stands at its far end, so the sum up to `far` lies half a texel before it.
    let k = u.grid.z * log(max(far, u.view.x) / u.view.x) / log(u.view.y / u.view.x);
    let uv = at.xy / vec2<f32>(textureDimensions(depth));
    let s = textureSampleLevel(sums, samp, vec3<f32>(uv, (k - 0.5) / u.grid.z), 0.0);
    // Nearer than the first layer's end there is only part of it.
    let some = clamp(k, 0.0, 1.0);
    let light = s.rgb * (some * u.more.x / AIR_SCALE);
    if (s.a > 0.9999 && max(light.r, max(light.g, light.b)) < 1.0e-5) {
        discard;
    }
    return vec4<f32>(light_out(light), mix(1.0, s.a, some));
}
