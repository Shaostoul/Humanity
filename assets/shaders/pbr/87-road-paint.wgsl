// ── WHAT IS PAINTED ON THE STREETS ── (2026-12-24, src/engine/path_stones.rs, docs/design/surface-marks.md)
// Roads, their lines, crossings and reflectors, on every street of a ring: boxes across and along the street, whole or
// cut into bars and dashes. 87-path-stones.wgsl finds the street a spot is on and asks for each. No picture.
//
// The rows of one, after the sidewalks':
//   0  from and to across the street; from and to along it (below 0: back from its end)
//   1  bars: how far apart (0: one whole) and how wide; dashes: how far apart and how long
//   2  its color; how much it hides      3  how worn it is; its roughness; what it gives back; (0)
// What it gives back is what a reflector sends to a lamp right beside the eye, nits for each lux that falls on it;
// 80-fragment-shared.wgsl adds it for each lamp.
//
// Or of a strip of glowing grass, which is drawn as real tufts near the eye (src/engine/street_grass.rs) and past them
// shines from the ground as much as they do:
//   1  (0); how far off tufts are drawn; (0); how thick (1 is all)      2  how many rows back the plants are; (0); (0); (0)
//   3  (0); how many rows on the places start where it is paved (0: nowhere; three rows, two places in each, from and to along
//      the street); (0); how much glowing leaf stands on a square metre

// The share of a pixel `wide` metres wide at `x` that lies between two edges.
fn road_box(x: f32, from_m: f32, to_m: f32, wide: f32) -> f32 {
    return path_edge(x - from_m, wide) - path_edge(x - to_m, wide);
}

// How much of the pixel at `at` (across the street and along it, from its start) the paint of `row` covers.
fn road_part(row: u32, at: vec2<f32>, long: f32, wide: vec2<f32>) -> f32 {
    let lies = path_row(row);
    let first = lies.z + select(0.0, long, lies.z < 0.0);
    let last = lies.w + select(0.0, long, lies.w <= 0.0);
    var part = road_box(at.x, lies.x, lies.y, wide.x) * road_box(at.y, first, last, wide.y);
    if (part <= 0.0) {
        return 0.0;
    }
    let cut = path_row(row + 1u);
    if (cut.x > 0.0) {
        part = part * path_covers(at.x - lies.x - 0.5 * cut.x, 0.5 * cut.y, cut.x, wide.x);
    }
    if (cut.z > 0.0) {
        part = part * path_covers(at.y - first - 0.5 * cut.z, 0.5 * cut.w, cut.z, wide.y);
    }
    return part;
}

// `laid` with that paint on it, worn thin in patches as feet and wheels leave it. `seed` tells one street from the next.
// It is seen from `away` metres off, `steep` from straight above (1) to flat along the ground (0).
fn road_paint(row: u32, at: vec2<f32>, long: f32, wide: vec2<f32>, seed: f32, away: f32, steep: f32, laid: PathLaid) -> PathLaid {
    var out = laid;
    let part = road_part(row, at, long, wide);
    if (part <= 0.0) {
        return out;
    }
    let color = path_row(row + 2u);
    let how = path_row(row + 3u);
    if (how.w > 0.0) {
        let cut = path_row(row + 1u);
        let there = cut.w * road_tufts(away, cut.y);
        var grows = 1.0;
        for (var k = 0u; k < 3u && how.y > 0.0; k = k + 1u) {
            let paved = path_row(row + u32(how.y) + k);
            grows = grows - road_box(at.y, paved.x, paved.y, wide.y) - road_box(at.y, paved.z, paved.w, wide.y);
        }
        let plant = grass_plants(row - u32(color.x), at, seed, max(wide.x, wide.y));
        out.sends = out.sends + plant.rgb * (part * max(grows, 0.0) * (1.0 - there) * (1.0 - exp(-how.w * plant.w / max(steep, 0.05))) * grass_patches(at, seed, max(wide.x, wide.y)) * grass_tufts(at, seed, max(wide.x, wide.y)));
        return out;
    }
    let patches = mix(value_noise(vec2<f32>(at.x * 6.0 + 531.0 * seed, at.y * 1.7)), 0.5, smoothstep(0.08, 0.5, max(wide.x, wide.y)));
    let hides = color.w * part * (1.0 - how.x * smoothstep(0.3, 0.7, patches));
    out.on.albedo = mix(laid.on.albedo, color.rgb, hides);
    out.on.metallic = laid.on.metallic * (1.0 - hides);
    out.on.roughness = mix(laid.on.roughness, how.y, hides);
    out.on.f0 = mix(laid.on.f0, vec3<f32>(0.04), hides);
    out.gives_back = out.gives_back + how.z * part;
    return out;
}

// Which plant grows at `at` (across the street and along it, from its start): what its edges send, and how much more leaf it has than
// the file's numbers say. They stand in patches of some 2.4 m, one kind in each. `head`: the row that says how many there are; theirs
// come after it. The tufts ask `Grass::plant` in src/engine/path_stones.rs, which a test compares.
fn grass_plants(head: u32, at: vec2<f32>, seed: f32, wide: f32) -> vec4<f32> {
    let many = u32(path_row(head).y);
    let on = at.y / 2.4 + 0.9 * (value_noise(vec2<f32>(at.y * 0.9 + 211.0 * seed, at.x * 1.6 + 3.0)) - 0.5);
    let pick = min(u32(lattice_hash(vec2<i32>(i32(floor(on)), i32(seed * 4096.0) + 77)) * f32(many)), many - 1u);
    let own = path_row(head + 1u + pick);
    let alike = smoothstep(0.8, 2.4, wide);
    if (alike <= 0.0) {
        return own;
    }
    var total = vec4<f32>(0.0);
    for (var i = 0u; i < many; i = i + 1u) {
        total = total + path_row(head + 1u + i) / f32(many);
    }
    return mix(own, total, alike);
}

// The color a tuft glows in, as `GrassInstance::glowing` packs it: four bits each of the root of its red, green and blue.
fn grass_tint(code: f32) -> vec3<f32> {
    let c = u32(code);
    let root = vec3<f32>(f32(c >> 8u), f32((c >> 4u) & 15u), f32(c & 15u)) / 15.0;
    return root * root;
}

// How brightly the grass beside a street shines at `at` (across the street and along it, from its start), 0 to 1: in some patches
// strong, in others hardly at all. `seed` tells one street from the next. A pixel `wide` metres wide that takes in whole
// patches has their average. The tufts ask `Grass::patches` in src/engine/path_stones.rs, which a test compares.
fn grass_patches(at: vec2<f32>, seed: f32, wide: f32) -> f32 {
    if (wide >= 2.4) {
        return GRASS_PATCHES;
    }
    let large = value_noise(vec2<f32>(at.y * 0.55 + 311.0 * seed, at.x * 1.1 + 7.0));
    let small = value_noise(vec2<f32>(at.y * 2.3 + 97.0 * seed, at.x * 2.9 + 41.0));
    return mix(mix(0.08, 1.0, smoothstep(0.38, 0.72, 0.6 * large + 0.4 * small)), GRASS_PATCHES, smoothstep(0.6, 2.4, wide));
}
const GRASS_PATCHES: f32 = 0.4407;

// Tuft by tuft it is uneven too, while a pixel is finer than one: brighter and darker by turns, 1 on average.
fn grass_tufts(at: vec2<f32>, seed: f32, wide: f32) -> f32 {
    let fine = 1.0 - smoothstep(0.03, 0.1, wide);
    if (fine <= 0.0) {
        return 1.0;
    }
    let tuft = value_noise(vec2<f32>(at.y * 11.0 + 53.0 * seed, at.x * 11.0));
    let blade = value_noise(vec2<f32>(at.y * 47.0 + 29.0 * seed, at.x * 47.0));
    return max(1.0 + fine * (2.6 * (tuft - 0.5) + 1.4 * (blade - 0.5)), 0.0);
}

// How much of the brightest light a spot of a blade sends: `bright` is its tuft's, `on` what the vertex stage wrote there: how far
// from its rib it is (0) toward its two edges (-1 and 1), and how high up the tuft. `wide`: how much of the first a pixel takes in. A
// lawn's blades (engine/lawns.rs) have how far their patch has come or gone there instead, and never glow: else whole patches
// would light up as you walk.
fn grass_glow(lawn: bool, bright: f32, on: vec2<f32>, wide: f32) -> f32 {
    return select(max(bright, 0.0) * grass_lines(on.x, wide) * grass_rise(on.y), 0.0, lawn);
}

// Light along a blade's two edges, which fades toward the rib, and a thin line of it along the rib. Never the whole blade:
// between them it stays dark. Where it is thinner than a pixel or two it has the average.
fn grass_lines(across: f32, wide: f32) -> f32 {
    let off = min(abs(across), 1.0);
    let edge = smoothstep(0.5, 1.0, off);
    let rib = 0.6 * (1.0 - smoothstep(0.03, 0.2, off));
    return mix(max(edge * edge, rib), GRASS_LINES, smoothstep(0.5, 1.4, wide));
}
const GRASS_LINES: f32 = 0.2547;

// How much of a glowing tuft's light comes from this height of it: little from its foot, more and more toward the tips.
fn grass_rise(high: f32) -> f32 {
    let t = clamp((high - 0.05) / 0.85, 0.0, 1.0);
    return t * (0.35 + 0.65 * t);
}

// The share of the tufts that are drawn `away` metres off, when none are past `far_m`: `grass_ramp_at` in
// crates/humanity-terrain/src/grass_fields.rs, which a test compares.
fn road_tufts(away: f32, far_m: f32) -> f32 {
    let near = mix(1.0, 0.311111, clamp((away - 6.0) / 6.0, 0.0, 1.0));
    return select(near, 0.311111 * clamp((far_m - away) / max(far_m - 12.0, 0.01), 0.0, 1.0), away > 12.0);
}

// How much of that comes back to the eye from a lamp the way `light`: all of it for a lamp beside the eye, a third at
// one degree, next to nothing past five, so your own lamp lights them up and nobody else's does.
fn road_returns(light: vec3<f32>, view: vec3<f32>) -> f32 {
    let off = light - view;
    let wide = dot(off, off) / 0.00023;
    return 1.0 / ((1.0 + wide) * sqrt(1.0 + wide));
}
