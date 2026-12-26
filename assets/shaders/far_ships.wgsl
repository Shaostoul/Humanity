// THE SHIPS OUT THERE (docs/design/ship-generator.md section 12, renderer/far_ships.rs has the whole story): up to
// 160,000 of them, each a record of a few bytes, chosen and lit here and drawn with one indirect draw a level.
//
// `choose` looks at every ship once a frame. It adds up where the ship is from what the processor worked out a moment ago,
// drops what lies outside the picture, and writes the rest to a list, with the light it sends to the eye worked out in
// closed form. `vs_point` and `fs_point` draw that list as spots of light.
//
// LENGTHS ARE FROM THE EYE, in the frame that travels with our ship (x away from the planet, y ahead along the path, z
// square to both), so a ship's error is a ten-millionth of its distance and never shows.
//
// The Rust twins of `axis_of`, `sunlit` and `light_of` are in renderer/far_ships.rs; change one, change both
// (`the_card_lights_a_ship_as_its_twin_does`). Compiled behind the shared tone curve (`light_out`).

const PI: f32 = 3.14159265;

struct Frame {
    // From this frame's axes to the picture, the eye at the origin.
    to_clip: mat4x4<f32>,
    // Toward the star; w = the light of it that falls on a face square to it, light units.
    sun: vec4<f32>,
    // The planet's middle; w = its radius.
    planet: vec4<f32>,
    // The picture's width and height in pixels; a pixel's width in the middle of it, radians; how far the eye is open.
    eye: vec4<f32>,
    // How many ships; how many pixels wide a ship starts and ends to turn from a spot into a shape; how far it may lean, radians.
    rules: vec4<f32>,
    // Our own ship's hour, 0 to 1 of a day; the gap between two rings, metres; the narrowest and widest sail, in rings.
    more: vec4<f32>,
    // What each square metre of a lived-in ship's floor sends out by night, all round, light units; w = how much of the
    // light on it a sail sends on, the gaps between its leaves counted.
    lamps: vec4<f32>,
    // What an open end sends back of the light that falls in it; w = our own circle's radius, metres.
    inside: vec4<f32>,
    // One for each slice of the ships, which are cut into SLICES even ones in their order: from the eye to where the slice's lengths are counted from, and how far our ship has
    // gone round since they were worked out, radians.
    slices: array<vec4<f32>, SLICES>,
};

// The last 12 bytes of a ship's record (crates/humanity-ship/src/fleet) and the low half of its seed.
struct Look {
    size: u32,
    has: u32,
    paint: u32,
    seed: u32,
};

struct Ship {
    radius: f32,
    ring: f32,
    rings: f32,
    parts: u32,
    facing: u32,
    clock: u32,
    hull: u32,
    sail: u32,
    state: u32,
    lived: f32,
};

const SLICES: u32 = 128u;
// The bits of `Ship.parts` (fleet::parts).
const DISC: u32 = 1u;
const HAS_SAIL: u32 = 8u;
const BAND: u32 = 16u;
// Where in `tables` things stand: the light aboard through a day (w = how far the lamps are up), the sails' colours,
// the hulls' paint.
const HOURS: u32 = 64u;
const SAILS_AT: u32 = 64u;
const HULLS_AT: u32 = 80u;

@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var<storage, read> looks: array<Look>;
// Six numbers a ship: where it was when its slice was worked out, and what that changes by for each radian since.
@group(0) @binding(2) var<storage, read> places: array<f32>;
@group(0) @binding(3) var<storage, read> tables: array<vec4<f32>>;

// The points' indirect draw: vertices, ships, first vertex, first ship.
@group(1) @binding(0) var<storage, read_write> point_draw: array<atomic<u32>, 4>;
// Five numbers a point: where in the picture, how deep, its light as half floats.
@group(1) @binding(1) var<storage, read_write> points: array<u32>;

fn ship_of(i: u32) -> Ship {
    let l = looks[i];
    var s: Ship;
    s.radius = f32(l.size & 0xffffu) * 0.25;
    s.ring = f32(l.size >> 16u) * 0.25;
    s.rings = f32(l.has & 0xffu);
    s.parts = (l.has >> 8u) & 0xffu;
    s.facing = (l.has >> 16u) & 0xffu;
    s.clock = l.has >> 24u;
    s.hull = l.paint & 0xffu;
    s.sail = (l.paint >> 8u) & 0xffu;
    s.state = (l.paint >> 16u) & 0xffu;
    s.lived = f32(l.paint >> 24u) / 255.0;
    return s;
}

// Where ship `i` is from the eye. Between two workings-out it goes on as it went, bent by the planet's pull and by the
// turn of the frame: r'' = r + 2 (v.y, -v.x, 0) - r a^3 / |r|^3, in lengths of our own circle's radius a and radians of it.
fn place_of(i: u32) -> vec3<f32> {
    let at = vec3<f32>(places[6u * i], places[6u * i + 1u], places[6u * i + 2u]);
    let v = vec3<f32>(places[6u * i + 3u], places[6u * i + 4u], places[6u * i + 5u]);
    let slice = frame.slices[i / ((u32(frame.rules.x) + SLICES - 1u) / SLICES)];
    let t = slice.w;
    let from_planet = at + slice.xyz - frame.planet.xyz;
    let a = frame.inside.w;
    let r = from_planet / a;
    let r2 = dot(r, r);
    let pull = r * inverseSqrt(r2) / r2;
    let bend = (vec3<f32>(r.x, r.y, 0.0) - pull) * a + vec3<f32>(2.0 * v.y, -2.0 * v.x, 0.0);
    return at + slice.xyz + v * t + bend * (0.5 * t * t);
}

// Which way the bow points.
fn axis_of(s: Ship) -> vec3<f32> {
    var a = vec3<f32>(0.0, 1.0, 0.0);
    if ((s.facing & 3u) == 0u) {
        a = -frame.sun.xyz;
    } else if ((s.facing & 3u) == 2u) {
        a = vec3<f32>(0.0, 0.0, 1.0);
    }
    // Leaned: the six bits go round by the golden angle and outward evenly.
    let k = f32(s.facing >> 2u) + 0.5;
    let lean = frame.rules.w * sqrt(k / 64.0);
    let round = k * 2.3999632;
    let up = select(vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(1.0, 0.0, 0.0), abs(a.z) > 0.7);
    let u = normalize(cross(up, a));
    let w = cross(a, u);
    return normalize(a * cos(lean) + (u * cos(round) + w * sin(round)) * sin(lean));
}

// How much of the star a ship at `at` sees past the planet, 0 to 1. The shadow's edge is as wide as the star is large,
// half a degree of the way behind the planet.
fn sunlit(at: vec3<f32>) -> f32 {
    let from_planet = at - frame.planet.xyz;
    let ahead = dot(from_planet, frame.sun.xyz);
    if (ahead >= 0.0) {
        return 1.0;
    }
    let off = length(from_planet - frame.sun.xyz * ahead);
    let edge = -ahead * 0.00465;
    return smoothstep(frame.planet.w - edge, frame.planet.w + edge, off);
}

// The light aboard at a ship's hour (rgb) and how far its lamps are up (w).
fn aboard(s: Ship) -> vec4<f32> {
    let t = fract(frame.more.x + f32(s.clock) / 256.0) * f32(HOURS);
    let i = u32(t);
    return mix(tables[i % HOURS], tables[(i + 1u) % HOURS], t - f32(i));
}

// All the light a ship sends toward the eye, as if from one point: light units times square metres. Its hull is a round
// drum in the star's light (the lit part of a drum's side that the eye sees adds up to the sum in `side`), its ends are
// flat and closed by steel or open on the ground inside, and behind the stern stands the sail.
fn light_of(s: Ship, to_eye: vec3<f32>, lit: f32) -> vec3<f32> {
    let axis = axis_of(s);
    let sa = dot(axis, frame.sun.xyz);
    let va = dot(axis, to_eye);
    let ls = sqrt(max(1.0 - sa * sa, 0.0));
    let vs = sqrt(max(1.0 - va * va, 0.0));
    let c = clamp((dot(frame.sun.xyz, to_eye) - sa * va) / max(ls * vs, 1e-4), -1.0, 1.0);
    let side = ls * vs * 0.5 * ((PI - acos(c)) * c + sqrt(max(1.0 - c * c, 0.0)));
    let long = s.rings * s.ring;
    let end = PI * s.radius * s.radius;
    let band = (s.parts & BAND) != 0u;
    let open_bow = band;
    let open_stern = band && (s.parts & DISC) == 0u;

    let hull = tables[HULLS_AT + s.hull].rgb;
    let bow = max(sa, 0.0) * max(va, 0.0);
    let stern = max(-sa, 0.0) * max(-va, 0.0);
    var by_the_star = hull * side * s.radius * long;
    by_the_star += select(hull, frame.inside.rgb, open_bow) * end * bow;
    by_the_star += select(hull, frame.inside.rgb, open_stern) * end * stern;
    if ((s.parts & HAS_SAIL) != 0u) {
        // Coloured film, as bright from both sides.
        let wide = s.radius * mix(frame.more.z, frame.more.w, f32(s.sail >> 4u) / 15.0);
        by_the_star += tables[SAILS_AT + (s.sail & 15u)].rgb * (frame.lamps.w * PI * wide * wide * abs(sa) * abs(va));
    }
    var all = by_the_star * (frame.sun.w * lit / PI);

    // Its own day, seen in at the open ends, and its lamps by night.
    let day = aboard(s);
    let seen = select(0.0, max(va, 0.0), open_bow) + select(0.0, max(-va, 0.0), open_stern);
    all += frame.inside.rgb * day.rgb * (end * seen / PI);
    all += frame.lamps.rgb * (day.w * s.lived * s.radius * long * 0.5);
    return all;
}

@compute @workgroup_size(64)
fn choose(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.x;
    if (i >= u32(frame.rules.x)) {
        return;
    }
    let at = place_of(i);
    let clip = frame.to_clip * vec4<f32>(at, 1.0);
    if (clip.w <= 0.0) {
        return;
    }
    let ndc = clip.xy / clip.w;
    // A spot reaches two pixels past its middle.
    if (any(abs(ndc) > vec2<f32>(1.0) + 4.0 / frame.eye.xy)) {
        return;
    }
    let s = ship_of(i);
    if (s.state == 0u) {
        return;
    }
    let far = length(at);
    // The same light spread over the sky a pixel there covers, which is smaller away from the middle of the picture.
    let sky = frame.eye.z * frame.eye.z * (clip.w / far) * (clip.w / far) * (clip.w / far) * far * far;
    let light = light_of(s, -at / far, sunlit(at)) * (frame.eye.w / sky);
    // Under a thirtieth of the darkest step a display shows, even four of them on one pixel do not.
    if (max(light.r, max(light.g, light.b)) < 1.0e-5) {
        return;
    }
    let n = 5u * atomicAdd(&point_draw[1], 1u);
    points[n] = bitcast<u32>(ndc.x);
    points[n + 1u] = bitcast<u32>(ndc.y);
    points[n + 2u] = bitcast<u32>(clip.z / clip.w);
    points[n + 3u] = pack2x16float(min(light.rg, vec2<f32>(LIGHT_MAX)));
    points[n + 4u] = pack2x16float(vec2<f32>(min(light.b, LIGHT_MAX), 0.0));
}

struct Point {
    @builtin(position) at: vec4<f32>,
    @location(0) @interpolate(flat) light: vec3<f32>,
    // Its middle, pixels.
    @location(1) @interpolate(flat) middle: vec2<f32>,
};

@vertex
fn vs_point(@builtin(vertex_index) corner: u32, @location(0) at: vec3<f32>, @location(1) light: vec2<u32>) -> Point {
    var out: Point;
    out.middle = (at.xy * vec2<f32>(0.5, -0.5) + 0.5) * frame.eye.xy;
    out.light = vec3<f32>(unpack2x16float(light.x), unpack2x16float(light.y).x);
    // The four by four pixels round it.
    let px = floor(out.middle - 0.5) - 1.0 + 4.0 * vec2<f32>(f32(corner & 1u), f32(corner >> 1u));
    out.at = vec4<f32>((px / frame.eye.xy - 0.5) * vec2<f32>(2.0, -2.0), at.z, 1.0);
    return out;
}

// The cubic B-spline. Its four values a pixel apart add up to 1 wherever they start, so a spot that moves by part of a
// pixel gives the picture the same light in every frame: it glides, and neither twinkles nor steps.
fn spline(x: f32) -> f32 {
    let t = abs(x);
    let near = 2.0 / 3.0 - t * t + 0.5 * t * t * t;
    let past = max(2.0 - t, 0.0);
    return select(past * past * past / 6.0, near, t < 1.0);
}

@fragment
fn fs_point(in: Point) -> @location(0) vec4<f32> {
    let off = in.at.xy - in.middle;
    return vec4<f32>(light_out(in.light * (spline(off.x) * spline(off.y))), 0.0);
}
