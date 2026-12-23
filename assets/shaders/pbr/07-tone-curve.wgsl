// ── THE ONE TONE CURVE (2026-12-22, docs/design/hdr-scene-target.md increment 5) ──
//
// The scene target holds LIGHT: every scene shader writes linear radiance in the render's own
// units (white paper facing the noon Sun is about 0.8), and the present pass (present.wgsl) puts
// the finished frame through this curve once, before the dither and the write to the display. Until
// this increment eleven shaders each applied a copy of it to their own output, so every blend (haze
// over ground, cloud over sky, glass over a room) added colours already squeezed for the screen.
//
// SHARED TEXT: the megashader compiles this file as a part, and every other module that needs it
// (present, the cloud composite, the stars, lines, particles, god rays, anti-aliasing) is built
// from this file plus its own (renderer/tone_curve.rs `WGSL`). There is no second copy to keep in
// step; tests/tone_curve_lint.rs refuses one. The CPU twin is renderer/tone_curve.rs.
//
// THE RULE for a scene shader: write light through `light_out`. A colour chosen by how it looks ON
// SCREEN (a map's flat colour, a debug line, a label) goes through `tone_curve_inverse` first, so
// the present's curve lands it on the colour that was chosen.

// The curve: Narkowicz's fit of the ACES reference transform (2015, public domain). 0 stays 0, white
// paper in the noon Sun lands at 0.75, and everything from 7.24 up is display white.
fn tone_curve(x: vec3<f32>) -> vec3<f32> {
    return clamp(
        (x * (2.51 * x + vec3<f32>(0.03))) / (x * (2.43 * x + vec3<f32>(0.59)) + vec3<f32>(0.14)),
        vec3<f32>(0.0), vec3<f32>(1.0));
}

// The light that the curve shows as `y`: solves y = x (a x + b) / (x (c x + d) + e) for x >= 0.
// Display white has no single answer; it gives 7.1, the start of what the curve shows as white.
fn tone_curve_inverse(y_in: vec3<f32>) -> vec3<f32> {
    let y = clamp(y_in, vec3<f32>(0.0), vec3<f32>(0.9995));
    let qa = 2.43 * y - vec3<f32>(2.51);
    let qb = 0.59 * y - vec3<f32>(0.03);
    let qc = 0.14 * y;
    let disc = max(qb * qb - 4.0 * qa * qc, vec3<f32>(0.0));
    return max((-qb - sqrt(disc)) / (2.0 * qa), vec3<f32>(0.0));
}

// The light of an effect whose colour `shown` was chosen by how it looks on screen, and may be brighter than
// white (particle_sprites.wgsl, effect_surface.wgsl, effect_strip.wgsl; renderer/particle_pool.rs). Given what
// it paints over black, its colour times how much of it is there, it is right for one that hides what is
// behind it, for one that only adds to it, and for all between, soft edges included.
fn light_shown(shown: vec3<f32>) -> vec3<f32> {
    let peak = max(max(shown.r, shown.g), max(shown.b, 1.0));
    return light_out(tone_curve_inverse(shown / peak) * peak);
}

// The brightest light a scene shader may write: the target is Rgba16Float, whose largest number is
// 65,504, and one infinity in it would spread through anti-aliasing's history. The Sun's own disc is
// about 36,000 in these units.
const LIGHT_MAX: f32 = 60000.0;

// What a scene shader writes: never negative, never past what the target holds, and a NaN becomes 0
// (max returns the operand that is a number).
fn light_out(c: vec3<f32>) -> vec3<f32> {
    return min(max(c, vec3<f32>(0.0)), vec3<f32>(LIGHT_MAX));
}

