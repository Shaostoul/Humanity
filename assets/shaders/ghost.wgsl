// ghost.wgsl - your ghost: your own body, see-through (2026-12-26, docs/design/bodies-from-bones.md;
// src/renderer/ghost_pass.rs, data/characters/ghost.ron).
//
// The body is the person's own skinned mesh in their own clothes. Only its outermost skin is drawn: first its depth alone,
// then its light, so nothing inside it (a second sleeve, the far side of a hand) shows as a tangle of layers. Straight
// on it is nearly clear; where it curves away it brightens to a soft rim, and past the skin a little light goes on.
//
// EVERY PLACE HERE IS COUNTED FROM THE CAMERA, never from the ship: far from it the ship's own metres come in steps of
// millimetres, and a hand half a metre from the eye would tremble.

struct Ghost {
    // Places counted from the camera to the screen.
    view_proj: mat4x4<f32>,
    // The mesh to places counted from the camera.
    model: mat4x4<f32>,
    // xyz = its colour, w = how much of it is there
    color: vec4<f32>,
    // its light: straight on, at the rim, on what faces up; w = how narrow the rim is
    light: vec4<f32>,
    // what it hides: straight on, at the rim; z = how far the halo reaches (m), w = how bright it is
    hides: vec4<f32>,
    // the veils: how strong, how many in a metre, how far they have drifted (m); w = 1 when only the arms are seen
    veils: vec4<f32>,
    // how near the camera all of it is there, and none of it (m); then how far behind the wrist the forearm starts to go,
    // and has gone (m)
    fades: vec4<f32>,
    // for the left and the right arm: the wrist (w = how much of the hand is there), the elbow (w = how much of it has
    // gone into sparks) and the end of the longest finger
    wrist: array<vec4<f32>, 2>,
    elbow: array<vec4<f32>, 2>,
    tip: array<vec4<f32>, 2>,
    // the camera's own right and up
    right: vec4<f32>,
    up: vec4<f32>,
};
@group(0) @binding(0) var<uniform> g: Ghost;
// The picture of what is cut out of a strip, such as hair.
@group(1) @binding(0) var picture: texture_2d<f32>;
@group(1) @binding(1) var picture_sampler: sampler;

fn hash(p: vec3<f32>) -> f32 {
    let i = vec3<u32>(vec3<i32>(p));
    var x = i.x * 747796405u + i.y * 2891336453u + i.z * 1181783497u + 1013904223u;
    x = ((x >> ((x >> 28u) + 4u)) ^ x) * 277803737u;
    x = (x >> 22u) ^ x;
    return f32(x) / 4294967295.0;
}

fn noise(p: vec3<f32>) -> f32 {
    let c = floor(p);
    let f = p - c;
    let s = f * f * (3.0 - 2.0 * f);
    let o = vec2<f32>(0.0, 1.0);
    let low = mix(mix(hash(c), hash(c + o.yxx), s.x), mix(hash(c + o.xyx), hash(c + o.yyx), s.x), s.y);
    let high = mix(mix(hash(c + o.xxy), hash(c + o.yxy), s.x), mix(hash(c + o.xyy), hash(c + o.yyy), s.x), s.y);
    return mix(low, high, s.z);
}

struct Out {
    @invariant @builtin(position) pos: vec4<f32>,
    // counted from the camera
    @location(0) at: vec3<f32>,
    @location(1) normal: vec3<f32>,
    // counted from the body, so what drifts in it stays with it
    @location(2) own: vec3<f32>,
    @location(3) uv: vec2<f32>,
};

fn placed(position: vec3<f32>, normal: vec3<f32>, uv: vec2<f32>, out_m: f32) -> Out {
    var out: Out;
    out.normal = normalize((g.model * vec4<f32>(normal, 0.0)).xyz);
    out.at = (g.model * vec4<f32>(position, 1.0)).xyz + out.normal * out_m;
    out.pos = g.view_proj * vec4<f32>(out.at, 1.0);
    out.own = position;
    out.uv = uv;
    return out;
}

@vertex
fn vs_skin(@location(0) position: vec3<f32>, @location(1) normal: vec3<f32>, @location(2) uv: vec2<f32>) -> Out {
    return placed(position, normal, uv, 0.0);
}

@vertex
fn vs_halo(@location(0) position: vec3<f32>, @location(1) normal: vec3<f32>, @location(2) uv: vec2<f32>) -> Out {
    return placed(position, normal, uv, g.hides.z);
}

// How much of one arm is at a place (x), and how brightly it is burning away there (y).
fn arm(k: u32, at: vec3<f32>, own: vec3<f32>) -> vec2<f32> {
    let wrist = g.wrist[k].xyz;
    let elbow = g.elbow[k].xyz;
    let tip = g.tip[k].xyz;
    let fore = normalize(elbow - wrist);
    let behind = dot(at - wrist, fore);
    // The hand is what is near the wrist, the forearm what is near its own line: the rest of the body is not theirs.
    let hand = 1.0 - smoothstep(0.24, 0.26, length(at - wrist));
    let forearm = 1.0 - smoothstep(0.09, 0.105, length(at - wrist - fore * behind));
    let mine = select(hand, forearm, behind > 0.0) * (1.0 - smoothstep(g.fades.z, g.fades.w, behind));
    var here = 1.0;
    var ember = 0.0;
    let gone = g.elbow[k].w;
    if (gone > 0.0) {
        let whole = elbow - tip;
        let along = clamp(dot(at - tip, whole) / dot(whole, whole), 0.0, 1.0);
        let left = along + (noise(own * 130.0) - 0.5) * 0.24 - (gone * 1.3 - 0.13);
        here = smoothstep(0.0, 0.05, left);
        ember = here * (1.0 - smoothstep(0.03, 0.16, left));
    }
    return vec2<f32>(here, ember) * (mine * g.wrist[k].w);
}

fn there(at: vec3<f32>, own: vec3<f32>) -> vec2<f32> {
    var part = vec2<f32>(1.0, 0.0);
    if (g.veils.w > 0.5) {
        part = max(arm(0u, at, own), arm(1u, at, own));
    }
    return part * (g.color.w * smoothstep(g.fades.y, g.fades.x, length(at)));
}

// A strip of hair is the shape its picture says; the picture stands in the left half of its sheet.
fn cut(uv: vec2<f32>) -> f32 {
    return textureSampleLevel(picture, picture_sampler, vec2<f32>(clamp(fract(uv.x), 0.002, 0.998) * 0.5, uv.y), 0.0).a;
}
const CUT_UNDER: f32 = 0.35;
// Less of it than this is none of it.
const NONE: f32 = 0.004;

@fragment
fn fs_depth(in: Out) {
    if (there(in.at, in.own).x < NONE) {
        discard;
    }
}

@fragment
fn fs_depth_cut(in: Out) {
    if (there(in.at, in.own).x < NONE || cut(in.uv) < CUT_UNDER) {
        discard;
    }
}

fn lit(in: Out) -> vec4<f32> {
    let part = there(in.at, in.own);
    if (part.x < NONE) {
        discard;
    }
    let n = normalize(in.normal);
    let rim = pow(1.0 - min(abs(dot(n, normalize(in.at))), 1.0), g.light.w);
    let drift = vec3<f32>(0.0, g.veils.z, 0.4 * g.veils.z);
    let p = (in.own - drift) * g.veils.y;
    let veil = g.veils.x * smoothstep(0.42, 0.8, (noise(p) * 2.0 + noise(p * 2.1 + 17.0)) / 3.0);
    let hides = clamp(g.hides.x + g.hides.y * rim + veil, 0.0, 0.8);
    let glows = g.light.x + g.light.y * rim + g.light.z * max(n.y, 0.0) + veil;
    let shown = g.color.rgb * glows * part.x + mix(g.color.rgb, vec3<f32>(1.0), 0.6) * part.y * 0.7;
    return vec4<f32>(light_shown(min(shown, vec3<f32>(1.0))), hides * part.x);
}

@fragment
fn fs_skin(in: Out) -> @location(0) vec4<f32> {
    return lit(in);
}

@fragment
fn fs_skin_cut(in: Out) -> @location(0) vec4<f32> {
    if (cut(in.uv) < CUT_UNDER) {
        discard;
    }
    return lit(in);
}

// The light past the skin: the far side of a skin a little larger than its own. Over the body itself its depth hides it,
// so what is left is the ring outside, brightest at the skin and nothing at its own edge.
@fragment
fn fs_halo(in: Out) -> @location(0) vec4<f32> {
    let away = dot(normalize(in.normal), normalize(in.at));
    if (away < 0.0) {
        discard;
    }
    let part = there(in.at, in.own).x;
    return vec4<f32>(light_shown(g.color.rgb * (g.hides.w * pow(away, 1.5) * part)), 0.0);
}

// ── Sparks and mist: soft dots that face the camera ──

struct Dot {
    @location(0) at: vec3<f32>,
    @location(1) wide: f32,
    // how it is lit, and 0 for a spark, 1 for mist
    @location(2) color: vec4<f32>,
};

struct DotOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) unit: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) at: vec3<f32>,
};

@vertex
fn vs_dot(@builtin(vertex_index) i: u32, d: Dot) -> DotOut {
    let corner = vec2<f32>(f32(i & 1u), f32(i >> 1u)) * 2.0 - 1.0;
    var out: DotOut;
    out.at = d.at + (g.right.xyz * corner.x + g.up.xyz * corner.y) * d.wide * 0.5;
    out.pos = g.view_proj * vec4<f32>(out.at, 1.0);
    out.unit = corner;
    out.color = d.color;
    return out;
}

@fragment
fn fs_dot(in: DotOut) -> @location(0) vec4<f32> {
    let r = dot(in.unit, in.unit);
    if (r >= 1.0) {
        discard;
    }
    // To nothing at its edge, whatever is in its middle.
    let soft = (1.0 - r) * (1.0 - r);
    if (in.color.w < 0.5) {
        return vec4<f32>(light_shown(min(in.color.rgb * (soft * soft * 1.4), vec3<f32>(1.0))), 0.0);
    }
    let torn = smoothstep(0.25, 0.8, noise(in.at * 9.0 + 40.0) * 0.65 + noise(in.at * 21.0 + 70.0) * 0.35);
    return vec4<f32>(light_shown(in.color.rgb * (soft * torn)), 0.0);
}
