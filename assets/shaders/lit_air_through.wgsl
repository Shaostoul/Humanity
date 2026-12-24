// The cells of lit_air.wgsl added up along each line of sight, and laid over the picture
// (renderer/lit_air.rs, docs/design/lit-air.md).

struct Through {
    // Cells across, down and deep, and the tiles across the flat picture.
    grid: vec4<f32>,
    // The nearest layer's start and the last one's end, m ahead; how far the picture's edge is to the
    // side and up at 1 m ahead.
    view: vec4<f32>,
    // The exposure; what fog takes per metre round the eye.
    more: vec4<f32>,
}
@group(0) @binding(0) var<uniform> u: Through;
@group(0) @binding(1) var cells: texture_2d<f32>;
@group(0) @binding(2) var to_sums: texture_storage_3d<rgba16float, write>;
@group(0) @binding(3) var sums: texture_3d<f32>;
@group(0) @binding(4) var samp: sampler;
// How far off everything is, metres (view_distance.wgsl).
@group(0) @binding(5) var distances: texture_2d<f32>;

const AIR_SCALE: f32 = 4096.0;

fn ahead_at(k: f32) -> f32 {
    return u.view.x * pow(u.view.y / u.view.x, k / u.grid.z);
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
    let far = textureLoad(distances, vec2<i32>(at.xy), 0).x;
    // A layer's sum stands at its far end, so the sum up to `far` lies half a texel before it.
    let k = u.grid.z * log(max(far, u.view.x) / u.view.x) / log(u.view.y / u.view.x);
    let uv = at.xy / vec2<f32>(textureDimensions(distances));
    let s = textureSampleLevel(sums, samp, vec3<f32>(uv, (k - 0.5) / u.grid.z), 0.0);
    // Nearer than the first layer's end there is only part of it.
    let some = clamp(k, 0.0, 1.0);
    let light = s.rgb * (some * u.more.x / AIR_SCALE);
    if (s.a > 0.9999 && max(light.r, max(light.g, light.b)) < 1.0e-5) {
        discard;
    }
    return vec4<f32>(light_out(light), mix(1.0, s.a, some));
}
