// THE SHAPE OF THE SUN'S GLARE (2026-10-21, renderer/sun_disc.rs and sun_glare.rs), for the two programs
// that need it: the present pass adds it to the picture (present.wgsl), and the eye counts it
// (exposure_meter.wgsl), because light spread inside the lens lands on the film like any other. The renderer
// puts this text in front of theirs (sun_glare::with_glare).

struct GlareParams {
    // xyz: the unit direction to the Sun in VIEW space (x right, y up, the
    // camera looking down -z); w: the disc's drawn angular radius, radians.
    sun: vec4<f32>,
    // x: the focal length, in picture heights; y: the picture's width over its
    // height; z spare; w: 1 when there is glare to add this frame, 0 when not.
    view: vec4<f32>,
    // rgb: the Sun's irradiance through the air and clouds times the far-field
    // constant, per channel; w: the angle (radians) beyond which the glare is
    // below a thousandth of a display level and is not evaluated.
    amp: vec4<f32>,
};

// The closed-form fit per channel (sun_disc::GLARE_FIT_B / _C / _P, GLARE_S_MAX).
const SUN_GLARE_B: vec3<f32> = vec3<f32>(0.2320, 0.2537, 0.2903);
const SUN_GLARE_C: vec3<f32> = vec3<f32>(0.2582, 0.2992, 0.3762);
const SUN_GLARE_P: vec3<f32> = vec3<f32>(0.7827, 0.7434, 0.6791);
const SUN_GLARE_S_MAX: f32 = 0.98;

// The glare's radiance at `uv` (0..1 across the picture and down it, whatever its size), scene units,
// before the visible share.
fn sun_glare_at(glare: GlareParams, uv: vec2<f32>) -> vec3<f32> {
    let f = max(glare.view.x, 1.0e-3);
    let ray = normalize(vec3<f32>((uv.x - 0.5) * glare.view.y / f, (0.5 - uv.y) / f, -1.0));
    let theta = 2.0 * asin(clamp(0.5 * length(ray - glare.sun.xyz), 0.0, 1.0));
    if (theta > glare.amp.w) {
        return vec3<f32>(0.0);
    }
    let r = max(glare.sun.w, 1.0e-7);
    let th = max(theta, r / SUN_GLARE_S_MAX);
    let s = r / th;
    let s2 = s * s;
    let h = (vec3<f32>(1.0) + SUN_GLARE_B * s2 + SUN_GLARE_C * (s2 * s2)) / pow(vec3<f32>(1.0 - s2), SUN_GLARE_P);
    return glare.amp.rgb * h / (th * th * th);
}
