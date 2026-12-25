// ── MARKS ON SURFACES ── (2026-12-23, src/renderer/surface_marks.rs, docs/design/surface-marks.md)
// Spills, scorches, prints and scuffs, worked out from their shape where they lie and laid on the surface
// before any light is added up, so a wet one shines and a print in snow has a shaded side.
//
// One storage buffer holds it all (group 0 binding 14):
//   [0]            how many marks, how many kinds (0 marks: none of the marks' rows are read), 1 when the
//                  sidewalks have stones and the row theirs start at (87-path-stones.wgsl), after all of the below
//   [1 .. 1025)    a table of 4,096 cells: a cell of 1 m, hashed, gives where its marks' numbers start and
//                  how many there are (start << 8 | count)
//   then           the kinds, 3 rows each, then the marks, 3 rows each, then the numbers, four to a row
// Marks and cells are in the render frame, made again every frame (renderer/surface_marks.rs says why).
@group(0) @binding(14) var<storage, read> surface_marks: array<vec4<u32>>;

const MARK_CELLS: u32 = 4096u;
const MARK_KIND_ROWS: u32 = 3u;
const MARK_ROWS: u32 = 3u;
const MARK_KINDS_AT: u32 = 1025u;

// What a surface wears and how it leans: `base` with the marks on it, how much of the snow there is trodden
// down (0 to 1), and the lean of what is pressed in (added to the normal).
struct Marked {
    on: Covered,
    trodden: f32,
    lean: vec3<f32>,
}

// The table's cell for a place (the same sum as `cell_of`, surface_marks.rs).
fn mark_cell(p: vec3<f32>) -> u32 {
    let c = bitcast<vec3<u32>>(vec3<i32>(floor(p)));
    return ((c.x * 73856093u) ^ (c.y * 19349663u) ^ (c.z * 83492791u)) & (MARK_CELLS - 1u);
}

fn mark_noise(p: vec2<f32>, seed: f32) -> f32 {
    let q = p + vec2<f32>(seed * 17.13, seed * 41.7);
    let i = floor(q);
    let f = fract(q);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash21(i), hash21(i + vec2<f32>(1.0, 0.0)), u.x), mix(hash21(i + vec2<f32>(0.0, 1.0)), hash21(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}

// How far inside an ellipse, metres (negative outside; exact on its axes, near enough elsewhere).
fn mark_ellipse(p: vec2<f32>, half: vec2<f32>) -> f32 {
    let k = length(p / half);
    return (1.0 - k) * min(half.x, half.y);
}

// How far inside a shape `p` is, metres. `p` is metres from the mark's middle, x across and y along;
// `half` its half width and length. For Scorch it is how thick the soot is there instead (0 to 1).
fn mark_shape(shape: u32, p: vec2<f32>, half: vec2<f32>, seed: f32) -> f32 {
    let small = min(half.x, half.y);
    switch (shape) {
        case 0u, 1u: {
            // A pool: a round whose edge wanders, in big bays and small.
            let q = p / half;
            let wander = (mark_noise(q * 1.7, seed) - 0.5) * 0.55 + (mark_noise(q * 5.0, seed + 3.0) - 0.5) * 0.16;
            var d = (0.72 - length(q) + wander) * small;
            if (shape == 1u) {
                // And its drops, thrown outward: one to a cell, smaller the farther they flew.
                let cells = q * 4.0;
                for (var k = 0u; k < 4u; k = k + 1u) {
                    let c = floor(cells - 0.5) + vec2<f32>(f32(k & 1u), f32(k >> 1u));
                    let r1 = hash21(c + seed * 7.0);
                    let at = c + 0.5 + (vec2<f32>(hash21(c + seed * 13.0), hash21(c + seed * 19.0)) - 0.5) * 0.7;
                    let far = length(at) / 4.0;
                    if (r1 > 0.35 + 0.5 * far && far < 1.0) {
                        d = max(d, (0.36 * (1.1 - far) * r1 - length(cells - at)) * small / 4.0);
                    }
                }
            }
            return d;
        }
        case 2u: {
            let q = p / half;
            let r = length(q);
            let turn = atan2(q.y, q.x);
            let streak = mark_noise(vec2<f32>(turn * 4.5, r * 1.5), seed) * 0.5 + mark_noise(q * 6.0, seed + 5.0) * 0.25;
            return clamp((1.0 - r) * 1.5 - streak * r * 1.6, 0.0, 1.0);
        }
        case 3u, 4u: {
            // A sole: the ball and toe, the heel, and a waist between; a bare foot has five toes instead of a tip.
            let y = p.y / half.y;
            let bow = 0.12 * half.x * (1.0 - y * y);
            let q = vec2<f32>(p.x - bow, p.y);
            let ball = mark_ellipse(q - vec2<f32>(0.0, 0.42 * half.y), vec2<f32>(half.x, 0.5 * half.y));
            let heel = mark_ellipse(q - vec2<f32>(0.0, -0.66 * half.y), vec2<f32>(0.74 * half.x, 0.34 * half.y));
            let waist = min(0.44 * half.x - abs(q.x - 0.12 * half.x), 0.62 * half.y - abs(q.y));
            var d = max(max(ball, heel), waist);
            if (shape == 3u) {
                // The tread: bars across it, and none under the waist.
                let bars = (abs(fract(p.y / 0.018 + 0.12 * abs(p.x) / 0.018) - 0.5) - 0.17) * 0.018;
                return min(d, max(bars, d - 0.006));
            }
            d = max(mark_ellipse(q - vec2<f32>(0.0, 0.32 * half.y), vec2<f32>(0.92 * half.x, 0.34 * half.y)), max(heel, waist));
            for (var k = 0u; k < 5u; k = k + 1u) {
                let t = f32(k) / 4.0;
                let toe = vec2<f32>(mix(-0.68, 0.74, t) * half.x, (0.86 - 0.24 * t * t) * half.y);
                d = max(d, mix(0.2, 0.12, t) * half.x - length(q - toe));
            }
            return d;
        }
        default: {
            // Streaks along y: lanes across, each its own strength, broken here and there, gone at the ends.
            let lane = mark_noise(vec2<f32>(p.x / 0.012, p.y / (half.y * 0.8)), seed);
            let ends = 1.0 - smoothstep(0.55, 1.0, abs(p.y) / half.y + 0.3 * mark_noise(vec2<f32>(p.x / 0.03, 0.0), seed + 9.0));
            let sides = half.x - abs(p.x);
            return min((lane - 0.42) * 0.02, sides) * ends - (1.0 - ends) * 0.01;
        }
    }
}

// `base` with the marks that lie here. `flat_n` is the mesh's own normal; `footprint` a pixel's width.
fn marks_on(p: vec3<f32>, flat_n: vec3<f32>, footprint: f32, base: Covered) -> Marked {
    var out = Marked(base, 0.0, vec3<f32>(0.0));
    let have = surface_marks[0];
    if (have.x == 0u) {
        return out;
    }
    let cell = mark_cell(p);
    let entry = surface_marks[1u + cell / 4u][cell % 4u];
    let count = entry & 255u;
    if (count == 0u) {
        return out;
    }
    let first = entry >> 8u;
    let marks_at = MARK_KINDS_AT + have.y * MARK_KIND_ROWS;
    let list_at = marks_at + have.x * MARK_ROWS;
    for (var i = first; i < first + count; i = i + 1u) {
        let at = marks_at + surface_marks[list_at + i / 4u][i % 4u] * MARK_ROWS;
        let m0 = bitcast<vec4<f32>>(surface_marks[at]);
        let m1 = bitcast<vec4<f32>>(surface_marks[at + 1u]);
        let m2 = surface_marks[at + 2u];
        let away = p - m0.xyz;
        // The mark's own frame: up is its y, along is its z.
        let q = vec4<f32>(-m1.xyz, m1.w);
        let l = away + 2.0 * cross(q.xyz, cross(q.xyz, away) + q.w * away);
        let half = vec2<f32>(m0.w, bitcast<f32>(m2.x));
        // It lies ON a thing: 6 cm above and below its plane, and not on a side of it that faces away.
        if (abs(l.x) > half.x || abs(l.z) > half.y || abs(l.y) > 0.06) {
            continue;
        }
        let up = flat_n + 2.0 * cross(q.xyz, cross(q.xyz, flat_n) + q.w * flat_n);
        let faces = smoothstep(0.35, 0.7, up.y);
        if (faces <= 0.0) {
            continue;
        }
        let kind = MARK_KINDS_AT + (m2.y & 255u) * MARK_KIND_ROWS;
        let shape = (m2.y >> 8u) & 255u;
        let left = (m2.y & 0x10000u) != 0u;
        let seed = f32(m2.y >> 17u) / 512.0;
        let strength = bitcast<f32>(m2.z) * faces;
        let k0 = bitcast<vec4<f32>>(surface_marks[kind]);
        let k1 = bitcast<vec4<f32>>(surface_marks[kind + 1u]);
        let k2 = bitcast<vec4<f32>>(surface_marks[kind + 2u]);
        let at2 = vec2<f32>(select(l.x, -l.x, left), l.z);
        let inside = mark_shape(shape, at2, half, seed);
        // An edge as soft as a pixel is wide, or 2 mm.
        let soft = max(footprint * 0.7, 0.002);
        var cover = inside;
        if (shape != 2u) {
            cover = smoothstep(-soft, soft, inside);
        }
        let a = cover * strength;
        if (a <= 0.003) {
            continue;
        }
        // k0 colour and how much it hides; k1 darkens, roughness, sheen, rim; k2 how deep, metres.
        var hides = k0.w;
        var ink = k0.rgb;
        if (k1.w > 0.0 && shape != 2u) {
            let edge = 1.0 - smoothstep(0.0, max(0.004, soft), abs(inside - 0.002));
            hides = min(hides + (1.0 - hides) * k1.w * edge, 1.0);
            ink = ink * (1.0 - 0.5 * k1.w * edge);
        }
        out.on.albedo = mix(out.on.albedo * (1.0 - k1.x * a), ink, hides * a);
        out.on.metallic = out.on.metallic * (1.0 - hides * a);
        out.on.roughness = mix(out.on.roughness, k1.y, k1.z * a);
        out.on.f0 = mix(out.on.f0, vec3<f32>(0.04), hides * a);
        out.on.shows = out.on.shows * (1.0 - hides * a);
        out.trodden = max(out.trodden, a * step(1.0e-5, k2.x));
        if (k2.x > 0.0 && footprint < 0.02) {
            // Pressed in: the wall of the print leans toward its middle, over 6 mm or a pixel.
            let e = max(0.003, footprint);
            let dx = smoothstep(-e, e, mark_shape(shape, at2 + vec2<f32>(e, 0.0), half, seed)) - smoothstep(-e, e, mark_shape(shape, at2 - vec2<f32>(e, 0.0), half, seed));
            let dy = smoothstep(-e, e, mark_shape(shape, at2 + vec2<f32>(0.0, e), half, seed)) - smoothstep(-e, e, mark_shape(shape, at2 - vec2<f32>(0.0, e), half, seed));
            let slope = clamp(vec2<f32>(select(dx, -dx, left), dy) * min(k2.x, 0.02) / (2.0 * e), vec2<f32>(-1.2), vec2<f32>(1.2)) * strength;
            let lean = vec3<f32>(slope.x, 0.0, slope.y);
            out.lean = out.lean + lean + 2.0 * cross(m1.xyz, cross(m1.xyz, lean) + m1.w * lean);
        }
    }
    return out;
}
