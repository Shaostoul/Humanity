// Crepuscular god rays (v0.895) — a screen-space depth march.
//
// Runs as ONE additive full-screen pass right after the celestial pass
// (terrain + bodies), while the depth buffer still holds the planet's
// silhouettes (the interior scene pass clears depth right afterwards).
// Each fragment marches the depth buffer toward the sun's screen position:
// sky taps (reverse-Z depth == 0, nothing drawn) let light through, terrain
// taps block it — so ridgelines carve visible shafts at low sun angles.
// Clouds write no depth, so each tap also asks the drawn clouds' own picture how much of the sky is
// covered there (2026-12-22): beams fan out through the gaps in a deck and from behind a cloud's edge,
// and an overcast sky throws none. The water shell writes no depth either, and lies under every ray.
//
// The Rust side skips the pass entirely when the sun is behind the camera
// or below the horizon glow window, so the cost is zero at night.

struct GodrayUniforms {
    // Sun position in uv space (0..1, y down) — may sit outside the screen.
    sun_uv: vec2<f32>,
    // Viewport aspect (w/h), so radial distance is measured in round units.
    aspect: f32,
    // Overall strength, pre-gated by daylight on the Rust side.
    intensity: f32,
    // Ray color (sunlight tint); a = the depth under which a tap is open
    // sky (the celestial depth of a point 10,000 km away, camera.rs
    // CELESTIAL_SKY_M, so it follows the near plane).
    color: vec4<f32>,
    // x = the sunlight here beside noon's, at this frame's exposure: 1 at noon.
    light: vec4<f32>,
};

@group(0) @binding(0) var depth_tex: texture_depth_2d;
@group(0) @binding(1) var<uniform> u: GodrayUniforms;
// The clouds as drawn (cloud_temporal.rs), at a half or whole of the screen's size: alpha = covered.
// One clear texel when none are drawn.
@group(0) @binding(2) var clouds_tex: texture_2d<f32>;

// Fullscreen triangle — no vertex buffer.
@vertex
fn vs_main(@builtin(vertex_index) vi: u32) -> @builtin(position) vec4<f32> {
    var pos = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -3.0),
        vec2<f32>(3.0, 1.0),
        vec2<f32>(-1.0, 1.0),
    );
    return vec4<f32>(pos[vi], 0.0, 1.0);
}

// The least glow worth 40 looks, as a share of a white screen.
const LEAST_GLOW: f32 = 0.003;

@fragment
fn fs_main(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
    let dims = vec2<f32>(textureDimensions(depth_tex));
    let uv = fc.xy / dims;
    let to_sun = u.sun_uv - uv;
    // Round radial distance from the sun for the glow falloff.
    let dist = length(to_sun * vec2<f32>(u.aspect, 1.0));

    // Glow gate FIRST (v0.911, perf audit #4): the radial falloff caps the
    // whole result, so when even a fully open sky could not add visible
    // light there is nothing to march - skip the 40 depth taps for the
    // majority of the screen away from the sun.
    let glow_gate = exp(-dist * 2.6);
    if (glow_gate * u.intensity < LEAST_GLOW) {
        return vec4<f32>(0.0);
    }

    // March from this fragment toward the sun, accumulating sky visibility
    // with a decay so taps near the fragment matter most (the classic
    // radial-blur shaft estimator, but fed by real depth instead of a
    // bright-pass texture).
    let cloud_dims = vec2<f32>(textureDimensions(clouds_tex));
    let steps = 40u;
    var lit = 0.0;
    var wsum = 0.0;
    var decay = 1.0;
    // Per-pixel march offset (v0.1047, operator: "can you see the banding of
    // the sun rays? can we somehow blend that"): every fragment used to tap
    // at the SAME 40 fractions along its ray, so neighbouring pixels shared
    // sampling positions and the visibility estimate stepped in unison -
    // concentric banding radiating from the sun, worst at sunset when the
    // shafts are long and low-contrast. Interleaved-gradient noise offsets
    // each pixel's taps by up to one step, which converts that correlated
    // stair-step into fine film-grain dither the eye reads as smooth. Free:
    // same tap count.
    let ign = fract(52.9829189
        * fract(dot(fc.xy, vec2<f32>(0.06711056, 0.00583715))));
    for (var i = 1u; i <= steps; i = i + 1u) {
        let t = (f32(i) - ign) / f32(steps);
        let suv = uv + to_sun * t;
        if (suv.x < 0.0 || suv.x > 1.0 || suv.y < 0.0 || suv.y > 1.0) {
            break;
        }
        let px = vec2<i32>(suv * dims);
        let d = textureLoad(depth_tex, px, 0);
        // Reverse-Z: the celestial pass clears depth to 0.0 (farthest), so
        // a still-zero tap is open sky and passes sunlight; so does anything
        // past 10,000 km (the Sun's own disc, far planets).
        let sky = select(0.0, 1.0, d <= u.color.a);
        let cloud = textureLoad(clouds_tex, vec2<i32>(min(suv * cloud_dims, cloud_dims - 1.0)), 0).a;
        lit = lit + sky * (1.0 - clamp(cloud, 0.0, 1.0)) * decay;
        wsum = wsum + decay;
        decay = decay * 0.965;
    }
    let open = lit / max(wsum, 1.0e-4);

    // Shafts live near the sun; fade with radial distance so the far half
    // of the sky never picks up a wash.
    // It runs out to nothing where the gate above stops it: cut off at LEAST_GLOW as it was, thin haze (5 km up) had a pale disc about
    // the Sun with a hard edge, for the tone curve is steepest at its foot and that little was plain to see.
    let a = clamp(open * (glow_gate * u.intensity - LEAST_GLOW), 0.0, 1.0);
    // Additive blend (ONE, ONE): rgb IS the added light. `color * a` was chosen as what the shaft
    // adds to a black screen, so it goes through the tone curve backwards. Added as light, the
    // same shaft shows less over a bright cloud than over a dark ridge, because the curve is flat
    // up there: what the old screen blend imitated (v0.897, "blowing out the clouds").
    // That is how a shaft looks at noon. It is sunlight, so it follows the Sun and the exposure from there:
    // a brightness fixed on the screen would read as more light the further the eye closed, without end.
    return vec4<f32>(light_out(tone_curve_inverse(u.color.rgb * a) * u.light.x), 0.0);
}
