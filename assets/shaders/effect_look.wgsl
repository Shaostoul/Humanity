// effect_look.wgsl - the finished picture's look: cartoon, sketch, big pixels, paint, night, heat; and the
// line round what you can use (2026-12-22, docs/design/visual-effects.md, blocks 6 and 7;
// src/renderer/effect_looks.rs). One shader for every look: what a look is made of is numbers in
// data/looks.ron.

struct Look {
    // lines, line_px, steps, pixel_px
    a: vec4<f32>,
    // paint_px, hatch, saturation, contrast
    b: vec4<f32>,
    // line_color, bright
    line: vec4<f32>,
    // paper, lift
    paper: vec4<f32>,
    // tint, grain
    tint: vec4<f32>,
    // vignette, scan, heat, streaks
    c: vec4<f32>,
    // veil_color, veil
    veil: vec4<f32>,
    // dark_tone, wash; zw spare
    d: vec4<f32>,
    // spare, the clock of what moves in it, how many warm things, 1 = the screen stores
    // light (an *Srgb one) and not what is shown
    how: vec4<f32>,
    // x, y: the projection's [2][2] and [3][2] (view depth z = y / (depth + x)); zw spare
    depth: vec4<f32>,
    // From the screen to render space.
    back: mat4x4<f32>,
};
struct Warm {
    // Its foot, and how far from its middle line it is warm.
    foot: vec4<f32>,
    // Its top, and how warm it is, 0 to 1.
    top: vec4<f32>,
};
@group(0) @binding(0) var<uniform> look: Look;
@group(0) @binding(1) var picture: texture_2d<f32>;
@group(0) @binding(2) var smooth_edge: sampler;
@group(0) @binding(3) var scene_depth: texture_depth_2d;
@group(0) @binding(4) var<uniform> warm: array<Warm, 64>;

@vertex
fn vs_whole(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32((i << 1u) & 2u) * 2.0 - 1.0, f32(i & 2u) * 2.0 - 1.0, 0.0, 1.0);
}

fn encode(v: vec3<f32>) -> vec3<f32> {
    let hi = 1.055 * pow(max(v, vec3<f32>(0.0031308)), vec3<f32>(1.0 / 2.4)) - 0.055;
    return select(v * 12.92, hi, v > vec3<f32>(0.0031308));
}

fn decode(e: vec3<f32>) -> vec3<f32> {
    let hi = pow((max(e, vec3<f32>(0.04045)) + 0.055) / 1.055, vec3<f32>(2.4));
    return select(e / 12.92, hi, e > vec3<f32>(0.04045));
}

// The picture at a dot, as the eye is shown it.
fn seen(at: vec2<f32>) -> vec3<f32> {
    let v = textureSampleLevel(picture, smooth_edge, at / vec2<f32>(textureDimensions(picture)), 0.0).rgb;
    return select(v, encode(v), look.how.w > 0.5);
}

fn luma(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
}

// How far away a dot of the scene is, metres; the sky is far.
fn away(at: vec2<f32>) -> f32 {
    let last = vec2<i32>(textureDimensions(scene_depth)) - vec2<i32>(1);
    let stored = textureLoad(scene_depth, clamp(vec2<i32>(at), vec2<i32>(0), last), 0);
    return min(look.depth.y / max(stored + look.depth.x, 1.0e-7), 1.0e5);
}

// Where one thing ends and another begins: the distance breaks, or the surface turns (what a flat one
// would have halfway between two dots is not there), or the brightness does. Smoke, flames and shields have
// no distance of their own, so what is behind them counts only where the picture itself changes. And a line
// lies on the darker side of its edge, or thin bright things (words, wires, a roof's bars) would be all line.
fn edge(at: vec2<f32>, far: f32) -> f32 {
    let x = vec2<f32>(far, 0.0);
    let y = vec2<f32>(0.0, far);
    let z = away(at);
    let bend = max(abs(away(at - x) + away(at + x) - 2.0 * z), abs(away(at - y) + away(at + y) - 2.0 * z)) / z;
    let a = seen(at - x);
    let b = seen(at + x);
    let c = seen(at - y);
    let d = seen(at + y);
    let here = seen(at);
    let changes = max(max(length(a - here), length(b - here)), max(length(c - here), length(d - here)));
    let gray = abs(luma(a) - luma(b)) + abs(luma(c) - luma(d));
    let line = max(smoothstep(0.012, 0.05, bend) * smoothstep(0.02, 0.06, changes), smoothstep(0.22, 0.5, gray));
    let about = min(luma(a) + luma(b), luma(c) + luma(d)) * 0.5;
    return line * (1.0 - smoothstep(0.02, 0.10, luma(here) - about));
}

fn speck(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(12.9898, 78.233))) * 43758.547);
}

// The brush: of four squares round the dot, the average of the one that is most of one colour (Kuwahara's
// filter), so that flat parts run together and edges stay.
fn brush(at: vec2<f32>, reach: f32) -> vec3<f32> {
    var best = seen(at);
    var least = 1.0e9;
    for (var q = 0; q < 4; q = q + 1) {
        let way = vec2<f32>(f32(q & 1) * 2.0 - 1.0, f32(q >> 1u) * 2.0 - 1.0);
        var sum = vec3<f32>(0.0);
        var squares = vec3<f32>(0.0);
        for (var i = 0; i < 9; i = i + 1) {
            let c = seen(at + way * vec2<f32>(f32(i % 3), f32(i / 3)) * reach * 0.5);
            sum = sum + c;
            squares = squares + c * c;
        }
        let mean = sum / 9.0;
        let spread = dot(squares / 9.0 - mean * mean, vec3<f32>(1.0));
        if (spread < least) {
            least = spread;
            best = mean;
        }
    }
    return best;
}

// How warm a dot of the scene is: near the middle line of a warm thing, 0 to 1.
fn warmth(at: vec2<f32>) -> f32 {
    let size = vec2<f32>(textureDimensions(picture));
    let last = vec2<i32>(textureDimensions(scene_depth)) - vec2<i32>(1);
    let stored = textureLoad(scene_depth, clamp(vec2<i32>(at), vec2<i32>(0), last), 0);
    if (stored <= 0.0) {
        return 0.0;
    }
    let here = look.back * vec4<f32>(at.x / size.x * 2.0 - 1.0, 1.0 - at.y / size.y * 2.0, stored, 1.0);
    let p = here.xyz / here.w;
    var most = 0.0;
    for (var i = 0; i < i32(look.how.z); i = i + 1) {
        let w = warm[i];
        let line = w.top.xyz - w.foot.xyz;
        let t = clamp(dot(p - w.foot.xyz, line) / max(dot(line, line), 1.0e-6), 0.0, 1.0);
        let far = length(p - (w.foot.xyz + line * t));
        most = max(most, w.top.w * smoothstep(w.foot.w, w.foot.w * 0.35, far));
    }
    return most;
}

// From cold to hot: blue-black, violet, red, orange, yellow, white.
fn heat_color(t: f32) -> vec3<f32> {
    let a = mix(vec3<f32>(0.01, 0.01, 0.10), vec3<f32>(0.32, 0.05, 0.55), smoothstep(0.0, 0.35, t));
    let b = mix(a, vec3<f32>(0.90, 0.16, 0.20), smoothstep(0.30, 0.55, t));
    let c = mix(b, vec3<f32>(1.0, 0.62, 0.10), smoothstep(0.52, 0.76, t));
    return mix(c, vec3<f32>(1.0, 1.0, 0.86), smoothstep(0.74, 1.0, t));
}

// The pencil goes over the paper in small patches, and turns a little from one to the next: which patch this dot is in,
// 0 to 1. Even strokes over the whole picture would be a pattern of stripes, and still stripes as strong as these can
// bring on a seizure (docs/reference/findings/2026-12-23-flash-and-pattern-limits.md); a patch holds four or five.
fn hand(at: vec2<f32>) -> f32 {
    let about = floor(at / 26.0);
    var least = 1.0e9;
    var which = 0.0;
    for (var i = 0; i < 9; i = i + 1) {
        let q = about + vec2<f32>(f32(i % 3), f32(i / 3)) - 1.0;
        let to = at - (q + 0.15 + 0.7 * vec2<f32>(speck(q), speck(q + 17.0))) * 26.0;
        let far = dot(to, to);
        if (far < least) {
            least = far;
            which = speck(q + vec2<f32>(3.0, 9.0));
        }
    }
    return which;
}

// A stroke of the pencil every so many dots, about one way: how much of it is on this dot.
fn stroke(at: vec2<f32>, about: f32, apart: f32, hand: f32) -> f32 {
    let way = about + (hand - 0.5) * 0.9;
    let far = abs(fract(dot(at, vec2<f32>(cos(way), sin(way))) / apart + fract(hand * 37.0)) - 0.5) * apart;
    return smoothstep(1.1, 0.35, far);
}

@fragment
fn fs_look(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(picture));
    var at = pos.xy;
    if (look.a.w > 1.0) {
        at = (floor(at / look.a.w) + 0.5) * look.a.w;
    }
    var c = seen(at);
    if (look.b.x > 0.5) {
        c = brush(at, look.b.x);
    }
    if (look.c.w > 0.001) {
        // Drawn out from the middle, more toward the rim.
        let out_from = (at - size * 0.5) * look.c.w * 0.35;
        var sum = c;
        for (var i = 1; i < 12; i = i + 1) {
            sum = sum + seen(at - out_from * f32(i) / 12.0);
        }
        c = sum / 12.0;
    }
    if (look.c.z > 0.001) {
        let shape = pow(luma(c), 0.7) * 0.34;
        c = mix(c, heat_color(max(shape, warmth(at) * (0.82 + 0.18 * luma(c)))), look.c.z);
    }
    // The dark is lifted, the bright stays.
    c = vec3<f32>(1.0) - pow(max(vec3<f32>(1.0) - c, vec3<f32>(0.0)), vec3<f32>(1.0 + look.paper.w));
    // Dark places keep some tone: only they are opened up, in their own colour.
    c = c * (1.0 + look.d.x * pow(1.0 - min(luma(c), 1.0), 3.0));
    c = mix(vec3<f32>(luma(c)), c, look.b.z);
    c = max((c - 0.5) * look.b.w + 0.5, vec3<f32>(0.0)) * look.line.w * look.tint.rgb;
    if (look.a.z > 1.5) {
        let was = max(luma(c), 1.0e-3);
        let most = look.a.z - 1.0;
        // Up to the next step at its middle, so black stays black and white stays white; a little of the way there
        // is a slope, or a soft shade would be cut into specks; and what is under the first step is dark, not black.
        let t = min(was, 1.0) * most + 0.5;
        let step_up = (floor(t) - 1.0 + smoothstep(0.0, 0.18, fract(t))) / most;
        let now = max(step_up, 0.38 / most * smoothstep(0.0, 0.05, was));
        c = c * min(mix(now, was, 0.12) / was, 4.0);
    }
    if (look.b.y > 0.001) {
        let shade = luma(c);
        var ink = 0.0;
        let turn = hand(pos.xy);
        ink = max(ink, 0.65 * stroke(pos.xy, 0.785, 7.0, turn) * smoothstep(0.62, 0.42, shade));
        ink = max(ink, stroke(pos.xy, -0.785, 7.0, fract(turn * 7.3)) * smoothstep(0.38, 0.22, shade));
        ink = max(ink, stroke(pos.xy, 1.571, 5.0, fract(turn * 13.7)) * smoothstep(0.20, 0.08, shade));
        // Flat shade under the strokes, so that light words on a dark board are light still.
        ink = max(ink, look.d.y * (1.0 - smoothstep(0.06, 0.30, shade)));
        let sheet = look.paper.rgb * (0.97 + 0.03 * speck(floor(pos.xy * 0.5)));
        c = mix(c, mix(sheet, look.line.rgb, ink * 0.8), look.b.y);
    }
    if (look.a.x > 0.001) {
        c = mix(c, look.line.rgb, clamp(edge(at, max(look.a.y, 1.0)) * look.a.x, 0.0, 1.0));
    }
    if (look.c.y > 0.001) {
        // The lines run together where the picture is bright, as on such a screen: none takes more than 7% of white
        // away. Still stripes stronger than that over the whole picture can bring on a seizure.
        let bare = decode(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)));
        let lined = decode(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)) * (1.0 - look.c.y * step(0.5, fract(pos.y / 4.0))));
        c = encode(mix(bare, lined, min(1.0, 0.07 / max(luma(bare) - luma(lined), 1.0e-4))));
    }
    c = c + (speck(pos.xy + fract(look.how.y * 7.13) * 911.0) - 0.5) * look.tint.w;
    let from_middle = length((pos.xy / size - 0.5) * vec2<f32>(1.0, 0.85)) * 1.6;
    c = c * (1.0 - look.c.x * smoothstep(0.55, 1.2, from_middle));
    // Over all of it, so that a dark room goes white as a bright one does.
    c = mix(c, look.veil.rgb, clamp(look.veil.w, 0.0, 1.0));
    let shown = clamp(c, vec3<f32>(0.0), vec3<f32>(1.0));
    return vec4<f32>(select(shown, decode(shown), look.how.w > 0.5), 1.0);
}
