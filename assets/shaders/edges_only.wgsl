// EDGES ONLY (2026-12-23, renderer/edges_only.rs; docs/design/renderer-roadmap.md section 3.5): smooths the
// stair-steps of one finished frame, with no memory of the frames before, so nothing can trail.
//
// A stair-step is a slanted edge that could only be drawn in whole pixels. Each step's length says how it slants, so
// the edge that was meant can be worked out again and every pixel beside it given the share it should have had
// (Reshetov 2009, "Morphological Antialiasing", HPG; Jimenez, Echevarria, Sousa, Gutierrez 2012, "SMAA: Enhanced
// Subpixel Morphological Antialiasing", Computer Graphics Forum 31(2), for the contrast test, the corners and the two
// ways blended). The shares are worked out here, exactly, rather than looked up in a picture.
//
// 1. cs_edges   which pixels differ from the one to their left (x) and the one above (y), as the eye sees them.
// 2. fs_smooth  at those pixels alone: the light mixed with the neighbour's by its share. Reads a copy of the picture.

@group(0) @binding(0) var scene: texture_2d<f32>;
@group(0) @binding(1) var edges_out: texture_storage_2d<rgba8unorm, write>;
@group(0) @binding(2) var edges: texture_2d<f32>;

// How different two pixels must look to be an edge, of 1 from black to white.
const STEP: f32 = 0.08;
// An edge beside one this many times as strong is that one's fringe, not a line of its own.
const OUTSHONE: f32 = 2.0;
// How far along an edge its ends are looked for, pixels: beyond it a line is so nearly level that no step shows.
const REACH: i32 = 48;

fn at(p: vec2<i32>) -> vec2<i32> {
    return clamp(p, vec2<i32>(0), vec2<i32>(textureDimensions(scene)) - 1);
}

// A pixel as it will look: through the tone curve, evenly spaced for the eye (the square root is near enough).
fn looks(p: vec2<i32>) -> vec3<f32> {
    return sqrt(tone_curve(textureLoad(scene, at(p), 0).rgb));
}

fn differ(a: vec3<f32>, b: vec3<f32>) -> f32 {
    let d = abs(a - b);
    return max(d.r, max(d.g, d.b));
}

@compute @workgroup_size(8, 8)
fn cs_edges(@builtin(global_invocation_id) id: vec3<u32>) {
    let p = vec2<i32>(id.xy);
    if (any(p >= vec2<i32>(textureDimensions(scene)))) { return; }
    let me = looks(p);
    let left = looks(p + vec2<i32>(-1, 0));
    let above = looks(p + vec2<i32>(0, -1));
    let d = vec2<f32>(differ(me, left), differ(me, above));
    var found = vec2<f32>(0.0);
    if (any(d >= vec2<f32>(STEP))) {
        // The strongest difference round here.
        var most = max(d.x, d.y);
        most = max(most, max(differ(me, looks(p + vec2<i32>(1, 0))), differ(me, looks(p + vec2<i32>(0, 1)))));
        most = max(most, max(differ(left, looks(p + vec2<i32>(-2, 0))), differ(above, looks(p + vec2<i32>(0, -2)))));
        found = select(vec2<f32>(0.0), vec2<f32>(1.0), (d >= vec2<f32>(STEP)) & (d * OUTSHONE >= vec2<f32>(most)));
    }
    textureStore(edges_out, p, vec4<f32>(found, 0.0, 0.0));
}

// Is there an edge on this pixel's near side: above it for a level line, to its left for an upright one?
fn edge(p: vec2<i32>, level: bool) -> bool {
    let e = textureLoad(edges, p, 0).xy;
    return select(e.x, e.y, level) > 0.5;
}

struct End {
    // How many more pixels the line runs this way.
    far: f32,
    // Where the step at its end goes: 1 to the far side (above, or left), -1 to the near one, 0 nowhere.
    way: f32,
    // The step goes on past one pixel: a corner, or a steep line that its upright edges answer for.
    long: bool,
};

// From pixel `p`, whose near side is the edge, along it one way.
fn end_of(p: vec2<i32>, dir: i32, level: bool) -> End {
    let along = select(vec2<i32>(0, 1), vec2<i32>(1, 0), level);
    let over = select(vec2<i32>(-1, 0), vec2<i32>(0, -1), level);
    // The picture's width only keeps the count from being known beforehand, or a compiler writes every turn out.
    let reach = min(REACH, i32(textureDimensions(edges).x));
    for (var i = 0; i < reach; i = i + 1) {
        // The pixel whose own near side across the line is where the line would end.
        let q = p + along * (i * dir + select(0, 1, dir > 0));
        let up = edge(q + over, !level);
        let down = edge(q, !level);
        if (up || down) {
            if (up && down) { return End(f32(i), 0.0, false); }
            let on = select(q - over, q + over * 2, up);
            return End(f32(i), select(-1.0, 1.0, up), edge(on, !level));
        }
        if (!edge(p + along * ((i + 1) * dir), level)) { return End(f32(i), 0.0, false); }
    }
    return End(f32(reach), 0.0, false);
}

// The area between the edge as drawn and the line that was meant, over the pixel `a` from one end and `b` from the
// other. That line leaves the end half a pixel up or down and meets the edge in the middle.
fn area(a: f32, b: f32) -> f32 {
    let long = a + b + 1.0;
    let from_end = max(0.5 - a / long, 0.0);
    let to_end = max(0.5 - (a + 1.0) / long, 0.0);
    return 0.5 * long * (from_end * from_end - to_end * to_end);
}

// For the edge on the near side of `p`: x = how much of `p`'s colour the pixel across the edge should have, y = how
// much of that one's `p` should.
fn shares(p: vec2<i32>, level: bool) -> vec2<f32> {
    if (!edge(p, level)) { return vec2<f32>(0.0); }
    let a = end_of(p, -1, level);
    let b = end_of(p, 1, level);
    // The near end makes the corner; at equal distances both do.
    var one = area(a.far, b.far);
    var two = area(b.far, a.far);
    // A real corner, a window's or a box's, stays one.
    if (a.long && a.far <= b.far) { one = 0.0; }
    if (b.long && b.far <= a.far) { two = 0.0; }
    return vec2<f32>(select(0.0, one, a.way > 0.5) + select(0.0, two, b.way > 0.5),
                     select(0.0, one, a.way < -0.5) + select(0.0, two, b.way < -0.5));
}

// Mixed as the screen will show it, or one spark would take the whole edge (Karis 2014).
fn squeezed(p: vec2<i32>) -> vec3<f32> {
    let c = textureLoad(scene, at(p), 0).rgb;
    return c / (1.0 + max(c.r, max(c.g, c.b)));
}

@vertex
fn vs_whole(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let at = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(at * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fs_smooth(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let p = vec2<i32>(frag.xy);
    let right = p + vec2<i32>(1, 0);
    let below = p + vec2<i32>(0, 1);
    let near = textureLoad(edges, p, 0).xy;
    if (max(near.x, near.y) + textureLoad(edges, right, 0).x + textureLoad(edges, below, 0).y < 0.5) { discard; }
    // How much of each neighbour this pixel should hold.
    let above_below = vec2<f32>(shares(p, true).y, shares(below, true).x);
    let left_right = vec2<f32>(shares(p, false).y, shares(right, false).x);
    // One way only, the stronger: a pixel at a step is beside a level edge and an upright one.
    let level = max(above_below.x, above_below.y) >= max(left_right.x, left_right.y);
    let w = select(left_right, above_below, level);
    if (w.x + w.y <= 0.0) { discard; }
    let one = select(p - vec2<i32>(1, 0), p - vec2<i32>(0, 1), level);
    let two = select(right, below, level);
    let c = squeezed(p) * (1.0 - w.x - w.y) + squeezed(one) * w.x + squeezed(two) * w.y;
    return vec4<f32>(light_out(c / max(1.0 - max(c.r, max(c.g, c.b)), 1.0e-4)), 1.0);
}
