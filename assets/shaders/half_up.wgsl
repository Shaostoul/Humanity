// A PICTURE DRAWN AT HALF SIZE, BROUGHT UP TO THE WHOLE (2026-12-26, src/renderer/half_up.rs): what is soft and dear, a smoke or an aurora,
// is worked out for every second pixel each way. Of the four round a pixel each counts by how near it is, and hardly where something else
// stands there, so that an edge before it stays sharp (Kopf, Cohen, Lischinski and Uyttendaele 2007, "Joint Bilateral Upsampling").

@group(0) @binding(0) var half_in: texture_2d<f32>;
@group(0) @binding(1) var depth: texture_depth_2d;

struct Over {
    @builtin(position) at: vec4<f32>,
    // From the picture's upper left corner.
    @location(0) uv: vec2<f32>,
}

@vertex
fn vs(@builtin(vertex_index) i: u32) -> Over {
    let c = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return Over(vec4<f32>(c * 2.0 - 1.0, 0.0, 1.0), vec2<f32>(c.x, 1.0 - c.y));
}

// How near what stands there is (reversed, endless). LOCKSTEP: smoke.wgsl `fs_smoke` and pbr/95-emission-pass.wgsl ask at the same pixel for each of
// theirs. The middle of a half picture's pixel lies between two of the whole one's: a quarter more makes it always the farther.
fn stands(uv: vec2<f32>) -> f32 {
    let size = vec2<i32>(textureDimensions(depth));
    return textureLoad(depth, clamp(vec2<i32>(uv * vec2<f32>(size) + 0.25), vec2<i32>(0), size - 1), 0);
}

@fragment
fn fs(in: Over) -> @location(0) vec4<f32> {
    let size = vec2<i32>(textureDimensions(half_in));
    let at = in.uv * vec2<f32>(size) - 0.5;
    let low = floor(at);
    let f = at - low;
    let mine = stands(in.uv);
    var sum = vec4<f32>(0.0);
    var all = 0.0;
    for (var i = 0; i < 4; i = i + 1) {
        let o = vec2<i32>(i & 1, i >> 1u);
        let its_at = clamp(vec2<i32>(low) + o, vec2<i32>(0), size - 1);
        let its = stands((vec2<f32>(its_at) + 0.5) / vec2<f32>(size));
        let near = mix(1.0 - f, f, vec2<f32>(o));
        let w = (near.x * near.y + 0.001) / (0.01 + abs(its - mine) / max(max(its, mine), 1.0e-9));
        sum = sum + textureLoad(half_in, its_at, 0) * w;
        all = all + w;
    }
    return sum / all;
}
