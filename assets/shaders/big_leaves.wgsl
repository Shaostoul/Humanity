// THE BIG LEAVES (master plan 1.31 and 1.33 rung 4; src/renderer/big_leaves.rs): 39 leaves of colored solar film
// round the ship, and the keel each is held by.
//
// THE SHAPE is the ship crate's own (crates/humanity-ship/src/leaves_and_armor/flower.rs `Row`): for each crown a
// list of lines across a leaf, worked out anew as the leaves move. Here a corner is put on its line, turned to its
// leaf's place round the ship, and to where the ship is. So nothing is built when they move.
//
// TWO LOOKS (data/ship/outside_look.ron `wears`): bare clear film (leaf_film.wgsl), and a butterfly's wing over gold (leaf_wing.wgsl), which
// `fs_leaf` draws.
//
// THE FILM IS DRAWN BY RULE, from how far along and how far across a point is, so it is as sharp at 20 metres as at 20 kilometres: the
// look, tapes every 12 metres, panes of 3 metres held by four clips, and behind the inner part's colors strips of
// solar cells. A line narrower than a pixel is as faint as its share of it.
//
// TAKEN, NOT COPIED: `CameraUniforms`, `taa_jitter`, `taa_motion`, `taa_hash_threshold`, `FragOut`, `sun_shown` and
// `light_out` are the megashader's own text, put before this file when it is built (big_leaves.rs `source`), and so is the shade of
// the ship's outside (pbr/09-ship-shade.wgsl).
//
// THE STAR'S VIEW over the ship is drawn by this file too, with leaves_shade.wgsl behind it and the star in the eye's place
// (big_leaves.rs `from_the_star`): what a leaf lets through is the same there and here.

@group(0) @binding(0) var<uniform> camera: CameraUniforms;

const PI: f32 = 3.14159265;
// LOCKSTEP with big_leaves.rs: the lines across a leaf, and how many crowns there is room for.
const PIECES: u32 = 64u;
const LINES: u32 = 65u;
const CROWNS: u32 = 3u;
// The lines of a sleeve, after all those of the leaves.
const SLEEVE: u32 = 5u;
// The pieces across a leaf, half on each side of its keel.
const ACROSS: u32 = 24u;

struct Line {
    // Aft and out, metres, and the sine and cosine of how it leans: now, and in the last picture.
    now: vec4<f32>,
    before: vec4<f32>,
    // Half as wide as the leaf is now, how high its edge curls, how far along the whole leaf this is, and how much of it carries
    // cells.
    size: vec4<f32>,
    // The first two in the last picture; half as wide as the leaf is with its film unfolded.
    film: vec4<f32>,
    // The keel: how deep, half as wide, how many of its bays lie before this line.
    keel: vec4<f32>,
};

struct Crown {
    // Its clear colors at the shaft, in the middle and toward the edge, and that of its lights. In w: how far along the leaf the number's
    // window is, and how large, metres; how much more of the edge's color the tip has than the foot (under 0: less).
    colors: array<vec4<f32>, 4>,
    // The light of its glowing lines, for one of brightness 1; w = how long a leaf is.
    glows: vec4<f32>,
    // How long its keels are now, with what is still in the sleeves; how tall its numbers are; how far from the foot its blade begins, and
    // how far the bare film's solar cells go.
    out: vec4<f32>,
};

struct Leaves {
    // From the ship's plan to here, now and in the last picture.
    now: mat4x4<f32>,
    before: mat4x4<f32>,
    // How much of the star's light comes through film and through cells; how much of the star is seen from here (0 in a
    // planet's shadow); how bright the glow is there.
    lets: vec4<f32>,
    // The waves of the glow: seconds from one to the next, metres from one to the next, the least, the clock.
    waves: vec4<f32>,
    // The panes: how large, how far apart the strong tapes; a strip of cells, and how near a hinge nothing glows.
    film: vec4<f32>,
    // How thick the keel's tubes are; how much of the glow the backs have now; how far the leaves' feet
    // stand from the ship's middle line.
    parts: vec4<f32>,
    // The numbers' color.
    number: vec4<f32>,
    // How much of what comes through a leaf goes straight on, 0 to 1: that much falls on the ship behind it. And how much of it
    // keeps the star's own color.
    through: vec4<f32>,
    // The wing (leaf_wing.wgsl), metres. 0: gold, and the setting: 0 Simplified, 1 Detailed, 2 Full. 1: how far apart the panes' long
    // sides are for each length of the leaf from where they fan out; how long a pane is; how far behind the foot, in lengths of the
    // blade, they fan out; how wide a wire is. 2: at what share of the way to the edge the dark margin begins; from one light in it to the
    // next, and its radius; from one groove of the ground to the next. 3: how steep the grooves are; how far a pane's ground leans; how
    // much clear color lies over it at least, and how much more in a pane's middle. 4, near by: how large a scale is, from one of its
    // ridges to the next, from one rivet to the next, and its radius. 5: from one engraved line of the gold to the next; how much light
    // the gold has from the ship's side, as a share of the star's; how much the scales' color turns as one moves; and which look the
    // leaves have: 0 this one, 1 the bare film, 2 a painted look.
    wing: array<vec4<f32>, 6>,
    // The bare film (leaf_film.wgsl). 0: what one layer lets through, and how much its faces mirror. 1: the same of its cells, and how much
    // it throws to the sides. 2: what the film throws back, and from one rib to the next. 3: the cells the same, and how wide a rib's tape
    // is. 4 and 5: the tints of their mirrors, how wide the hem is, a rib's radius. 6: carbon. 7: three sizes of folds, and how many times
    // as long they are. 8: how steep each is, and how far the film stands out between two ribs. 9: from one hair line of the cells to the
    // next, and half its width. 10: aluminum.
    bare: array<vec4<f32>, 11>,
    crowns: array<Crown, 3>,
    lines: array<Line, 210>,
};
@group(1) @binding(0) var<uniform> leaves: Leaves;
// The leaf nearest to the star at each place of the star's view: what it lets through, and how far along the light it is
// (`ship_metric` in ship_view.wgsl).
@group(1) @binding(1) var nearest_leaf: texture_2d<f32>;
// The look the petals are painted in (ship_paint.wgsl).
@group(1) @binding(2) var<uniform> paint: ShipPaint;

struct Leaf {
    // The sine and cosine of its place round the ship, its crown, its number less one.
    @location(0) place: vec4<f32>,
    // Of so many lines one is drawn, so many pieces across are one.
    @location(1) coarse: vec4<f32>,
};

struct Seen {
    @builtin(position) clip: vec4<f32>,
    // This place, seen from the eye.
    @location(0) at: vec3<f32>,
    // The way out of the skin on the bow's side.
    @location(1) out: vec3<f32>,
    // Metres along the leaf, metres across it from its keel (minus to one side), half its width there, the share of
    // cells. On the keel: bays along, metres across the face, the face's width, the face.
    @location(2) on: vec4<f32>,
    @location(3) now: vec3<f32>,
    @location(4) before: vec3<f32>,
    @location(5) @interpolate(flat) which: vec2<u32>,
    // How many layers of film lie on each other while it is folded; 1 when it is spread.
    @location(6) layers: f32,
    // For the paint: whole metres across and along the leaf, the same for all of a triangle; the rest of them; and the sine and cosine of
    // its place round the ship.
    @location(7) @interpolate(flat) base: vec2<i32>,
    @location(8) off: vec2<f32>,
    @location(9) @interpolate(flat) turn: vec2<f32>,
};

// A place of a leaf, `across` from -1 to 1: aft, out, and to the side. LOCKSTEP: flower.rs `Row::place`.
fn leaf_place(line: vec4<f32>, size: vec4<f32>, across: f32) -> vec3<f32> {
    let a = abs(across);
    let lift = size.y * (0.75 * pow(max(a, 1.0e-6), 1.35) + 0.25 * a * a);
    return vec3<f32>(line.x - line.w * lift, line.y + line.z * lift, size.x * across);
}

// Aft, out and to the side, at a leaf's place round the ship, in the plan's metres.
fn round_the_ship(p: vec3<f32>, sc: vec2<f32>) -> vec3<f32> {
    return vec3<f32>(p.x, p.y * sc.y - p.z * sc.x, p.y * sc.x + p.z * sc.y);
}

fn seen_at(plan: vec3<f32>, plan_before: vec3<f32>) -> Seen {
    var s: Seen;
    let world = leaves.now * vec4<f32>(plan, 1.0);
    let clip = camera.view_proj * world;
    s.clip = taa_jitter(clip);
    s.at = world.xyz - camera.view_pos.xyz;
    s.now = clip.xyw;
    s.before = (camera.prev_view_proj * (leaves.before * vec4<f32>(plan_before, 1.0))).xyw;
    return s;
}

// The corner `i` of a net of squares, two triangles each: which line, and which place across.
fn corner_of(i: u32, wide: u32) -> vec2<u32> {
    var corners = array<vec2<u32>, 6>(vec2<u32>(0u, 0u), vec2<u32>(1u, 0u), vec2<u32>(1u, 1u), vec2<u32>(0u, 0u), vec2<u32>(1u, 1u), vec2<u32>(0u, 1u));
    let square = i / 6u;
    return vec2<u32>(square / wide, square % wide) + corners[i % 6u];
}

@vertex
fn vs_leaf(@builtin(vertex_index) i: u32, leaf: Leaf) -> Seen {
    let step = u32(leaf.coarse.x);
    let crown = u32(leaf.place.z);
    let c = corner_of(i, ACROSS / step) * step;
    let first = crown * LINES;
    let line = leaves.lines[first + c.x];
    let across = f32(c.y) / f32(ACROSS) * 2.0 - 1.0;
    var s = seen_at(round_the_ship(leaf_place(line.now, line.size, across), leaf.place.xy), round_the_ship(leaf_place(line.before, line.film, across), leaf.place.xy));
    // The way out, from the places beside this one.
    let up = leaves.lines[first + min(c.x + 1u, PIECES)];
    let down = leaves.lines[first + max(c.x, 1u) - 1u];
    let e = 1.0 / f32(ACROSS);
    let along = leaf_place(up.now, up.size, across) - leaf_place(down.now, down.size, across);
    let aside = leaf_place(line.now, line.size, min(across + e, 1.0)) - leaf_place(line.now, line.size, max(across - e, -1.0));
    s.out = (leaves.now * vec4<f32>(round_the_ship(cross(aside, along), leaf.place.xy), 0.0)).xyz;
    s.on = vec4<f32>(line.size.z, across * line.film.z, line.film.z, line.size.w);
    s.which = vec2<u32>(crown, u32(leaf.place.w));
    s.layers = line.film.z / max(line.size.x, 0.01);
    let first_corner = vec2<u32>(i / 6u / (ACROSS / step), i / 6u % (ACROSS / step)) * step;
    let first_line = leaves.lines[first + first_corner.x];
    let whole = round(vec2<f32>((f32(first_corner.y) / f32(ACROSS) * 2.0 - 1.0) * first_line.film.z, first_line.size.z));
    s.base = vec2<i32>(whole);
    s.off = s.on.yx - whole;
    s.turn = leaf.place.xy;
    return s;
}

// The keel stands on the leaf's back, the star's side: a truss of four tubes with struts between, drawn as the four
// sides of a box with holes.
@vertex
fn vs_keel(@builtin(vertex_index) i: u32, leaf: Leaf) -> Seen {
    return box_side(i, leaf, leaves.lines[u32(leaf.place.z) * LINES + corner_of(i, 4u).x], 0.5);
}

// The sleeve it slides out of, a closed box round its foot, open at its end.
@vertex
fn vs_sleeve(@builtin(vertex_index) i: u32, leaf: Leaf) -> Seen {
    return box_side(i, leaf, leaves.lines[CROWNS * LINES + u32(leaf.place.z) * SLEEVE + corner_of(i, 4u).x], 4.0);
}

// A corner of a box round the keel's line, its near side `behind` metres behind the film.
fn box_side(i: u32, leaf: Leaf, line: Line, behind: f32) -> Seen {
    let crown = u32(leaf.place.z);
    let c = corner_of(i, 4u);
    // Round the box: on the film to the one side, on the star's side, and back. A side's own two corners.
    let side = (i / 6u) % 4u;
    let corner = side + (c.y - (i / 6u) % 4u);
    var ring = array<vec2<f32>, 5>(vec2<f32>(-1.0, 0.0), vec2<f32>(1.0, 0.0), vec2<f32>(1.0, 1.0), vec2<f32>(-1.0, 1.0), vec2<f32>(-1.0, 0.0));
    var outs = array<vec2<f32>, 4>(vec2<f32>(0.0, -1.0), vec2<f32>(1.0, 0.0), vec2<f32>(0.0, 1.0), vec2<f32>(-1.0, 0.0));
    let q = ring[corner];
    // A little behind the film, so that the two never fight for a pixel.
    let deep = behind + q.y * line.keel.x;
    let to_star = vec2<f32>(line.now.w, -line.now.z);
    let to_star_before = vec2<f32>(line.before.w, -line.before.z);
    let at = vec3<f32>(line.now.xy + to_star * deep, q.x * line.keel.y);
    let at_before = vec3<f32>(line.before.xy + to_star_before * deep, q.x * line.keel.y);
    var s = seen_at(round_the_ship(at, leaf.place.xy), round_the_ship(at_before, leaf.place.xy));
    let o = outs[side];
    s.out = (leaves.now * vec4<f32>(round_the_ship(vec3<f32>(to_star * o.y, o.x), leaf.place.xy), 0.0)).xyz;
    let wide = select(line.keel.x, 2.0 * line.keel.y, side % 2u == 0u);
    s.on = vec4<f32>(line.keel.z, f32(corner - side) * wide, wide, line.size.z);
    s.which = vec2<u32>(crown, side);
    s.layers = 1.0;
    return s;
}

// ---- What a point of the film looks like ----

// How much of a pixel `foot` wide a line covers whose middle is `q` away and which is `half` to each side.
fn covers(q: f32, half: f32, foot: f32) -> f32 {
    let f = max(foot, 1.0e-4);
    return clamp((half + 0.5 * f - q) / f, 0.0, 1.0) * min(1.0, 2.0 * half / f);
}

// How far `x` is from the nearest of the marks that stand every `every`.
fn from_mark(x: f32, every: f32) -> f32 {
    return abs(fract(x / every + 0.5) - 0.5) * every;
}

// A number from 0 to 1 for each three whole ones (PCG, Jarzynski and Olano 2020).
fn any_of(a: i32, b: i32, c: i32) -> vec3<f32> {
    var v = vec3<u32>(bitcast<u32>(a), bitcast<u32>(b), bitcast<u32>(c)) * 1664525u + 1013904223u;
    v.x += v.y * v.z;
    v.y += v.z * v.x;
    v.z += v.x * v.y;
    v = v ^ (v >> vec3<u32>(16u));
    v.x += v.y * v.z;
    v.y += v.z * v.x;
    v.z += v.x * v.y;
    return vec3<f32>(v >> vec3<u32>(8u)) / 16777216.0;
}

// One stroke of a digit: how far `p` is from the line between two places.
fn stroke(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let d = b - a;
    return length(p - a - d * clamp(dot(p - a, d) / dot(d, d), 0.0, 1.0));
}

// How far `p` is from digit `n`, which is 1 tall and stands with its middle at 0.
fn digit(p: vec2<f32>, n: u32) -> f32 {
    // The seven strokes: top, upper right, lower right, bottom, lower left, upper left, middle.
    var lit = array<u32, 10>(63u, 6u, 91u, 79u, 102u, 109u, 125u, 7u, 127u, 111u);
    var ends = array<vec4<f32>, 7>(
        vec4<f32>(-0.22, 0.42, 0.22, 0.42), vec4<f32>(0.25, 0.39, 0.25, 0.03), vec4<f32>(0.25, -0.03, 0.25, -0.39), vec4<f32>(-0.22, -0.42, 0.22, -0.42),
        vec4<f32>(-0.25, -0.03, -0.25, -0.39), vec4<f32>(-0.25, 0.39, -0.25, 0.03), vec4<f32>(-0.22, 0.0, 0.22, 0.0));
    var d = 9.0;
    for (var k = 0u; k < 7u; k++) {
        if (((lit[n] >> k) & 1u) == 1u) {
            d = min(d, stroke(p, ends[k].xy, ends[k].zw));
        }
    }
    return d;
}

// How much of the pixel a petal's or a hull's number covers (a leaf's is in leaf_wing.wgsl).
fn number_on(p: vec2<f32>, n: u32, tall: f32, foot: f32) -> f32 {
    let q = p / tall;
    if (abs(q.x) > 0.8 || abs(q.y) > 0.6) {
        return 0.0;
    }
    var d = 9.0;
    if (n < 10u) {
        d = digit(q, n);
    } else {
        d = min(digit(q + vec2<f32>(0.37, 0.0), n / 10u), digit(q - vec2<f32>(0.37, 0.0), n % 10u));
    }
    return covers(d * tall, 0.075 * tall, foot);
}

// The star outside every ring: which way, and its light. While the eye is in a ring its leading light is the ring's own.
// `seen`: how much of it is seen from the ship, 0 to 1.
fn star_light(seen: f32) -> vec3<f32> {
    let inside = camera.ring_light[0].w > 0.5;
    let light = select(vec4<f32>(camera.sun_color.rgb, camera.sun_direction.w), camera.ring_key[0], inside);
    return light.rgb * sun_shown(light.w) * seen;
}

fn drawn(light: vec3<f32>, s: Seen) -> FragOut {
    var o: FragOut;
    o.color = vec4<f32>(light_out(light * camera.exposure.x), 1.0);
    o.motion = vec4<f32>(taa_motion(s.now, s.before), 0.0, 1.0);
    o.near = vec2<u32>(0u);
    // The leaves give their own mirror light; the reflections pass has nothing to add.
    o.surf = vec2<u32>(0u);
    return o;
}

// How much of the star a place of a leaf gets past the ship and past the leaves before it. `out`: the way out of its skin, to
// either side. Of the leaves the nearest to the star counts: all of them together would hold the place's own leaf as well.
fn shade_on_leaf(p: vec3<f32>, out: vec3<f32>) -> vec3<f32> {
    let told = shadow_table[SHIP_SHADE_ROW];
    if (told.x < 0.5) {
        return vec3<f32>(1.0);
    }
    let star = camera.true_sun.xyz;
    let faces = dot(out, star);
    let solid = ship_shade_solid(p, select(-out, out, faces > 0.0));
    let row = u32(told.x + 0.5);
    let ndc = shadow_table[row].xy * p.x + shadow_table[row + 1u].xy * p.y + shadow_table[row + 2u].xy * p.z + shadow_table[row + 3u].xy;
    let size = vec2<i32>(textureDimensions(nearest_leaf));
    let t = vec2<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5) * vec2<f32>(size);
    let middle = vec2<i32>(floor(t));
    let f = fract(t);
    // Nine pixels, each on its own, by a curve without a corner (a quadratic B-spline), so that an edge shows no steps.
    var shares = array<vec2<f32>, 3>(0.5 * (1.0 - f) * (1.0 - f), 0.75 - (f - 0.5) * (f - 0.5), 0.5 * f * f);
    let along = told.w - dot(p, star);
    // How much farther along the light the leaf itself is, one pixel of that view to the side and one down: compared without it, a
    // slanted leaf's shade has teeth.
    let straight = select(-1.0, 1.0, faces > 0.0) * max(abs(faces), 0.06);
    let deep = shadow_table[row + 6u].w;
    let slant = 0.5 * deep / straight * deep / f32(size.x) * vec2<f32>(
        dot(out, vec3<f32>(shadow_table[row].x, shadow_table[row + 1u].x, shadow_table[row + 2u].x)),
        -dot(out, vec3<f32>(shadow_table[row].y, shadow_table[row + 1u].y, shadow_table[row + 2u].y)));
    let same = told.z + 0.25 * (abs(slant.x) + abs(slant.y));
    var film = vec3<f32>(0.0);
    for (var k = 0; k < 9; k = k + 1) {
        let o = vec2<i32>(k % 3, k / 3);
        let there = textureLoad(nearest_leaf, clamp(middle + o - vec2<i32>(1), vec2<i32>(0), size - vec2<i32>(1)), 0);
        let share = shares[o.x].x * shares[o.y].y;
        let behind = along + dot(slant, vec2<f32>(o) - vec2<f32>(0.5) - f) - there.a;
        film = film + share * mix(vec3<f32>(1.0), there.rgb, smoothstep(same, 2.0 * same, behind));
    }
    return film * solid;
}

// What the film is like at a place, whatever light falls on it.
struct Film {
    // How much of the light gets past the tapes, the seams, the keel and the stem; how much of the place has cells behind it.
    open: f32,
    cells: f32,
    // Which way across the leaf is, which way along it, and how many layers of film lie on each other.
    across: vec3<f32>,
    along: vec3<f32>,
    layers: f32,
    // How each pane leans in its frame.
    bulge: vec2<f32>,
    // The keel, and the stem at the leaf's foot; the band over the keel, which no window parts.
    keel: f32,
    stem: f32,
    band: f32,
    // How far along the slanted rows of panes this is, and how much of that a pixel spans; where in its pane, from its middle, -0.5 to
    // 0.5; the pane's own luck; the seams between panes, the clips at their corners and the strong tapes; how near by all this is seen.
    rise: f32,
    foot_rise: f32,
    in_pane: vec2<f32>,
    luck: vec3<f32>,
    seam: f32,
    clip: f32,
    tape: f32,
    near: f32,
    // How many metres one pixel spans, at most and across the leaf.
    foot: f32,
    foot_across: f32,
};

fn film_of(s: Seen) -> Film {
    let crown = s.which.x;
    let c = leaves.crowns[crown];
    let leaf = i32(s.which.y);
    let own = s.on.x;
    let half = max(s.on.z, 0.01);
    let d = abs(s.on.y);
    // How many metres of the leaf one pixel spans, each way.
    let foot_along = fwidth(own);
    let foot_across = fwidth(s.on.y);
    let foot = max(foot_along, foot_across);
    let rise = own - 0.95 * d + 0.00016 * d * d;
    let foot_rise = max(fwidth(rise), 1.0e-4);
    // Which way across the leaf is, for the folds; and how far a place is really from its keel and its edge while it is folded.
    let across = cross(dpdy(s.at), s.out) * dpdx(s.on.y) + cross(s.out, dpdx(s.at)) * dpdy(s.on.y);
    let lengthwise = cross(dpdy(s.at), s.out) * dpdx(own) + cross(s.out, dpdx(s.at)) * dpdy(own);
    let layers = max(s.layers, 1.0);
    let foot_real = foot_across / layers;

    // THE PANES, tapes between them, the clips at their corners. Some are newer and clearer, and here and there one is
    // missing until a machine sets the next.
    let pane_m = leaves.film.x;
    let near = 1.0 - smoothstep(0.6, 2.5, foot);
    var clear = 1.0;
    var bulge = vec2<f32>(0.0);
    var in_pane = vec2<f32>(0.0);
    var luck = vec3<f32>(0.5);
    var seam = 0.0;
    var clip = 0.0;
    if (near > 0.0) {
        let pane = vec2<i32>(floor(vec2<f32>(rise, s.on.y) / pane_m));
        luck = any_of(pane.x, pane.y, leaf + 97);
        // Seen from very near only: from farther off it would look like dirt.
        if (luck.x < 0.0004 && foot < 0.12) {
            discard;
        }
        in_pane = fract(vec2<f32>(rise, s.on.y) / pane_m) - 0.5;
        seam = max(covers((0.5 - abs(in_pane.x)) * pane_m, 0.012, foot_rise), covers((0.5 - abs(in_pane.y)) * pane_m, 0.012, foot_across));
        clip = covers(length(vec2<f32>(0.5) - abs(in_pane)) * pane_m, 0.07, foot);
        clear = mix(1.0, (0.93 + 0.14 * luck.y) * (1.0 - 0.8 * max(seam, clip)), near);
        // Light pushes it, so each pane stands out a little and leans in its frame by a hair.
        bulge = (in_pane * 0.05 + (luck.yz - 0.5) * 0.02) * near;
    }
    let tape = max(covers(from_mark(rise, leaves.film.y), 0.09, foot_rise), covers(from_mark(d, leaves.film.y), 0.09, foot_across));

    // THE CELLS, dark strips along the leaf with clear film between them; from afar only their share.
    let film_t = leaves.lets.x;
    let covered = 1.0 - leaves.lets.y / max(film_t, 1.0e-3);
    let strip = leaves.film.z;
    let strips = covers(from_mark(s.on.y, strip / covered), 0.5 * strip, foot_across);
    let cells = s.on.w * mix(covered, strips, 1.0 - smoothstep(0.02, 0.12, foot_across));

    // The keel stands behind its middle, but goes round the number's window in its golden ring; and at the foot it is all stem.
    let stem = 1.0 - smoothstep(60.0, 260.0, 2.0 * half);
    let behind = covers(d / layers, 16.0 + 20.0 * (1.0 - clamp(own / c.glows.w, 0.0, 1.0)), foot_real);
    let keel = select(behind, 0.0, length(vec2<f32>(s.on.y, (own - c.colors[0].w) * 0.86)) < 1.03 * c.colors[1].w);
    let open = (1.0 - 0.75 * tape) * (1.0 - 0.8 * keel) * clear * (1.0 - stem);
    return Film(open, cells, across, lengthwise, layers, bulge, keel, stem, behind, rise, foot_rise, in_pane, luck, seam, clip, tape, near, foot, foot_across);
}

// What clear color leaves of light that went through so much of it.
fn colored(color: vec3<f32>, depth: f32) -> vec3<f32> {
    return pow(max(color, vec3<f32>(0.004)), vec3<f32>(depth));
}

// Light that comes through a leaf goes through its color a little deeper than light that comes back; folded, through several layers.
fn through_wing(w: Wing, layers: f32) -> vec3<f32> {
    return colored(w.color, (0.62 + 1.15 * w.depth) * (0.5 + 0.5 * min(layers, 8.0))) * (1.0 - w.gold) * (1.0 - w.black);
}

// Metres across and along the leaf: to the right and up for its number, which stands along the leaf, its top toward the foot, and reads from
// left to right on both sides. Up, for everybody aboard a turning ring, is toward the ship's middle, and so toward the leaves' feet. (Until 2026-12-29 every number stood upright, as on the face of a clock. The operator, looking up at them
// from inside the ship: "The letters don't seem to be rotating with the petals".)
fn as_one_reads(s: Seen, bow_side: bool) -> array<vec2<f32>, 2> {
    return array<vec2<f32>, 2>(vec2<f32>(select(1.0, -1.0, bow_side), 0.0), vec2<f32>(0.0, -1.0));
}

// The planet beside the ship, as polished gold mirrors it from this height: a disc 17 degrees wide, white and blue where the star lights
// it. (Where it stands is the camera's row: it goes round the ship once a day.)
fn planet_in(way: vec3<f32>, rough: f32) -> vec3<f32> {
    if (camera.planet_light[0].w <= 0.0) {
        return vec3<f32>(0.0);
    }
    let down = camera.planet_light[0].xyz;
    let on = smoothstep(0.985 - 0.35 * rough, 0.992, dot(way, down));
    let day = clamp(0.5 + 0.5 * dot(-down, camera.true_sun.xyz) + 1.6 * dot(way - down, camera.true_sun.xyz), 0.0, 1.0);
    return vec3<f32>(0.30, 0.38, 0.52) * on * day;
}

@fragment
fn fs_leaf(s: Seen) -> FragOut {
    let c = leaves.crowns[s.which.x];
    let own = s.on.x;
    let f = film_of(s);
    let to_eye = -normalize(s.at);
    let out = normalize(s.out);
    let bow_side = dot(out, to_eye) > 0.0;
    let star = camera.true_sun.xyz;
    let reads = as_one_reads(s, bow_side);
    var w = wing_of(s, f, reads[0], reads[1]);

    // THREE FACES: the film's own, turned to the eye; its smooth top, rounded by what stands high on it; and the grooved ground under the
    // color.
    let flat_face = select(-out, out, bow_side);
    let px = dpdx(s.at);
    let py = dpdy(s.at);
    let toward_x = cross(py, flat_face);
    let area = dot(px, toward_x);
    var slope = (dpdx(w.high) * toward_x + dpdy(w.high) * cross(flat_face, px)) * sign(area) / max(abs(area), 1.0e-6);
    slope *= min(1.0, 1.4 / max(length(slope), 1.0e-4));
    let across = normalize(f.across + flat_face * 1.0e-6);
    let along = normalize(f.along + flat_face * 1.0e-6);
    let fine = across * w.fine.x + along * w.fine.y;
    // The smooth top mirrors the star so sharply that a scale of a few pixels would flicker: there it lies flat again.
    let steady = 1.0 - smoothstep(0.03, 0.10, f.foot / leaves.wing[4].x);
    var top = normalize(flat_face - slope + across * f.bulge.x + along * f.bulge.y - fine * steady);
    var ground = normalize(flat_face - 0.25 * slope - across * w.leans.x - along * w.leans.y - fine);
    // THE SHIMMER: a scale that leans toward the eye shows less of its color's depth and more of the brightest one, as the ridges on a
    // butterfly's scales do. It moves as the eye does.
    let turns = dot(w.fine, vec2<f32>(dot(to_eye, across) + 0.2, dot(to_eye, along) + 0.3)) * w.scale * leaves.wing[5].z;
    w.depth *= clamp(1.0 - 2.0 * turns, 0.4, 1.8);
    w.color = mix(w.color, c.colors[3].rgb, clamp(1.6 * turns, 0.0, 0.45));
    // Folded, it lies to and fro in lanes of a strong tape's width, each leaning against the next as far as the folding goes.
    let folded = 1.0 - 1.0 / f.layers;
    if (folded > 0.001) {
        let lean = select(-1.0, 1.0, fract(s.on.y / (2.0 * leaves.film.y)) < 0.5) * (1.0 - smoothstep(0.3, 1.0, f.foot_across / leaves.film.y));
        top = normalize(top * (1.0 - 0.8 * folded) + across * lean * folded);
        ground = top;
    }
    let light = star_light(leaves.lets.z) / PI * shade_on_leaf(s.at + camera.view_pos.xyz, out);
    // Which side the star lights is the film's own matter, however what lies on it leans.
    let straight = dot(flat_face, star);
    let sunny = smoothstep(-0.02, 0.02, straight);
    let halfway = normalize(star + to_eye);
    let lit = max(dot(top, star), 0.0) * sunny;
    let toward = max(dot(top, halfway), 0.0);

    // LIGHT ON THE COLOR goes in, comes back from the ground and is colored by its way. The grooves catch the star in thin lines; where
    // they are too fine to see, their light is one wide sheen. A pane that curves is lit from within on its far side. Where cells lie,
    // they are the ground and keep part of it.
    let ground_lit = max(dot(ground, star), 0.0) * sunny;
    let caught = max(dot(ground, halfway), 0.0);
    let sheen = 0.55 * pow(caught, 5.0) + mix(3.6 * pow(caught, 60.0), 0.75 * pow(caught, 9.0), w.rough);
    let under = (0.05 * sunny + 0.42 * ground_lit + sheen * sunny) * 1.55 * (1.0 - 0.30 * f.cells);
    let far_side = max(dot(top - flat_face, -star), 0.0);
    let grazing = pow(1.0 - max(dot(halfway, to_eye), 0.0), 5.0);
    let glint = (1.0 - w.still) * (1.0 - w.gold) * (1.0 - w.gold) * sunny * (pow(toward, 1500.0) * 9.0 * (1.0 + 6.0 * grazing) + 0.05 * pow(toward, 40.0));
    var seen = light * (colored(w.color, 0.52 + 1.35 * w.depth) * vec3<f32>(1.0, 0.90, 0.72) * under + colored(w.color, 0.62) * far_side * far_side * 2.0 * sunny) * f.open * w.dim;
    seen += light * glint * f.open;

    // LIGHT THROUGH IT: the film throws most of it a little to every side, some straight on, so a leaf before the star glows as a church
    // window does, brighter along one side of each groove.
    let ahead = max(dot(-to_eye, star), 0.0);
    let face = smoothstep(0.02, 0.4, abs(dot(flat_face, to_eye)));
    let shines = max(-straight, 0.0) * (0.55 + 1.6 * pow(ahead, 14.0) + 5.0 * pow(ahead, 190.0)) * (0.35 + 0.65 * face) * 1.6;
    let bends = clamp(1.0 + 0.7 * dot(w.leans, vec2<f32>(0.8, 0.6)), 0.4, 1.6);
    seen += light * through_wing(w, f.layers) * shines * bends * 1.5 * leaves.lets.x * (1.0 - f.cells) * f.open * w.dim;

    // THE BLACK behind the number, and THE GOLD: foil, so its mirror is a wide one and a narrow one, and the planet stands in it.
    seen = mix(seen, light * (vec3<f32>(0.006, 0.006, 0.010) * lit + 0.4 * glint), w.black);
    let gold = leaves.wing[0].rgb;
    // With the star behind it, it has the light of the ship's side: what the hull and the other leaves throw back, from the bow.
    let bow = normalize((leaves.now * vec4<f32>(-1.0, 0.0, 0.0, 0.0)).xyz);
    let from_ship = leaves.wing[5].y * (1.0 - 0.75 * sunny) * (0.35 + 0.65 * max(dot(top, bow), 0.0) + 1.6 * pow(max(dot(top, normalize(bow + to_eye)), 0.0), 24.0));
    let foil = gold * (lit * (0.26 + 1.15 * pow(toward, 5.0) + 7.0 * pow(toward, 260.0)) + from_ship) + gold * 2.2 * planet_in(reflect(-to_eye, top), 0.1);
    seen = mix(seen, light * foil * w.dim, w.gold);
    // THE NUMBER, on both sides.
    seen = mix(seen, light * leaves.number.rgb * 0.95 * (max(straight, 0.0) + shines), w.number);
    // The stem at its foot is bare steel.
    seen = mix(seen, light * vec3<f32>(0.55, 0.41, 0.22) * (lit + 0.12 * max(-straight, 0.0)), f.stem);

    // THE DARK SIDE GLOWS along the gold, in slow waves that run outward. The lights and the number are lit from within, the color
    // faintly.
    let shines_here = select(leaves.parts.y, 1.0, bow_side);
    if (shines_here > 0.0) {
        let v = leaves.waves;
        let beat = pow(0.5 + 0.5 * sin(6.2831853 * (own / v.y - v.w / v.x) + f32(s.which.y) * 2.4), 1.6);
        let lives = v.z + (1.0 - v.z) * beat;
        let bright = shines_here * leaves.lets.w * smoothstep(leaves.film.w, leaves.film.w + 500.0, own) * (1.0 - f.stem);
        let clear = (1.0 - w.gold) * (1.0 - w.black);
        seen += bright * (c.glows.rgb * lives * 0.9 * w.line * w.gold + colored(w.color, 0.6 + w.depth) * clear * (0.13 + 1.1 * w.light));
        seen += bright * leaves.number.rgb * (1.5 * w.number + 0.14 * w.shine * (1.0 - w.gold));
    }
    return drawn(seen, s);
}

// THE PAINT at a place of a leaf. `foot`: how many metres a pixel spans there.
fn paint_on_leaf(s: Seen, foot: f32) -> Coat {
    let c = leaves.crowns[s.which.x];
    let out = leaves.parts.z + s.on.x;
    // Pressed flat, the flower's middle is the ship's middle line.
    let whole = vec2<f32>(s.turn.y * out - s.turn.x * s.on.y, s.turn.x * out + s.turn.y * s.on.y);
    let round = atan2(whole.y, whole.x) / PAINT_TAU;
    return paint_at(PaintPlace(s.base, s.off, whole, out, round, clamp(s.on.x / c.glows.w, 0.0, 1.0), clamp(abs(s.on.y) / max(s.on.z, 0.01), 0.0, 1.0), foot));
}

// What of the star's light comes through a painted leaf: the ink colors it, and where the keel stands behind it less comes. Of the solar cells
// behind the ink only the share: strip by strip they drew even bands over the picture (seen in the game 2027-01-02).
fn through_paint(color: vec3<f32>, f: Film, on_cells: f32) -> vec3<f32> {
    let covered = on_cells * (1.0 - leaves.lets.y / max(leaves.lets.x, 1.0e-3));
    return colored(color, 0.8 * (0.5 + 0.5 * min(f.layers, 8.0))) * (1.0 - 0.55 * f.keel) * (1.0 - f.stem) * (1.0 - 0.35 * covered);
}

@fragment
fn fs_painted(s: Seen) -> FragOut {
    let c = leaves.crowns[s.which.x];
    let f = film_of(s);
    let foot = paint_foot(s.off);
    let coat = paint_on_leaf(s, foot);

    let to_eye = -normalize(s.at);
    let out = normalize(s.out);
    let bow_side = dot(out, to_eye) > 0.0;
    let face = select(-out, out, bow_side);
    let star = camera.true_sun.xyz;
    let side = (leaves.now * vec4<f32>(round_the_ship(vec3<f32>(0.0, 0.0, 1.0), s.turn), 0.0)).xyz;
    let across = normalize(side - out * dot(side, out));
    let along = cross(out, across);
    let light = star_light(leaves.lets.z) / PI * shade_on_leaf(s.at + camera.view_pos.xyz, out);
    var seen = light * paint_lit(coat, face, across, along, to_eye, star, planet_in(reflect(-to_eye, face), 0.2));

    // LIGHT THROUGH IT, as through a church window.
    let straight = dot(face, star);
    let ahead = max(dot(-to_eye, star), 0.0);
    let faces = smoothstep(0.02, 0.4, abs(dot(face, to_eye)));
    let shines = max(-straight, 0.0) * (0.55 + 1.6 * pow(ahead, 14.0) + 5.0 * pow(ahead, 190.0)) * (0.35 + 0.65 * faces) * 1.6;
    seen += light * through_paint(coat.color, f, s.on.w) * shines * 1.5 * leaves.lets.x;
    // What the hull and the other leaves throw back, from the bow.
    let bow = normalize((leaves.now * vec4<f32>(-1.0, 0.0, 0.0, 0.0)).xyz);
    seen += light * coat.color * leaves.wing[5].y * (0.3 + 0.5 * max(dot(face, bow), 0.0));
    // ONLY THE FILM IS PAINTED, as on the hull only the plates are: the ribs, the hem and the keel that hold it stay black carbon, so a painted
    // petal keeps its veins. The tapes between two panes are printed over, and show a little.
    let frame = frame_of(s, f);
    let bare = 1.0 - (1.0 - frame.held) * (1.0 - 0.35 * frame.carbon);
    seen = mix(seen, light * leaves.bare[6].rgb * (0.4 * step(0.0, straight) + 2.2 * max(straight, 0.0)), bare);

    // ITS NUMBER: white, on black that is solid at the strokes and thins out into the paint.
    let reads = as_one_reads(s, bow_side);
    let tall = c.out.y * 0.5;
    let p = vec2<f32>(s.on.y, s.on.x - c.colors[0].w) / tall;
    var number = 0.0;
    if (dot(p, p) < 5.0) {
        let away = number_edge(vec2<f32>(dot(p, reads[0]), dot(p, reads[1])), s.which.y + 1u);
        seen = mix(seen, light * vec3<f32>(0.006, 0.006, 0.010), max(paint_within(away - 0.16, foot / tall), 0.8 * smoothstep(0.55, 0.16, away)));
        number = paint_within(away, foot / tall);
        seen = mix(seen, light * leaves.number.rgb * 0.95 * (max(straight, 0.0) + shines), number);
    }
    // The stem at its foot is bare steel.
    seen = mix(seen, light * vec3<f32>(0.55, 0.41, 0.22) * (max(straight, 0.0) + 0.12 * max(-straight, 0.0)), f.stem);

    // ON THE DARK SIDE the paint glows softly in its own colors, steadily.
    let shines_here = select(leaves.parts.y, 1.0, bow_side);
    if (shines_here > 0.0) {
        let bright = shines_here * leaves.lets.w * smoothstep(leaves.film.w, leaves.film.w + 500.0, s.on.x) * (1.0 - f.stem);
        seen += bright * (mix((0.22 * coat.color + coat.glow) * (1.0 - bare), 1.5 * leaves.number.rgb, number));
    }
    return drawn(seen, s);
}

@fragment
fn fs_keel(s: Seen) -> FragOut {
    // At the number's window the golden ring carries what the keel does.
    let number = leaves.crowns[s.which.x];
    let bare = leaves.wing[5].w > 0.5;
    if (!bare && abs(s.on.w - number.colors[0].w) * 0.86 < 1.035 * number.colors[1].w) {
        discard;
    }
    let wide = max(s.on.z, 0.5);
    let bays = s.on.x;
    // One bay is as long as the keel is deep.
    let bay_m = max(1.0 / max(fwidth(bays) / max(fwidth(s.on.w), 1.0e-6), 1.0e-6), 1.0);
    let tube = 0.5 * leaves.parts.x;
    let foot = max(fwidth(s.on.y), 1.0e-4);
    let foot_along = max(fwidth(bays) * bay_m, 1.0e-4);
    let y = s.on.y / wide;
    let b = fract(bays);
    // The two tubes at its edges, a strut across at each bay's end, and one from corner to corner.
    let chords = covers(min(s.on.y, wide - s.on.y), tube, foot);
    let across = covers(from_mark(bays, 1.0) * bay_m, 0.6 * tube, foot_along);
    let up = select(1.0 - b, b, i32(floor(bays)) % 2 == 0);
    let leans = wide / length(vec2<f32>(wide, bay_m));
    let slope = covers(abs(y - up) * bay_m * leans, 0.6 * tube, max(foot, foot_along));
    let share = 1.0 - (1.0 - chords) * (1.0 - across) * (1.0 - slope);
    if (share <= taa_hash_threshold(s.clip.xy)) {
        discard;
    }
    let to_eye = -normalize(s.at);
    let n = normalize(s.out);
    let star = camera.true_sun.xyz;
    // A round tube shows the star some of its skin whichever way its side of the truss looks.
    let falls = 0.35 + 0.65 * max(dot(select(-n, n, dot(n, to_eye) > 0.0), star), 0.0);
    return drawn(star_light(leaves.lets.z) / PI * shade_on_leaf(s.at + camera.view_pos.xyz, s.out) * falls * select(vec3<f32>(0.62, 0.60, 0.56), 2.0 * leaves.bare[6].rgb, bare), s);
}

@fragment
fn fs_sleeve(s: Seen) -> FragOut {
    // Bands of bronze and of bright steel, eight along it.
    let band = fract(0.5 * s.on.x);
    let foot = max(fwidth(0.5 * s.on.x), 1.0e-4);
    let bronze = mix(select(0.0, 1.0, band < 0.5), 0.5, smoothstep(0.3, 1.0, foot));
    let bare = leaves.wing[5].w > 0.5;
    let paint = mix(vec3<f32>(0.62, 0.60, 0.56), select(vec3<f32>(0.55, 0.41, 0.22), vec3<f32>(0.40, 0.40, 0.39), bare), bronze);
    let to_eye = -normalize(s.at);
    let n = normalize(s.out);
    let falls = max(dot(select(-n, n, dot(n, to_eye) > 0.0), camera.true_sun.xyz), 0.0);
    return drawn(star_light(leaves.lets.z) / PI * shade_on_leaf(s.at + camera.view_pos.xyz, s.out) * (0.04 + falls) * paint, s);
}
