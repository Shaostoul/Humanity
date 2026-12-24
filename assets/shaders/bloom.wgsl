// GLOW AROUND BRIGHT LIGHTS (bloom, rebuilt 2026-12-22; docs/design/renderer-roadmap.md rung 5b).
//
// WHAT IT IS. No lens and no eye is perfect: a few percent of the light from every point lands
// around it instead of on it. Beside something much brighter than the rest of the view (a lamp, a
// fire, a window from a dark room) that few percent outshines the surroundings, and it is most of
// how a picture says "this is brighter than your screen can show". The amount and the shape are
// data (data/lighting/bloom.ron), and nothing is cut off by a threshold: every pixel gives the same
// share away, so a white wall in daylight only trades light with itself and looks the same.
//
// HOW. A chain of half-size pictures (Jimenez, "Next Generation Post Processing in Call of Duty:
// Advanced Warfare", SIGGRAPH 2014): each level a 13-tap downsample of the one before (`fs_down`'s
// job in that talk, a compute dispatch here), then back up, each level mixed with a 3x3 tent of the
// smaller one. Mixing by a constant share s gives level l the weight (1 - s) s^l, and a level's
// kernel covers 4^l times the area, so the light falls off as distance to the power (log2 s - 2):
// s = 0.5 is the inverse cube, s = 1 the inverse square. The eye's own veil lies between them (the
// CIE's 1999 glare equation is a sum of an inverse cube and an inverse square).
//
// The present pass mixes level 0 into the scene's light before the tone curve (present.wgsl).
//
// THE SUN'S DISC is held to the same ceiling as everything else (`params.x`): its own glare is
// computed exactly, from the diffraction of the pupil (present.wgsl, renderer/sun_glare.rs), and
// 36,000 units spread by this chain would count it twice and white the picture out.

struct BloomParams {
    // x: the most light one pixel may give, y: the share s that comes from the next level up,
    // zw spare.
    params: vec4<f32>,
};

@group(0) @binding(0) var src: texture_2d<f32>;
@group(0) @binding(1) var smp: sampler;
@group(0) @binding(2) var<uniform> bloom: BloomParams;
@group(0) @binding(3) var dst: texture_storage_2d<rgba16float, write>;
// The way up only: this level's own downsample (`src` is the smaller level's finished picture).
@group(0) @binding(4) var level: texture_2d<f32>;

fn tap(uv: vec2<f32>) -> vec3<f32> {
    return textureSampleLevel(src, smp, uv, 0.0).rgb;
}

// Hold a tap to the ceiling by its brightest channel, so a held light keeps its colour. Blends can
// pass the scene target's own range, and a NaN here would spread over a quarter of the screen.
fn held(c_in: vec3<f32>) -> vec3<f32> {
    let c = min(max(c_in, vec3<f32>(0.0)), vec3<f32>(60000.0));
    let m = max(c.r, max(c.g, c.b));
    return c * min(1.0, bloom.params.x / max(m, 1.0e-6));
}

// Karis's weight (SIGGRAPH 2013): a box of four taps counts less the brighter it is, on the first
// step only. It keeps one lit pixel from flickering as a whole block when it moves.
fn calm(c: vec3<f32>) -> f32 {
    return 1.0 / (1.0 + max(c.r, max(c.g, c.b)));
}

struct Thirteen { mid: vec3<f32>, tl: vec3<f32>, tr: vec3<f32>, bl: vec3<f32>, br: vec3<f32> };

// The 13 taps as five overlapping boxes of four: one in the middle (half the weight), four round it
// (an eighth each). Each tap is itself a bilinear 2x2, so 36 texels are read.
fn thirteen(uv: vec2<f32>, t: vec2<f32>, hold: bool) -> Thirteen {
    var g: array<vec3<f32>, 13>;
    let o = array<vec2<f32>, 13>(
        vec2<f32>(-2.0, -2.0), vec2<f32>(0.0, -2.0), vec2<f32>(2.0, -2.0),
        vec2<f32>(-2.0, 0.0), vec2<f32>(0.0, 0.0), vec2<f32>(2.0, 0.0),
        vec2<f32>(-2.0, 2.0), vec2<f32>(0.0, 2.0), vec2<f32>(2.0, 2.0),
        vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, -1.0), vec2<f32>(-1.0, 1.0), vec2<f32>(1.0, 1.0));
    for (var i = 0; i < 13; i = i + 1) {
        let c = tap(uv + o[i] * t);
        if (hold) { g[i] = held(c); } else { g[i] = c; }
    }
    var b: Thirteen;
    b.mid = (g[9] + g[10] + g[11] + g[12]) * 0.25;
    b.tl = (g[0] + g[1] + g[3] + g[4]) * 0.25;
    b.tr = (g[1] + g[2] + g[4] + g[5]) * 0.25;
    b.bl = (g[3] + g[4] + g[6] + g[7]) * 0.25;
    b.br = (g[4] + g[5] + g[7] + g[8]) * 0.25;
    return b;
}

// The scene to level 0, at half its size.
@compute @workgroup_size(8, 8)
fn cs_first(@builtin(global_invocation_id) id: vec3<u32>) {
    let size = textureDimensions(dst);
    if (id.x >= size.x || id.y >= size.y) { return; }
    let uv = (vec2<f32>(id.xy) + 0.5) / vec2<f32>(size);
    let b = thirteen(uv, 1.0 / vec2<f32>(textureDimensions(src)), true);
    let w = vec4<f32>(calm(b.tl), calm(b.tr), calm(b.bl), calm(b.br)) * 0.125;
    let wm = calm(b.mid) * 0.5;
    let sum = b.mid * wm + b.tl * w.x + b.tr * w.y + b.bl * w.z + b.br * w.w;
    textureStore(dst, id.xy, vec4<f32>(sum / (wm + w.x + w.y + w.z + w.w), 1.0));
}

// Each level to the next, at half its size.
@compute @workgroup_size(8, 8)
fn cs_down(@builtin(global_invocation_id) id: vec3<u32>) {
    let size = textureDimensions(dst);
    if (id.x >= size.x || id.y >= size.y) { return; }
    let uv = (vec2<f32>(id.xy) + 0.5) / vec2<f32>(size);
    let b = thirteen(uv, 1.0 / vec2<f32>(textureDimensions(src)), false);
    textureStore(dst, id.xy, vec4<f32>(b.mid * 0.5 + (b.tl + b.tr + b.bl + b.br) * 0.125, 1.0));
}

// Back up: this level's own picture mixed with a 3x3 tent of the smaller level's.
@compute @workgroup_size(8, 8)
fn cs_up(@builtin(global_invocation_id) id: vec3<u32>) {
    let size = textureDimensions(dst);
    if (id.x >= size.x || id.y >= size.y) { return; }
    let uv = (vec2<f32>(id.xy) + 0.5) / vec2<f32>(size);
    let t = 1.0 / vec2<f32>(textureDimensions(src));
    var far = tap(uv) * 4.0;
    far += (tap(uv + vec2<f32>(t.x, 0.0)) + tap(uv - vec2<f32>(t.x, 0.0)) + tap(uv + vec2<f32>(0.0, t.y)) + tap(uv - vec2<f32>(0.0, t.y))) * 2.0;
    far += tap(uv + t) + tap(uv - t) + tap(uv + vec2<f32>(t.x, -t.y)) + tap(uv + vec2<f32>(-t.x, t.y));
    let near = textureLoad(level, vec2<i32>(id.xy), 0).rgb;
    textureStore(dst, id.xy, vec4<f32>(mix(near, far / 16.0, bloom.params.y), 1.0));
}
