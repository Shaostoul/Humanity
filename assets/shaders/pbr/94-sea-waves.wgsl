// THE SEA'S WAVES (2026-12-23; docs/design/sea-waves.md): the four squares of water worked out this frame
// (assets/shaders/sea_waves.wgsl), read. A place on the sea is a place on a flat sheet: its distances along two fixed
// directions of the planet's frame, `camera.waves[4]` and `[5]`. The eye's place in each square is `camera.waves[0..3].xy`
// (a share of the square), so every number here is small near the eye.
//
// Layers: 0 to 3 this frame's or the last one's movement of each size (along, across, up, foam), 4 to 7 the other's
// (`waves[5].w` says which), 8 to 11 this frame's slopes and squeeze.

fn sea_waves_on() -> bool {
    return camera.waves[4].w > 0.5;
}

// The sheet's directions laid flat against the ground at `radial`, both in the planet's frame.
fn sea_flat(way: vec3<f32>, radial: vec3<f32>) -> vec3<f32> {
    return normalize(way - radial * dot(way, radial));
}

// How far the water that rests `from_eye` (planet frame, metres) has moved: along, across, up. `cell_m`: how far apart
// the mesh's points are here; waves the mesh cannot carry are left out by reading a smaller copy. The finest size is
// too fine for any mesh: only light sees it.
fn sea_moved(from_eye: vec3<f32>, cell_m: f32, last: bool) -> vec3<f32> {
    let on = vec2<f32>(dot(from_eye, camera.waves[4].xyz), dot(from_eye, camera.waves[5].xyz));
    let turn = select(camera.waves[5].w, 1.0 - camera.waves[5].w, last);
    var sum = vec3<f32>(0.0);
    for (var c = 0u; c < 3u; c = c + 1u) {
        let row = camera.waves[c];
        // The copy whose points lie as far apart as the mesh's.
        let lod = log2(max(cell_m * row.w, 1.0));
        let kept = 1.0 - smoothstep(4.0, 5.5, lod);
        if (kept > 0.0) {
            sum = sum + kept * textureSampleLevel(sea_waves_tex, ground_samp, row.xy + on * row.z, i32(c + 4u * u32(turn)), lod).xyz;
        }
    }
    return sum;
}

// SHORT WAVES BREAK ON THE CRESTS OF THE LONG ONES (2026-12-26): how much of a smaller square's white is there, where the larger ones
// squeeze the water by `long` (below nothing where they draw it together). Each square has its white in the same places every time it
// repeats, which from the air stood in straight rows, 61 and 311 m apart. `wide`: how wide a pixel is on the water, metres.
// `camera.waves[4].w` is one over how much the first size squeezes it (root mean square). The two numbers are
// humanity_terrain::sea_waves's, which makes the smaller squares so much whiter: the sea has as much white as before.
const SEA_GATHERS: vec2<f32> = vec2<f32>(0.6, 1.6);
const SEA_GATHERED: f32 = 0.142;
fn sea_gathered(size: u32, long: f32, wide: f32) -> f32 {
    if (size == 0u) {
        return 1.0;
    }
    // The first two sizes together squeeze it 1.6 times as much, until a pixel is wider than the second one's waves.
    let more = select(mix(1.6, 1.0, smoothstep(3.0, 15.0, wide)), 1.0, size == 1u);
    let there = smoothstep(SEA_GATHERS.x, SEA_GATHERS.y, -long * camera.waves[4].w / more);
    return mix(there, SEA_GATHERED, smoothstep(15.0, 50.0, wide));
}

// ---- Foam falls apart into strands (2026-12-26) ----
// The bubbles of a patch draw together on the borders between larger ones, so that white water becomes a net, and the net thinner and
// thinner. Where `foam` of the water is white, that share of these strands is: near by one sees them, and from farther than one can tell them
// apart the same white as before. (Until then a pattern was multiplied with it, which took two thirds of the white away.)

// How far `p` is from the border between the two nearest of points strewn one to a cell, 0 on it. Repeats after `n` cells.
fn foam_net(p: vec2<f32>, n: f32, other: f32) -> f32 {
    let cell = floor(p);
    var near = 9.0;
    var next = 9.0;
    for (var k = 0; k < 9; k = k + 1) {
        let c = cell + vec2<f32>(f32(k % 3) - 1.0, f32(k / 3) - 1.0);
        let own = c - n * floor(c / n);
        let d = length(c + vec2<f32>(hash21(own + other), hash21(own + other + 37.7)) - p);
        next = min(next, max(d, near));
        near = min(near, d);
    }
    return next - near;
}

// `foam` of the water white, as strands. `uv`: where in a square that repeats after `every_m` metres; `wide`: a pixel there, metres.
fn sea_strands(uv: vec2<f32>, every_m: f32, foam: f32, wide: f32) -> f32 {
    let afar = smoothstep(0.12, 0.45, wide);
    if (foam < 0.004 || afar >= 1.0) {
        return foam;
    }
    let u = fract(uv);
    // Bent, so that no border is straight; whole bends to a square, so that it goes on past its edge.
    let turn = 6.2831853 * u;
    let at = u * every_m + 0.25 * sin(vec2<f32>(20.0 * turn.y + 1.3 * sin(9.0 * turn.x), 17.0 * turn.x + 1.1 * sin(11.0 * turn.y)));
    let n = max(round(every_m / vec2<f32>(1.1, 0.36)), vec2<f32>(1.0));
    let net = 0.68 * foam_net(at * n.x / every_m, n.x, 0.0) + 0.32 * foam_net(at * n.y / every_m, n.y, 11.3);
    // So much of the net lies under this: worked out from its own numbers (`as_much_white_in_strands_as_there_was`).
    let under = 0.26 * sqrt(foam) + 0.126 * foam + 0.21 * pow(foam, 5.3);
    // Its edge is thin froth, some 8 cm wide. (Until 2026-12-27 a third of that: close by the strands looked cut out of paper.)
    let soft = min(0.07 + 0.3 * wide, under);
    return mix(1.0 - smoothstep(under - soft, under + soft, net), foam, afar);
}

struct SeaSlope {
    // The way uphill in the planet's frame, metres up a metre along.
    grad: vec3<f32>,
    foam: f32,
    // The share of a real sea's steepness that is in `grad`; the rest is finer than this pixel.
    seen: f32,
}

// The sea's slope at a point of its surface. `from_eye`: where the water there rests (planet frame); `across_m`: how wide a
// pixel is there across the sight line, `along`: the sight line over the water, `graze`: how much longer the pixel is
// along it.
fn sea_slope(from_eye: vec3<f32>, radial: vec3<f32>, across_m: f32, along: vec3<f32>, graze: f32) -> SeaSlope {
    let e = camera.waves[4].xyz;
    let n = camera.waves[5].xyz;
    let on = vec2<f32>(dot(from_eye, e), dot(from_eye, n));
    let far = vec2<f32>(dot(along, e), dot(along, n)) * (across_m / max(graze, 0.05));
    let side = normalize(vec2<f32>(-far.y, far.x) + vec2<f32>(1.0e-6, 0.0)) * across_m;
    var slope = vec2<f32>(0.0);
    var squeeze = vec2<f32>(0.0);
    var foam = 0.0;
    var long = 0.0;
    let wide = across_m / sqrt(max(graze, 0.05));
    for (var c = 0u; c < 4u; c = c + 1u) {
        let row = camera.waves[c];
        let uv = row.xy + on * row.z;
        let s = textureSampleGrad(sea_waves_tex, ground_samp, uv, i32(8u + c), side * row.z, far * row.z);
        slope = slope + s.xy;
        squeeze = squeeze + s.zw;
        let white = textureSampleGrad(sea_waves_tex, ground_samp, uv, i32(c + 4u * u32(camera.waves[5].w)), side * row.z, far * row.z).w;
        foam = foam + white * sea_gathered(c, long, wide);
        if (c < 2u) {
            long = long + s.z + s.w;
        }
    }
    // The water there has been moved sideways, which steepens a crest's sides.
    let real = slope / max(vec2<f32>(1.0) + squeeze, vec2<f32>(0.35));
    var out: SeaSlope;
    out.grad = sea_flat(e, radial) * real.x + sea_flat(n, radial) * real.y;
    let square = camera.waves[2];
    out.foam = sea_strands(square.xy + on * square.z, 1.0 / max(square.z, 1.0e-6), clamp(foam, 0.0, 1.0), wide);
    // The waves longer than two pixels, by the table in rows 6 and 7: each number four times the length of the last.
    let step = clamp(log2(max(2.0 * wide, 0.125) * 8.0) * 0.5, 0.0, 6.999);
    let i = u32(step);
    let a = camera.waves[6u + i / 4u][i % 4u];
    let b = camera.waves[6u + (i + 1u) / 4u][(i + 1u) % 4u];
    out.seen = mix(a, b, fract(step));
    return out;
}
