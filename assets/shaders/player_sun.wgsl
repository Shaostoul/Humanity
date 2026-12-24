// player_sun.wgsl - the small suns players are on the floor map (2026-12-23, src/renderer/player_suns.rs).
//
// One draw for all of them, farthest first: of each the glow round it, then its twenty faces over that. A face that looks
// away is not painted, so nothing of one needs the depth of another.

struct Camera {
    view_proj: mat4x4<f32>,
    view_pos: vec4<f32>,
    // The buffer goes on (lights, sun, fill); nothing here reads the rest.
};
@group(0) @binding(0) var<uniform> camera: Camera;

const TAU: f32 = 6.2831853;
// How much darker the sun is toward its edge, red, green and blue (`LIMB_ALPHA` in sun_disc.rs).
const LIMB: vec3<f32> = vec3<f32>(0.4346, 0.5132, 0.6417);

struct In {
    @location(0) corner: vec4<f32>,
    @location(1) out: vec3<f32>,
    @location(2) place: vec4<f32>,
    @location(3) color: vec4<f32>,
    @location(4) axis: vec4<f32>,
    @location(5) spot: vec4<f32>,
    @location(6) skin: vec4<f32>,
    @location(7) more: vec4<f32>,
};

struct Out {
    @builtin(position) pos: vec4<f32>,
    // On a face: where on the star, in its own axes. On the sheet: how far out, in radii.
    @location(0) own: vec3<f32>,
    // On a face: the same in the scene's axes. On the sheet: the star's axis as it is seen there.
    @location(1) round: vec3<f32>,
    @location(2) world: vec3<f32>,
    @location(3) @interpolate(flat) out: vec4<f32>,
    @location(4) @interpolate(flat) color: vec4<f32>,
    @location(5) @interpolate(flat) spot: vec4<f32>,
    @location(6) @interpolate(flat) skin: vec4<f32>,
    @location(7) @interpolate(flat) more: vec4<f32>,
};

fn turned(v: vec3<f32>, axis: vec4<f32>) -> vec3<f32> {
    let c = cos(axis.w);
    return v * c + cross(axis.xyz, v) * sin(axis.w) + axis.xyz * dot(axis.xyz, v) * (1.0 - c);
}

@vertex
fn vs_main(v: In) -> Out {
    var o: Out;
    if (v.corner.w > 0.5) {
        o.own = v.corner.xyz;
        o.round = turned(v.corner.xyz, v.axis);
        o.world = v.place.xyz + o.round * v.place.w;
        o.out = vec4<f32>(turned(v.out, v.axis), 1.0);
    } else {
        // A sheet that faces the eye.
        let to_eye = normalize(camera.view_pos.xyz - v.place.xyz);
        let over = select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), abs(to_eye.y) > 0.99);
        let right = normalize(cross(over, to_eye));
        let up = cross(to_eye, right);
        // As wide as the glow goes, `more.z`.
        let at = v.corner.xy * v.more.z;
        o.own = vec3<f32>(at, 0.0);
        o.round = vec3<f32>(dot(v.axis.xyz, right), dot(v.axis.xyz, up), v.axis.w);
        o.world = v.place.xyz + (right * at.x + up * at.y) * v.place.w;
        o.out = vec4<f32>(to_eye, 0.0);
    }
    o.pos = camera.view_proj * vec4<f32>(o.world, 1.0);
    o.color = v.color;
    o.spot = v.spot;
    o.skin = v.skin;
    o.more = v.more;
    return o;
}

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

// The bubbles: how far a place is from the edge between the two nearest middles, and how bright the nearest one is
// (Worley 1996).
fn bubbles(p: vec3<f32>) -> vec2<f32> {
    let c = floor(p);
    var near = 9.0;
    var next = 9.0;
    var bright = 0.5;
    for (var i = 0; i < 27; i++) {
        let cell = c + vec3<f32>(f32(i % 3), f32((i / 3) % 3), f32(i / 9)) - 1.0;
        let middle = cell + vec3<f32>(hash(cell), hash(cell + vec3<f32>(57.0, 0.0, 113.0)), hash(cell + vec3<f32>(0.0, 171.0, 29.0)));
        let d = distance(p, middle);
        if (d < near) {
            next = near;
            near = d;
            bright = hash(cell + vec3<f32>(91.0, 17.0, 0.0));
        } else if (d < next) {
            next = d;
        }
    }
    return vec2<f32>(next - near, bright);
}

// The glow round it: strongest at its edge, in rays that lean toward its middle belt, as an eclipse shows them.
fn glow(in: Out) -> vec4<f32> {
    let r = length(in.own.xy);
    let way = in.own.xy / max(r, 1.0e-4);
    let pole = in.round.xy / max(length(in.round.xy), 1.0e-3);
    // Once round in the noise for one turn of the star, so that it goes on without a jump.
    let at = vec3<f32>(way * 2.6, 0.0) + vec3<f32>(cos(in.round.z), sin(in.round.z), 1.0) * 1.3 + in.more.x;
    let rays = mix(0.35, 1.75, noise(at) * 0.65 + noise(at * 2.7 + 11.0) * 0.35);
    let belt = 1.25 - 0.55 * dot(way, pole) * dot(way, pole);
    let out = max(r - 0.85, 0.0);
    let fall = (exp(-out * 3.2) + 0.22 * exp(-out * 1.1) * rays) * belt * (1.0 - smoothstep(in.more.z * 0.55, in.more.z, r));
    return vec4<f32>(in.color.rgb * fall * in.skin.w * in.color.w * 0.6, 0.0);
}

@fragment
fn fs_main(in: Out) -> @location(0) vec4<f32> {
    // How much of the star one dot of the picture covers: what is finer is not painted, or it would twinkle.
    let dot_wide = length(fwidth(in.own));
    if (in.out.w < 0.5) {
        return glow(in);
    }
    let own = normalize(in.own);
    let to_eye = normalize(camera.view_pos.xyz - in.world);
    // Round as a sun is, with each face still told from the next.
    let facing = clamp(mix(dot(normalize(in.round), to_eye), dot(in.out.xyz, to_eye), 0.45), 0.02, 1.0);

    // Its spots: dark in the middle, half dark round that, near its middle belt.
    var dark = 0.0;
    let ragged = (noise(own * 13.0 + in.more.x) - 0.5) * 0.4;
    for (var i = 0; i < i32(in.spot.w + 0.5); i++) {
        let n = vec3<f32>(f32(i), in.more.x, 3.0);
        let high = (hash(n) * 2.0 - 1.0) * 0.62;
        let round_it = hash(n + vec3<f32>(0.0, 0.0, 5.0)) * TAU;
        let middle = vec3<f32>(cos(round_it) * sqrt(1.0 - high * high), high, sin(round_it) * sqrt(1.0 - high * high));
        let size = in.skin.x * mix(0.45, 1.0, hash(n + vec3<f32>(0.0, 0.0, 9.0)));
        let far = acos(clamp(dot(own, middle), -1.0, 1.0)) / size + ragged;
        dark = max(dark, 0.5 * (1.0 - smoothstep(0.8, 1.0, far)) + 0.5 * (1.0 - smoothstep(0.38, 0.55, far)));
    }

    let b = bubbles(own * in.skin.z + in.more.x);
    let fine = 1.0 - smoothstep(0.3, 0.8, dot_wide * in.skin.z);
    let lane = smoothstep(0.0, 0.28, b.x);
    let bubble = mix(1.0, mix(0.35, 0.95 + 0.4 * b.y, lane), in.skin.y * fine * (1.0 - 0.7 * dark));
    // Larger, fainter patches, which stay when the bubbles are too small to see.
    let patches = 1.0 + in.skin.y * 0.5 * (noise(own * 3.1 + in.more.x) + 0.5 * noise(own * 6.3 + in.more.x) - 0.75);

    let light = mix(in.color.rgb, in.spot.rgb, dark) * bubble * patches * pow(vec3<f32>(facing), LIMB * in.more.y);
    return vec4<f32>(light, 1.0) * in.color.w;
}
