// THE SHIPS OUT THERE (docs/design/ship-generator.md section 12, renderer/far_ships.rs has the whole story): more than
// 100,000 of them, each a record of a few bytes, chosen and lit here and drawn with one indirect draw a level.
//
// `choose` looks at every ship once a frame. It adds up where the ship is from what the processor worked out a moment ago,
// drops what lies outside the picture, and writes the rest to a list, with the light it sends to the eye worked out in
// closed form. `vs_point` and `fs_point` draw that list as spots of light.
//
// A ship more than a few pixels wide goes on a second list, and `vs_shape` and `fs_shape` draw its shape: one quad a ship,
// the same for all, on which each pixel looks along its line of sight for the ship's rings, disc, spine, mast and sail
// (`trace`). They are all round about one axis, so that is a few square roots, the edges come out smooth however small the
// ship is, and its light is the spot's light, so nothing shows where one turns into the other.
//
// The few ships near enough to look at are the generator's own plan, a mesh each (`vs_near`, `fs_near`), in the same
// colours and turning the same way. A mesh comes in under the shape, and the shape then goes. Round the ships close by
// small craft fly, a spot each.
//
// THE LEAVES of a ship that has its flower out (src/renderer/far_cup.rs makes all three from the flower's own data) are sums in a
// spot's light, a picture for each way to look on a ship of a few pixels (`leaves_at`), and from LEAVES_PX on the leaves
// themselves, one mesh for all ships (`vs_leaf`, `fs_leaf`).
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
    // Our own ship's hour, 0 to 1 of a day; how far a clock of TURNS_S seconds has gone, 0 to 1; how far a flower's leaves reach round
    // their middle, and how far that is ahead of the ring they stand on, both in radii of the ship's widest ring.
    more: vec4<f32>,
    // What each square metre of a ship's floor sends out by night, all round, light units; w = how much of the
    // light on it a leaf's film sends on.
    lamps: vec4<f32>,
    // What the ground inside sends back of the light on it, seen from outside; w = our own circle's radius, metres.
    inside: vec4<f32>,
    // Metres: how far the hull is under the floor; between the two rings of a pair; from the last ring to the disc; how deep the disc is.
    train: vec4<f32>,
    // Metres: the spine's radius; how far the mast reaches ahead of the first ring; how far the disc's rim is past the floor;
    // how high the wall stands at the stern end of a ring (its front is glass from the floor up).
    core: vec4<f32>,
    // Small craft: how many a ship that is close by has; the light of one the star shines on; of its lamps; how hard it
    // pushes, metres a second a second.
    craft: vec4<f32>,
    // How far to one side this picture is drawn (anti-aliasing over time), in the picture's -1 to 1; z = how much of the way
    // round a ring's floor its spokes and their lifts take, all their widths together.
    aside: vec4<f32>,
    // The ships whose own plan is ready: which, counted from 1 (0: none), and how much of it is there, 0 to 1.
    near: array<vec4<f32>, NEAR>,
    // One for each slice of the ships, which are cut into SLICES even ones in their order: from the eye to where the slice's lengths are counted from, and how far our ship has
    // gone round since they were worked out, radians.
    slices: array<vec4<f32>, SLICES>,
};

// The last 12 bytes of a ship's record (crates/humanity-ship/src/fleet) and the low half of its seed.
struct Look {
    rings: u32,
    has: u32,
    more: u32,
    seed: u32,
};

struct Ship {
    // Which pairs of rings it has, a bit for each tier (the smallest first); none is a disc out alone. How long they are, a
    // step from 1. Its disc's tier from 1, or 0.
    pairs: u32,
    length: u32,
    disc: u32,
    parts: u32,
    facing: u32,
    clock: u32,
    paint: u32,
    sail: u32,
    state: u32,
};

const SLICES: u32 = 128u;
const NEAR: u32 = 6u;
// Only the first so many ships, the nearest, have craft about.
const CRAFT_SHIPS: u32 = 4096u;
// Craft show round a ship from this many pixels wide on, and all of their light from the second on.
const CRAFT_PX: vec2<f32> = vec2<f32>(8.0, 16.0);
// The bits of `Ship.parts` (fleet::parts), and the state of our own ship, which the world draws (fleet::state).
const SPINE: u32 = 1u;
const MAST: u32 = 2u;
const HAS_SAIL: u32 = 4u;
const OURS: u32 = 3u;
// Where in `tables` things stand: the light aboard through a day (w = how far the lamps are up), the leaves' colours (a row
// for each of the CROWNS crowns), the
// tiers of ring (x = the floor's radius, then one ring's length at each step, metres), the hulls' paint.
const HOURS: u32 = 64u;
const SAILS_AT: u32 = 64u;
const CROWNS: u32 = 3u;
const TIERS_AT: u32 = 112u;
// The leaves' sums (src/renderer/far_cup.rs): A_WAY rows for each of WAYS ways to look, and one for the light on the ship.
const CUP_AT: u32 = 116u;
const WAYS: u32 = 24u;
const A_WAY: u32 = 7u;
const PAINTS_AT: u32 = 285u;
const TIERS: u32 = 4u;
// The clock the rings turn by starts over after this many seconds.
const TURNS_S: f32 = 4096.0;
// What a leaf leaves of the light behind it, and from how many pixels wide to how many a ship's leaves take over from their
// picture.
const THROUGH: f32 = 0.3;
const LEAVES_PX: vec2<f32> = vec2<f32>(16.0, 24.0);
// From how many pixels wide to how many an eye gets used to a ship, and how bright its brightest part is then (rests_on).
const SEEN: vec3<f32> = vec3<f32>(8.0, 40.0, 1.6);

@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var<storage, read> looks: array<Look>;
// Six numbers a ship: where it was when its slice was worked out, and what that changes by for each radian since.
@group(0) @binding(2) var<storage, read> places: array<f32>;
@group(0) @binding(3) var<storage, read> tables: array<vec4<f32>>;
// The leaves' pictures, one behind another from straight ahead to straight behind: the near side's leaves in the left half,
// the far side's in the right. rgb = the three crowns' light, a = how much they hide.
@group(0) @binding(4) var leaves_seen: texture_3d<f32>;
@group(0) @binding(5) var smooth_way: sampler;

// Three indirect draws of four numbers (corners, how many, first corner, first of them): the points, the shapes, and the
// craft that are drawn after those. Then two of five (corners, how many, first corner, what to add, first of them): the
// leaves seen from inside their flower and from outside.
@group(1) @binding(0) var<storage, read_write> draws: array<atomic<u32>, 22>;
const POINTS: u32 = 1u;
const SHAPES: u32 = 5u;
const CRAFT: u32 = 9u;
const INSIDE: u32 = 13u;
const OUTSIDE: u32 = 18u;
// Five numbers a point: where in the picture, how deep, its light as half floats.
@group(1) @binding(1) var<storage, read_write> points: array<u32>;
// Two numbers a shape: which ship, and how much of it is there yet, 0 to 1.
@group(1) @binding(2) var<storage, read_write> shapes: array<vec2<u32>>;
// Craft, as the points.
@group(1) @binding(3) var<storage, read_write> crafts: array<u32>;
// The ships whose leaves are drawn, as the shapes.
@group(1) @binding(4) var<storage, read_write> flowers: array<vec2<u32>>;

fn ship_of(i: u32) -> Ship {
    let l = looks[i];
    var s: Ship;
    s.pairs = l.rings & ((1u << TIERS) - 1u);
    s.length = clamp((l.rings >> 8u) & 0xffu, 1u, 3u);
    s.disc = min((l.rings >> 16u) & 0xffu, TIERS);
    s.parts = l.has & 0xffu;
    s.facing = (l.has >> 8u) & 0xffu;
    s.clock = (l.has >> 16u) & 0xffu;
    s.paint = l.has >> 24u;
    s.sail = l.more & 0xffu;
    s.state = (l.more >> 8u) & 0xffu;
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

// ONE PAIR OF RINGS of tier `k`, both sides of the ship's waist: the hull's radius, the floor's (the hole down the middle),
// how far from the waist they reach, one ring's length.
fn pair_of(length: u32, k: u32) -> vec4<f32> {
    let t = tables[TIERS_AT + k];
    let long = t[length];
    return vec4<f32>(t.x + frame.train.x, t.x, long + 0.5 * frame.train.y, long);
}

// WHAT A SHIP LOOKS LIKE FROM ONE SIDE: its measures along its own axis (x toward the bow, 0 at its waist, in the middle of
// its rings) and how bright each part of it is. `light_of` adds that up in closed form for a spot; `trace` finds it along
// one line of sight.
struct Shape {
    // Its rings, as in its `Ship`.
    pairs: u32,
    length: u32,
    // The widest pair, as `pair_of` has it: the hull's radius (0: a disc out alone), the hole's, how far it reaches.
    outer: f32,
    hole: f32,
    half: f32,
    // Where its stern is: the disc's back, or the end of its rings.
    stern: f32,
    // The disc's radius, how far the leaves reach round their middle, the spine's radius and how far the mast reaches, each 0
    // where the ship has none.
    disc: f32,
    sail: f32,
    spine: f32,
    mast: f32,
    // Toward the star in the ship's own axes; w = its light there over PI.
    sun: vec4<f32>,
    // What the hull sends back of the light on it.
    hull: vec3<f32>,
    // The brightness of the ground inside, of what else the day aboard shines on (the disc's face inside, the spine, the
    // hulls of the rings inside other rings), and of the hull by its lamps.
    ground: vec3<f32>,
    inner: vec3<f32>,
    // How bright white film would be, the star square on it; where in `tables` its colours are; and how much of the leaves'
    // picture there is to see.
    film: f32,
    colors: u32,
    pictured: f32,
    // The light the leaves throw on the rings inside them, as a white hull sends it back; w = how much of the star's own light
    // comes to the rings, which is all without leaves and none with.
    glow: vec4<f32>,
    lamps: vec3<f32>,
};

// The light of film that is lit so much of each crown.
fn film_light(o: Shape, crowns: vec3<f32>) -> vec3<f32> {
    return (tables[o.colors].rgb * crowns.x + tables[o.colors + 1u].rgb * crowns.y + tables[o.colors + 2u].rgb * crowns.z) * o.film;
}

// Where along the ship the ring is that the leaves stand on, between its last ring and the disc, and where their middle is.
fn leaves_ring(o: Shape) -> f32 {
    return o.stern + frame.train.w + 0.5 * frame.train.z;
}

fn leaves_middle(o: Shape) -> f32 {
    return leaves_ring(o) + frame.more.w * o.sail / frame.more.z;
}

fn shape_of(s: Ship, sun: vec3<f32>, lit: f32) -> Shape {
    var o: Shape;
    o.pairs = s.pairs;
    o.length = s.length;
    var radius = tables[TIERS_AT + max(s.disc, 1u) - 1u].x;
    if (s.pairs != 0u) {
        let top = firstLeadingBit(s.pairs);
        radius = tables[TIERS_AT + top].x;
        let widest = pair_of(s.length, top);
        o.outer = widest.x;
        o.hole = widest.y;
        o.half = widest.z;
    }
    o.stern = -o.half;
    if (s.disc != 0u) {
        o.disc = tables[TIERS_AT + s.disc - 1u].x + frame.core.z;
        o.stern = select(-o.half - frame.train.z - frame.train.w, -0.5 * frame.train.w, s.pairs == 0u);
    }
    let has_leaves = (s.parts & HAS_SAIL) != 0u;
    o.sail = select(0.0, radius * frame.more.z, has_leaves);
    o.spine = select(0.0, frame.core.x, (s.parts & SPINE) != 0u);
    o.mast = select(0.0, frame.core.y, (s.parts & MAST) != 0u);
    let star = frame.sun.w * lit / PI;
    o.sun = vec4<f32>(sun, star);
    let hull = tables[PAINTS_AT + s.paint].rgb;
    o.hull = hull;
    o.film = frame.lamps.w * star * abs(sun.x);
    o.colors = SAILS_AT + s.sail * CROWNS;
    o.pictured = 1.0;
    o.glow = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    if (has_leaves) {
        o.glow = vec4<f32>(film_light(o, tables[CUP_AT + A_WAY * WAYS].rgb), 0.0);
    }
    let day = aboard(s);
    o.lamps = frame.lamps.rgb * (day.w / PI);
    // What of the star falls in at an open end spreads over all there is inside.
    let falls_in = max(sun.x, 0.0) + select(0.0, max(-sun.x, 0.0), o.disc == 0.0);
    let spread = falls_in * o.hole / max(4.0 * o.half + o.hole, 1.0);
    o.ground = frame.inside.rgb * (day.rgb / PI + star * spread) + o.lamps;
    o.inner = hull * 0.8 * o.ground;
    return o;
}

// What share of a round opening of radius 1 a round thing of radius `r` covers whose middle is `off` to one side.
fn covered(r: f32, off: f32) -> f32 {
    if (off <= abs(1.0 - r)) {
        return min(r * r, 1.0);
    }
    if (off >= 1.0 + r) {
        return 0.0;
    }
    let x = (off * off + 1.0 - r * r) / (2.0 * off);
    let y = off - x;
    let near = acos(clamp(x, -1.0, 1.0)) - x * sqrt(max(1.0 - x * x, 0.0));
    return (near + r * r * acos(clamp(y / r, -1.0, 1.0)) - y * sqrt(max(r * r - y * y, 0.0))) / PI;
}

// THE SPOKES of a ring stand at its waist end, from the floor to the hub, and are far too thin to see one by one: 112 of
// 4 m and 37 lifts of 6 m on the largest. They are a veil there, closer the nearer the middle: at the floor they take
// `frame.aside.z` of the way round, and at any other radius as many metres of a shorter one. Seen from the side their 4 m
// of depth add to it.
fn bars(slope: f32) -> f32 {
    return frame.aside.z * (1.0 + 0.55 * slope);
}

// How bright the open end of the ship's rings is on the whole, seen `slope` times as far to the side as along the axis.
// `end`: the brightness of a ring's end wall; `far`: of what closes the other end.
//
// Through an opening you see the ground on the far side, and past it the other end; with a ring inside, that one's end, its
// side as far as the opening shows it, and through its own opening the same again. So the sum goes from the innermost out.
// All that lies past the waist is seen through the spokes of both rings of the pair, and of the pairs outside it.
fn open_end(o: Shape, slope: f32, by_stern: bool, end: vec3<f32>, far: vec3<f32>) -> vec3<f32> {
    // The wall at the stern end; where a disc closes the rings it does not show.
    let wall = select(frame.core.w, 0.0, o.disc > 0.0);
    var seen = vec3<f32>(0.0);
    var inner = vec4<f32>(0.0);
    var floors = 0.0;
    for (var k = 0u; k < TIERS; k++) {
        floors += select(0.0, tables[TIERS_AT + k].x, ((o.pairs >> k) & 1u) == 1u);
    }
    for (var k = 0u; k < TIERS; k++) {
        if (((o.pairs >> k) & 1u) == 0u) {
            continue;
        }
        var ring = pair_of(o.length, k);
        let share = clamp(bars(slope) * floors / ring.y, 1e-4, 0.3);
        floors -= ring.y;
        // Lengths from here on are in the opening's radius.
        let way_in = ring.y - select(0.0, wall, by_stern);
        let slant = slope / way_in;
        let past = covered(ring.y / way_in, 2.0 * ring.z * slant);
        if (inner.x == 0.0) {
            let waist = covered(ring.y / way_in, ring.z * slant);
            let shut = select(past - covered(1.0 - wall / way_in, 2.0 * ring.z * slant), 0.0, by_stern);
            let veil = share * (4.0 + 2.0 * share * log(share));
            seen = o.ground * (1.0 - waist) + mix(o.ground * (waist - past) + far * (past - shut) + o.inner * shut, o.inner * waist, veil);
        } else {
            let r = inner.x / way_in;
            let back = (ring.z - inner.z) * slant;
            let its_end = covered(r, back);
            let room = asin(min(r, 1.0)) + r * sqrt(max(1.0 - r * r, 0.0)) - 2.0 * r * back - 0.5 * PI * r * r;
            let its_side = min(max(min(4.0 * r * inner.z * slant, room), 0.0) / PI, 1.0 - its_end);
            let hole = inner.y / inner.x;
            let left = 1.0 - its_end - its_side;
            let clear = max(1.0 - 2.0 * share / (1.0 + r), 0.0);
            seen = its_end * mix(end, seen, hole * hole) + its_side * (o.inner + o.lamps) + min(1.0 - past, left) * o.ground
                + max(left - 1.0 + past, 0.0) * mix(o.inner, far, clear * clear);
        }
        ring.y = way_in;
        inner = ring;
    }
    return seen;
}

// All the light a ship sends toward the eye (`eye`: which way that is, in the ship's own axes), as if from one point: light
// units times square metres. The lit part of a ring's side that the eye sees adds up to the sum in `side`; an end is the
// steel round a hole, through which the eye sees the ground inside and, straight down the middle, the disc. The rings
// inside the widest show only through that hole.
fn light_of(o: Shape, eye: vec3<f32>) -> vec3<f32> {
    let sa = o.sun.x;
    let va = eye.x;
    let ls = sqrt(max(1.0 - sa * sa, 0.0));
    let vs = sqrt(max(1.0 - va * va, 0.0));
    let c = clamp((dot(o.sun.xyz, eye) - sa * va) / max(ls * vs, 1e-4), -1.0, 1.0);
    // (Seen from straight behind the light it is nothing, which rounding leaves a hair under.)
    let side = o.sun.w * ls * vs * 0.5 * max((PI - acos(c)) * c + sqrt(max(1.0 - c * c, 0.0)), 0.0);
    let by_stern = va < 0.0;
    let has_disc = o.disc > 0.0;
    let has_rings = o.outer > 0.0;
    // From behind, the disc's rim hides the last of the hull.
    let hidden = select(0.0, (o.disc - o.outer) * abs(va) / max(vs, 1e-4), by_stern && has_disc);
    let long = select(0.0, max(2.0 * o.half - frame.train.y - hidden, 0.0), has_rings);

    // The star's light on the hull and the lamps on it, then the end that is turned this way.
    var sides = o.hull * (side * o.glow.w * o.outer * long) + (o.lamps + o.hull * o.glow.rgb) * (2.0 * o.outer * long * vs);
    var ends = vec3<f32>(0.0);
    let face = max(sa * sign(va), 0.0) * o.sun.w;
    if (has_disc) {
        sides += o.hull * (side * o.disc * frame.train.w);
        // Its back whole, or from ahead what stands out round the rings.
        let hides = select(o.outer * o.outer, 0.0, by_stern);
        ends += o.hull * (PI * max(o.disc * o.disc - hides, 0.0) * abs(va) * face);
    }
    if (has_rings && !(by_stern && has_disc)) {
        let end = o.hull * (face * o.glow.w + o.glow.rgb) + o.lamps;
        let far = select(vec3<f32>(0.0), o.inner, has_disc);
        let way_in = o.hole - select(0.0, frame.core.w, by_stern);
        let hole = way_in * way_in;
        ends += (end * (o.outer * o.outer - hole) + open_end(o, vs / max(abs(va), 1e-4), by_stern, end, far) * hole) * (PI * abs(va));
    }
    if (o.sail > 0.0) {
        // The ship shows through the leaves on this side of it, and stands before those on the other.
        let at = acos(clamp(va, -1.0, 1.0)) / PI * f32(WAYS - 1u);
        let way = min(u32(at), WAYS - 2u);
        let a = CUP_AT + A_WAY * way;
        let part = at - f32(way);
        let long_as = select(0u, o.length, has_rings);
        let film = mix(tables[a] + tables[a + 1u], tables[a + A_WAY] + tables[a + A_WAY + 1u], part);
        let behind = mix(tables[a + 2u + long_as], tables[a + A_WAY + 2u + long_as], part);
        let end_shows = mix(tables[a + A_WAY - 1u][long_as], tables[a + 2u * A_WAY - 1u][long_as], part);
        return sides * behind.w + ends * end_shows + film_light(o, max(film.rgb - behind.rgb, vec3<f32>(0.0))) * (o.sail * o.sail);
    }
    return sides + ends;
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

// How far a ring with its floor at `radius` has turned, in turns: the stern's one way (`k` 0), the bow's the other. Whole turns
// in TURNS_S, so the clock can start over.
fn turned(radius: f32, k: f32) -> f32 {
    let turns = round(sqrt(9.80665 / radius) * TURNS_S / (2.0 * PI));
    return fract(turns * frame.more.y) * (1.0 - 2.0 * k);
}

// The mixed-up number of one place on a ring, 0 to 1.
fn mixed(a: f32, b: f32, c: f32) -> f32 {
    return fract(sin(dot(vec3<f32>(a, b, c), vec3<f32>(12.9898, 78.233, 37.719))) * 43758.547);
}

// What is at `x` along a pair of rings: which of the two (0 the stern's), and how far along it from the waist, 0 to 1; under
// 0 it is the gap between them.
fn ring_at(ring: vec4<f32>, x: f32) -> vec2<f32> {
    return vec2<f32>(select(0.0, 1.0, x > 0.0), (abs(x) - ring.z + ring.w) / ring.w);
}

// Blocks round a turning ring and along it, some lighter and some darker, 1 on the whole: 0 to 2 at `sharp` 1.
fn blocks(ring: vec4<f32>, at: vec2<f32>, yz: vec2<f32>, round_blocks: f32, sharp: f32) -> f32 {
    let around = fract(atan2(yz.y, yz.x) / (2.0 * PI) + turned(ring.x - frame.train.x, at.x) + 1.0);
    let along = 2.0 * max(round(ring.w * round_blocks / (4.0 * PI * ring.x)), 1.0);
    return 1.0 + (2.0 * mixed(floor(around * round_blocks), floor(at.y * along), at.x) - 1.0) * sharp;
}

// The leaves in a ship's picture, at `off` from their middle across the line of sight `d`: those on the near side of the ship
// and those on the far side, their light and how much they hide.
fn leaves_at(o: Shape, off: vec3<f32>, d: vec3<f32>) -> array<vec4<f32>, 2> {
    // Across the picture is the way the bow points as seen from here.
    let bow = vec3<f32>(1.0, 0.0, 0.0) - d * d.x;
    let across = select(vec3<f32>(0.0, 1.0, 0.0), bow / max(length(bow), 1e-6), length(bow) > 1e-3);
    let at = vec2<f32>(dot(off, across), dot(off, cross(across, d))) / o.sail;
    if (any(abs(at) >= vec2<f32>(1.0))) {
        return array<vec4<f32>, 2>(vec4<f32>(0.0), vec4<f32>(0.0));
    }
    let way = (acos(clamp(-d.x, -1.0, 1.0)) / PI * f32(WAYS - 1u) + 0.5) / f32(WAYS);
    let in_it = vec3<f32>(at.x * 0.25 + 0.25, at.y * 0.5 + 0.5, way);
    let near = textureSampleLevel(leaves_seen, smooth_way, in_it, 0.0);
    let past = textureSampleLevel(leaves_seen, smooth_way, in_it + vec3<f32>(0.5, 0.0, 0.0), 0.0);
    return array<vec4<f32>, 2>(vec4<f32>(film_light(o, near.rgb), near.a) * o.pictured, vec4<f32>(film_light(o, past.rgb), past.a) * o.pictured);
}

// What is seen of a ship along the line `p` + t `d` (in its own axes): its light, and how much of the sky behind is hidden.
// `p` is on the quad, square to the line of sight through the middle of the ship. `sharp` is 0 for a ship a few pixels wide,
// whose blocks would only flicker, and 1 for a large one.
fn trace(o: Shape, p: vec3<f32>, d: vec3<f32>, sharp: f32) -> vec4<f32> {
    let dx = select(d.x, 1e-6, abs(d.x) < 1e-6);
    let star = o.sun.w;
    // Which end of a thing a line can come in by.
    let end = -sign(dx);
    var first = 1e30;
    var seen = vec4<f32>(0.0);

    // Where the line passes the waist, and how much of what is behind there the spokes leave to see.
    let waist = -p.x / dx;
    let out = max(length(p.yz + d.yz * waist), 1.0);
    let spokes = bars(length(d.yz) / abs(dx));
    var clear = 1.0;

    // Each pair of rings, the widest first: its side, its end wall, down its hole the ground on the far side, or past that
    // from within the wall at the stern end.
    var widest = true;
    for (var n = TIERS; n > 0u; n--) {
        if (((o.pairs >> (n - 1u)) & 1u) == 0u) {
            continue;
        }
        let ring = pair_of(o.length, n - 1u);
        let hull = round_hits(p, d, ring.x);
        let hole = round_hits(p, d, ring.y);
        let x = p.x + dx * hull.x;
        let gx = p.x + dx * hole.y;
        let te = (end * ring.z - p.x) / dx;
        if (hull.x < hull.y && abs(x) <= ring.z) {
            if (hull.x < first) {
                first = hull.x;
                let at = ring_at(ring, x);
                let q = p.yz + d.yz * hull.x;
                // The star reaches only the widest; the ones inside have the day of the homes they hang over.
                let lit = select(o.inner, o.hull * (star * o.glow.w * max(dot(q, o.sun.yz) / ring.x, 0.0) + o.glow.rgb), widest);
                if (at.y < 0.0) {
                    seen = vec4<f32>(lit * 0.15, 1.0);
                } else {
                    seen = vec4<f32>(lit * mix(1.0, blocks(ring, at, q, 24.0, sharp), 0.15) + o.lamps * blocks(ring, at, q, 96.0, sharp), 1.0);
                }
            }
        } else if (te > hull.x && te < hull.y && length(p.yz + d.yz * te) > ring.y - select(0.0, frame.core.w, end < 0.0)) {
            if (te < first) {
                first = te;
                seen = vec4<f32>(o.hull * (star * o.glow.w * max(o.sun.x * end, 0.0) + o.glow.rgb) + o.lamps, 1.0);
            }
        } else if (hole.x < hole.y && abs(gx) <= ring.z && hole.y < first) {
            first = hole.y;
            let at = ring_at(ring, gx);
            let q = p.yz + d.yz * hole.y;
            seen = vec4<f32>(o.ground * select(mix(1.0, blocks(ring, at, q, 48.0, sharp), 0.5), 0.1, at.y < 0.0), 1.0);
        } else if (dx < 0.0 && hole.x < hole.y) {
            let t = (-ring.z - p.x) / dx;
            let r = length(p.yz + d.yz * t);
            if (t < first && r < ring.y && r > ring.y - frame.core.w) {
                first = t;
                seen = vec4<f32>(o.inner, 1.0);
            }
        }
        if (out < ring.y) {
            let left = max(1.0 - spokes * ring.y / out, 0.0);
            clear *= left * left;
        }
        widest = false;
    }
    if (o.spine > 0.0) {
        let spine = round_hits(p, d, o.spine);
        if (spine.x < spine.y && spine.x < first && abs(p.x + dx * spine.x) < o.half) {
            first = spine.x;
            seen = vec4<f32>(o.inner, 1.0);
        }
    }

    if (o.disc > 0.0) {
        let rim = round_hits(p, d, o.disc);
        // Its back from behind, its other face from ahead: that one is lit by the day aboard where it closes the rings.
        let face = (select(o.stern + frame.train.w, o.stern, dx > 0.0) - p.x) / dx;
        let at = p.x + dx * rim.x;
        if (face > rim.x && face < rim.y) {
            if (face < first) {
                first = face;
                let q = p.yz + d.yz * face;
                let lit = o.hull * (star * max(o.sun.x * end, 0.0));
                seen = vec4<f32>(select(lit, o.inner, dx < 0.0 && dot(q, q) < o.hole * o.hole), 1.0);
            }
        } else if (rim.x < rim.y && rim.x < first && at >= o.stern && at <= o.stern + frame.train.w) {
            first = rim.x;
            let n = (p.yz + d.yz * rim.x) / o.disc;
            seen = vec4<f32>(o.hull * (star * max(dot(n, o.sun.yz), 0.0)), 1.0);
        }
    }
    if (o.mast > 0.0) {
        let mast = round_hits(p, d, 20.0);
        let at = p.x + dx * mast.x;
        if (mast.x < mast.y && mast.x < first && at >= o.half && at <= o.half + o.mast) {
            first = mast.x;
            let n = (p.yz + d.yz * mast.x) / 20.0;
            seen = vec4<f32>(o.hull * (star * max(dot(n, o.sun.yz), 0.0)), 1.0);
        }
    }
    if (clear < 1.0 && waist < first) {
        seen = mix(vec4<f32>(o.inner, 1.0), seen, clear);
    }
    if (o.sail > 0.0) {
        let leaves = leaves_at(o, p - vec3<f32>(leaves_middle(o), 0.0, 0.0), d);
        seen = leaves[0] + (seen + leaves[1] * (1.0 - seen.a)) * (1.0 - leaves[0].a);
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
    let bow = select(o.stern + frame.train.w, o.half + o.mast, o.outer > 0.0);
    let tall = max(o.outer, o.disc);
    if (o.sail > 0.0) {
        let middle = leaves_middle(o);
        return vec2<f32>(middle, max(o.sail, length(vec2<f32>(max(bow - middle, middle - o.stern), tall))));
    }
    return vec2<f32>(0.5 * (bow + o.stern), length(vec2<f32>(0.5 * (bow - o.stern), tall)));
}

// How much of a ship is drawn as its shape, 0 to 1, when it is `wide` pixels wide; the rest is its spot.
fn as_shape(wide: f32) -> f32 {
    return smoothstep(frame.rules.y, frame.rules.z, wide);
}

// HOW MUCH OF ITS LIGHT A SHIP IS DRAWN WITH, `wide` pixels wide. A sail in the star is a hundred times brighter than white
// paper by a street lamp, and an eye open for the street would see a white patch. But an eye that rests on a bright thing of
// some size gets used to it there, and sees what is on it; a point only dazzles. So a spot keeps all its light, and a ship
// is drawn darker the wider it is from SEEN.x to SEEN.y pixels, every part of it by as much, until its brightest part is no
// brighter than SEEN.z, which is a little over white paper in the noon Sun. It never gets brighter by it.
fn rests_on(o: Shape, wide: f32) -> f32 {
    // With its leaves out it is they that one looks at.
    let film = max(max(tables[o.colors].rgb, tables[o.colors + 1u].rgb), tables[o.colors + 2u].rgb) * o.film;
    let brightest = select(max(o.hull * o.sun.w, o.ground), film, o.glow.w == 0.0);
    let shows = max(max(brightest.r, brightest.g), brightest.b) * frame.eye.w;
    return pow(SEEN.z / max(shows, SEEN.z), smoothstep(SEEN.x, SEEN.y, wide));
}

// How much of a ship's leaves are the leaves themselves, 0 to 1, when it is `wide` pixels wide; the rest is their picture.
fn as_leaves(wide: f32) -> f32 {
    return smoothstep(LEAVES_PX.x, LEAVES_PX.y, wide);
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
    if (s.state == 0u || s.state == OURS) {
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
            // Once its own plan stands under it, it goes.
            let left = there * (1.0 - smoothstep(0.5, 1.0, own));
            if (left > 0.0) {
                shapes[atomicAdd(&draws[SHAPES], 1u)] = vec2<u32>(i, bitcast<u32>(left));
            }
            let open = as_leaves(wide);
            if (open > 0.0 && shape.sail > 0.0) {
                flowers[atomicAdd(&draws[INSIDE], 1u)] = vec2<u32>(i, bitcast<u32>(open));
                atomicAdd(&draws[OUTSIDE], 1u);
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
    // How wide its widest rings are, the hole down them, how far they reach, where its stern is.
    @location(2) @interpolate(flat) size: vec4<f32>,
    // The disc, the leaves, the spine, the mast.
    @location(3) @interpolate(flat) more: vec4<f32>,
    @location(4) @interpolate(flat) sun: vec4<f32>,
    // w: how much of the ship is there yet.
    @location(5) @interpolate(flat) hull: vec4<f32>,
    @location(6) @interpolate(flat) ground: vec3<f32>,
    // w: how many looks a pixel takes each way.
    @location(7) @interpolate(flat) inner: vec4<f32>,
    // Of the leaves: the film's light, its colours, how much of their picture there is.
    @location(8) @interpolate(flat) film: vec3<f32>,
    @location(9) @interpolate(flat) lamps: vec3<f32>,
    // Which pairs of rings, and how long.
    @location(10) @interpolate(flat) rings: vec2<u32>,
    // How far the eye is open for it.
    @location(11) @interpolate(flat) open: f32,
    @location(12) @interpolate(flat) glow: vec4<f32>,
};

@vertex
fn vs_shape(@builtin(vertex_index) corner: u32, @location(0) which: vec2<u32>) -> Seen {
    let i = which.x;
    let s = ship_of(i);
    let at = place_of(i);
    let far = length(at);
    let axes = axes_of(s);
    var o = shape_of(s, frame.sun.xyz * axes, sunlit(at));
    let wide = 2.0 * bounds(o).y / (far * frame.eye.z);
    let open = frame.eye.w * rests_on(o, wide);
    // Once the leaves themselves are there the quad is only for what they stand round.
    o.pictured = 1.0 - as_leaves(wide);
    if (o.pictured <= 0.0) {
        o.sail = 0.0;
    }
    let round = bounds(o);
    let middle = at + axes[0] * round.x;
    // A square that faces the eye, a pixel and a half larger than the ship all round.
    let ahead = normalize(middle);
    let right = normalize(cross(ahead, select(vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(1.0, 0.0, 0.0), abs(ahead.z) > 0.7)));
    let way = vec2<f32>(f32(corner & 1u), f32(corner >> 1u)) * 2.0 - 1.0;
    let out_to = round.y + 1.5 * frame.eye.z * far;
    let from_ship = axes[0] * round.x + (right * way.x + cross(right, ahead) * way.y) * out_to;

    var out: Seen;
    out.at = frame.to_clip * vec4<f32>(at + from_ship, 1.0);
    // As deep as the near side of the ship, so it is not lost behind its own plan or the leaves past it.
    out.at.z *= far / max(far - round.y, 0.1 * far);
    out.p = from_ship * axes;
    out.from_eye = vec4<f32>(at * axes, smoothstep(10.0, 30.0, wide));
    out.size = vec4<f32>(o.outer, o.hole, o.half, o.stern);
    out.more = vec4<f32>(o.disc, o.sail, o.spine, o.mast);
    out.sun = o.sun;
    out.hull = vec4<f32>(o.hull, bitcast<f32>(which.y));
    out.ground = o.ground;
    out.inner = vec4<f32>(o.inner, select(2.0, 4.0, wide < 40.0));
    out.film = vec3<f32>(o.film, f32(o.colors), o.pictured);
    out.glow = o.glow;
    out.lamps = o.lamps;
    out.rings = vec2<u32>(o.pairs, o.length);
    out.open = open;
    return out;
}

@fragment
fn fs_shape(in: Seen) -> @location(0) vec4<f32> {
    var o: Shape;
    o.pairs = in.rings.x;
    o.length = in.rings.y;
    o.outer = in.size.x;
    o.hole = in.size.y;
    o.half = in.size.z;
    o.stern = in.size.w;
    o.disc = in.more.x;
    o.sail = in.more.y;
    o.spine = in.more.z;
    o.mast = in.more.w;
    o.sun = in.sun;
    o.hull = in.hull.rgb;
    o.ground = in.ground;
    o.inner = in.inner.rgb;
    o.film = in.film.x;
    o.colors = u32(in.film.y);
    o.pictured = in.film.z;
    o.glow = in.glow;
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
            sum += trace(o, p, d, in.from_eye.w);
        }
    }
    sum *= in.hull.w / (n * n);
    return vec4<f32>(light_out(sum.rgb * in.open), sum.a);
}

// ─────────────────────────────── The nearest ships, their own plan ───────────────────────────────

struct Near {
    @invariant @builtin(position) at: vec4<f32>,
    // In the ship's own axes, metres and the way out of the face.
    @location(0) p: vec3<f32>,
    @location(1) out: vec3<f32>,
    // What the face is, which ship it is, which of a pair of rings turns it (1 the stern's, 0 none), and the pair's tier.
    @location(2) @interpolate(flat) what: vec4<u32>,
};

@vertex
fn vs_near(@location(0) corner: vec3<f32>, @location(1) out: vec4<f32>, @location(2) what: vec4<u32>, @builtin(instance_index) i: u32) -> Near {
    let s = ship_of(i);
    let at = place_of(i);
    // A ring's corners go round with it, the way its blocks do.
    let turn = select(0.0, -2.0 * PI * turned(tables[TIERS_AT + what.z].x, f32(what.y) - 1.0), what.y > 0u);
    let c = cos(turn);
    let n = sin(turn);
    var to: Near;
    to.p = vec3<f32>(corner.x, c * corner.y - n * corner.z, n * corner.y + c * corner.z);
    to.out = vec3<f32>(out.x, c * out.y - n * out.z, n * out.y + c * out.z);
    to.what = vec4<u32>(what.x, i, what.y, what.z);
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
    let ring = pair_of(o.length, in.what.w);
    let on_ring = ring_at(ring, in.p.x);
    // The rings inside the widest have the day of the homes they hang over, and no star.
    let within = in.what.z > 0u && (o.pairs >> in.what.w) > 1u;
    let out = normalize(in.out);
    let star = o.sun.w * max(dot(out, sun), 0.0);
    // What falls on the hull: of the star, and of the leaves round it, which leave the rings nothing of the star itself.
    let on = select(vec3<f32>(star), vec3<f32>(star * o.glow.w) + o.glow.rgb, in.what.z > 0u);
    var light = vec3<f32>(0.0);
    switch (in.what.x) {
        case 0u: {
            var paint = 1.0;
            var lamps = 1.0;
            if (in.what.z > 0u && abs(out.x) < 0.5) {
                paint = mix(1.0, blocks(ring, on_ring, in.p.yz, 24.0, 1.0), 0.15) * mix(1.0, blocks(ring, on_ring, in.p.yz, 384.0, 1.0), 0.12 * fine);
                // By night a window here and there, and the rest of the block dark.
                let window = blocks(ring, on_ring, in.p.yz, 768.0, 1.0);
                lamps = blocks(ring, on_ring, in.p.yz, 96.0, 1.0) * mix(1.0, select(0.2, 4.2, window > 1.6), fine);
            }
            light = select(o.hull * on, o.inner, within && abs(out.x) < 0.5) * paint + o.lamps * lamps * f32(in.what.z > 0u);
        }
        case 2u: {
            light = o.ground * mix(1.0, blocks(ring, on_ring, in.p.yz, 48.0, 1.0), 0.5) * mix(1.0, blocks(ring, on_ring, in.p.yz, 384.0, 1.0), 0.4 * fine);
        }
        case 3u: {
            light = o.inner;
        }
        case 4u: {
            light = o.hull * (on * 1.6);
        }
        case 5u: {
            light = o.hull * (on * 0.35);
        }
        default: {
            light = o.hull * (on * 0.75);
        }
    }
    // It comes in under the shape, and what stands out from under that with it.
    let there = smoothstep(0.0, 0.5, planned(in.what.y));
    let open = frame.eye.w * rests_on(o, 2.0 * bounds(o).y / (length(at) * frame.eye.z));
    return vec4<f32>(light_out(light * (open * there)), there);
}

// ─────────────────────────────── The leaves ─────────────────────────────

struct LeafSeen {
    @builtin(position) at: vec4<f32>,
    // The way out of the film in the ship's own axes; w = how much of the star's light the leaves before it leave it.
    @location(0) out: vec4<f32>,
    // Its colour in the star, square on.
    @location(1) @interpolate(flat) film: vec3<f32>,
    // Toward the star; w = how much of the leaves is there yet.
    @location(2) @interpolate(flat) sun: vec4<f32>,
};

// One flower for all ships, as large as the ship's widest ring asks for.
@vertex
fn vs_leaf(@location(0) corner: vec3<f32>, @location(1) out: vec4<f32>, @location(2) what: vec4<u32>, @location(3) which: vec2<u32>) -> LeafSeen {
    let s = ship_of(which.x);
    let at = place_of(which.x);
    let axes = axes_of(s);
    let sun = frame.sun.xyz * axes;
    let o = shape_of(s, sun, sunlit(at));
    let p = vec3<f32>(leaves_ring(o), 0.0, 0.0) + corner * (o.sail / frame.more.z);
    let open = frame.eye.w * rests_on(o, 2.0 * bounds(o).y / (length(at) * frame.eye.z));
    var to: LeafSeen;
    to.at = frame.to_clip * vec4<f32>(at + axes * p, 1.0);
    to.at = vec4<f32>(to.at.xy + frame.aside.xy * to.at.w, to.at.zw);
    to.out = vec4<f32>(out.xyz, f32(what.y) / 255.0);
    to.film = tables[o.colors + what.x].rgb * (frame.lamps.w * o.sun.w * open);
    to.sun = vec4<f32>(sun, bitcast<f32>(which.y));
    return to;
}

@fragment
fn fs_leaf(in: LeafSeen) -> @location(0) vec4<f32> {
    let light = in.film * (abs(dot(normalize(in.out.xyz), in.sun.xyz)) * in.out.w);
    return vec4<f32>(light_out(light * in.sun.w), (1.0 - THROUGH) * in.sun.w);
}
