// lightning.wgsl - a flash of lightning (2026-12-23, docs/design/lightning.md; src/renderer/lightning.rs): the cloud
// lit from inside, and the bolt under it. Both are drawn over the finished sky, land and clouds while the depth still
// holds the land's. The numbers come with the frame's exposure in them. The light it throws on the land and the sea is
// in 08-sky-light.wgsl.

struct Flash {
    // The camera's axes: w = half the picture's width and its height a metre away, and how many metres a pixel is there.
    right: vec4<f32>,
    up: vec4<f32>,
    ahead: vec4<f32>,
    // From metres from the eye to the picture.
    view_proj: mat4x4<f32>,
    // x, y: view depth is y / (depth + x); z: how much of the clouds' picture is shown.
    depth: vec4<f32>,
    // The channel in the cloud, from one end to the other, metres from the eye: w = what it gives, over the way light
    // goes free in cloud; and 1 / how far it reaches in it.
    one_end: vec4<f32>,
    other_end: vec4<f32>,
    color: vec4<f32>,
};
@group(0) @binding(0) var<uniform> flash: Flash;
@group(0) @binding(1) var scene_depth: texture_depth_2d;
// The clouds as they are drawn (premultiplied; a = how much of what is behind they hide), and how far off each begins,
// kilometres (0 = none there).
@group(0) @binding(2) var clouds: texture_2d<f32>;
@group(0) @binding(3) var clouds_away: texture_2d<f32>;
@group(0) @binding(4) var smooth_samp: sampler;

const LIGHT_MOST: f32 = 2000.0;

fn land_away(at: vec2<f32>) -> f32 {
    return flash.depth.y / max(textureLoad(scene_depth, vec2<i32>(at), 0) + flash.depth.x, 1.0e-9);
}

struct Screen {
    @builtin(position) pos: vec4<f32>,
    @location(0) ndc: vec2<f32>,
};

@vertex
fn vs_glow(@builtin(vertex_index) i: u32) -> Screen {
    var out: Screen;
    out.ndc = vec2<f32>(f32(i32(i & 1u) * 4 - 1), f32(i32(i & 2u) * 2 - 1));
    out.pos = vec4<f32>(out.ndc, 0.0, 1.0);
    return out;
}

// How far off the cloud begins there, metres; 0 = no cloud.
fn cloud_away(uv: vec2<f32>) -> f32 {
    let size = vec2<f32>(textureDimensions(clouds_away));
    let at = uv * size - 0.5;
    let f = fract(at);
    var sum = 0.0;
    var much = 0.0;
    for (var i = 0; i < 4; i++) {
        let c = vec2<i32>(i & 1, i >> 1u);
        let km = textureLoad(clouds_away, clamp(vec2<i32>(floor(at)) + c, vec2<i32>(0), vec2<i32>(size) - 1), 0).r;
        let w = mix(1.0 - f.x, f.x, f32(c.x)) * mix(1.0 - f.y, f.y, f32(c.y)) * select(0.0, 1.0, km > 0.0) + select(0.0, 1.0e-5, km > 0.0);
        sum += km * w;
        much += w;
    }
    return select(0.0, 1000.0 * sum / max(much, 1.0e-9), much > 0.0);
}

// What a place of the cloud's side gets from the channel.
fn from_channel(p: vec3<f32>) -> f32 {
    var light = 0.0;
    for (var i = 0; i < 8; i++) {
        let r = max(distance(p, mix(flash.one_end.xyz, flash.other_end.xyz, (f32(i) + 0.5) / 8.0)), 60.0);
        light += exp(-r * flash.other_end.w) / r;
    }
    return light * 0.125;
}

// A WISP IN FRONT IS NOT THE CLOUD (2026-12-26). The picture has where a cloud begins, and it begins at the first trace of one: a shred that hangs far
// before the lit cloud was as dark as if nothing were behind it, and stood round a near bolt like the shadow of a hand. So the
// cloud's side is looked for all round the pixel too, as wide as light spreads on its way out (WIDE of how far it reaches), and
// the brighter places count the most.
const LOOKS: i32 = 13;
const WIDE: f32 = 0.2;
const WIDEST: f32 = 0.15;

// Light that wanders through a cloud from a line in it: it falls off as one over the way from it, and faster past the
// cloud's own depth (diffusion; van de Hulst 1980).
@fragment
fn fs_glow(in: Screen) -> @location(0) vec4<f32> {
    let uv = vec2<f32>(in.ndc.x, -in.ndc.y) * 0.5 + 0.5;
    let hides = textureSampleLevel(clouds, smooth_samp, uv, 0.0).a * flash.depth.z;
    let away = cloud_away(uv);
    if (hides < 0.004 || away <= 0.0) {
        discard;
    }
    let ray = flash.ahead.xyz + flash.right.xyz * (in.ndc.x * flash.right.w) + flash.up.xyz * (in.ndc.y * flash.up.w);
    let way = normalize(ray);
    // Land in front of the cloud hides it.
    if (land_away(in.pos.xy) * length(ray) < away) {
        discard;
    }
    let far = max(length(flash.one_end.xyz + flash.other_end.xyz) * 0.5, 1.0);
    let wide = min(WIDE / (max(flash.other_end.w, 1.0e-6) * far), WIDEST) * vec2<f32>(0.5 / flash.right.w, 0.5 / flash.up.w);
    var lit = array<f32, LOOKS>();
    var share = array<f32, LOOKS>();
    var most = 0.0;
    var much = 0.0;
    for (var i = 0; i < LOOKS; i++) {
        let turn = f32(i) * 2.3999632;
        let there = uv + vec2<f32>(cos(turn), sin(turn)) * sqrt(f32(i) / f32(LOOKS - 1)) * wide;
        let off = cloud_away(clamp(there, vec2<f32>(0.0), vec2<f32>(1.0)));
        share[i] = select(0.0, textureSampleLevel(clouds, smooth_samp, there, 0.0).a, off > 0.0);
        lit[i] = from_channel(way * off);
        most = max(most, lit[i] * share[i]);
        much += share[i];
    }
    // Nearly the brightest of them, and yet no step where one more or less looks past a wisp: their twelfth powers' mean.
    var sum = 0.0;
    for (var i = 0; i < LOOKS; i++) {
        let part = min(lit[i] / max(most, 1.0e-30), 1.0e3);
        let four = part * part * part * part;
        sum += share[i] * four * four * four;
    }
    let light = most * pow(sum / max(much, 1.0e-6), 1.0 / 12.0);
    return vec4<f32>(flash.color.rgb * min(light * flash.one_end.w * clamp(hides, 0.0, 1.0), LIGHT_MOST), 0.0);
}

struct Bolt {
    @builtin(position) pos: vec4<f32>,
    @location(0) side: f32,
    @location(1) light: f32,
};

@vertex
fn vs_bolt(@location(0) at: vec3<f32>, @location(1) side: f32, @location(2) along: vec3<f32>, @location(3) half_m: f32, @location(4) light: f32) -> Bolt {
    let away = max(length(at), 1.0);
    let across = cross(along, at / away);
    let far = length(across);
    // Never thinner than two pixels: a far one is fainter instead, and does not break up. (A slope a pixel long on
    // either side adds up to the same wherever the bolt lies between the pixels.)
    let half_now = max(half_m, flash.ahead.w * away);
    var out: Bolt;
    out.pos = flash.view_proj * vec4<f32>(at + select(flash.right.xyz, across / max(far, 1.0e-6), far > 1.0e-3) * side * half_now, 1.0);
    out.side = side;
    out.light = light * half_m / half_now;
    return out;
}

@fragment
fn fs_bolt(in: Bolt) -> @location(0) vec4<f32> {
    if (land_away(in.pos.xy) < flash.depth.y / max(in.pos.z + flash.depth.x, 1.0e-9)) {
        discard;
    }
    // (Over the whole width this adds up to one.)
    return vec4<f32>(flash.color.rgb * min(in.light * 2.0 * (1.0 - abs(in.side)), LIGHT_MOST), 0.0);
}
