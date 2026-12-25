// THE SEA'S WAVES (2026-12-23; docs/design/sea-waves.md, src/renderer/sea_waves.rs): four squares of water of
// different sizes, worked out anew every frame and read by the megashader (pbr/94-sea-waves.wgsl).
//
// Tessendorf 2001, "Simulating Ocean Water": the sea is a sum of waves of every length and way, each as high as the
// wind makes such waves (`sea_share`, LOCKSTEP with `Sea::share` in crates/humanity-terrain/src/sea_waves.rs), and the
// inverse Fourier transform adds them all up at once. The transform is Govindaraju and others 2008 ("High Performance
// Discrete Fourier Transforms on Graphics Processors"): four waves are joined into one at a time, so a row of 256
// takes four rounds. Each carries two real pictures, one as the other's imaginary part.
//
//   cs_share   how high each wave is: only when the wind has changed
//   cs_waves   where each stands now, and from it the eight pictures' waves
//   cs_rows    the transform along
//   cs_columns the transform across, the foam, and the two textures of each size
//   cs_smaller the textures' smaller copies

const N: u32 = 256u;
const SIZES: u32 = 4u;
const TAU: f32 = 6.28318530718;
const PI: f32 = 3.14159265359;

struct SeaNow {
    // The way the wind blows on the sheet, the peak's turn (radians a second), the weight.
    wind: vec4<f32>,
    // The swell's way, its peak's turn, its weight.
    swell: vec4<f32>,
    // Gravity, how the spread narrows, how much the peaks stand out (wind sea, swell).
    more: vec4<f32>,
    // The clock as a share of its round, seconds since the last frame, how much the water moves sideways, how long foam
    // stays, seconds.
    clock: vec4<f32>,
    // Which of the two textures is this frame's; 1 when there is no last frame; the round of the clock, seconds.
    turn: vec4<f32>,
    // Each size: it repeats after x metres and carries the waves from y to z metres long; the squeeze at which its
    // water breaks.
    size: array<vec4<f32>, 4>,
}

@group(0) @binding(0) var<uniform> sea: SeaNow;
// Each wave's two random numbers, and the two halves of its height.
@group(0) @binding(1) var<storage, read_write> waves: array<vec4<f32>>;
// The eight pictures, two to a number pair: sideways, height, the slopes and how they squeeze the water.
@group(0) @binding(2) var<storage, read_write> work_a: array<vec4<f32>>;
@group(0) @binding(3) var<storage, read_write> work_b: array<vec4<f32>>;
@group(0) @binding(4) var<storage, read_write> foam: array<f32>;
@group(0) @binding(5) var made: texture_storage_2d_array<rgba16float, write>;

fn at(size: u32, x: u32, y: u32) -> u32 {
    return (size * N + y) * N + x;
}

// The wave number of a point of a row, in whole waves.
fn signed_of(i: u32) -> f32 {
    return select(f32(i) - f32(N), f32(i), i <= N / 2u);
}

fn spread_whole(s: f32) -> f32 {
    return sqrt(s + 0.25 + 1.0 / (32.0 * s + 14.6)) / (2.0 * sqrt(PI));
}

fn jonswap(w: f32, wp: f32, stands_out: f32) -> f32 {
    let sigma = select(0.09, 0.07, w <= wp);
    let off = (w - wp) / (sigma * wp);
    let ratio = wp / w;
    let r4 = ratio * ratio * ratio * ratio;
    return exp(-1.25 * r4) * pow(stands_out, exp(-0.5 * off * off)) / (w * w * w * w * w);
}

const SWELL_NARROW: f32 = 25.0;

fn sea_share(k: vec2<f32>) -> f32 {
    let kl = length(k);
    if (kl < 1.0e-6) {
        return 0.0;
    }
    let w = sqrt(sea.more.x * kl);
    let u = k / kl;
    let wp = sea.wind.z;
    let narrow = select(9.77 * pow(w / wp, sea.more.y), 6.97 * pow(w / wp, 4.06), w < wp);
    let with_wind = clamp(0.5 + 0.5 * dot(u, sea.wind.xy), 0.0, 1.0);
    let with_swell = clamp(0.5 + 0.5 * dot(u, sea.swell.xy), 0.0, 1.0);
    let wind = sea.wind.w * jonswap(w, wp, sea.more.z) * spread_whole(narrow) * pow(max(with_wind, 1.0e-20), narrow);
    let far = sea.swell.w * jonswap(w, sea.swell.z, sea.more.w) * spread_whole(SWELL_NARROW)
        * pow(max(with_swell, 1.0e-20), SWELL_NARROW);
    return (wind + far) * sea.more.x / (2.0 * w) / kl;
}

@compute @workgroup_size(8, 8, 1)
fn cs_share(@builtin(global_invocation_id) id: vec3<u32>) {
    let size = sea.size[id.z];
    let side = TAU / size.x;
    let k = vec2<f32>(signed_of(id.x), signed_of(id.y)) * side;
    let long = TAU / max(length(k), 1.0e-9);
    let i = at(id.z, id.x, id.y);
    let own = id.x != N / 2u && id.y != N / 2u && (id.x + id.y) > 0u && long > size.y && long <= size.z;
    let high = select(0.0, 0.5 * side * sqrt(sea_share(k)), own);
    waves[i] = vec4<f32>(waves[i].xy, waves[i].xy * high);
}

fn times(a: vec2<f32>, b: vec2<f32>) -> vec2<f32> {
    return vec2<f32>(a.x * b.x - a.y * b.y, a.x * b.y + a.y * b.x);
}

fn turned(turns: f32) -> vec2<f32> {
    let a = TAU * fract(turns);
    return vec2<f32>(cos(a), sin(a));
}

@compute @workgroup_size(8, 8, 1)
fn cs_waves(@builtin(global_invocation_id) id: vec3<u32>) {
    let side = TAU / sea.size[id.z].x;
    let k = vec2<f32>(signed_of(id.x), signed_of(id.y)) * side;
    let kl = max(length(k), 1.0e-9);
    let i = at(id.z, id.x, id.y);
    let there = waves[i].zw;
    let back = waves[at(id.z, (N - id.x) % N, (N - id.y) % N)].zw;
    // A whole number of times round, so that the clock may start again without a jump.
    let rounds = round(sqrt(sea.more.x * kl) * sea.turn.z / TAU);
    let now = turned(-rounds * sea.clock.x);
    let h = times(there, now) + times(vec2<f32>(back.x, -back.y), vec2<f32>(now.x, -now.y));
    // i times h, which is what a slope or a sideways step is made of.
    let ih = vec2<f32>(-h.y, h.x);
    let u = k / kl;
    // Sideways: i u h. The slope: i k h. How the sideways steps change over the water: -u k h.
    let along = ih * u.x;
    let across = ih * u.y;
    let twist = -h * (u.x * k.y);
    let slope_a = ih * k.x;
    let slope_b = ih * k.y;
    let squeeze_a = -h * (u.x * k.x);
    let squeeze_b = -h * (u.y * k.y);
    // Two real pictures in one: the first plus i times the second.
    work_a[i] = vec4<f32>(along.x - across.y, along.y + across.x, h.x - twist.y, h.y + twist.x);
    work_b[i] = vec4<f32>(slope_a.x - slope_b.y, slope_a.y + slope_b.x, squeeze_a.x - squeeze_b.y, squeeze_a.y + squeeze_b.x);
}

var<workgroup> line_a: array<vec4<f32>, 256>;
var<workgroup> line_b: array<vec4<f32>, 256>;

fn two(v: vec4<f32>, w: vec2<f32>) -> vec4<f32> {
    return vec4<f32>(times(v.xy, w), times(v.zw, w));
}

fn i_times(v: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(-v.y, v.x, -v.w, v.z);
}

// One round of the transform for point `j` of 64: its four numbers, turned and joined.
fn joined(v0: vec4<f32>, v1_in: vec4<f32>, v2_in: vec4<f32>, v3_in: vec4<f32>, j: u32, span: u32) -> mat4x4<f32> {
    let part = f32(j % span) / f32(span * 4u);
    let v1 = two(v1_in, turned(part));
    let v2 = two(v2_in, turned(2.0 * part));
    let v3 = two(v3_in, turned(3.0 * part));
    let a0 = v0 + v2;
    let a1 = v0 - v2;
    let a2 = v1 + v3;
    let a3 = i_times(v1 - v3);
    return mat4x4<f32>(a0 + a2, a1 + a3, a0 - a2, a1 - a3);
}

@compute @workgroup_size(64, 1, 1)
fn cs_rows(@builtin(workgroup_id) group: vec3<u32>, @builtin(local_invocation_index) j: u32) {
    let row = at(group.y, 0u, group.x);
    var a = mat4x4<f32>(work_a[row + j], work_a[row + j + 64u], work_a[row + j + 128u], work_a[row + j + 192u]);
    var b = mat4x4<f32>(work_b[row + j], work_b[row + j + 64u], work_b[row + j + 128u], work_b[row + j + 192u]);
    var span = 1u;
    for (var round_no = 0u; round_no < 4u; round_no = round_no + 1u) {
        a = joined(a[0], a[1], a[2], a[3], j, span);
        b = joined(b[0], b[1], b[2], b[3], j, span);
        let first = (j / span) * span * 4u + (j % span);
        line_a[first] = a[0];
        line_a[first + span] = a[1];
        line_a[first + 2u * span] = a[2];
        line_a[first + 3u * span] = a[3];
        line_b[first] = b[0];
        line_b[first + span] = b[1];
        line_b[first + 2u * span] = b[2];
        line_b[first + 3u * span] = b[3];
        workgroupBarrier();
        a = mat4x4<f32>(line_a[j], line_a[j + 64u], line_a[j + 128u], line_a[j + 192u]);
        b = mat4x4<f32>(line_b[j], line_b[j + 64u], line_b[j + 128u], line_b[j + 192u]);
        workgroupBarrier();
        span = span * 4u;
    }
    work_a[row + j] = a[0];
    work_a[row + j + 64u] = a[1];
    work_a[row + j + 128u] = a[2];
    work_a[row + j + 192u] = a[3];
    work_b[row + j] = b[0];
    work_b[row + j + 64u] = b[1];
    work_b[row + j + 128u] = b[2];
    work_b[row + j + 192u] = b[3];
}

// One point of the water is done: write it down.
fn finish(size: u32, x: u32, y: u32, a: vec4<f32>, b: vec4<f32>) {
    let sideways = sea.clock.z;
    let squeezed = b.zw * sideways;
    let twist = a.w * sideways;
    // How much room this piece of water has left (the determinant of its move): under a limit it breaks.
    let room = (1.0 + squeezed.x) * (1.0 + squeezed.y) - twist * twist;
    let i = at(size, x, y);
    let breaks = sea.size[size].w;
    let now = smoothstep(breaks, breaks * 1.25 + 1.0e-3, 1.0 - room);
    let kept = select(foam[i] * exp(-sea.clock.y / max(sea.clock.w, 0.01)), 0.0, sea.turn.y > 0.5);
    let white = max(now, kept);
    foam[i] = white;
    let p = vec2<u32>(x, y);
    textureStore(made, p, size + SIZES * u32(sea.turn.x), vec4<f32>(a.xy * sideways, a.z, white));
    textureStore(made, p, size + SIZES * 2u, vec4<f32>(b.xy, squeezed));
}

@compute @workgroup_size(64, 1, 1)
fn cs_columns(@builtin(workgroup_id) group: vec3<u32>, @builtin(local_invocation_index) j: u32) {
    let top = at(group.y, group.x, 0u);
    let q = 64u * N;
    let me = top + j * N;
    var a = mat4x4<f32>(work_a[me], work_a[me + q], work_a[me + 2u * q], work_a[me + 3u * q]);
    var b = mat4x4<f32>(work_b[me], work_b[me + q], work_b[me + 2u * q], work_b[me + 3u * q]);
    var span = 1u;
    for (var round_no = 0u; round_no < 4u; round_no = round_no + 1u) {
        a = joined(a[0], a[1], a[2], a[3], j, span);
        b = joined(b[0], b[1], b[2], b[3], j, span);
        let first = (j / span) * span * 4u + (j % span);
        line_a[first] = a[0];
        line_a[first + span] = a[1];
        line_a[first + 2u * span] = a[2];
        line_a[first + 3u * span] = a[3];
        line_b[first] = b[0];
        line_b[first + span] = b[1];
        line_b[first + 2u * span] = b[2];
        line_b[first + 3u * span] = b[3];
        workgroupBarrier();
        a = mat4x4<f32>(line_a[j], line_a[j + 64u], line_a[j + 128u], line_a[j + 192u]);
        b = mat4x4<f32>(line_b[j], line_b[j + 64u], line_b[j + 128u], line_b[j + 192u]);
        workgroupBarrier();
        span = span * 4u;
    }
    finish(group.y, group.x, j, a[0], b[0]);
    finish(group.y, group.x, j + 64u, a[1], b[1]);
    finish(group.y, group.x, j + 128u, a[2], b[2]);
    finish(group.y, group.x, j + 192u, a[3], b[3]);
}

@group(1) @binding(0) var larger: texture_2d_array<f32>;
@group(1) @binding(1) var smaller: texture_storage_2d_array<rgba16float, write>;

// A smaller copy: each point the mean of four, so that far water is calm where its waves are finer than a pixel.
@compute @workgroup_size(8, 8, 1)
fn cs_smaller(@builtin(global_invocation_id) id: vec3<u32>) {
    let size = textureDimensions(smaller);
    if (id.x >= size.x || id.y >= size.y) {
        return;
    }
    let p = vec2<i32>(id.xy) * 2;
    let l = i32(id.z);
    let sum = textureLoad(larger, p, l, 0) + textureLoad(larger, p + vec2<i32>(1, 0), l, 0)
        + textureLoad(larger, p + vec2<i32>(0, 1), l, 0) + textureLoad(larger, p + vec2<i32>(1, 1), l, 0);
    textureStore(smaller, vec2<i32>(id.xy), l, sum * 0.25);
}
