// THE SHIP'S OUTSIDE (master plan 1.31 and 1.33 rung 5; src/renderer/ship_outside.rs): the still rings, the skin of plates over the
// drums' hulls, the posts under the leaves and the petals, the lotus of armor, and the lamps.
//
// THE SHAPES are the ship crate's (crates/humanity-ship/src/leaves_and_armor/outside.rs): a hoop is one face all round the ship, a
// bar goes from one place to another, a petal stands on a list of lines as a leaf does. Here they are turned round the ship, and
// with their drum. So nothing is built when the rings turn or the lotus shuts.
//
// THE PAINT IS DRAWN BY RULE from where on the hull a point is, in metres, so a number is as sharp at 50 metres as at 50
// kilometres. A line narrower than a pixel is as faint as its share of it.
//
// The same corners are what the star sees of it (renderer/ship_shade.rs), with the star in the eye's place (big_leaves.rs
// `from_the_star`).
//
// TAKEN, NOT COPIED: the camera, anti-aliasing, light and shade as in big_leaves.wgsl, and from big_leaves.wgsl itself `covers`,
// `from_mark`, `any_of`, `stroke`, `digit`, `number_on`, `star_light`, `planet_shines_on` and `drawn` (ship_outside.rs `source`).

@group(0) @binding(0) var<uniform> camera: CameraUniforms;

const PI: f32 = 3.14159265;
const TAU: f32 = 6.2831853;
// LOCKSTEP with ship_outside.rs.
const PARTS: u32 = 5u;
const DRUMS: u32 = 4u;
const ROUND: u32 = 1024u;
const SIDES: u32 = 16u;
const PETAL_LINES: u32 = 33u;
const PETAL_ACROSS: u32 = 16u;
const RIBS: u32 = 28u;
const BEAMS: u32 = 9u;
const SIGN: u32 = 6u;
// LOCKSTEP with outside.rs `Kind`.
const KIND_HULL: u32 = 0u;
const KIND_DRUM_END: u32 = 1u;
const KIND_RING_OUT: u32 = 2u;
const KIND_RING_RIM: u32 = 3u;
const KIND_RING_SIDE: u32 = 4u;
const KIND_RING_SLOT: u32 = 5u;
const KIND_RING_IN: u32 = 6u;
const KIND_LEG: u32 = 7u;
const KIND_AXLE: u32 = 8u;
const KIND_BRACKET: u32 = 9u;
const KIND_HOUSING: u32 = 10u;
const KIND_ROD: u32 = 11u;

struct PetalLine {
    // Its middle, aft and out, and the sine and cosine of how it leans: now, and in the last picture.
    now: vec4<f32>,
    before: vec4<f32>,
    // Half as wide as the petal is; how far its edge curls to the inside while open; how far one edge stands over the
    // other's while shut; how far it has shut.
    shape: vec4<f32>,
    // The last of those in the last picture; how far along the petal this is, metres.
    more: vec4<f32>,
};

struct Outside {
    // From the ship's plan to here for what stands still and for each drum, now and in the last picture.
    now: array<mat4x4<f32>, 5>,
    before: array<mat4x4<f32>, 5>,
    // How much of the star is seen from here (0 in a planet's shadow); how bright the glow is; the clock of the
    // lamps that flash, seconds, under 0 where they burn steadily; how many metres half a pixel is for each metre of distance.
    lit: vec4<f32>,
    // To the right and upward in the picture, for the lamps.
    right: vec4<f32>,
    up: vec4<f32>,
    // The waves of the glow: seconds from one to the next, metres from one to the next, the least, the clock.
    waves: vec4<f32>,
    // The light the leaves send to the ship, as a share of the star's, at three places along it: a color a row, how it leans to
    // each side and in w how much there is of it.
    leaf_light: array<vec4<f32>, 9>,
    // Where those places are, metres aft.
    stations: vec4<f32>,
    // Each drum from its front end to its back end, and how many blocks are round it.
    drums: array<vec4<f32>, 4>,
    // How far out the skin is; how wide the stripes at its ends and how long a pair; how many pairs on what stands still.
    sizes: vec4<f32>,
    // The hull's paints. In w: panels along the ship; panels from one name to the next; the gap between two; how wide a name's strip
    // is; how wide a seam of gold; how far apart they are.
    paint: vec4<f32>,
    paint_too: vec4<f32>,
    frame: vec4<f32>,
    band: vec4<f32>,
    gold: vec4<f32>,
    glows: vec4<f32>,
    // The band of block numbers and how tall one is; how tall a panel's number is, and a letter of the name.
    marks: vec4<f32>,
    // How often the name stands round a drum, how many letters it has, how far from one to the next and how broad the brush.
    name: vec4<f32>,
    // The share of the places where a seam of gold could be that have one; a petal's number, how tall and how far along; its veins.
    more: vec4<f32>,
    // What moves wears these two in stripes, and what stands still those.
    stripe_a: vec4<f32>,
    stripe_b: vec4<f32>,
    still_a: vec4<f32>,
    still_b: vec4<f32>,
    number: vec4<f32>,
    // The petals: at the foot, toward the point, the rim, the glow; in w of the last half the width of a glowing vein.
    petal_foot: vec4<f32>,
    petal_point: vec4<f32>,
    petal_rim: vec4<f32>,
    petal_glows: vec4<f32>,
    // Bare metal (ship_metal.wgsl). 0: steel, and which look the outside has: 0 painted, 1 bare metal, 2 bare metal with
    // a paint on its plates. 1: aluminum, and the setting, 0 to 2.
    // 2: the lamps of the dark side, and how much one plate's tone differs from the next. 3: how rough steel is along its rolling lines and
    // across them, and how far a plate leans. 4: a plate and a block of them, along and across. 5: half a weld's width and how far its
    // colors reach, from plate to plate and from block to block. 6: a hull's lamps, how far apart, half as wide, how far their light
    // reaches, and the share of the windows that is lit. 7: half a window's width and height, and how far apart they are.
    // 8: the armor's ribs and beams, how far apart, how deep, and the main ones. 9: how thick its plate is, how far from the hinge the
    // girders begin, how large its number's sign is, and which way round the ship is up.
    bare: array<vec4<f32>, 10>,
    // The soft floodlights, three rows a drum. 0: where their ring stands, aft and out; the first lamp's place round the ship and how far from
    // one to the next. 1: their light at the brightest place of a pool; in w what is left of it at the far end. 2: half a pool's width.
    // Angles are radians.
    floods: array<vec4<f32>, 12>,
    // For each letter of the name the first of its strokes, and how many it has.
    letters: array<vec4<f32>, 24>,
    strokes: array<vec4<f32>, 160>,
    petals: array<PetalLine, 99>,
};
@group(1) @binding(0) var<uniform> ship: Outside;
// The look its plates are painted in (ship_paint.wgsl).
@group(1) @binding(1) var<uniform> paint: ShipPaint;

struct Seen {
    @builtin(position) clip: vec4<f32>,
    // This place, seen from the eye.
    @location(0) at: vec3<f32>,
    // The way out of the face.
    @location(1) out: vec3<f32>,
    // A hoop: metres along its cut, how far round, how far out, metres aft. A bar: metres along it, across the wall it is on, its
    // length, half its width. A petal: metres along it, metres across, half its width, 0.
    @location(2) on: vec4<f32>,
    @location(3) now: vec3<f32>,
    @location(4) before: vec3<f32>,
    // Its kind, its part (0 stands still), how long it is in whole metres. A petal: its row, 0, its number less one.
    @location(5) @interpolate(flat) which: vec3<u32>,
    // For the paint, on the hull and the petals: whole metres across and along, the same for all of a triangle, and the rest of them; and
    // the sine and cosine of a petal's place round the ship.
    @location(6) @interpolate(flat) base: vec2<i32>,
    @location(7) off: vec2<f32>,
    @location(8) @interpolate(flat) turn: vec2<f32>,
};

fn seen_at(plan: vec3<f32>, plan_before: vec3<f32>, out: vec3<f32>, part: u32) -> Seen {
    var s: Seen;
    let world = ship.now[part] * vec4<f32>(plan, 1.0);
    let clip = camera.view_proj * world;
    s.clip = taa_jitter(clip);
    s.at = world.xyz - camera.view_pos.xyz;
    s.out = (ship.now[part] * vec4<f32>(out, 0.0)).xyz;
    s.now = clip.xyw;
    s.before = (camera.prev_view_proj * (ship.before[part] * vec4<f32>(plan_before, 1.0))).xyw;
    return s;
}

struct Piece {
    // A hoop: aft and out where it begins, aft and out where it ends. A bar: its first end, half so wide.
    @location(0) a: vec4<f32>,
    // A bar: its other end, half so wide.
    @location(1) b: vec4<f32>,
    // A bar: its side; 1 when it is round.
    @location(2) side: vec4<f32>,
    // Its kind, its part, how long it is in whole metres.
    @location(3) what: vec4<f32>,
};

@vertex
fn vs_hoop(@builtin(vertex_index) i: u32, h: Piece) -> Seen {
    var corners = array<vec2<u32>, 6>(vec2<u32>(0u, 0u), vec2<u32>(1u, 1u), vec2<u32>(1u, 0u), vec2<u32>(0u, 0u), vec2<u32>(0u, 1u), vec2<u32>(1u, 1u));
    let c = corners[i % 6u];
    let nth = i / 6u + c.y;
    // The last one stands on the first, so that no crack is left; it counts on, so that the paint knows where it is.
    let angle = f32(nth % ROUND) / f32(ROUND) * TAU;
    let sc = vec2<f32>(sin(angle), cos(angle));
    let cut = mix(h.a.xy, h.a.zw, f32(c.x));
    let d = h.a.zw - h.a.xy;
    let length_m = max(length(d), 1.0e-4);
    let n = vec2<f32>(-d.y, d.x) / length_m;
    let plan = vec3<f32>(cut.x, cut.y * sc.y, cut.y * sc.x);
    let part = u32(h.what.y);
    var s = seen_at(plan, plan, vec3<f32>(n.x, n.y * sc.y, n.y * sc.x), part);
    s.on = vec4<f32>(length_m * f32(c.x), f32(nth) / f32(ROUND), cut.y, cut.x);
    let one_m = TAU * ship.sizes.x / f32(ROUND);
    let whole = round(vec2<f32>(f32(i / 6u) * one_m, h.a.x));
    s.base = vec2<i32>(whole);
    s.off = vec2<f32>(f32(nth) * one_m, cut.x) - whole;
    s.which = vec3<u32>(u32(h.what.x), part, u32(h.what.z));
    return s;
}

@vertex
fn vs_bar(@builtin(vertex_index) i: u32, h: Piece) -> Seen {
    let along = h.b.xyz - h.a.xyz;
    let length_m = max(length(along), 1.0e-4);
    let d = along / length_m;
    let side = normalize(h.side.xyz - d * dot(h.side.xyz, d));
    let third = cross(d, side);
    let is_round = h.side.w > 0.5;
    let walls = SIDES * 6u;
    // Which of its sixteen walls, and which corner of it: how far round, and at which end.
    var wall = (i % walls) / 6u;
    var corner = vec2<u32>(0u, 0u);
    var middle = false;
    var n = vec3<f32>(0.0);
    if (i < walls) {
        var corners = array<vec2<u32>, 6>(vec2<u32>(0u, 0u), vec2<u32>(1u, 0u), vec2<u32>(1u, 1u), vec2<u32>(0u, 0u), vec2<u32>(1u, 1u), vec2<u32>(0u, 1u));
        corner = corners[i % 6u];
        let m = (f32(wall) + select(0.5, f32(corner.x), is_round)) / f32(SIDES) * TAU;
        var w = vec2<f32>(cos(m), sin(m));
        if (!is_round) {
            w = select(vec2<f32>(0.0, sign(w.y)), vec2<f32>(sign(w.x), 0.0), abs(w.x) > abs(w.y));
        }
        n = side * w.x + third * w.y;
    } else {
        // The lid at each end, a fan of triangles.
        let j = i - walls;
        let far = j >= SIDES * 3u;
        let q = j % 3u;
        wall = (j % (SIDES * 3u)) / 3u;
        middle = q == 0u;
        corner = vec2<u32>(select(0u, 1u, (q == 2u && far) || (q == 1u && !far)), select(0u, 1u, far));
        n = select(-d, d, far);
    }
    let angle = f32((wall + corner.x) % SIDES) / f32(SIDES) * TAU;
    var q = vec2<f32>(cos(angle), sin(angle));
    if (!is_round) {
        q = q / max(abs(q.x), abs(q.y));
    }
    if (middle) {
        q = vec2<f32>(0.0);
    }
    let half = mix(h.a.w, h.b.w, f32(corner.y));
    let plan = mix(h.a.xyz, h.b.xyz, f32(corner.y)) + (side * q.x + third * q.y) * half;
    let part = u32(h.what.y);
    var s = seen_at(plan, plan, n, part);
    let across = select(select(q.x, q.y, abs(dot(n, side)) > 0.5), f32(wall + corner.x) / f32(SIDES), is_round);
    s.on = vec4<f32>(length_m * f32(corner.y), across, length_m, half);
    s.which = vec3<u32>(u32(h.what.x), part, u32(h.what.z));
    return s;
}

// A place of a petal, `across` from -1 to 1, `inward` metres off its plate, at the angle whose sine and cosine are `sc`. LOCKSTEP: armor.rs
// `ArmorLotus::point`.
fn petal_place(line: vec4<f32>, shape: vec4<f32>, shut: f32, across: f32, inward: f32, sc: vec2<f32>) -> vec3<f32> {
    let side = shape.x * across;
    let lift = shape.y * pow(max(abs(across), 1.0e-6), 1.7) + inward;
    let open = vec2<f32>(line.x - line.w * lift, line.y - line.z * lift);
    let as_open = vec3<f32>(open.x, open.y * sc.y - side * sc.x, open.y * sc.x + side * sc.y);
    if (shut <= 0.0) {
        return as_open;
    }
    let over = shape.z * across + inward;
    let shutting = vec2<f32>(line.x - line.w * over, line.y - line.z * over);
    let by = side / max(shutting.y, 30.0);
    let turned = vec2<f32>(sc.x * cos(by) + sc.y * sin(by), sc.y * cos(by) - sc.x * sin(by));
    return mix(as_open, vec3<f32>(shutting.x, shutting.y * turned.y, shutting.y * turned.x), shut);
}

struct Petal {
    // The sine and cosine of its place round the ship, its row, its number less one.
    @location(0) place: vec4<f32>,
};

@vertex
fn vs_petal(@builtin(vertex_index) i: u32, p: Petal) -> Seen {
    var corners = array<vec2<u32>, 6>(vec2<u32>(0u, 0u), vec2<u32>(1u, 0u), vec2<u32>(1u, 1u), vec2<u32>(0u, 0u), vec2<u32>(1u, 1u), vec2<u32>(0u, 1u));
    let square = i / 6u;
    let c = vec2<u32>(square / PETAL_ACROSS, square % PETAL_ACROSS) + corners[i % 6u];
    let row = u32(p.place.z);
    let line = ship.petals[row * PETAL_LINES + c.x];
    let below = ship.petals[row * PETAL_LINES + max(c.x, 1u) - 1u];
    let above = ship.petals[row * PETAL_LINES + min(c.x + 1u, PETAL_LINES - 1u)];
    let across = f32(c.y) / f32(PETAL_ACROSS) * 2.0 - 1.0;
    let sc = p.place.xy;
    let plan = petal_place(line.now, line.shape, line.shape.w, across, 0.0, sc);
    let up = petal_place(above.now, above.shape, above.shape.w, across, 0.0, sc) - petal_place(below.now, below.shape, below.shape.w, across, 0.0, sc);
    // At its point it has no width of its own to tell which way across is.
    let wide = vec4<f32>(max(line.shape.x, 1.0), line.shape.yzw);
    let to_side = petal_place(line.now, wide, line.shape.w, across + 0.03, 0.0, sc) - petal_place(line.now, wide, line.shape.w, across - 0.03, 0.0, sc);
    // Out of its outer side: the one an enemy sees while it is shut, and which looks aft while it is open.
    let n = cross(up, to_side);
    var s = seen_at(plan, petal_place(line.before, line.shape, line.more.x, across, 0.0, sc), n / max(length(n), 1.0e-6), 0u);
    s.on = vec4<f32>(line.more.y, line.shape.x * across, line.shape.x, 0.0);
    let corner = vec2<u32>(square / PETAL_ACROSS, square % PETAL_ACROSS);
    let at_corner = ship.petals[row * PETAL_LINES + corner.x];
    let whole = round(vec2<f32>((f32(corner.y) / f32(PETAL_ACROSS) * 2.0 - 1.0) * at_corner.shape.x, at_corner.more.y));
    s.base = vec2<i32>(whole);
    s.off = s.on.yx - whole;
    s.turn = sc;
    s.which = vec3<u32>(row, 0u, u32(p.place.w));
    return s;
}

// ---- The armor from the inside ----
// What stands on the plate of a petal, all of it from the corner's number alone: ribs across it, beams along it, its two edges, and the
// round sign with its number. (ship_metal.wgsl `frame_metal` says what they are made of.)

const RIB_SQUARES: u32 = 896u; // RIBS * PETAL_ACROSS * 2
const BEAM_SQUARES: u32 = 576u; // BEAMS * (PETAL_LINES - 1) * 2
const EDGE_SQUARES: u32 = 192u; // 2 * (PETAL_LINES - 1) * 3
const FRAME_WEB: u32 = 0u;
const FRAME_FLANGE: u32 = 1u;
const FRAME_CUT: u32 = 2u;
const FRAME_EDGE: u32 = 3u;
const FRAME_LIP: u32 = 4u;
const FRAME_SIGN: u32 = 5u;
const FRAME_MAIN: u32 = 16u;

struct OnPetal {
    now: vec3<f32>,
    before: vec3<f32>,
    // Half as wide as the petal is there.
    half: f32,
};

// `own` metres along a petal, `y` across it, `inward` off its plate. Between two of its lines it is on the straight way from one to the
// other, as the plate's own faces are.
fn on_petal(row: u32, own: f32, y: f32, inward: f32, sc: vec2<f32>) -> OnPetal {
    let last = PETAL_LINES - 1u;
    let length_m = ship.petals[row * PETAL_LINES + last].more.y;
    let k = min(u32(pow(clamp(own / length_m, 1.0e-9, 1.0), 1.0 / 0.92) * f32(last)), last - 1u);
    let a = ship.petals[row * PETAL_LINES + k];
    let b = ship.petals[row * PETAL_LINES + k + 1u];
    let t = clamp((own - a.more.y) / max(b.more.y - a.more.y, 0.01), 0.0, 1.0);
    var p: OnPetal;
    p.half = mix(a.shape.x, b.shape.x, t);
    let across = clamp(y / max(p.half, 0.01), -1.0, 1.0);
    p.now = mix(petal_place(a.now, a.shape, a.shape.w, across, inward, sc), petal_place(b.now, b.shape, b.shape.w, across, inward, sc), t);
    p.before = mix(petal_place(a.before, a.shape, a.more.x, across, inward, sc), petal_place(b.before, b.shape, b.more.x, across, inward, sc), t);
    return p;
}

@vertex
fn vs_frame(@builtin(vertex_index) i: u32, p: Petal) -> Seen {
    var corners = array<vec2<u32>, 6>(vec2<u32>(0u, 0u), vec2<u32>(1u, 0u), vec2<u32>(1u, 1u), vec2<u32>(0u, 0u), vec2<u32>(1u, 1u), vec2<u32>(0u, 1u));
    let at = corners[i % 6u];
    let c = vec2<f32>(at);
    var q = i / 6u;
    let row = u32(p.place.z);
    let sc = p.place.xy;
    let length_m = ship.petals[row * PETAL_LINES + PETAL_LINES - 1u].more.y;
    let sizes = ship.bare[8];
    let begins = ship.bare[9].y;
    // Where a girder is less than a pixel deep it lies flat on the plate, whose shading knows of it.
    let middle = ship.now[0] * vec4<f32>(on_petal(row, 0.5 * length_m, 0.0, 0.0, sc).now, 1.0);
    let pixel = 2.0 * ship.lit.w * max(distance(middle.xyz, camera.view_pos.xyz) - 0.5 * length_m, 1.0);
    let stands = vec2<f32>(1.0) - smoothstep(vec2<f32>(0.5), vec2<f32>(1.2), pixel / sizes.zw);
    var own = 0.0;
    var y = 0.0;
    var inward = 0.0;
    var kind = FRAME_WEB;
    var on = vec4<f32>(0.0);
    // Which way it looks: 0 along the petal, 1 across it, 2 off its plate.
    var way = 0u;
    if (q < RIB_SQUARES) {
        let rib = q / (PETAL_ACROSS * 2u);
        let main = rib % 3u == 0u;
        own = begins + sizes.x * f32(rib);
        let half = on_petal(row, own, 0.0, 0.0, sc).half;
        let deep = select(sizes.z * stands.x, sizes.w * stands.y, main) * clamp(half / 160.0, 0.0, 1.0) * select(1.0, 0.0, own > 0.985 * length_m);
        y = (f32(q % PETAL_ACROSS + at.x) / f32(PETAL_ACROSS) * 2.0 - 1.0) * max(half - 1.0, 0.0);
        if ((q / PETAL_ACROSS) % 2u == 0u) {
            inward = c.y * deep;
            on = vec4<f32>(y, inward, deep, own);
        } else {
            let wide = (c.y * 2.0 - 1.0) * select(0.7, 1.8, main);
            own += wide;
            inward = deep;
            on = vec4<f32>(y, wide, select(0.7, 1.8, main), own);
            kind = FRAME_FLANGE;
            way = 2u;
        }
        kind += select(0u, FRAME_MAIN, main);
    } else if (q < RIB_SQUARES + BEAM_SQUARES) {
        q -= RIB_SQUARES;
        let pieces = PETAL_LINES - 1u;
        let beam = q / (pieces * 2u);
        let main = beam == BEAMS / 2u;
        own = max(ship.petals[row * PETAL_LINES + q % pieces + at.x].more.y, begins);
        y = (f32(beam) - f32(BEAMS / 2u)) * sizes.y;
        let half = on_petal(row, own, 0.0, 0.0, sc).half;
        let deep = select(sizes.z * stands.x, sizes.w * stands.y, main) * clamp(half / 160.0, 0.0, 1.0) * select(1.0, 0.0, abs(y) > half - 3.0);
        y = clamp(y, 1.0 - half, half - 1.0);
        way = 1u;
        if ((q / pieces) % 2u == 0u) {
            inward = c.y * deep;
            on = vec4<f32>(own, inward, deep, y);
        } else {
            let wide = (c.y * 2.0 - 1.0) * select(0.7, 1.8, main);
            y += wide;
            inward = deep;
            on = vec4<f32>(own, wide, select(0.7, 1.8, main), y);
            kind = FRAME_FLANGE;
            way = 2u;
        }
        kind += select(0u, FRAME_MAIN, main);
    } else if (q < RIB_SQUARES + BEAM_SQUARES + EDGE_SQUARES) {
        // An edge: the plate's own cut, an inch and no more; a web one metre in from it; and a lip on that.
        q -= RIB_SQUARES + BEAM_SQUARES;
        let pieces = PETAL_LINES - 1u;
        let side = select(-1.0, 1.0, q >= pieces * 3u);
        let part = (q / pieces) % 3u;
        own = ship.petals[row * PETAL_LINES + q % pieces + at.x].more.y;
        let half = on_petal(row, own, 0.0, 0.0, sc).half;
        let deep = 0.5 * sizes.w * stands.y * clamp(half / 60.0, 0.0, 1.0);
        kind = FRAME_CUT + part;
        way = select(1u, 2u, part == 2u);
        if (part == 0u) {
            y = side * half;
            inward = c.y * ship.bare[9].x;
            on = vec4<f32>(own, inward, ship.bare[9].x, side);
        } else if (part == 1u) {
            y = side * max(half - 1.0, 0.0);
            inward = c.y * deep;
            on = vec4<f32>(own, inward, deep, side);
        } else {
            y = side * max(half - 1.0 - 3.0 * c.y, 0.0);
            inward = deep;
            on = vec4<f32>(own, 3.0 * c.y - 1.5, 1.5, side);
        }
    } else {
        // The number's sign stands on the main girders.
        q -= RIB_SQUARES + BEAM_SQUARES + EDGE_SQUARES;
        let place = (vec2<f32>(f32(q % SIGN + at.x), f32(q / SIGN + at.y)) / f32(SIGN) * 2.0 - 1.0) * ship.bare[9].z;
        own = ship.more.z * length_m + place.y;
        y = place.x;
        inward = sizes.w + 0.6;
        on = vec4<f32>(place, ship.bare[9].z, 0.0);
        kind = FRAME_SIGN;
        way = 2u;
    }
    let here = on_petal(row, own, y, inward, sc);
    let along = on_petal(row, own + 6.0, y, inward, sc).now - on_petal(row, max(own - 6.0, 0.0), y, inward, sc).now;
    let to_side = on_petal(row, own, y + 3.0, inward, sc).now - on_petal(row, own, y - 3.0, inward, sc).now;
    var out = -cross(along, to_side);
    if (way < 2u) {
        out = select(along, to_side, way == 1u);
    }
    var s = seen_at(here.now, here.before, out / max(length(out), 1.0e-6), 0u);
    s.on = on;
    s.which = vec3<u32>(kind, 0u, u32(p.place.w));
    return s;
}

// ---- What a point of it looks like ----

struct Paint {
    color: vec3<f32>,
    // How far it throws the star back as a sheet of polished metal does.
    shine: f32,
    // The light it sends out by itself.
    glow: vec3<f32>,
};

fn painted(color: vec3<f32>) -> Paint {
    return Paint(color, 0.15, vec3<f32>(0.0));
}

// By day the leaves are a sky of colored light round the ship, and its dark side stands in it. As a share of the star's.
fn light_of_leaves(n: vec3<f32>, x: f32) -> vec3<f32> {
    let first = clamp((x - ship.stations.x) / max(ship.stations.y - ship.stations.x, 1.0), 0.0, 1.0);
    let second = clamp((x - ship.stations.y) / max(ship.stations.z - ship.stations.y, 1.0), 0.0, 1.0);
    var e = vec3<f32>(0.0);
    for (var c = 0u; c < 3u; c++) {
        let k = mix(mix(ship.leaf_light[c], ship.leaf_light[3u + c], first), ship.leaf_light[6u + c], second);
        e[c] = max(0.5 * dot(k.xyz, n) + 0.25 * k.w, 0.0);
    }
    return e;
}

fn wave(own: f32, number: f32) -> f32 {
    let w = ship.waves;
    let beat = pow(0.5 + 0.5 * sin(TAU * (own / w.y - w.w / w.x) + number * 2.4), 1.6);
    return w.z + (1.0 - w.z) * beat;
}

// As `covers`, but it gets no thinner than a tenth of a pixel: what must be seen at night from afar.
fn glowing(d: f32, half: f32, foot: f32) -> f32 {
    return covers(d, max(half, 0.1 * foot), foot);
}

// Stripes: 1 and 0 by turns, 1 from a quarter to three quarters of each pair, and one half where a pair is as small as a
// pixel. `foot`: how many pairs a pixel spans.
fn striped(x: f32, foot: f32) -> f32 {
    let soft = clamp(foot, 1.0e-4, 0.5);
    let edge = clamp((0.25 - abs(fract(x) - 0.5)) / soft + 0.5, 0.0, 1.0);
    return mix(edge, 0.5, smoothstep(0.4, 1.2, foot));
}

// The letters of the ship's name; `p` to the right and up from the middle of the line, metres.
fn name_ink(p: vec2<f32>, foot: f32) -> f32 {
    let tall = ship.marks.w;
    let next = ship.name.z;
    let q = p / tall + vec2<f32>(0.5 * ship.name.y * next, 0.5);
    let k = i32(floor(q.x / next));
    if (k < 0 || k >= i32(ship.name.y) || q.y < -0.2 || q.y > 1.2) {
        return 0.0;
    }
    let own = ship.letters[k];
    let local = vec2<f32>(q.x - f32(k) * next - 0.5 * (next - 0.5), q.y);
    var d = 9.0;
    for (var i = u32(own.x); i < u32(own.x + own.y); i++) {
        d = min(d, stroke(local, ship.strokes[i].xy, ship.strokes[i].zw));
    }
    return covers(d * tall, 0.5 * ship.name.w * tall, foot);
}

// A panel's number, twice as on a playing card: whichever end of the ship is at the left, one of the two is upright. The line under
// it says which way up it is, for 25 turned round reads 52. `p` to the right and up from the panel's middle, `half` the panel's size.
fn panel_number(p: vec2<f32>, half: vec2<f32>, n: u32, foot: f32) -> f32 {
    let tall = ship.marks.z;
    if (tall <= 0.0) {
        return 0.0;
    }
    let from_corner = vec2<f32>(0.85, 0.85) * tall;
    let q = p * select(-1.0, 1.0, p.y > 0.0) - vec2<f32>(from_corner.x - half.x, half.y - from_corner.y);
    let line = stroke(q, vec2<f32>(-0.55, -0.68) * tall, vec2<f32>(0.55, -0.68) * tall);
    return max(number_on(q, n, tall, foot), covers(line, 0.035 * tall, foot));
}

// Which field of the seams' pattern `x` is round the drum: after the last one comes the first.
fn field_round(x: i32, fields: i32) -> i32 {
    return ((x % fields) + fields) % fields;
}

// How far `p` (metres round the drum, metres along it) is from the nearest seam of gold, and how thick that one came out. They are the
// edges between fields of uneven size, and only a share of those.
fn seam_at(p: vec2<f32>, round_m: f32, drum: i32) -> vec2<f32> {
    let fields = i32(max(round(round_m / ship.glows.w), 4.0));
    let size = round_m / f32(fields);
    // By hand, not with a ruler. The bends round the drum meet themselves too.
    let turn = p.x / round_m * TAU;
    let bent = p + 24.0 * vec2<f32>(sin(p.y * 0.011 + 1.3) + 0.5 * sin(p.y * 0.031), sin(turn * 22.0) + 0.5 * sin(turn * 61.0 + 0.7));
    let q = bent / size;
    var best = 9.0;
    var nearest = vec2<f32>(0.0);
    var own = vec2<i32>(0);
    for (var j = -1; j <= 1; j++) {
        for (var i = -1; i <= 1; i++) {
            let c = vec2<i32>(floor(q)) + vec2<i32>(i, j);
            let luck = any_of(field_round(c.x, fields), c.y, drum + 41);
            let there = vec2<f32>(c) + 0.5 + 0.8 * (luck.xy - 0.5) - q;
            let d = dot(there, there);
            if (d < best) {
                best = d;
                nearest = there;
                own = c;
            }
        }
    }
    let mine = field_round(own.x, fields);
    var found = vec2<f32>(9.0e5, 1.0);
    for (var j = -2; j <= 2; j++) {
        for (var i = -2; i <= 2; i++) {
            if (i == 0 && j == 0) {
                continue;
            }
            let c = own + vec2<i32>(i, j);
            let other = field_round(c.x, fields);
            // The same luck from both sides of it.
            let pair = any_of(mine * other + mine + other, own.y * c.y + own.y + c.y, drum + 57);
            if (pair.x > ship.more.x) {
                continue;
            }
            let luck = any_of(other, c.y, drum + 41);
            let there = vec2<f32>(c) + 0.5 + 0.8 * (luck.xy - 0.5) - q;
            let d = dot(0.5 * (nearest + there), normalize(there - nearest)) * size;
            if (d < found.x) {
                found = vec2<f32>(d, 0.45 + 1.1 * pair.y);
            }
        }
    }
    return found;
}

// `span`: how much of each of `on` a pixel spans. `dark`: how much of this place stands in the dark.
fn hull(s: Seen, span: vec4<f32>, dark: f32) -> Paint {
    let drum = s.which.y - 1u;
    let ends = ship.drums[drum];
    let length_m = ends.y - ends.x;
    let x = clamp(s.on.w - ends.x, 0.0, length_m);
    let round_m = TAU * ship.sizes.x;
    let arc = s.on.y * round_m;
    let foot_x = max(span.w, 1.0e-4);
    let foot_arc = max(span.y * round_m, 1.0e-4);
    let foot = max(foot_x, foot_arc);
    let glow = ship.lit.y * dark;
    let to_end = min(x, length_m - x);
    var p = painted(ship.frame.rgb);

    // Which strip with the name this is and how far from its middle, or which field between two and how far round in it.
    // With no name on it there is no strip, and the panels go all the way round.
    let named = ship.name.x > 0.5;
    let times = max(ship.name.x, 1.0);
    let turn = s.on.y * times;
    let off_name = (fract(turn) - 0.5) * round_m / times;
    let strip = select(0.0, ship.band.w, named);
    let between = round_m / times - strip;
    let field = i32(floor(turn + 0.5)) % i32(times);
    let in_field = fract(turn - 0.5) * round_m / times - 0.5 * strip;

    let edge = ship.sizes.y;
    let start = edge + ship.marks.x;
    if (to_end < edge) {
        // ITS TWO ENDS wear slanted stripes, for it moves.
        let pairs = max(round(round_m / ship.sizes.z), 1.0);
        p.color = mix(ship.stripe_b.rgb, ship.stripe_a.rgb, striped(s.on.y * pairs + x / ship.sizes.z, (foot_x + foot_arc) / ship.sizes.z));
        p.glow = p.color * glow * 0.7;
    } else if (to_end < start) {
        // THE BLOCKS' NUMBERS, on a black field and a white one by turns.
        let blocks = max(ends.z, 2.0);
        let b = s.on.y * blocks;
        let k = i32(floor(b)) % i32(blocks);
        let black = striped(0.5 * b + 0.25 + 0.5 * f32(drum), 0.5 * foot_arc * blocks / round_m);
        let middle = select(length_m - edge - 0.5 * ship.marks.x, edge + 0.5 * ship.marks.x, x < 0.5 * length_m);
        let ink = number_on(vec2<f32>((0.5 - fract(b)) * round_m / blocks, middle - x), u32(k) + 1u, ship.marks.y, foot);
        p.color = mix(mix(ship.paint.rgb, vec3<f32>(0.03), black), mix(vec3<f32>(0.03), ship.number.rgb, black), ink);
        p.glow = p.color * glow * 0.4;
    } else if (named && abs(off_name) < 0.5 * strip) {
        // THE NAME, along the ship; every second strip the other way round.
        let way = select(-1.0, 1.0, i32(floor(turn)) % 2 == 0);
        let ink = name_ink(vec2<f32>((x - 0.5 * length_m) * way, -off_name * way), foot);
        let border = covers(abs(0.5 * strip - 16.0 - abs(off_name)), 4.0, foot_arc);
        p.color = mix(mix(ship.band.rgb, ship.gold.rgb, border), ship.number.rgb, ink);
        p.shine = 0.1 + 0.6 * border;
        // On the dark side the lamps along its edges light it.
        p.glow = (ship.number.rgb * ink + ship.band.rgb * 1.6 + ship.glows.rgb * border) * glow;
    } else {
        // THE PANELS that send the ship's heat into space.
        let n_along = ship.paint.w;
        let n_round = ship.paint_too.w;
        let size = vec2<f32>((length_m - 2.0 * start) / n_along, between / n_round);
        let q = vec2<f32>((x - start) / size.x, in_field / size.y);
        let cell = floor(q);
        let in_panel = (q - cell - 0.5) * size;
        let gap = 0.5 * ship.frame.w;
        let to_gap = 0.5 * size - abs(in_panel);
        let inside = clamp((to_gap.x - gap) / foot_x + 0.5, 0.0, 1.0) * clamp((to_gap.y - gap) / foot_arc + 0.5, 0.0, 1.0);
        let round_no = i32(cell.y) + field * i32(n_round);
        let light_one = (i32(cell.x) + round_no) % 2 == 0;
        var sheet = select(ship.paint_too.rgb, ship.paint.rgb, light_one);
        // Sheets of thirty metres, none quite like the next; a pipe between two; from near the fine pipes in each.
        let luck = any_of(i32(floor(in_panel.x / 30.0)), i32(cell.x) + 64 * round_no, i32(drum) + 7);
        sheet *= mix(1.0, 0.90 + 0.16 * luck.x, 1.0 - smoothstep(12.0, 45.0, foot_x));
        sheet *= 1.0 - 0.45 * covers(from_mark(in_panel.x, 30.0), 0.35, foot_x);
        sheet *= 1.0 - 0.35 * covers(from_mark(in_panel.y, 130.0), 1.6, foot_arc);
        sheet *= 1.0 - 0.5 * covers(from_mark(in_panel.x, 0.6), 0.04, foot_x) * (1.0 - smoothstep(0.2, 0.8, foot_x));
        let ink = panel_number(vec2<f32>(in_panel.x, -in_panel.y), 0.5 * size - vec2<f32>(gap), u32(i32(cell.x) + i32(n_along) * round_no) + 1u, foot);
        sheet = mix(sheet, select(vec3<f32>(0.92), ship.band.rgb, light_one), ink);
        // Between the panels the steel shows, plates of 12 by 2.5 metres.
        let plate = any_of(i32(floor(x / 12.0)), i32(floor(arc / 2.5)), 3);
        var plates = ship.frame.rgb * (1.0 + (0.3 * plate.x - 0.15) * (1.0 - smoothstep(1.0, 4.0, foot)));
        plates *= 1.0 - 0.5 * max(covers(from_mark(x, 12.0), 0.02, foot_x), covers(from_mark(arc, 2.5), 0.02, foot_arc));
        p.color = mix(plates, sheet, inside);
        p.shine = 0.12 + 0.2 * inside;
        // On the dark side the gaps glow, in slow waves from the leaves toward the bow.
        let rib = max(glowing(to_gap.x, 5.0, foot_x), glowing(to_gap.y, 5.0, foot_arc));
        let lives = wave(length_m - x, f32(drum) + 0.37 * f32(round_no % 5));
        // And light the panels beside them, so that one sees a hull at night and not a net of lines.
        let beside = 0.30 * exp(-min(to_gap.x, to_gap.y) / 55.0) + 0.03;
        p.glow = (ship.glows.rgb * (rib + beside * p.color) * lives + ship.number.rgb * ink * 0.7) * glow;

        // THE SEAMS OF GOLD.
        if (ship.gold.w > 0.0 && ship.more.x > 0.0) {
            let seam = seam_at(vec2<f32>(arc, x), round_m, i32(drum));
            let half = 0.5 * ship.gold.w * seam.y;
            let gold = covers(seam.x, half, foot);
            p.color = mix(p.color, ship.gold.rgb, gold);
            p.shine = mix(p.shine, 1.0, gold);
            p.glow = max(p.glow, ship.glows.rgb * glowing(seam.x, half, foot) * lives * glow);
        }
    }
    return p;
}

// What stands still, and the ends of the drums beside it.
fn still(s: Seen, span: vec4<f32>, dark: f32) -> Paint {
    let kind = s.which.x;
    let own = s.on.x;
    let round_m = TAU * s.on.z;
    let arc = s.on.y * round_m;
    let foot_own = max(span.x, 1.0e-4);
    let foot_arc = max(span.y * round_m, 1.0e-4);
    let glow = ship.lit.y * dark;
    // A frame every eighth of a block, about 29 metres.
    let bay = round_m / 512.0;
    let bays = covers(from_mark(arc, bay), 0.6, foot_arc);
    var p = painted(vec3<f32>(0.34, 0.36, 0.38) * (1.0 - 0.4 * bays));
    if (kind == KIND_RING_OUT) {
        let pair = round_m / ship.sizes.w;
        // Stripes only along its two edges, where the drums turn past it; between them the same light metal as theirs.
        let edge = covers(min(own, f32(s.which.z) - own), ship.sizes.y, foot_own);
        let stripes = mix(ship.still_b.rgb, ship.still_a.rgb, striped((arc + own) / pair, (foot_own + foot_arc) / pair));
        p.color = mix(ship.paint.rgb * (1.0 - 0.4 * bays), stripes, edge);
        p.shine = 0.3;
        p.glow = mix(ship.glows.rgb * 0.05 + 0.03 * p.color, stripes * 0.8, edge) * glow;
    } else if (kind == KIND_RING_RIM) {
        p.color = ship.still_a.rgb * (1.0 - 0.5 * bays);
        p.glow = p.color * glow * 0.8;
    } else if (kind == KIND_RING_SIDE) {
        // Plates on frames, and in each large one a round lid: the clamps and the pumps stand behind them.
        let q = vec2<f32>((fract(arc / bay) - 0.5) * bay, own - 0.5 * f32(s.which.z));
        let lid = select(0.0, covers(abs(length(q) - 6.0), 0.5, max(foot_own, foot_arc)), s.which.z > 24u);
        p.color = vec3<f32>(0.62, 0.65, 0.68) * (1.0 - 0.45 * max(bays, lid));
        p.glow = ship.number.rgb * glow * (0.06 * p.color + 0.6 * covers(from_mark(arc + 0.5 * bay, bay), 1.2, foot_arc));
    } else if (kind == KIND_RING_SLOT) {
        // The magnets: copper, one after the other all round.
        let coil = striped(arc / 6.0, foot_arc / 6.0);
        p.color = mix(vec3<f32>(0.05), vec3<f32>(0.55, 0.26, 0.10), coil);
        p.shine = 0.5;
        p.glow = vec3<f32>(1.0, 0.62, 0.30) * glow * 0.15 * coil;
    } else if (kind == KIND_DRUM_END) {
        p.glow = ship.glows.rgb * glow * 0.25 * bays;
    }
    return p;
}

// The posts: legs of steel lattice, and the axles striped, for they turn.
fn bar(s: Seen, span: vec4<f32>, dark: f32) -> Paint {
    let own = s.on.x;
    let foot = max(span.x, 1.0e-4);
    let glow = ship.lit.y * dark;
    if (s.which.x == KIND_AXLE) {
        var axle = painted(mix(ship.stripe_b.rgb, ship.stripe_a.rgb, striped(own / 26.0 + s.on.y, foot / 26.0)));
        axle.glow = axle.color * glow * 0.8;
        axle.shine = 0.4;
        return axle;
    }
    let wide = 2.0 * s.on.w;
    let a = 0.5 + 0.5 * s.on.y;
    let foot_a = max(span.y * s.on.w, 1.0e-4);
    let t = own / wide;
    let rises = select(1.0 - fract(t), fract(t), i32(floor(t)) % 2 == 0);
    let tube = 0.09 * wide;
    let edges = max(covers(min(a, 1.0 - a) * wide, tube, foot_a), covers(from_mark(own, wide), 0.7 * tube, foot));
    let web = max(edges, covers(abs(a - rises) * wide * 0.7, 0.7 * tube, max(foot, foot_a)));
    var leg = painted(mix(vec3<f32>(0.03, 0.035, 0.04), vec3<f32>(0.72, 0.74, 0.76), web));
    leg.glow = ship.number.rgb * glow * 0.45 * web;
    return leg;
}

// How much of the star a face gets past the rest of the ship, and in which colors past the leaves.
fn shade_here(s: Seen, n: vec3<f32>) -> vec3<f32> {
    if (dot(n, camera.true_sun.xyz) <= 0.0) {
        return vec3<f32>(1.0);
    }
    return ship_shade(s.at + camera.view_pos.xyz, n);
}

fn shown(p: Paint, s: Seen, n: vec3<f32>, shade: vec3<f32>) -> FragOut {
    let to_eye = -normalize(s.at);
    let star = camera.true_sun.xyz;
    let light = star_light(ship.lit.x) / PI;
    let falls = max(dot(n, star), 0.0);
    // How far aft it is, along the ship's own middle line.
    let aft = dot(s.at + camera.view_pos.xyz - ship.now[0][3].xyz, ship.now[0][0].xyz);
    let metal = pow(max(dot(n, normalize(star + to_eye)), 0.0), 60.0) * 3.0 * p.shine;
    let seen = p.color * (light * ((falls + metal * smoothstep(0.0, 0.02, falls)) * shade + light_of_leaves(n, aft)) + planet_shines_on(n)) + p.glow;
    return drawn(seen, s);
}

// How much of a face stands in the dark, 0 to 1: that much of its glow is there.
fn in_the_dark(n: vec3<f32>, shade: vec3<f32>) -> f32 {
    return 1.0 - ship.lit.x * smoothstep(0.0, 0.12, dot(n, camera.true_sun.xyz) * max(shade.r, max(shade.g, shade.b)));
}

@fragment
fn fs_solid(s: Seen) -> FragOut {
    let span = fwidth(s.on);
    let n = normalize(s.out);
    let shade = shade_here(s, n);
    let dark = in_the_dark(n, shade);
    if (ship.bare[0].w > 0.5) {
        var m: Metal;
        if (s.which.x == KIND_HULL) {
            m = hull_metal(s, span, dark);
        } else if (s.which.x >= KIND_LEG) {
            m = bar_metal(s, span, dark);
        } else {
            m = still_metal(s, span, dark);
        }
        // The drums are painted; the still rings and the posts stay bare.
        m.plain *= select(0.0, 1.0, s.which.x == KIND_HULL);
        let round_m = TAU * ship.sizes.x;
        let aft = s.on.w - ship.drums[0].x;
        let ends = ship.drums[max(s.which.y, 1u) - 1u];
        // The drum is unrolled into 13 straight petals.
        let aside = abs(fract(s.on.y * 13.0) * 2.0 - 1.0);
        let place = PaintPlace(s.base, s.off, vec2<f32>(s.on.y * round_m, aft), 2400.0 + aft, s.on.y, clamp((s.on.w - ends.x) / (ends.y - ends.x), 0.0, 1.0), aside, paint_foot(s.off));
        return shown_metal(m, s, n, shade, select(s.on.x, s.on.w, s.which.x == KIND_HULL), s.on.y, place, ship.lit.y * dark);
    }
    var p: Paint;
    if (s.which.x == KIND_HULL) {
        p = hull(s, span, dark);
    } else if (s.which.x >= KIND_LEG) {
        p = bar(s, span, dark);
    } else {
        p = still(s, span, dark);
    }
    return shown(p, s, n, shade);
}

@fragment
fn fs_petal(s: Seen) -> FragOut {
    let half = max(s.on.z, 0.01);
    let own = s.on.x;
    let length_m = ship.petals[s.which.x * PETAL_LINES + PETAL_LINES - 1u].more.y;
    let u = own / length_m;
    let d = abs(s.on.y);
    let foot_own = max(fwidth(own), 1.0e-4);
    let foot_d = max(fwidth(s.on.y), 1.0e-4);
    let foot = max(foot_own, foot_d);
    let out = normalize(s.out);
    let outer = dot(out, s.at) < 0.0;
    let n = select(-out, out, outer);
    let shade = shade_here(s, n);
    let glow = ship.lit.y * in_the_dark(n, shade);
    if (ship.bare[0].w > 0.5) {
        let ways = ways_on(s, n, own, s.on.y);
        let past = select(past_frames(own, s.on.y, half, n, ways, vec2<f32>(foot_own, foot_d)), 1.0, outer);
        let out_m = ship.sizes.x + own;
        let whole = vec2<f32>(s.turn.y * out_m - s.turn.x * s.on.y, s.turn.x * out_m + s.turn.y * s.on.y);
        let place = PaintPlace(s.base, s.off, whole, out_m, atan2(whole.y, whole.x) / TAU, clamp(u, 0.0, 1.0), clamp(d / half, 0.0, 1.0), paint_foot(s.off));
        return shown_metal(petal_metal(s, outer, length_m, vec2<f32>(foot_own, foot_d), glow), s, n, shade * past, own, s.on.y, place, glow);
    }

    // White at the foot, pink toward the point; steel plates of 12 by 6 metres.
    let luck = any_of(i32(floor(own / 12.0)), i32(floor(s.on.y / 6.0)), i32(s.which.z));
    var p = painted(mix(ship.petal_foot.rgb, ship.petal_point.rgb, smoothstep(0.12, 0.95, u + 0.10 * d / half)));
    p.color *= mix(1.0, 0.93 + 0.12 * luck.x, 1.0 - smoothstep(3.0, 12.0, foot));
    p.color *= 1.0 - 0.4 * max(covers(from_mark(own, 12.0), 0.03, foot_own), covers(from_mark(s.on.y, 6.0), 0.03, foot_d));
    if (outer) {
        // The ribs that carry it stand on its outer side.
        let ribs = max(covers(from_mark(own, 90.0), 3.0, foot_own), covers(from_mark(s.on.y, 110.0), 2.0, foot_d));
        p.color = mix(p.color, vec3<f32>(0.42, 0.43, 0.45), 0.35) * (1.0 - 0.4 * ribs);
    }
    // Its veins run from the foot to the point, as many as the file says.
    let veins = max(ship.more.w, 1.0);
    let v = 0.5 + 0.5 * s.on.y / half;
    let to_vein = from_mark(v * veins + 0.5, 1.0) / veins * 2.0 * half;
    let vein = glowing(to_vein, ship.petal_glows.w, foot_d) * (1.0 - smoothstep(0.93, 0.99, u));
    let rim = covers(half - d, 14.0, foot_d);
    p.color = mix(p.color, ship.petal_rim.rgb, max(rim, 0.55 * vein));
    p.shine = 0.25 + 0.75 * rim;

    // Its number, and an arrow that points to the open bow.
    let tall = ship.more.y;
    let at = vec2<f32>(select(s.on.y, -s.on.y, outer), own - ship.more.z * length_m);
    let tip = at - vec2<f32>(0.0, 1.05 * tall);
    let arrow = min(stroke(tip, vec2<f32>(0.0), vec2<f32>(-0.32, -0.32) * tall), stroke(tip, vec2<f32>(0.0), vec2<f32>(0.32, -0.32) * tall));
    let ink = max(number_on(at, s.which.z + 1u, tall, foot), covers(arrow, 0.07 * tall, foot));
    p.color = mix(p.color, vec3<f32>(0.05, 0.05, 0.07), ink);
    p.glow = (ship.petal_glows.rgb * max(vein, glowing(half - d, 10.0, foot_d)) * wave(own, f32(s.which.z)) + ship.number.rgb * ink * 0.5) * glow;
    return shown(p, s, n, shade);
}

@fragment
fn fs_frame(s: Seen) -> FragOut {
    let foot = max(fwidth(s.on.xy), vec2<f32>(1.0e-4));
    let out = normalize(s.out);
    let n = select(out, -out, dot(out, s.at) > 0.0);
    let shade = shade_here(s, n);
    let m = frame_metal(s, foot, ship.lit.y * in_the_dark(n, shade));
    return drawn(light_of_metal(m, s, n, shade, s.on.x, s.on.y), s);
}

// ---- The lamps ----

struct Lamp {
    // Where it hangs in its part's own metres, and which part that is.
    @location(0) at: vec4<f32>,
    // Its light, candela in the scene's measure, and how large the lamp itself is, metres.
    @location(1) light: vec4<f32>,
    // The arc it shines into, radians from straight ahead toward starboard: its middle and half as wide; how much brighter it is by day.
    @location(2) arc: vec4<f32>,
    // Its flashes, seconds: from one to the next (0: steady), how long, when in the beat; how much brighter it is in one.
    @location(3) beat: vec4<f32>,
};

// Half of the 5 degrees in which a sidelight fades at the end of its arc, radians.
const ARC_EDGE: f32 = 0.0436;

// How much of its light goes a way that is so far `ahead` and so far to `starboard`: only into its arc, which ends softly.
fn in_arc(ahead: f32, starboard: f32, middle: f32, half: f32) -> f32 {
    if (half > 3.1) {
        return 1.0;
    }
    let turned = atan2(starboard, ahead) - middle;
    let off = abs(turned - TAU * floor(turned / TAU + 0.5));
    return 1.0 - smoothstep(half - ARC_EDGE, half + ARC_EDGE, off);
}

// How bright a lamp of this beat is at `clock` seconds; under 0 it burns steadily.
fn in_beat(clock: f32, beat: vec4<f32>) -> f32 {
    if (beat.x <= 0.0 || clock < 0.0) {
        return 1.0;
    }
    let t = (clock - beat.z) / beat.x;
    return select(0.0, beat.w, (t - floor(t)) * beat.x < beat.y);
}

// How far ahead of a lamp at `at` somebody `to` from it is, and how far to starboard OF THE SHIP'S MIDDLE: her two sidelights hang 31 km
// apart, and measured from each lamp whoever is right ahead would be on the dark side of both.
fn lamp_way(at: vec3<f32>, to: vec3<f32>, up: f32) -> vec2<f32> {
    // The bow looks toward -x, and up is where the numbers have it.
    let off = at.yz + to.yz;
    return vec2<f32>(-to.x, off.x * sin(up) - off.y * cos(up));
}

// How much of its light a lamp sends to somebody `to` from it, in the ship's plan, now.
fn lamp_sends(l: Lamp, to: vec3<f32>) -> f32 {
    let way = lamp_way(l.at.xyz, to, ship.bare[9].w);
    let arc = in_arc(way.x, way.y, l.arc.x, l.arc.y);
    return (1.0 + (l.arc.z - 1.0) * ship.lit.x) * arc * in_beat(ship.lit.z, l.beat);
}

struct Lit {
    @builtin(position) clip: vec4<f32>,
    @location(0) on: vec2<f32>,
    @location(1) @interpolate(flat) light: vec3<f32>,
};

@vertex
fn vs_lamp(@builtin(vertex_index) i: u32, l: Lamp) -> Lit {
    var corners = array<vec2<f32>, 6>(vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, -1.0), vec2<f32>(1.0, 1.0), vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, 1.0), vec2<f32>(-1.0, 1.0));
    let q = corners[i] * 3.0;
    let world = (ship.now[u32(l.at.w)] * vec4<f32>(l.at.xyz, 1.0)).xyz;
    let far = max(distance(world, camera.view_pos.xyz), 1.0);
    // A lamp far away is a point: its light is spread over a pixel and a bit. Near by it is as large as it is.
    let sigma = max(1.5 * ship.lit.w * far, 0.5 * l.light.w);
    var o: Lit;
    o.clip = taa_jitter(camera.view_proj * vec4<f32>(world + (ship.right.xyz * q.x + ship.up.xyz * q.y) * sigma, 1.0));
    // The wall it stands on does not cut its light in half: it counts as so much nearer.
    let nearer = camera.view_proj * vec4<f32>(mix(world, camera.view_pos.xyz, min(4.0 * sigma / far, 0.5)), 1.0);
    o.clip.z = nearer.z / nearer.w * o.clip.w;
    o.on = q;
    let to = camera.view_pos.xyz - world;
    let sends = lamp_sends(l, vec3<f32>(dot(ship.now[0][0].xyz, to), dot(ship.now[0][1].xyz, to), dot(ship.now[0][2].xyz, to)));
    o.light = l.light.rgb * sends / (TAU * sigma * sigma);
    if (sends <= 0.0) {
        // Nothing of it is seen from here: no picture.
        o.clip = vec4<f32>(0.0, 0.0, -1.0, 1.0);
    }
    return o;
}

@fragment
fn fs_lamp(l: Lit) -> FragOut {
    let there = exp(-0.5 * dot(l.on, l.on)) - 0.0111;
    if (there <= 0.0) {
        discard;
    }
    var o: FragOut;
    o.color = vec4<f32>(light_out(l.light * there * camera.exposure.x), 0.0);
    o.motion = vec4<f32>(0.0);
    o.near = vec2<u32>(0u);
    return o;
}
