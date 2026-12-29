// ── LEAVES AND PETALS THAT GLOW ── (2026-12-26, src/engine/leaf_lights.rs, docs/design/surface-marks.md "Plants that glow")
// The light sits where a leaf's outline and its veins are and fades inward by a pattern: smooth, wisps, cells, freckles, frost or
// ripples. Never one brightness over a leaf, and no lamp: a plant's own light is all of it.
//
// `leaf_look` (81-leaves.wgsl) says how far a place is from the outline and how thick the leaf is there (its veins). Which kinds of
// leaf glow, how and in which color comes from data/plants_visual.ron, `leaf_lights`, in a table behind the pictures of the marks'
// buffer (87-marks.wgsl): one row [how bright a nit is just now, how much is left from afar, how far
// round a town they glow, how much is left away from it]; then a number for each kind, four to a row, 0 for none;
// then three rows for each that glows. LOCKSTEP with renderer/surface_marks.rs `LEAF_LIGHTS_AT` and engine/leaf_lights.rs.
//
// All lengths here are in lengths of the leaf.
const LEAF_LIGHTS_AT: u32 = 540672u;
const LEAF_LIGHT_KINDS: u32 = 64u;
const LEAF_LIGHT_ROWS: u32 = 3u;

struct LeafLit {
    // The pattern: 0 smooth, 1 wisps, 2 cells, 3 freckles, 4 frost, 5 ripples.
    pattern: u32,
    // How far in the light reaches, how large the pattern is, and how wild, 0 to 1.
    depth: f32,
    size: f32,
    wild: f32,
    // Its share of light over the whole leaf, which it has from afar; and how strongly its veins shine beside its outline.
    mean: f32,
    veins: f32,
};
// A place on a leaf.
struct LeafPlace {
    // How far aside of its middle rib and how far up from its stalk.
    on: vec2<f32>,
    // How far to the outline, and which way that is (0, 0: not known).
    inside: f32,
    out: vec2<f32>,
    // How much of a rib it is, 0 to 1 (`leaf_rib`).
    rib: f32,
    // How much of the leaf a pixel is.
    px: f32,
    // The leaf's own number, 0 to 1, by which its pattern is shifted.
    own: f32,
    // How well the plant is, 0 to 1.
    health: f32,
};

// A leaf's own number, and how well its plant is, as its faces tell (terrain/plant_mesh.rs `LEAF_NUMBER`, `LEAF_ILL`).
fn leaf_number(packed: u32) -> f32 {
    return f32((packed >> 16u) & 7u) / 8.0;
}
fn leaf_health(packed: u32) -> f32 {
    return 1.0 - f32((packed >> 22u) & 3u) / 3.0;
}

// How bright it is so far in as a share of its depth, when nothing disturbs it: what all patterns have on average.
fn leaf_fade(q: f32) -> f32 {
    return pow(clamp(1.0 - q, 0.0, 1.0), 1.7);
}
// How bright each pattern would be beside that on average, and how much more the wilder it is: it is divided by this, so that a leaf
// keeps its light when its pattern melts (a test adds it up).
const LEAF_WISPS: vec2<f32> = vec2<f32>(1.02, -0.28);
const LEAF_CELLS: vec2<f32> = vec2<f32>(0.8, -0.135);
const LEAF_FRECKLES: vec2<f32> = vec2<f32>(0.644, -0.083);
const LEAF_FROST: vec2<f32> = vec2<f32>(0.802, -0.451);
const LEAF_RIPPLES: vec2<f32> = vec2<f32>(0.51, 0.0);

// The two nearest of the points strewn one to a square, and the nearest one's number: how far to each, how far to that point (from `p`).
struct LeafCell { near: f32, next: f32, at: vec2<f32>, number: f32 };
fn leaf_cell(p: vec2<f32>) -> LeafCell {
    let home = floor(p);
    var out = LeafCell(9.0, 9.0, vec2<f32>(0.0), 0.0);
    for (var k = 0; k < 9; k = k + 1) {
        let c = home + vec2<f32>(f32(k % 3 - 1), f32(k / 3 - 1));
        let i = vec2<i32>(c);
        let to = c + 0.12 + 0.76 * vec2<f32>(lattice_hash(i), lattice_hash(i + vec2<i32>(57, 113))) - p;
        let d = length(to);
        if (d < out.near) {
            out = LeafCell(d, out.near, to, lattice_hash(i + vec2<i32>(211, 17)));
        } else {
            out.next = min(out.next, d);
        }
    }
    return out;
}

// The pattern's light at a place, 0 to about 1, without the line along the outline and the veins.
fn leaf_pattern(l: LeafLit, at: LeafPlace) -> f32 {
    let q = at.inside / l.depth;
    let even = leaf_fade(q);
    // Before what it is made of is finer than a pixel or two, it has melted into its average: the wisps' soft clouds last.
    let finest = l.size * select(0.33, 0.7, l.pattern == 1u);
    let melt = smoothstep(0.35, 0.9, at.px / finest);
    if (l.pattern == 0u || melt >= 1.0 || q > 2.2) {
        return even;
    }
    let shift = vec2<f32>(at.own * 71.0, at.own * 37.0);
    let p = at.on / l.size + shift;
    let w = l.wild;
    var g = 0.0;
    var has = LEAF_WISPS;
    if (l.pattern == 1u) {
        // Wisps: how deep it goes is a cloud's, and dark threads run through it.
        let n = fbm(p);
        let thread = abs(2.0 * fbm(p * 0.8 + vec2<f32>(31.0, 5.0)) - 1.0);
        g = pow(clamp(1.0 - q - (n - 0.45) * 2.1 * w, 0.0, 1.0), 1.6) * (1.0 - w * 0.75 * clamp(thread * 3.4, 0.0, 1.0) * clamp(q * 2.2, 0.0, 1.0));
    } else if (l.pattern == 2u) {
        // Cells: each as bright as its middle is near the outline, with bright walls between.
        let c = leaf_cell(p);
        let middle = max(at.inside - dot(c.at * l.size, at.out), 0.0) / l.depth;
        let fill = pow(clamp(1.12 - middle - w * 0.5 * (c.number - 0.3), 0.0, 1.0), 1.4);
        let wall = clamp(1.0 - (c.next - c.near) * 5.5, 0.0, 1.0);
        g = fill * (0.12 + 0.55 * c.number * c.number) + wall * pow(clamp(1.25 - q, 0.0, 1.0), 1.2) * 0.95;
        has = LEAF_CELLS;
    } else if (l.pattern == 3u) {
        // Freckles: smaller and fewer the farther in.
        let c = leaf_cell(p * 1.25);
        let wide = 0.52 * pow(clamp(1.08 - q - w * 0.5 * (c.number - 0.4), 0.0, 1.0), 0.8);
        let soft = max(0.14, 1.6 * at.px / l.size);
        g = clamp((wide - c.near) / soft, 0.0, 1.0) * (0.55 + 0.45 * c.number) * clamp(1.5 - q, 0.0, 1.0) + 0.35 * pow(clamp(1.0 - q * 2.6, 0.0, 1.0), 2.0);
        has = LEAF_FRECKLES;
    } else if (l.pattern == 4u) {
        // Frost: needles that grow in from the outline, each as long as its own place there says.
        let from_there = (at.on + at.out * at.inside) / l.size + shift;
        let n = 0.62 * value_noise(from_there * 1.9) + 0.38 * value_noise(from_there * 4.7 + vec2<f32>(8.0, 3.0));
        let long = 0.18 + 1.25 * pow(n, 1.0 + 2.4 * w);
        g = pow(clamp(1.0 - q / long, 0.0, 1.0), 0.85) * (0.62 + 0.38 * value_noise(from_there * 7.0 + vec2<f32>(q * 1.3, q * 4.0)));
        has = LEAF_FROST;
    } else {
        // Ripples: rings that follow the outline inward, a little uneven.
        let n = fbm(p * 0.7);
        let ring = 0.5 + 0.5 * cos((at.inside / l.size + (n - 0.47) * w * 1.7) * 6.2831853);
        g = pow(clamp(1.0 - q, 0.0, 1.0), 1.1) * pow(ring, 1.8);
        has = LEAF_RIPPLES;
    }
    return mix(g / (has.x + has.y * w), even, melt);
}

// All of a leaf's light at a place: the pattern, a fine line along the outline, and the veins. In a sick plant it is dimmer and
// breaks up, and the veins go dark from the tip toward the stalk.
fn leaf_light(l: LeafLit, at: LeafPlace) -> f32 {
    // A leaf only a few pixels long has its average.
    let far = smoothstep(0.06, 0.25, at.px);
    let well = clamp(at.health, 0.0, 1.0);
    let dim = 0.15 + 0.85 * well * well;
    // As much of it as has not gone dark yet, close by (`broken`).
    let left = clamp(well * 1.9 - 0.44, 0.0, 1.0);
    if (far >= 1.0) {
        return l.mean * dim * left;
    }
    let line = exp(-pow(at.inside / max(0.012, 0.8 * at.px), 2.0));
    let vein = smoothstep(0.08, 0.7, at.rib) * l.veins * smoothstep(0.0, 0.3, well * 1.3 - at.on.y);
    let broken = smoothstep(well * 1.35 - 0.35, well * 1.35, value_noise(at.on * 9.0 + vec2<f32>(at.own * 53.0, 11.0)));
    let near = max(0.86 * leaf_pattern(l, at) + 0.5 * line, vein) * (1.0 - select(broken, 0.0, well >= 1.0));
    return mix(near, l.mean * left, far) * dim;
}

// A leaf's own color or its row's as light of one nit, as bright whatever its hue, and by `deepens` deeper toward the stalk: in a flower,
// its heart. `along`: 0 at the stalk, 1 at the tip.
fn leaf_hue(hue: vec3<f32>, along: f32, deepens: f32) -> vec3<f32> {
    let deep = mix(hue, hue * hue / max(max(hue.r, max(hue.g, hue.b)), 1.0e-3), deepens * (1.0 - clamp(along * 1.6, 0.0, 1.0)));
    let seen = max(dot(deep, vec3<f32>(0.2126, 0.7152, 0.0722)), 0.35 * max(deep.r, max(deep.g, deep.b)));
    return deep / max(seen, 1.0e-3);
}

// What is left of a leaf's light where a pixel is `px` of the leaf: all of it while its edge can be told from its middle, and only
// `share` once it is a few pixels long. With all of it a tree across the street stood there as one lit shape (2026-12-28).
fn leaf_afar(px: f32, share: f32) -> f32 {
    return mix(1.0, share, smoothstep(0.015, 0.12, px));
}

// How near the middle of a town a place is, 1 there, down to `away` far from any: the towns are the streets' (`path_lively`), how far
// it reaches is the leaves' own (`town_m`), since the streets' takes in every home. Where no ring is, nothing glows.
fn leaf_near_town(p: vec3<f32>) -> f32 {
    if (surface_marks[0].z == 0u) {
        return 0.0;
    }
    let top = surface_marks[0].w;
    let eye = path_row(top);
    let along = path_row(top + 1u);
    let down = path_row(top + 2u);
    let q = p - eye.xyz;
    let x = dot(q, cross(down.xyz, along.xyz));
    let y = dot(q, down.xyz) + eye.w;
    let a = dot(q, along.xyz);
    for (var i = 0u; i < u32(along.w); i = i + 1u) {
        let at = top + PATH_HEAD + PATH_RING * i;
        let ring = path_row(at);
        // A tree's crown and a roof's garden count as the ground under them.
        if (a < ring.x || a > ring.y || abs(ring.z - sqrt(x * x + y * y)) > 40.0) {
            continue;
        }
        let shines = path_row(at + 2u);
        let about = path_row(at + 3u);
        let own = path_row(LEAF_LIGHTS_AT);
        let round_m = ring.z * atan2(x, y) - about.x;
        let far = vec2<f32>(a - shines.x, round_m - floor(round_m / about.y + 0.5) * about.y) / max(own.z, 1.0);
        return mix(own.w, 1.0, exp(-dot(far, far)));
    }
    return 0.0;
}

// What a leaf or a petal sends out here. `spot` and `look` as `leaf_look` has them, `p` the place, `albedo` the leaf's own color
// there, `own` its number and `health` its plant's.
fn leaf_sends(spot: vec3<f32>, look: LeafLook, p: vec3<f32>, albedo: vec3<f32>, own: f32, health: f32) -> vec3<f32> {
    // (Every pixel asks for its steps, whether its leaf glows or not.)
    let sx = vec3<f32>(dpdx(spot.xy), dpdx(look.inside));
    let sy = vec3<f32>(dpdy(spot.xy), dpdy(look.inside));
    let bright = path_row(LEAF_LIGHTS_AT).x;
    if (!look.told || bright <= 0.0) {
        return vec3<f32>(0.0);
    }
    let kind = u32(round(spot.z)) - 1u;
    let nth = u32(bitcast<f32>(surface_marks[LEAF_LIGHTS_AT + 1u + kind / 4u][kind % 4u]));
    if (nth == 0u) {
        return vec3<f32>(0.0);
    }
    let row = LEAF_LIGHTS_AT + 1u + LEAF_LIGHT_KINDS + LEAF_LIGHT_ROWS * (nth - 1u);
    let color = path_row(row);
    let form = path_row(row + 1u);
    let more = path_row(row + 2u);
    // How wide its picture is beside how long.
    let wide = more.x;
    // Which way `inside` falls: toward the outline.
    let ax = vec2<f32>(sx.y * wide, sx.x);
    let ay = vec2<f32>(sy.y * wide, sy.x);
    let det = ax.x * ay.y - ax.y * ay.x;
    let falls = -vec2<f32>(sx.z * ay.y - sy.z * ax.y, sy.z * ax.x - sx.z * ay.x) * sign(det);
    let steep = length(falls);
    let out = select(vec2<f32>(0.0), falls / max(steep, 1.0e-12), steep > 1.0e-12);
    let px = sqrt(max(dot(ax, ax), dot(ay, ay)));
    let lit = LeafLit(u32(form.x), form.y, form.z, form.w, more.y, more.z);
    let g = leaf_light(lit, LeafPlace(vec2<f32>((spot.y - 0.5) * wide, spot.x), look.inside, out, leaf_rib(look.thick), px, own, health));
    return leaf_hue(select(color.rgb, albedo, color.r < 0.0), spot.x, more.w) * (color.w * bright * g * leaf_afar(px, path_row(LEAF_LIGHTS_AT).y) * leaf_near_town(p));
}
