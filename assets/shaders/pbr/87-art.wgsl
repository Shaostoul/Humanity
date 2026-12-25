// ── PICTURES THAT LIE ON A SURFACE ── (2026-12-24, src/renderer/surface_art.rs, docs/design/surface-marks.md)
// What a hand drew with chalk: a mark (87-marks.wgsl) whose shape is a picture. The pictures are worked out once from
// recipes (crates/humanity-art) and lie at the end of the marks' own buffer, so they take no place among the textures:
//   [ART_AT ..]    a row to a picture: where its first dot is, how many dots wide and high it is, and how wide a dot
//                  is, metres (its bits). Dots are counted from ART_AT, four to a row
//   then           the dots, from each picture's lower left corner, row by row, and after them the same picture at half
//                  the size, ART_HALVED times. A dot: the square roots of red, green and blue, and how much of the
//                  surface the color covers on average, 8 bits each
const ART_AT: u32 = 16384u;
const ART_HALVED: u32 = 5u;

fn art_row(i: u32) -> vec4<u32> {
    return surface_marks[ART_AT + i];
}

// A dot, its color already weighed by how much it covers. Outside the picture there is none.
fn art_dot(first: u32, size: vec2<i32>, at: vec2<i32>) -> vec4<f32> {
    if (at.x < 0 || at.y < 0 || at.x >= size.x || at.y >= size.y) {
        return vec4<f32>(0.0);
    }
    let i = first + u32(at.y * size.x + at.x);
    var row = art_row(i / 4u);
    let d = row[i % 4u];
    let c = vec4<f32>(f32(d & 255u), f32((d >> 8u) & 255u), f32((d >> 16u) & 255u), f32(d >> 24u)) / 255.0;
    return vec4<f32>(c.rgb * c.rgb * c.a, c.a);
}

// Between the dots, `at` in dots from the lower left corner.
fn art_between(first: u32, size: vec2<i32>, at: vec2<f32>) -> vec4<f32> {
    let c = vec2<i32>(floor(at - 0.5));
    let t = fract(at - 0.5);
    let below = mix(art_dot(first, size, c), art_dot(first, size, c + vec2<i32>(1, 0)), t.x);
    let above = mix(art_dot(first, size, c + vec2<i32>(0, 1)), art_dot(first, size, c + vec2<i32>(1, 1)), t.x);
    return mix(below, above, t.y);
}

// Picture `nth` at `p`, metres from its lower left corner, over a spot `seen` metres wide: the color weighed by how much it
// covers, and how much that is.
fn art_at(nth: u32, p: vec2<f32>, seen: f32) -> vec4<f32> {
    let head = art_row(nth);
    if (head.y == 0u) {
        return vec4<f32>(0.0);
    }
    var first = head.x;
    var size = vec2<i32>(i32(head.y), i32(head.z));
    var dot_m = bitcast<f32>(head.w);
    var k = 0u;
    while (k < ART_HALVED && seen >= 2.0 * dot_m) {
        first = first + u32(size.x * size.y);
        size = (size + 1) / 2;
        dot_m = dot_m * 2.0;
        k = k + 1u;
    }
    let fine = art_between(first, size, p / dot_m);
    let more = clamp(seen / dot_m - 1.0, 0.0, 1.0);
    if (more <= 0.0 || k >= ART_HALVED) {
        return fine;
    }
    return mix(fine, art_between(first + u32(size.x * size.y), (size + 1) / 2, p / (2.0 * dot_m)), more);
}

// The same over a pixel, which reaches further one way than the other: up to four looks along its longer side.
// `dx` and `dy`: how far the next pixel to the right and the next one down are.
fn art_over(nth: u32, p: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> vec4<f32> {
    let far = max(length(dx), length(dy));
    let near = min(length(dx), length(dy));
    let long = select(dy, dx, length(dx) > length(dy));
    let looks = clamp(ceil(far / max(near, 1.0e-5)), 1.0, 4.0);
    var sum = vec4<f32>(0.0);
    for (var i = 0.0; i < looks; i = i + 1.0) {
        sum = sum + art_at(nth, p + long * ((i + 0.5) / looks - 0.5), max(near, far / looks));
    }
    return sum / looks;
}

// CHALK CATCHES ON THE HIGH GRAINS. Where it covers `cover` of the stone on average, all or nothing of it at `p` (metres),
// as much of it in all: a test compares. `seen` is how wide a pixel is; from far off the grains run together.
fn art_grain(cover: f32, p: vec2<f32>, seen: f32) -> f32 {
    let near = 1.0 - smoothstep(0.0008, 0.005, seen);
    if (near <= 0.0) {
        return cover;
    }
    let high = 0.5 + 0.38 * (value_noise(p * 70.0) - 0.5) + 0.45 * (value_noise(p * 190.0 + 31.0) - 0.5) + 0.30 * (value_noise(p * 560.0 + 67.0) - 0.5);
    let z = 2.0 * cover - 1.0;
    let from_here = 0.5 - z * (0.2 + 0.1 * z * z * z * z);
    return mix(cover, smoothstep(from_here - 0.12, from_here + 0.12, high) * smoothstep(0.0, 0.04, cover), near);
}
