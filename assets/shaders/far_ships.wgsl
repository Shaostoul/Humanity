// THE SHIPS OUT THERE (docs/design/ship-generator.md section 12, renderer/far_ships.rs has the whole story): up to
// 160,000 of them, each a record of a few bytes, chosen and lit here and drawn with one indirect draw a level.
//
// `choose` looks at every ship once a frame. It adds up where the ship is from what the processor worked out a moment ago,
// drops what lies outside the picture, and writes the rest to a list, with the light it sends to the eye worked out in
// closed form. `vs_point` and `fs_point` draw that list as spots of light.
//
// A ship more than a few pixels wide goes on a second list, and `vs_shape` and `fs_shape` draw its shape: one quad a ship,
// the same for all, on which each pixel looks along its line of sight for the ship's drums, disc, spine, mast and sail
// (`trace`). They are all round about one axis, so that is a few square roots, the edges come out smooth however small the
// ship is, and its light is the spot's light, so nothing shows where one turns into the other.
//
// The few ships near enough to look at are the generator's own plan, a mesh each (`vs_near`, `fs_near`), in the same
// colours and turning the same way. A mesh comes in under the shape, and the shape then goes; the sail, which no plan has,
// stays as it was, drawn alone where it stands. Round the ships close by small craft fly, a spot each.
//
// LENGTHS ARE FROM THE EYE, in the frame that travels with our ship (x away from the planet, y ahead along the path, z
// square to both), so a ship's error is a ten-millionth of its distance and never shows.
//
// The Rust twins of `axis_of`, `sunlit`, `light_of` and `trace` are in renderer/far_ships.rs; change one, change both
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
    // Our own ship's hour, 0 to 1 of a day; how far a clock of TURNS_S seconds has gone, 0 to 1; the narrowest and widest sail, in rings.
    more: vec4<f32>,
    // What each square metre of a lived-in ship's floor sends out by night, all round, light units; w = how much of the
    // light on it a sail sends on, the gaps between its leaves counted.
    lamps: vec4<f32>,
    // What the ground inside sends back of the light on it, seen from outside; w = our own circle's radius, metres.
    inside: vec4<f32>,
    // Metres: how far the hull is under the floor; between two rings; from the last ring to the disc; how deep the disc is.
    train: vec4<f32>,
    // Metres: the spine's radius; how far the mast reaches ahead of the first ring; how far the disc's rim is past the floor;
    // how high a band's roof stands over the floor.
    core: vec4<f32>,
    // Small craft: how many a ship that is close by has; the light of one the star shines on; of its lamps; how hard it
    // pushes, metres a second a second.
    craft: vec4<f32>,
    // How far to one side this picture is drawn (anti-aliasing over time), in the picture's -1 to 1.
    aside: vec4<f32>,
    // The ships whose own plan is ready: which, counted from 1 (0: none), and how much of it is there, 0 to 1.
    near: array<vec4<f32>, NEAR>,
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
const NEAR: u32 = 6u;
// Only the first so many ships, the nearest, have craft about.
const CRAFT_SHIPS: u32 = 4096u;
// Craft show round a ship from this many pixels wide on, and all of their light from the second on.
const CRAFT_PX: vec2<f32> = vec2<f32>(8.0, 16.0);
// The bits of `Ship.parts` (fleet::parts).
const DISC: u32 = 1u;
const SPINE: u32 = 2u;
const MAST: u32 = 4u;
const HAS_SAIL: u32 = 8u;
const BAND: u32 = 16u;
// Where in `tables` things stand: the light aboard through a day (w = how far the lamps are up), the sails' colours,
// the hulls' paint.
const HOURS: u32 = 64u;
const SAILS_AT: u32 = 64u;
const HULLS_AT: u32 = 80u;
// The clock the rings turn by starts over after this many seconds.
const TURNS_S: f32 = 4096.0;
// A sail's three crowns of leaves: how far out a leaf of the first reaches and half its width at the widest, in the sail's radius,
// and what both change by for each crown after it; and how much film they are together, as a share of the whole round.
const LEAF: vec4<f32> = vec4<f32>(1.0, 0.0964, -0.143, -0.023);
const LEAF_SHARE: f32 = 0.96;

@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var<storage, read> looks: array<Look>;
// Six numbers a ship: where it was when its slice was worked out, and what that changes by for each radian since.
@group(0) @binding(2) var<storage, read> places: array<f32>;
@group(0) @binding(3) var<storage, read> tables: array<vec4<f32>>;

// Three indirect draws of four numbers (corners, how many, first corner, first of them): the points, the shapes, and the
// craft that are drawn after those.
@group(1) @binding(0) var<storage, read_write> draws: array<atomic<u32>, 12>;
const POINTS: u32 = 1u;
const SHAPES: u32 = 5u;
const CRAFT: u32 = 9u;
// Five numbers a point: where in the picture, how deep, its light as half floats.
@group(1) @binding(1) var<storage, read_write> points: array<u32>;
// Two numbers a shape: which ship, and how much of it is there yet, 0 to 1. With SAIL_ALONE it is the ship's sail and
// nothing else, and the second number is how much of the whole shape stands over it.
@group(1) @binding(2) var<storage, read_write> shapes: array<vec2<u32>>;
// Craft, as the points.
@group(1) @binding(3) var<storage, read_write> crafts: array<u32>;
const SAIL_ALONE: u32 = 0x80000000u;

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

// WHAT A SHIP LOOKS LIKE FROM ONE SIDE: its measures along its own axis (x toward the bow, 0 in the middle of its rings) and
// how bright each part of it is. `light_of` adds that up in closed form for a spot; `trace` finds it along one line of sight.
struct Shape {
    // The hull's radius; the radius of the hole down a band's middle (0: a drum, closed at both ends); half the train's
    // length; one ring's length.
    outer: f32,
    hole: f32,
    half: f32,
    ring: f32,
    rings: f32,
    // The disc's radius, the sail's, the spine's and how far the mast reaches, each 0 where the ship has none.
    disc: f32,
    sail: f32,
    spine: f32,
    mast: f32,
    // Toward the star in the ship's own axes; w = its light there over PI.
    sun: vec4<f32>,
    // What the hull sends back of the star's light. A sail between the two lets through only what its film scatters.
    hull: vec3<f32>,
    // The brightness of the ground inside, of the disc's face inside and the spine, of the film, and of the hull by its lamps.
    ground: vec3<f32>,
    inner: vec3<f32>,
    film: vec3<f32>,
    lamps: vec3<f32>,
};

fn shape_of(s: Ship, sun: vec3<f32>, lit: f32) -> Shape {
    var o: Shape;
    let band = (s.parts & BAND) != 0u;
    o.outer = s.radius + frame.train.x;
    o.hole = select(0.0, s.radius - frame.core.w, band);
    o.half = 0.5 * (s.rings * s.ring + (s.rings - 1.0) * frame.train.y);
    o.ring = s.ring;
    o.rings = s.rings;
    o.disc = select(0.0, s.radius + frame.core.z, (s.parts & DISC) != 0u);
    let wide = mix(frame.more.z, frame.more.w, f32(s.sail >> 4u) / 15.0);
    o.sail = select(0.0, s.radius * wide, (s.parts & HAS_SAIL) != 0u);
    o.spine = select(0.0, frame.core.x, (s.parts & SPINE) != 0u);
    o.mast = select(0.0, frame.core.y, (s.parts & MAST) != 0u);
    let star = frame.sun.w * lit / PI;
    o.sun = vec4<f32>(sun, star);
    let film = tables[SAILS_AT + (s.sail & 15u)].rgb * frame.lamps.w;
    let on_hull = select(vec3<f32>(1.0), film, o.sail > 0.0);
    let hull = tables[HULLS_AT + s.hull].rgb;
    o.hull = hull * on_hull;
    o.film = film * (star * abs(sun.x));
    let day = aboard(s);
    o.lamps = frame.lamps.rgb * (day.w * s.lived / PI);
    // What of the star falls in at an open end spreads over all there is inside.
    let falls_in = max(sun.x, 0.0) + select(0.0, max(-sun.x, 0.0), o.disc == 0.0);
    let spread = falls_in * o.hole / (4.0 * o.half + o.hole);
    o.ground = frame.inside.rgb * (day.rgb / PI + on_hull * (star * spread)) + o.lamps;
    o.inner = hull * 0.8 * o.ground;
    return o;
}

// All the light a ship sends toward the eye (`eye`: which way that is, in the ship's own axes), as if from one point: light
// units times square metres. The lit part of a drum's side that the eye sees adds up to the sum in `side`; an end is flat
// steel or the rim of a hole, through which the eye sees the ground inside and, straight down the middle, the disc.
fn light_of(o: Shape, eye: vec3<f32>) -> vec3<f32> {
    let sa = o.sun.x;
    let va = eye.x;
    let ls = sqrt(max(1.0 - sa * sa, 0.0));
    let vs = sqrt(max(1.0 - va * va, 0.0));
    let c = clamp((dot(o.sun.xyz, eye) - sa * va) / max(ls * vs, 1e-4), -1.0, 1.0);
    let side = ls * vs * 0.5 * ((PI - acos(c)) * c + sqrt(max(1.0 - c * c, 0.0)));
    let rim = PI * (o.outer * o.outer - o.hole * o.hole);
    let by_stern = va < 0.0;
    let has_disc = o.disc > 0.0;
    // From behind, the disc's rim hides the last of the hull.
    let hidden = select(0.0, (o.disc - o.outer) * abs(va) / max(vs, 1e-4), by_stern && has_disc);
    let long = max(o.rings * o.ring - hidden, 0.0);

    // The star's light on the hull and the lamps on it, then the end that is turned this way.
    var all = o.hull * (o.sun.w * side * o.outer * long) + o.lamps * (2.0 * o.outer * long * vs);
    let face = max(sa * sign(va), 0.0) * abs(va) * o.sun.w;
    if (by_stern && has_disc) {
        all += o.hull * (PI * o.disc * o.disc * face);
    } else {
        all += o.hull * (rim * face) + o.lamps * (rim * abs(va));
        // Two round openings one behind the other: how much of the far one shows through the near one.
        let off = 2.0 * o.half * vs / max(abs(va) * max(o.hole, 1.0), 1e-3);
        let u = min(0.5 * off, 1.0);
        let through = 2.0 * (acos(u) - u * sqrt(1.0 - u * u)) / PI;
        let far_end = select(vec3<f32>(0.0), o.inner, has_disc);
        all += mix(o.ground, far_end, through) * (PI * o.hole * o.hole * abs(va));
    }
    if (o.sail > 0.0) {
        // From the bow the ship stands before its sail: its end, and as much of its length as lies across it. From the stern
        // the film stands before the ship.
        let across = min(2.0 * o.half * vs, o.sail * abs(va));
        let before = select(o.outer * (PI * o.outer * va + 2.0 * across), 0.0, by_stern);
        all *= select(1.0, 1.0 - 0.6 * across / max(2.0 * o.half * vs, 1.0), by_stern);
        all += o.film * (PI * o.sail * o.sail * abs(va) - before);
    }
    return all;
}

// Where a line of sight from `p` along `d` goes into a round thing of radius `r` about the axis (x) and where it comes out,
// in lengths of `d`; the first is past the second when it goes by.
fn round_hits(p: vec3<f32>, d: vec3<f32>, r: f32) -> vec2<f32> {
    let a = max(dot(d.yz, d.yz), 1e-9);
    let b = dot(p.yz, d.yz);
    let h = b * b - a * (dot(p.yz, p.yz) - r * r);
    if (h < 0.0) {
        return vec2<f32>(1e30, -1e30);
    }
    let root = sqrt(h);
    return vec2<f32>(-b - root, -b + root) / a;
}

// How far ring `k` has turned, in turns; every second one the other way. Whole turns in TURNS_S, so the clock can start over.
fn turned(o: Shape, k: f32) -> f32 {
    let turns = round(sqrt(9.80665 / (o.outer - frame.train.x)) * TURNS_S / (2.0 * PI));
    return fract(turns * frame.more.y) * (1.0 - 2.0 * (k - 2.0 * floor(k * 0.5)));
}

// The mixed-up number of one place on a ring, 0 to 1.
fn mixed(a: f32, b: f32, c: f32) -> f32 {
    return fract(sin(dot(vec3<f32>(a, b, c), vec3<f32>(12.9898, 78.233, 37.719))) * 43758.547);
}

// What is at `x` along the train: which ring, and how far along it, 0 to 1; past 1 it is the gap to the next.
fn ring_at(o: Shape, x: f32) -> vec2<f32> {
    let u = clamp(x + o.half, 0.0, 2.0 * o.half);
    let k = min(floor(u / (o.ring + frame.train.y)), o.rings - 1.0);
    return vec2<f32>(k, (u - k * (o.ring + frame.train.y)) / o.ring);
}

// Blocks round a turning ring and along it, some lighter and some darker, 1 on the whole: 0 to 2 at `sharp` 1.
fn blocks(o: Shape, at: vec2<f32>, yz: vec2<f32>, round_blocks: f32, sharp: f32) -> f32 {
    let around = fract(atan2(yz.y, yz.x) / (2.0 * PI) + turned(o, at.x) + 1.0);
    let along = 2.0 * max(round(o.ring * round_blocks / (4.0 * PI * o.outer)), 1.0);
    return 1.0 + (2.0 * mixed(floor(around * round_blocks), floor(at.y * along), at.x) - 1.0) * sharp;
}

// The film of a sail at `yz` across it: rgb, and how much of what is behind it is hidden. A flower of three crowns of
// thirteen leaves (docs/design/open-flower-spec-sheet.md), or, too small for leaves to show, one even round.
fn sail_at(o: Shape, yz: vec2<f32>, sharp: f32) -> vec4<f32> {
    let r = length(yz) / o.sail;
    if (r > 1.0) {
        return vec4<f32>(0.0);
    }
    let around = atan2(yz.y, yz.x) * (13.0 / (2.0 * PI));
    var layers = 0.0;
    var clear = 1.0;
    for (var c = 0u; c < 3u; c++) {
        let leaf = LEAF.xy + LEAF.zw * f32(c);
        let t = (r - 0.1) / (leaf.x - 0.1);
        let off = fract(around + f32(c) / 3.0 + 0.5) - 0.5;
        if (t > 0.0 && t < 1.0 && r * abs(sin(off * (2.0 * PI / 13.0))) < leaf.y * 4.0 * t * (1.0 - t)) {
            layers += 1.0 / LEAF_SHARE;
            clear *= 0.3;
        }
    }
    return vec4<f32>(o.film * mix(1.0, layers, sharp), mix(0.6, 1.0 - clear, sharp));
}

// What is seen of a ship along the line `p` + t `d` (in its own axes): its light, and how much of the sky behind is hidden.
// `sharp` is 0 for a ship a few pixels wide, whose blocks and leaves would only flicker, and 1 for a large one.
fn trace(o: Shape, p: vec3<f32>, d: vec3<f32>, sharp: f32) -> vec4<f32> {
    let dx = select(d.x, 1e-6, abs(d.x) < 1e-6);
    let star = o.sun.w;
    var first = 1e30;
    var seen = vec4<f32>(0.0);

    let hull = round_hits(p, d, o.outer);
    let x = p.x + dx * hull.x;
    // The end the line comes in by, if not through the side.
    let end = -sign(dx) * o.half;
    let te = (end - p.x) / dx;
    if (hull.x < hull.y && abs(x) <= o.half) {
        first = hull.x;
        let at = ring_at(o, x);
        let q = p + d * hull.x;
        let n = q.yz / o.outer;
        let lit = o.hull * (star * max(dot(n, o.sun.yz), 0.0));
        if (at.y > 1.0) {
            seen = vec4<f32>(lit * 0.15, 1.0);
        } else {
            seen = vec4<f32>(lit * mix(1.0, blocks(o, at, q.yz, 24.0, sharp), 0.15) + o.lamps * blocks(o, at, q.yz, 96.0, sharp), 1.0);
        }
    } else if (te > hull.x && te < hull.y) {
        first = te;
        let q = p + d * te;
        if (dot(q.yz, q.yz) >= o.hole * o.hole) {
            seen = vec4<f32>(o.hull * (star * max(o.sun.x * sign(end), 0.0)) + o.lamps, 1.0);
        } else {
            // Down the hole: the spine, the ground on the far side, or out at the other end.
            let ground = round_hits(p, d, o.hole).y;
            let spine = round_hits(p, d, o.spine);
            let gx = p.x + dx * ground;
            if (o.spine > 0.0 && spine.x < spine.y && spine.x > te && abs(p.x + dx * spine.x) < o.half) {
                seen = vec4<f32>(o.inner, 1.0);
            } else if (abs(gx) <= o.half) {
                let at = ring_at(o, gx);
                let q = p + d * ground;
                seen = vec4<f32>(o.ground * select(mix(1.0, blocks(o, at, q.yz, 48.0, sharp), 0.5), 0.1, at.y > 1.0), 1.0);
            } else if (o.disc > 0.0) {
                seen = vec4<f32>(o.inner, 1.0);
            }
        }
    }

    let stern = -o.half - frame.train.z - frame.train.w;
    if (o.disc > 0.0) {
        let rim = round_hits(p, d, o.disc);
        let back = (stern - p.x) / dx;
        let at = p.x + dx * rim.x;
        if (dx > 0.0 && back > rim.x && back < rim.y && back < first) {
            first = back;
            seen = vec4<f32>(o.hull * (star * max(-o.sun.x, 0.0)), 1.0);
        } else if (rim.x < rim.y && rim.x < first && at >= stern && at <= stern + frame.train.w) {
            first = rim.x;
            let n = (p.yz + d.yz * rim.x) / o.disc;
            seen = vec4<f32>(o.hull * (star * max(dot(n, o.sun.yz), 0.0)), 1.0);
        }
    }
    if (o.mast > 0.0) {
        let mast = round_hits(p, d, 20.0);
        let at = p.x + dx * mast.x;
        if (mast.x < mast.y && mast.x < first && at >= o.half && at <= o.half + o.mast) {
            let n = (p.yz + d.yz * mast.x) / 20.0;
            seen = vec4<f32>(o.hull * (star * max(dot(n, o.sun.yz), 0.0)), 1.0);
        }
    }
    if (o.sail > 0.0) {
        let q = p + d * ((stern - p.x) / dx);
        let film = sail_at(o, q.yz, sharp);
        // Seen from the stern it is before the ship, from the bow behind it.
        if (dx > 0.0) {
            seen = film + seen * (1.0 - film.a);
        } else {
            seen += film * (1.0 - seen.a);
        }
    }
    return seen;
}

// The ship's own axes: x the bow, y and z square to it.
fn axes_of(s: Ship) -> mat3x3<f32> {
    let x = axis_of(s);
    let up = select(vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(1.0, 0.0, 0.0), abs(x.z) > 0.7);
    let y = normalize(cross(up, x));
    return mat3x3<f32>(x, y, cross(x, y));
}

// The round thing that holds all of a ship: where along its axis its middle is, and its radius.
fn bounds(o: Shape) -> vec2<f32> {
    let bow = o.half + o.mast;
    let stern = select(-o.half, -o.half - frame.train.z - frame.train.w, o.disc > 0.0);
    let tall = max(o.outer, o.disc);
    if (o.sail > 0.0) {
        return vec2<f32>(stern, max(o.sail, length(vec2<f32>(bow - stern, tall))));
    }
    return vec2<f32>(0.5 * (bow + stern), length(vec2<f32>(0.5 * (bow - stern), tall)));
}

// How much of a ship is drawn as its shape, 0 to 1, when it is `wide` pixels wide; the rest is its spot.
fn as_shape(wide: f32) -> f32 {
    return smoothstep(frame.rules.y, frame.rules.z, wide);
}

// How much of ship `i`'s own plan is there, 0 to 1.
fn planned(i: u32) -> f32 {
    var there = 0.0;
    for (var k = 0u; k < NEAR; k++) {
        if (u32(frame.near[k].x) == i + 1u) {
            there = frame.near[k].y;
        }
    }
    return there;
}

// One more spot on the points' list, or on the craft's: `light` is what the thing at `at` sends to the eye, as if from one
// point.
fn add_spot(at: vec3<f32>, light: vec3<f32>, is_craft: bool) {
    let clip = frame.to_clip * vec4<f32>(at, 1.0);
    // It reaches two pixels past its middle.
    if (clip.w <= 0.0 || any(abs(clip.xy) > (vec2<f32>(1.0) + 4.0 / frame.eye.xy) * clip.w)) {
        return;
    }
    let far = length(at);
    // The same light spread over the sky a pixel there covers, which is smaller away from the middle of the picture.
    let sky = frame.eye.z * frame.eye.z * (clip.w / far) * (clip.w / far) * (clip.w / far) * far * far;
    let shown = light * (frame.eye.w / sky);
    // Under a thirtieth of the darkest step a display shows, even four of them on one pixel do not.
    if (max(shown.r, max(shown.g, shown.b)) < 1.0e-5) {
        return;
    }
    let rg = pack2x16float(min(shown.rg, vec2<f32>(LIGHT_MAX)));
    let spot = array<u32, 5>(bitcast<u32>(clip.x / clip.w), bitcast<u32>(clip.y / clip.w), bitcast<u32>(clip.z / clip.w), rg, pack2x16float(vec2<f32>(min(shown.b, LIGHT_MAX), 0.0)));
    // Both lists have room for all there can be.
    if (is_craft) {
        let n = 5u * atomicAdd(&draws[CRAFT], 1u);
        crafts[n] = spot[0];
        crafts[n + 1u] = spot[1];
        crafts[n + 2u] = spot[2];
        crafts[n + 3u] = spot[3];
        crafts[n + 4u] = spot[4];
    } else {
        let n = 5u * atomicAdd(&draws[POINTS], 1u);
        points[n] = spot[0];
        points[n + 1u] = spot[1];
        points[n + 2u] = spot[2];
        points[n + 3u] = spot[3];
        points[n + 4u] = spot[4];
    }
}

// A way from 0 to 1 that speeds up to the middle and slows down after it, as a craft flies that pushes all the way.
fn pushed(s: f32) -> f32 {
    return select(1.0 - 2.0 * (1.0 - s) * (1.0 - s), 2.0 * s * s, s < 0.5);
}

// Where craft `k` of ship `i` (at `at` from the eye, as large as `large`, along `bow`) is by the clock; w = how much of it
// shows, none while it is in a hangar. Half of them go from it to another ship, half out to wait a little way off and back in.
fn craft_at(i: u32, k: u32, at: vec3<f32>, bow: vec3<f32>, large: f32) -> vec4<f32> {
    let a = f32(i);
    let b = f32(k);
    let start = mixed(a, b, 3.0);
    let ships = u32(frame.rules.x);
    let other = (i + 1u + u32(mixed(a, b, 2.0) * 16.0)) % ships;
    if (k % 2u == 0u && other != i && ship_of(other).state != 0u) {
        let way = place_of(other) - at;
        let far = length(way);
        // As long as pushing half the way and braking the other half takes, a whole number of times in the clock.
        let trips = max(round(TURNS_S / (2.0 * sqrt(far / frame.craft.w))), 1.0);
        let s = fract(trips * frame.more.y + start);
        // From the hull of one to the hull of the other.
        let rim = min(0.5 * large / far, 0.4);
        return vec4<f32>(at + way * mix(rim, 1.0 - rim, pushed(s)), smoothstep(0.0, 0.02, min(s, 1.0 - s)));
    }
    let round = 2.0 * PI * mixed(a, b, 4.0);
    let up = select(vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(1.0, 0.0, 0.0), abs(bow.z) > 0.7);
    let u = normalize(cross(up, bow));
    let out = normalize(u * cos(round) + cross(bow, u) * sin(round) + bow * (2.0 * mixed(a, b, 5.0) - 0.6));
    let s = fract(floor(1.0 + 3.0 * mixed(a, b, 6.0)) * frame.more.y + start);
    let gone = select(select(1.0, pushed((1.0 - s) / 0.35), s > 0.65), pushed(s / 0.35), s < 0.35);
    return vec4<f32>(at + out * (large * (0.4 + (1.5 + 4.0 * mixed(a, b, 7.0)) * gone)), smoothstep(0.0, 0.02, gone));
}

@compute @workgroup_size(64)
fn choose(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.x;
    if (i >= u32(frame.rules.x)) {
        return;
    }
    let s = ship_of(i);
    if (s.state == 0u) {
        return;
    }
    let at = place_of(i);
    let far = length(at);
    let axes = axes_of(s);
    let lit = sunlit(at);
    let shape = shape_of(s, frame.sun.xyz * axes, lit);
    // Its width in pixels.
    let large = bounds(shape).y;
    let wide = 2.0 * large / (far * frame.eye.z);
    // How much of its own plan is there: only ever for a wide one.
    var own = 0.0;
    if (wide > CRAFT_PX.x) {
        own = planned(i);
    }
    if (i < CRAFT_SHIPS && wide > CRAFT_PX.x) {
        for (var k = 0u; k < u32(frame.craft.x); k++) {
            let craft = craft_at(i, k, at, axes[0], large);
            let away = length(craft.xyz);
            let day = frame.craft.y * lit * (0.5 - 0.5 * dot(craft.xyz / away, frame.sun.xyz));
            let light = vec3<f32>(day) + frame.craft.z * vec3<f32>(1.0, 0.9, 0.75);
            // One behind its ship goes under it. Where the ship's own plan stands the depth sorts them.
            add_spot(craft.xyz, light * (craft.w * smoothstep(CRAFT_PX.x, CRAFT_PX.y, wide)), away < far || own > 0.0);
        }
    }
    let there = as_shape(wide);
    if (there > 0.0) {
        // How far past its middle it reaches in the picture, pixels.
        let clip = frame.to_clip * vec4<f32>(at, 1.0);
        let ahead = max(clip.w, 0.05 * far);
        let reach = 1.5 * wide * far / ahead;
        if (clip.w > -large && all(abs(clip.xy) <= (vec2<f32>(1.0) + 2.0 * reach / frame.eye.xy) * ahead)) {
            // Once its own plan stands under it, it goes; its sail, drawn first, takes over what the shape had of it.
            let left = there * (1.0 - smoothstep(0.5, 1.0, own));
            if (left < there && shape.sail > 0.0) {
                shapes[atomicAdd(&draws[SHAPES], 1u)] = vec2<u32>(i | SAIL_ALONE, bitcast<u32>(left));
            }
            if (left > 0.0) {
                shapes[atomicAdd(&draws[SHAPES], 1u)] = vec2<u32>(i, bitcast<u32>(left));
            }
        }
    }
    if (there < 1.0) {
        add_spot(at, light_of(shape, (-at / far) * axes) * (1.0 - there), false);
    }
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

struct Seen {
    @builtin(position) at: vec4<f32>,
    // Where on the ship's quad, in the ship's own axes, metres from the middle of its rings.
    @location(0) p: vec3<f32>,
    // Where the ship is from the eye in those axes; w = how sharp its blocks and leaves are.
    @location(1) @interpolate(flat) from_eye: vec4<f32>,
    @location(2) @interpolate(flat) size: vec4<f32>,
    @location(3) @interpolate(flat) more: vec4<f32>,
    @location(4) @interpolate(flat) sun: vec4<f32>,
    // w of these: how much of the ship is there yet; the mast; how many looks a pixel takes each way.
    @location(5) @interpolate(flat) hull: vec4<f32>,
    @location(6) @interpolate(flat) ground: vec4<f32>,
    @location(7) @interpolate(flat) inner: vec4<f32>,
    // w: 1 when it is the sail alone.
    @location(8) @interpolate(flat) film: vec4<f32>,
    @location(9) @interpolate(flat) lamps: vec3<f32>,
};

@vertex
fn vs_shape(@builtin(vertex_index) corner: u32, @location(0) which: vec2<u32>) -> Seen {
    let i = which.x & ~SAIL_ALONE;
    let alone = i != which.x;
    let s = ship_of(i);
    let at = place_of(i);
    let far = length(at);
    let axes = axes_of(s);
    let o = shape_of(s, frame.sun.xyz * axes, sunlit(at));
    let round = bounds(o);
    let middle = at + axes[0] * round.x;
    // A square that faces the eye, a pixel and a half larger than the ship all round.
    let ahead = normalize(middle);
    let right = normalize(cross(ahead, select(vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(1.0, 0.0, 0.0), abs(ahead.z) > 0.7)));
    let way = vec2<f32>(f32(corner & 1u), f32(corner >> 1u)) * 2.0 - 1.0;
    let out_to = round.y + 1.5 * frame.eye.z * far;
    var from_ship = axes[0] * round.x + (right * way.x + cross(right, ahead) * way.y) * out_to;
    let wide = 2.0 * round.y / (far * frame.eye.z);
    if (alone) {
        // In the sail's own plane, a little behind the disc: as deep as it is.
        let film_at = -o.half - frame.train.z - frame.train.w - 20.0;
        from_ship = axes * vec3<f32>(film_at, way * (o.sail + 1.5 * frame.eye.z * far));
    }

    var out: Seen;
    out.at = frame.to_clip * vec4<f32>(at + from_ship, 1.0);
    if (!alone) {
        // As deep as the near side of the ship, so it is not lost behind its own plan.
        out.at.z *= far / max(far - round.y, 0.1 * far);
    }
    out.p = from_ship * axes;
    out.from_eye = vec4<f32>(at * axes, smoothstep(10.0, 30.0, wide));
    out.size = vec4<f32>(o.outer, o.hole, o.half, o.ring);
    out.more = vec4<f32>(o.rings, o.disc, o.sail, o.spine);
    out.sun = o.sun;
    out.hull = vec4<f32>(o.hull, bitcast<f32>(which.y));
    out.ground = vec4<f32>(o.ground, o.mast);
    out.inner = vec4<f32>(o.inner, select(2.0, 4.0, wide < 40.0));
    out.film = vec4<f32>(o.film, select(0.0, 1.0, alone));
    out.lamps = o.lamps;
    return out;
}

@fragment
fn fs_shape(in: Seen) -> @location(0) vec4<f32> {
    var o: Shape;
    o.outer = in.size.x;
    o.hole = in.size.y;
    o.half = in.size.z;
    o.ring = in.size.w;
    o.rings = in.more.x;
    o.disc = in.more.y;
    o.sail = in.more.z;
    o.spine = in.more.w;
    o.mast = in.ground.w;
    o.sun = in.sun;
    o.hull = in.hull.rgb;
    o.ground = in.ground.rgb;
    o.inner = in.inner.rgb;
    o.film = in.film.rgb;
    o.lamps = in.lamps;
    let across = dpdx(in.p);
    let down = dpdy(in.p);
    let d = normalize(in.from_eye.xyz + in.p);
    // Several looks inside the pixel, evenly: what a pixel shows is what fills it.
    let n = in.inner.w;
    var sum = vec4<f32>(0.0);
    for (var j = 0.0; j < n; j += 1.0) {
        for (var i = 0.0; i < n; i += 1.0) {
            let p = in.p + across * ((i + 0.5) / n - 0.5) + down * ((j + 0.5) / n - 0.5);
            if (in.film.w > 0.0) {
                sum += sail_at(o, p.yz, in.from_eye.w);
            } else {
                sum += trace(o, p, d, in.from_eye.w);
            }
        }
    }
    if (in.film.w > 0.0) {
        // As much as makes it whole together with the shape that is still over it.
        sum /= n * n;
        sum *= (1.0 - in.hull.w) / max(1.0 - in.hull.w * sum.a, 1e-3);
        return vec4<f32>(light_out(sum.rgb * frame.eye.w), sum.a);
    }
    sum *= in.hull.w / (n * n);
    return vec4<f32>(light_out(sum.rgb * frame.eye.w), sum.a);
}

// ─────────────────────────────── The nearest ships, their own plan ───────────────────────────────

struct Near {
    @invariant @builtin(position) at: vec4<f32>,
    // In the ship's own axes, metres and the way out of the face.
    @location(0) p: vec3<f32>,
    @location(1) out: vec3<f32>,
    // What the face is, which ship it is, and which ring turns it (0: none).
    @location(2) @interpolate(flat) what: vec3<u32>,
};

@vertex
fn vs_near(@location(0) corner: vec3<f32>, @location(1) out: vec4<f32>, @location(2) what: vec4<u32>, @builtin(instance_index) i: u32) -> Near {
    let s = ship_of(i);
    let at = place_of(i);
    let o = shape_of(s, frame.sun.xyz, 1.0);
    // A ring's corners go round with it, the way its blocks do.
    let turn = select(0.0, -2.0 * PI * turned(o, f32(what.y) - 1.0), what.y > 0u);
    let c = cos(turn);
    let n = sin(turn);
    var to: Near;
    to.p = vec3<f32>(corner.x, c * corner.y - n * corner.z, n * corner.y + c * corner.z);
    to.out = vec3<f32>(out.x, c * out.y - n * out.z, n * out.y + c * out.z);
    to.what = vec3<u32>(what.x, i, what.y);
    to.at = frame.to_clip * vec4<f32>(at + axes_of(s) * to.p, 1.0);
    to.at = vec4<f32>(to.at.xy + frame.aside.xy * to.at.w, to.at.zw);
    return to;
}

@fragment
fn fs_near_depth(in: Near) -> @location(0) vec4<f32> {
    return vec4<f32>(0.0);
}

@fragment
fn fs_near(in: Near) -> @location(0) vec4<f32> {
    let s = ship_of(in.what.y);
    let at = place_of(in.what.y);
    let sun = frame.sun.xyz * axes_of(s);
    let o = shape_of(s, sun, sunlit(at));
    // How many pixels the smaller blocks are wide: they come in as they grow past a few.
    let block = 2.0 * PI * o.outer / 384.0 / (length(at) * frame.eye.z);
    let fine = smoothstep(2.0, 6.0, block);
    let on_ring = ring_at(o, in.p.x);
    let out = normalize(in.out);
    let star = o.sun.w * max(dot(out, sun), 0.0);
    var light = vec3<f32>(0.0);
    switch (in.what.x) {
        case 0u: {
            var paint = 1.0;
            var lamps = 1.0;
            if (in.what.z > 0u && abs(out.x) < 0.5) {
                paint = mix(1.0, blocks(o, on_ring, in.p.yz, 24.0, 1.0), 0.15) * mix(1.0, blocks(o, on_ring, in.p.yz, 384.0, 1.0), 0.12 * fine);
                // By night a window here and there, and the rest of the block dark.
                let window = blocks(o, on_ring, in.p.yz, 768.0, 1.0);
                lamps = blocks(o, on_ring, in.p.yz, 96.0, 1.0) * mix(1.0, select(0.2, 4.2, window > 1.6), fine);
            }
            light = o.hull * (star * paint) + o.lamps * lamps * f32(in.what.z > 0u);
        }
        case 2u: {
            light = o.ground * mix(1.0, blocks(o, on_ring, in.p.yz, 48.0, 1.0), 0.5) * mix(1.0, blocks(o, on_ring, in.p.yz, 384.0, 1.0), 0.4 * fine);
        }
        case 3u: {
            light = o.inner;
        }
        case 4u: {
            light = o.hull * (star * 1.6);
        }
        case 5u: {
            light = o.hull * (star * 0.35);
        }
        default: {
            light = o.hull * (star * 0.75);
        }
    }
    // It comes in under the shape, and what stands out from under that with it.
    let there = smoothstep(0.0, 0.5, planned(in.what.y));
    return vec4<f32>(light_out(light * (frame.eye.w * there)), there);
}
