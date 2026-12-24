// RENDER SCALE (2026-12-23; docs/design/render-scale.md; driven by src/renderer/render_scale.rs): a world drawn
// smaller than the window, built up to the window's size over the next frames.
//
// Compiled behind taa.wgsl, whose history, motion, clip and squeeze it shares: this is the same blend, with a
// history of the window's size and a frame of the world's. The frame is drawn a different part of a pixel to one side
// each time, so over a cycle every pixel of the window gets samples that fell near its own middle. A sample counts
// by how near it fell (Karis 2014, "High Quality Temporal Supersampling", SIGGRAPH Advances; Yang, Liu and Salvi
// 2020, "A Survey of Temporal Antialiasing Techniques", section 6).
//
// THE COUNT. The history's alpha is how much each pixel was told so far, 1 for all it can hold. A place just
// uncovered starts at nothing, so what its first frames say weighs the most and it is sharp again in a few.
//
// THIN THINGS. A wire half a pixel wide is missed by every other frame, and a frame that missed it says there is
// nothing there: the clip would rub it out. So the clip is left off where the place stands still, nothing went from
// in front of it, and the past, taken over the same few pixels, is no brighter or darker than the frame.
//
// WHAT WENT. Something nearer than what is here now stood here in the last frame. It has gone if it moved otherwise
// than what is here; if both stand still it is a thin thing this frame missed. The pixels beside what went hold a
// little of its colour, so they are held to the frame too. A thing that is taken away without moving leaves such a
// rim of one pixel, which fades in about a second.
//
// THE STRETCH, after it: the depth, the motion and the distances the world's passes left, at the window's size, for
// what is drawn after the blend (lines, particles, a camera's blur) and for the next frame's count.

struct Upscale {
    // xy: the size the world was drawn at, in pixels; zw: one over it.
    world: vec4<f32>,
    // xy: how far this frame was drawn to one side, in its own pixels, right and down; zw: the window's pixels in
    // one of the world's.
    shift: vec4<f32>,
};
@group(0) @binding(8) var<uniform> up: Upscale;
// The depth the last frame's stretch left: what stood nearest at each of the window's pixels.
@group(0) @binding(10) var before_tex: texture_depth_2d;
// And how that moved.
@group(0) @binding(11) var moved_tex: texture_2d<f32>;

// How much of the picture there is before anything was told: a soft one, from the frame alone.
const GUESS: f32 = 0.15;
// Nearer than what is here now by this much, and it was something else, which has moved away.
const NEARER: f32 = 1.15;
// Two things that moved this much otherwise, in the window's pixels, are not one.
const OTHERWISE: f32 = 0.3;
// Samples a place still counts for once its light has changed.
const RECENT: f32 = 4.0;

// The world's pixel nearest a place in the window (0 to 1).
fn nearest(uv: vec2<f32>) -> vec2<i32> {
    return clamp(vec2<i32>(floor(uv * up.world.xy + up.shift.xy)), vec2<i32>(0), vec2<i32>(up.world.xy) - 1);
}

// Whether what stood in the last frame at `uv` was nearer than `d`, and went another way than `way`.
fn went(uv: vec2<f32>, d: f32, way: vec2<f32>) -> bool {
    let p = clamp_px(vec2<i32>(floor(uv * params.size.xy)));
    let apart = (textureLoad(moved_tex, p, 0).xy - way) * params.size.xy;
    return textureLoad(before_tex, p, 0) > d * NEARER + 1.0e-7 && dot(apart, apart) > OTHERWISE * OTHERWISE;
}

fn past_at(uv: vec2<f32>) -> vec3<f32> {
    return rgb_to_ycocg(re_expose(textureSampleLevel(history_prev, lin_samp, uv, 0.0).rgb, params.light.x));
}

@compute @workgroup_size(8, 8)
fn cs_upscale(@builtin(global_invocation_id) gid: vec3<u32>) {
    let size = vec2<i32>(params.size.xy);
    if (i32(gid.x) >= size.x || i32(gid.y) >= size.y) {
        return;
    }
    let p = vec2<i32>(gid.xy);
    let uv = (vec2<f32>(p) + 0.5) * params.size.zw;
    let q0 = nearest(uv);
    let last = vec2<i32>(up.world.xy) - 1;

    var m1 = vec3<f32>(0.0);
    var m2 = vec3<f32>(0.0);
    var lo = vec3<f32>(9.0);
    var hi = vec3<f32>(-9.0);
    var best_d = 0.0;
    var best_p = q0;
    // What this frame says of this very pixel, each sample by how near its middle it fell, in the window's pixels;
    // and the same in the world's pixels, which is smooth but no sharper than the frame.
    var near = vec4<f32>(0.0);
    var soft = vec4<f32>(0.0);
    for (var dy = -1; dy <= 1; dy = dy + 1) {
        for (var dx = -1; dx <= 1; dx = dx + 1) {
            let q = clamp(q0 + vec2<i32>(dx, dy), vec2<i32>(0), last);
            let c = rgb_to_ycocg(squeeze(light_out(textureLoad(scene_tex, q, 0).rgb)));
            m1 = m1 + c;
            m2 = m2 + c * c;
            lo = min(lo, c);
            hi = max(hi, c);
            // The sample was taken at the pixel's middle, of a world drawn `shift` to one side.
            let off = vec2<f32>(q0 + vec2<i32>(dx, dy)) + 0.5 - up.shift.xy - uv * up.world.xy;
            // A bell that reaches a hundredth at 1.4 pixels (the Gaussian fitted to Blackman and Harris's window).
            let across = off * up.shift.zw;
            near = near + vec4<f32>(c, 1.0) * exp(-2.29 * dot(across, across));
            soft = soft + vec4<f32>(c, 1.0) * exp(-2.29 * dot(off, off));
            let d = textureLoad(depth_tex, q, 0);
            if (d > best_d) {
                best_d = d;
                best_p = q;
            }
        }
    }
    let mean = m1 / 9.0;
    let sigma = sqrt(max(m2 / 9.0 - mean * mean, vec3<f32>(0.0)));
    let guess = soft.rgb / max(soft.w, 1.0e-4);

    let here = textureLoad(motion_tex, q0, 0);
    var mv = here;
    if (best_d > 0.0) {
        mv = textureLoad(motion_tex, best_p, 0);
    }
    var prev_uv = uv - mv.xy;
    var valid = params.ctl.x < 0.5;
    if (mv.w < 0.5) {
        // The sky: the direction through the camera's turn (taa.wgsl).
        let pc = params.sky_reproj * vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0);
        if (pc.w <= 1.0e-6) {
            valid = false;
        } else {
            prev_uv = vec2<f32>(pc.x / pc.w * 0.5 + 0.5, 0.5 - pc.y / pc.w * 0.5);
        }
    }
    if (any(prev_uv < vec2<f32>(0.0)) || any(prev_uv > vec2<f32>(1.0))) {
        valid = false;
    }

    var hist = vec3<f32>(0.0);
    // How much the past weighs, in samples that fell on the very middle. A smaller world's fall there less often, and
    // so are kept the longer.
    var past = 0.0;
    let least = params.ctl.w * up.world.x * params.size.z;
    if (valid) {
        let speed_px = length((uv - prev_uv) * params.size.xy);
        let most = 1.0 / mix(least, 0.25, clamp(speed_px / 24.0, 0.0, 1.0));
        past = min(textureSampleLevel(history_prev, lin_samp, prev_uv, 0.0).a / least, most);
        if (went(prev_uv, best_d, mv.xy)) {
            past = 0.0;
        }
        hist = rgb_to_ycocg(re_expose(history_catmull_rom(prev_uv), params.light.x));
        // The past over the pixels the frame's mean is over: the middle and four places three quarters of a world
        // pixel to each side.
        let wide = 0.75 * up.world.zw;
        let places = array<vec2<f32>, 4>(prev_uv - wide, prev_uv + wide, prev_uv + vec2<f32>(wide.x, -wide.y), prev_uv + vec2<f32>(-wide.x, wide.y));
        let t = array<vec3<f32>, 5>(past_at(prev_uv), past_at(places[0]), past_at(places[1]), past_at(places[2]), past_at(places[3]));
        let beside = went(places[0], best_d, mv.xy) || went(places[1], best_d, mv.xy) || went(places[2], best_d, mv.xy) || went(places[3], best_d, mv.xy);
        let was_lo = min(min(min(t[0], t[1]), min(t[2], t[3])), t[4]);
        let was_hi = max(max(max(t[0], t[1]), max(t[2], t[3])), t[4]);
        // The light has changed where the darkest and the brightest of the past both lie beyond the frame's, the same
        // way: a thing the frame missed moves one of the two alone.
        let apart = max(min(was_lo - lo, was_hi - hi), min(lo - was_lo, hi - was_hi)) - 0.03;
        let changed = clamp(max(apart.x, max(apart.y, apart.z)) * 10.0, 0.0, 1.0);
        let trusted = select((1.0 - changed) * (1.0 - smoothstep(0.5, 4.0, speed_px)), 0.0, beside);
        hist = mix(clip_to_box(mean - 1.25 * sigma, mean + 1.25 * sigma, hist), hist, trusted);
        past = mix(past, min(past, RECENT), changed);
    }

    let told = min(near.w, 1.0);
    let unsure = max(GUESS - past, 0.0);
    let all = past + told + unsure;
    var out = (hist * past + near.rgb / max(near.w, 1.0e-4) * told + guess * unsure) / all;
    // Behind glass and under water the motion is not what is seen there: half of it is this frame, soft.
    let glass = clamp(here.z, 0.0, 1.0) * 0.5;
    out = mix(out, guess, glass);
    textureStore(history_out, p, vec4<f32>(max(ycocg_to_rgb(out), vec3<f32>(0.0)), min(all * least, 1.0)));
}

@group(0) @binding(9) var far_tex: texture_2d<f32>;

struct Stretched {
    @location(0) motion: vec4<f32>,
    @location(1) near: vec2<u32>,
    @location(2) far: vec4<f32>,
    // Only the alpha is written: how much of the pixel is something (exposure_meter.wgsl).
    @location(3) scene: vec4<f32>,
    @builtin(frag_depth) depth: f32,
};

@fragment
fn fs_stretch(in: FullOut) -> Stretched {
    let q = nearest(in.pos.xy * params.size.zw);
    var o: Stretched;
    o.motion = textureLoad(motion_tex, q, 0);
    o.near = vec2<u32>(0u);
    o.far = textureLoad(far_tex, min(q, vec2<i32>(textureDimensions(far_tex)) - 1), 0);
    o.scene = vec4<f32>(0.0, 0.0, 0.0, textureLoad(scene_tex, q, 0).a);
    o.depth = textureLoad(depth_tex, q, 0);
    return o;
}
