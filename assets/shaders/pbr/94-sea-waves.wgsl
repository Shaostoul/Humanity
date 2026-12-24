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
    for (var c = 0u; c < 4u; c = c + 1u) {
        let row = camera.waves[c];
        let uv = row.xy + on * row.z;
        let s = textureSampleGrad(sea_waves_tex, ground_samp, uv, i32(8u + c), side * row.z, far * row.z);
        slope = slope + s.xy;
        squeeze = squeeze + s.zw;
        foam = foam + textureSampleGrad(sea_waves_tex, ground_samp, uv, i32(c + 4u * u32(camera.waves[5].w)), side * row.z, far * row.z).w;
    }
    // The water there has been moved sideways, which steepens a crest's sides.
    let real = slope / max(vec2<f32>(1.0) + squeeze, vec2<f32>(0.35));
    var out: SeaSlope;
    out.grad = sea_flat(e, radial) * real.x + sea_flat(n, radial) * real.y;
    out.foam = clamp(foam, 0.0, 1.0);
    // The waves longer than two pixels, by the table in rows 6 and 7: each number four times the length of the last.
    let step = clamp(log2(max(2.0 * across_m / sqrt(max(graze, 0.05)), 0.125) * 8.0) * 0.5, 0.0, 6.999);
    let i = u32(step);
    let a = camera.waves[6u + i / 4u][i % 4u];
    let b = camera.waves[6u + (i + 1u) / 4u][(i + 1u) % 4u];
    out.seen = mix(a, b, fract(step));
    return out;
}
