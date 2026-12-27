// THE SKIN OF THE THROWN WATER (docs/design/water-effects.md, section 3): its bits as balls, drawn out along the way they go
// for as long as the shutter is open. How far ahead of the eye the nearest is, at every dot; how much water lies
// behind that, at every fourth; and then the nearest's distances evened out, so that balls become one skin.
//
// The evening is a narrow-range filter after Truong and Yuksel ("A Narrow-Range Filter for Screen-Space Fluid Rendering",
// 2018): a neighbour far in front belongs to other water and is left out, one far behind counts as if it stood just
// behind, so that edges stay where they are. One way across the picture, then the other.

struct Bit {
    at: vec4<f32>,
    goes: vec4<f32>,
}

@group(0) @binding(0) var<uniform> water: Water;
@group(0) @binding(1) var<storage, read> bits: array<Bit>;
// The scene's own distances, metres ahead of the eye
@group(0) @binding(2) var scene_far: texture_2d<f32>;
@group(1) @binding(0) var nearest: texture_2d<f32>;

struct Ball {
    @builtin(position) pos: vec4<f32>,
    // Along its way and across, in its own size
    @location(0) on: vec2<f32>,
    // How far ahead it is, its size, how far its middle is drawn out (in its size), how much water it is, metres
    @location(1) @interpolate(flat) ball: vec4<f32>,
    // How it goes over the picture (metres a second, right and up), how white
    @location(2) @interpolate(flat) more: vec3<f32>,
}

// Where a dot `s` of the picture (-1 to 1) at `z` metres ahead is.
fn at_dot(s: vec2<f32>, z: f32) -> vec3<f32> {
    return water.eye.xyz + (water.ahead.xyz + water.right.xyz * s.x + water.up.xyz * s.y) * z;
}

@vertex
fn vs_ball(@builtin(vertex_index) corner: u32, @builtin(instance_index) n: u32) -> Ball {
    var out: Ball;
    out.pos = vec4<f32>(2.0, 2.0, 0.0, 1.0);
    if (n >= arrayLength(&bits)) { return out; }
    let b = bits[n];
    let to = b.at.xyz - water.eye.xyz;
    let z = dot(to, water.ahead.xyz);
    let size = max(b.at.w, 0.7 * z / water.depth.z);
    if (z < 0.08 + size || b.at.w <= 0.0) { return out; }
    // Right and up of the picture, one metre long.
    let right = normalize(water.right.xyz);
    let up = normalize(water.up.xyz);
    let goes = vec2<f32>(dot(b.goes.xyz, right), dot(b.goes.xyz, up));
    let fast = length(goes);
    let way = select(vec2<f32>(1.0, 0.0), goes / max(fast, 1.0e-4), fast > 1.0e-4);
    let long = min(0.5 * fast * water.look.x, 12.0 * size) / size;
    let c = vec2<f32>(f32(corner & 1u) * 2.0 - 1.0, f32(corner >> 1u) * 2.0 - 1.0);
    let on = vec2<f32>(c.x * (1.0 + long), c.y);
    let flat_at = way * (on.x * size) + vec2<f32>(-way.y, way.x) * (on.y * size);
    // The picture's own square: right and up there are 1 / |right| and 1 / |up| of a metre at one metre.
    let s = vec2<f32>(dot(to, right) + flat_at.x, dot(to, up) + flat_at.y) / (z * vec2<f32>(length(water.right.xyz), length(water.up.xyz)));
    out.pos = vec4<f32>(s + vec2<f32>(water.right.w, water.up.w), 0.5, 1.0);
    out.on = on;
    let ball = 4.18879 * b.at.w * b.at.w * b.at.w;
    out.ball = vec4<f32>(z, size, long, ball / (size * size * (3.14159 + 4.0 * long)));
    out.more = vec3<f32>(goes, b.goes.w);
    return out;
}

// How far from the drawn-out ball's middle line, in its size, squared; 1 is its edge.
fn off_line(on: vec2<f32>, long: f32) -> f32 {
    let x = max(abs(on.x) - long, 0.0);
    return x * x + on.y * on.y;
}

struct Near {
    @location(0) far: f32,
    @builtin(frag_depth) depth: f32,
}

@fragment
fn fs_near(in: Ball) -> Near {
    let d2 = off_line(in.on, in.ball.z);
    if (d2 >= 1.0) { discard; }
    let z = in.ball.x - in.ball.y * sqrt(1.0 - d2);
    if (z > textureLoad(scene_far, vec2<i32>(in.pos.xy), 0).r) { discard; }
    var out: Near;
    out.far = z;
    out.depth = clamp(water.depth.y / z - water.depth.x, 0.0, 1.0);
    return out;
}

// How much water, metres of it along the line of sight, spread smoothly over the ball; how white all of that is; and
// how it moves.
@fragment
fn fs_much(in: Ball) -> @location(0) vec4<f32> {
    let d2 = off_line(in.on, in.ball.z);
    if (d2 >= 1.0) { discard; }
    // A dot here is two of the picture's.
    if (in.ball.x > textureLoad(scene_far, vec2<i32>(in.pos.xy) * 2, 0).r) { discard; }
    let much = in.ball.w * 2.0 * (1.0 - d2);
    return vec4<f32>(much, much * in.more.z, in.more.xy * much);
}

@vertex
fn vs_all(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0);
}

fn evened(at: vec2<i32>, way: vec2<i32>) -> f32 {
    let own = textureLoad(nearest, at, 0).r;
    if (own <= 0.0) { discard; }
    // Twice as wide as a ball of the skin, in dots.
    let wide = water.more.z * water.depth.z / own;
    let reach = i32(clamp(ceil(2.0 * wide), 1.0, 24.0));
    let s = max(wide, 0.6);
    let other = 8.0 * water.more.z;
    let just = water.more.z;
    var low = own - other;
    var high = own + other;
    var sum = own;
    var all = 1.0;
    // Out from the middle, both ways at once.
    for (var i = 1; i <= reach; i = i + 1) {
        let a = textureLoad(nearest, at + way * i, 0).r;
        let b = textureLoad(nearest, at - way * i, 0).r;
        var w = vec2<f32>(exp(-f32(i * i) / (2.0 * s * s)));
        // Left out on both sides, or one side alone would lean the skin.
        if (a <= 0.0 || a < low) { w = vec2<f32>(0.0); }
        if (b <= 0.0 || b < low) { w = vec2<f32>(0.0); }
        if (w.x <= 0.0) { continue; }
        let za = select(a, own + just, a > high);
        let zb = select(b, own + just, b > high);
        sum = sum + w.x * (za + zb);
        all = all + 2.0 * w.x;
        // What is near may lead on to what is a little farther.
        if (a <= high) { low = min(low, a - other); high = max(high, a + other); }
        if (b <= high) { low = min(low, b - other); high = max(high, b + other); }
    }
    return sum / all;
}

@fragment
fn fs_across(@builtin(position) pos: vec4<f32>) -> @location(0) f32 {
    return evened(vec2<i32>(pos.xy), vec2<i32>(1, 0));
}

@fragment
fn fs_down(@builtin(position) pos: vec4<f32>) -> @location(0) f32 {
    return evened(vec2<i32>(pos.xy), vec2<i32>(0, 1));
}
