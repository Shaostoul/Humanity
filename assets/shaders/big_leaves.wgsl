// THE BIG LEAVES (master plan 1.31 and 1.33 rung 4; src/renderer/big_leaves.rs): 39 leaves of colored solar film
// round the ship, and the keel each is held by.
//
// THE SHAPE is the ship crate's own (crates/humanity-ship/src/leaves_and_armor/flower.rs `Row`): for each crown a
// list of lines across a leaf, worked out anew as the leaves move. Here a corner is put on its line, turned to its
// leaf's place round the ship, and to where the ship is. So nothing is built when they move.
//
// THE GLASS IS DRAWN BY RULE, from how far along and how far across a point is, so it is as sharp at 20 metres as at
// 20 kilometres: fields of one color between dark lines, tapes every 12 metres, panes of 3 metres held by four clips,
// and on the inner part strips of solar cells. A line narrower than a pixel is as faint as its share of it.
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
// LOCKSTEP with flower.rs `ROWS_BUNCH`: the lines stand at this power of their share of the length.
const ROWS_BUNCH: f32 = 0.95;

struct Line {
    // Aft and out, metres, and the sine and cosine of how it leans: now, and in the last picture.
    now: vec4<f32>,
    before: vec4<f32>,
    // Half as wide as the leaf is now, how high its edge curls, how far along the whole leaf this is, and how much of it carries
    // cells.
    size: vec4<f32>,
    // The first two in the last picture; half as wide as the leaf is with its film unfolded.
    film: vec4<f32>,
    // The keel: how deep, half as wide, how many of its bays lie before this line; the share of the leaf's width at
    // which the drawing of the fields counts its columns.
    keel: vec4<f32>,
};

struct Crown {
    // Its glass, and in w how often each color comes, added up to 1.
    glass: array<vec4<f32>, 7>,
    // All of it as the eye mixes it from far away; w = how long a field is, metres.
    afar: vec4<f32>,
    // The light of its glowing lines, for one of brightness 1; w = how long a leaf is.
    glows: vec4<f32>,
    // How long its keels are now, with what is still in the sleeves; how tall its numbers are.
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
    // About how wide a field is; the keel's tubes; the stripes' width and the length of a pair.
    parts: vec4<f32>,
    // The stripes' two colors, and in w of the first how tall a number is and of the second how far along it stands.
    stripe_a: vec4<f32>,
    stripe_b: vec4<f32>,
    // The numbers' color, and which way round the ship is up for them, radians.
    number: vec4<f32>,
    // How much of what comes through a leaf goes straight on, 0 to 1: that much falls on the ship behind it. And how much of it
    // keeps the star's own color.
    through: vec4<f32>,
    // The wing (leaf_wing.wgsl). 0: how large its scales are, three sizes, and how far they lean, radians. 1: how thin the skin is
    // at least and at most, nanometres; how much it throws back; the setting, 0 to 2. 2: gold, and how far apart its veins are.
    // 3: a steering panel's width and length, and metres from one wave to the next. 4: where the pulses and the waves are, 0 to 1;
    // nothing; how far the black scales reach round the number, in its heights.
    wing: array<vec4<f32>, 5>,
    crowns: array<Crown, 3>,
    lines: array<Line, 210>,
};
@group(1) @binding(0) var<uniform> leaves: Leaves;
// The leaf nearest to the star at each place of the star's view: what it lets through, and how far along the light it is
// (`ship_metric` in ship_view.wgsl).
@group(1) @binding(1) var nearest_leaf: texture_2d<f32>;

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
    // The sine and cosine of the leaf's place round the ship.
    @location(7) @interpolate(flat) turned: vec2<f32>,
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
    s.turned = leaf.place.xy;
    s.layers = line.film.z / max(line.size.x, 0.01);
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

// Half as wide as the whole leaf is `along` metres from its foot, for the drawing of the fields.
fn half_wide(crown: u32, along: f32) -> f32 {
    let c = leaves.crowns[crown];
    let x = pow(clamp((along - c.glows.w) / c.out.x + 1.0, 0.0, 1.0), 1.0 / ROWS_BUNCH) * f32(PIECES);
    let i = min(u32(x), PIECES - 1u);
    return mix(leaves.lines[crown * LINES + i].keel.w, leaves.lines[crown * LINES + i + 1u].keel.w, x - f32(i));
}

// Where the line between two columns of fields stands, as a share of half the width: not quite even, as cut by hand.
fn column_line(j: i32, columns: i32, row: i32, side: i32, leaf: i32) -> f32 {
    if (j <= 0) {
        return 0.0;
    }
    if (j >= columns) {
        return 1.0;
    }
    return (f32(j) + 0.5 * (any_of(row, j + 7 * side, leaf).x - 0.5)) / f32(columns);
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
    // The color of its glass, and how much of the light gets past the lines, the tapes, the keel and the stem.
    glass: vec3<f32>,
    open: f32,
    stripes: vec3<f32>,
    cells: f32,
    // Which way across the leaf is, and how many layers of film lie on each other.
    across: vec3<f32>,
    layers: f32,
    // How each pane leans in its frame.
    bulge: vec2<f32>,
    // The dark lines between the fields, the keel, the striped edge, the stem at its foot.
    lead: f32,
    keel: f32,
    rim: f32,
    stem: f32,
    // How many metres one pixel spans, at most and across the leaf.
    foot: f32,
    foot_across: f32,
    // The field: how far into it this is, metres; its row; its own three numbers, and one of its row; the color after its own.
    into: f32,
    row: i32,
    luck: vec3<f32>,
    luck_row: f32,
    other: vec3<f32>,
};

fn film_of(s: Seen) -> Film {
    let crown = s.which.x;
    let c = leaves.crowns[crown];
    let leaf = i32(s.which.y);
    let own = s.on.x;
    let half = max(s.on.z, 0.01);
    let d = abs(s.on.y);
    let side = select(0, 1, s.on.y > 0.0);
    // How many metres of the leaf one pixel spans, each way.
    let foot_along = fwidth(own);
    let foot_across = fwidth(s.on.y);
    let foot = max(foot_along, foot_across);
    let rise = own - 0.95 * d + 0.00016 * d * d;
    let foot_rise = max(fwidth(rise), 1.0e-4);
    // Which way across the leaf is, for the folds; and how far a place is really from its keel and its edge while it is folded.
    let across = cross(dpdy(s.at), s.out) * dpdx(s.on.y) + cross(s.out, dpdx(s.at)) * dpdy(s.on.y);
    let layers = max(s.layers, 1.0);
    let foot_real = foot_across / layers;

    // THE FIELDS: rows that rise like a feather's from the keel, each parted into one to four columns.
    let field = c.afar.w;
    let row = i32(floor(rise / field));
    let into = rise - f32(row) * field;
    let columns = clamp(i32(round(half_wide(crown, (f32(row) + 0.5) * field) / leaves.parts.x)), 1, 4);
    let a = d / half;
    var col = 0;
    var lead = covers(min(into, field - into) * 0.72, 11.0, foot_rise * 0.72);
    for (var j = 1; j < columns; j++) {
        let at = column_line(j, columns, row, side, leaf);
        if (a > at) {
            col = j;
        }
        lead = max(lead, covers(abs(a - at) * half, 7.0, foot_across));
    }
    let own_luck = any_of(row + 31 * side, col, leaf);
    var glass = c.glass[6].rgb;
    var other = c.glass[5].rgb;
    for (var k = 5; k >= 0; k--) {
        if (own_luck.x < c.glass[k].w) {
            glass = c.glass[k].rgb;
            other = c.glass[(k + 1) % 5].rgb;
        }
    }
    // From where a field is no wider than a pixel or two, their mean.
    glass = mix(glass * (0.8 + 0.4 * own_luck.y), c.afar.rgb, smoothstep(0.35, 1.2, foot / leaves.parts.x));

    // THE PANES, tapes between them, the clips at their corners. Some are newer and clearer, and here and there one is
    // missing until a machine sets the next.
    let pane_m = leaves.film.x;
    let near = 1.0 - smoothstep(0.6, 2.5, foot);
    var clear = 1.0;
    var bulge = vec2<f32>(0.0);
    if (near > 0.0) {
        let pane = vec2<i32>(floor(vec2<f32>(rise, s.on.y) / pane_m));
        let luck = any_of(pane.x, pane.y, leaf + 97);
        if (luck.x < 0.0004 && foot < 1.5) {
            discard;
        }
        let in_pane = fract(vec2<f32>(rise, s.on.y) / pane_m) - 0.5;
        let seam = max(covers((0.5 - abs(in_pane.x)) * pane_m, 0.012, foot_rise), covers((0.5 - abs(in_pane.y)) * pane_m, 0.012, foot_across));
        let clip = covers(length(vec2<f32>(0.5) - abs(in_pane)) * pane_m, 0.07, foot);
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

    // ITS EDGE wears slanted stripes, for it moves. The keel stands behind its middle, and at the foot it is all stem.
    let rim = covers((half - d) / layers, leaves.parts.z, foot_real);
    let slant = fract((own + d) / leaves.parts.w);
    let stripes = mix(select(leaves.stripe_b.rgb, leaves.stripe_a.rgb, slant < 0.5), 0.5 * (leaves.stripe_a.rgb + leaves.stripe_b.rgb), smoothstep(0.2, 0.7, foot / leaves.parts.w));
    let stem = 1.0 - smoothstep(60.0, 260.0, 2.0 * half);
    let keel = covers(d / layers, 16.0 + 20.0 * (1.0 - clamp(own / c.glows.w, 0.0, 1.0)), foot_real);
    let open = (1.0 - 0.95 * lead) * (1.0 - 0.75 * tape) * (1.0 - 0.8 * keel) * clear * (1.0 - stem);
    return Film(glass, open, stripes, cells, across, layers, bulge, lead, keel, rim, stem, foot, foot_across, into, row, own_luck, any_of(row, side, leaf + 401).x, other);
}

// Through several layers the color is deeper and the light less.
fn deeper(f: Film) -> vec3<f32> {
    return pow(max(f.glass, vec3<f32>(0.02)), vec3<f32>(0.5 * (min(f.layers, 8.0) - 1.0)));
}

@fragment
fn fs_leaf(s: Seen) -> FragOut {
    let c = leaves.crowns[s.which.x];
    let leaf = i32(s.which.y);
    let own = s.on.x;
    let f = film_of(s);
    let open = f.open;
    let stripes = f.stripes;
    let cells = f.cells;
    let layers = f.layers;
    let bulge = f.bulge;
    let lead = f.lead;
    let keel = f.keel;
    let rim = f.rim;
    let stem = f.stem;
    let foot = f.foot;
    let foot_across = f.foot_across;

    // The number stands upright whichever way the leaf points, and reads from left to right on both sides.
    let to_eye = -normalize(s.at);
    let out = normalize(s.out);
    let bow_side = dot(out, to_eye) > 0.0;
    let up = vec2<f32>(sin(leaves.number.w), cos(leaves.number.w));
    let upward = vec2<f32>(up.x * s.turned.y - up.y * s.turned.x, up.y * s.turned.y + up.x * s.turned.x);
    let rightward = vec2<f32>(upward.y, -upward.x) * select(-1.0, 1.0, bow_side);
    let star = camera.true_sun.xyz;
    let w = wing_of(s, f, 0.5 * (abs(dot(out, star)) + abs(dot(out, to_eye))), rightward, upward);

    // WHICH SIDE of it the eye is on, and which the star.
    var n = select(-out, out, bow_side);
    let aside = normalize(cross(n, vec3<f32>(0.291, 0.732, 0.616)));
    let leans = bulge + w.lean;
    n = normalize(n + aside * leans.x + cross(n, aside) * leans.y);
    // Folded, it lies to and fro in lanes of a strong tape's width, each leaning against the next as far as the folding goes.
    let folded = 1.0 - 1.0 / layers;
    if (folded > 0.001) {
        let lean = select(-1.0, 1.0, fract(s.on.y / (2.0 * leaves.film.y)) < 0.5) * (1.0 - smoothstep(0.3, 1.0, foot_across / leaves.film.y));
        n = normalize(n * (1.0 - 0.8 * folded) + normalize(f.across + n * 1.0e-6) * lean * folded);
    }
    let light = star_light(leaves.lets.z) / PI * shade_on_leaf(s.at + camera.view_pos.xyz, out);
    let falls = dot(n, star);
    // The Sun is half a degree wide and the film no mirror: grazing light still finds it.
    let face = smoothstep(0.02, 0.4, abs(dot(n, to_eye)));

    // LIGHT THROUGH IT: the glass throws most of it a little to every side, some straight on, so a leaf before the star
    // glows as a church window does.
    let ahead = max(dot(-to_eye, star), 0.0);
    let lets = leaves.lets.x * (1.0 - cells);
    let shines = max(-falls, 0.0) * (0.55 + 1.6 * pow(ahead, 14.0) + 5.0 * pow(ahead, 190.0)) * (0.35 + 0.65 * face) * 1.6;
    let through = shines * lets * open;
    // LIGHT ON IT: the film's own color, darker where cells are, and the star in its skin.
    let halfway = normalize(star + to_eye);
    // Scales too small to see lean all the same, and make the star's spot in the skin wider and weaker.
    let sharp = 160.0 / (1.0 + 160.0 * w.rough);
    let toward = max(dot(n, halfway), 0.0);
    let mirrored = pow(toward, sharp) * (sharp + 2.0) / 162.0 * 6.0 * (0.04 + 0.96 * pow(1.0 - max(dot(halfway, to_eye), 0.0), 5.0));
    let sheen = w.skin * (0.10 + 1.5 * pow(toward, 9.0));
    let dark_cells = vec3<f32>(0.015, 0.02, 0.05);
    let skin = mix(0.34 * w.glass + 0.03, dark_cells, 0.85 * cells) * open + vec3<f32>(0.05) * (1.0 - open);
    let lit = max(falls, 0.0);
    var seen = light * (w.glass * (1.0 - w.skin) * deeper(f) * through + lit * (skin + (sheen + mirrored) * open));
    // THE PANELS IT STEERS WITH: milky ones shine white with a breath of the leaf's color, clear ones show the dark behind them.
    let milk = mix(vec3<f32>(0.92, 0.95, 1.0), c.afar.rgb, 0.22);
    seen = mix(seen, light * (w.milky * milk * (0.62 * shines + 0.60 * lit) + (1.0 - w.milky) * (vec3<f32>(0.02) * shines + lit * (0.02 + 4.0 * mirrored))), w.panel);
    // THE GOLD, and the small things.
    let gold = leaves.wing[2].rgb;
    seen = mix(seen, light * gold * (lit * (0.40 + 4.0 * pow(toward, 50.0)) + 0.05 * shines), w.gold);
    seen = mix(seen, light * w.thing_color * (lit + 0.12 * shines), w.thing);
    // THE NUMBER: film without color, so it is white with the star before it and behind it. Round it scales that let nothing through.
    seen = mix(seen, light * (vec3<f32>(0.012, 0.012, 0.016) * (lit + shines) + lit * 0.6 * mirrored), w.cloud);
    seen = mix(seen, light * leaves.number.rgb * (0.86 * lit + 0.92 * shines), w.number);
    seen = mix(seen, light * gold * (0.85 * lit + 0.60 * shines), w.line);
    // Its own paint: the stripes, the stem.
    let painted = light * (lit + 0.12 * max(-falls, 0.0));
    let steel = vec3<f32>(0.55, 0.41, 0.22);
    seen = mix(seen, painted * steel, stem);
    seen = mix(seen, painted * stripes, rim * (1.0 - stem));

    // THE DARK SIDE GLOWS along its lines and its keel, in slow waves that run outward; along the gold what its cells make runs in to
    // the ship. The stripes and the number are lit by it.
    if (bow_side) {
        let v = leaves.waves;
        let beat = pow(0.5 + 0.5 * sin(6.2831853 * (own / v.y - v.w / v.x) + f32(leaf) * 2.4), 1.6);
        let lives = v.z + (1.0 - v.z) * beat;
        let bright = leaves.lets.w * smoothstep(leaves.film.w, leaves.film.w + 500.0, own) * (1.0 - stem);
        let plain = (1.0 - rim) * (1.0 - w.number) * (1.0 - w.cloud);
        seen += c.glows.rgb * bright * (lives * max(max(lead, 0.8 * keel), 0.55 * w.gold) + 2.2 * w.pulse) * plain;
        seen += leaves.number.rgb * bright * (0.9 * w.number + 5.0 * w.lamp);
        seen += gold * bright * 1.6 * w.line;
        seen += stripes * bright * 0.25 * rim;
    }
    return drawn(seen, s);
}

@fragment
fn fs_keel(s: Seen) -> FragOut {
    let wide = max(s.on.z, 0.5);
    let bays = s.on.x;
    // One bay is as long as the keel is deep.
    let bay_m = max(1.0 / max(fwidth(bays) / max(fwidth(s.on.w), 1.0e-6), 1.0e-6), 1.0);
    let tube = 0.5 * leaves.parts.y;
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
    return drawn(star_light(leaves.lets.z) / PI * shade_on_leaf(s.at + camera.view_pos.xyz, s.out) * falls * vec3<f32>(0.62, 0.60, 0.56), s);
}

@fragment
fn fs_sleeve(s: Seen) -> FragOut {
    // Bands of bronze and of bright steel, eight along it.
    let band = fract(0.5 * s.on.x);
    let foot = max(fwidth(0.5 * s.on.x), 1.0e-4);
    let bronze = mix(select(0.0, 1.0, band < 0.5), 0.5, smoothstep(0.3, 1.0, foot));
    let paint = mix(vec3<f32>(0.62, 0.60, 0.56), vec3<f32>(0.55, 0.41, 0.22), bronze);
    let to_eye = -normalize(s.at);
    let n = normalize(s.out);
    let falls = max(dot(select(-n, n, dot(n, to_eye) > 0.0), camera.true_sun.xyz), 0.0);
    return drawn(star_light(leaves.lets.z) / PI * shade_on_leaf(s.at + camera.view_pos.xyz, s.out) * (0.04 + falls) * paint, s);
}
