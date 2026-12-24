// HOW BRIGHT THE PICTURE IS (2026-12-22, renderer/exposure.rs; docs/design/hdr-scene-target.md
// section 9). Counts the finished scene's pixels by their light, in bins of about 0.4 of a stop, so
// the processor can find the middle of it and set the exposure as an eye would. One pixel in
// sixteen is counted, the middle of the view for more than its edge (the bins' range and the
// weights are exposure_curve.rs's).
//
// ONLY WHAT IS THERE COUNTS: the target's alpha is how much of a pixel is something other than the
// stars (the star pass clears it to 0 and writes none; every surface, and a sky bright enough to hide
// the stars, writes it). The rest is empty sky, black to an eye, and counts for almost nothing: from
// space the eye adapts to the sunlit Earth and not to the dark round it. The stars are drawn at a
// brightness chosen for the screen, not at their light, so counting them would be wrong twice.
//
// The last number counted is every pixel, whatever it holds: what the light in view is shared out over, to know
// how much of it spreads inside the eye (exposure_curve.rs `scatter`).
//
// A SURFACE drawn at such a chosen brightness (the ship's zone colours, a wall screen; g_mark in
// pbr/80-fragment-shared.wgsl) looks the same at every exposure, so counting it would send the exposure
// to one end. The motion target's w is 3 there, and it is left out whole. SUNLIGHT THAT WAS HELD BACK
// (sun_shown, the same file) looks the same at every exposure too: w is 5, and it counts for what it was
// before. (A share from 0 to 1 may be added to either.)

struct Meter {
    // x: nits for one unit of what the target holds (the frame's exposure undone), y: the log2 of
    // the darkest nits counted, z: bins for each stop, w: how much the picture's edge counts, 0..1.
    m: vec4<f32>,
    // x: how much empty sky counts beside something seen, 0..1, y: how many times brighter sunlight that
    // was held back is than it was drawn.
    n: vec4<f32>,
    // xy: where the colour of the room the eye is in stands in the rooms' picture; x is below 0 outside every room.
    room: vec4<f32>,
};
// What one pixel in the middle adds. 128 bins hold a sixteenth of an 8K picture at this.
const ONE: f32 = 1000.0;

const BINS: u32 = 128u;
const STRIDE: u32 = 4u;

@group(0) @binding(0) var scene_tex: texture_2d<f32>;
@group(0) @binding(1) var<uniform> meter: Meter;
@group(0) @binding(2) var<storage, read_write> bins: array<atomic<u32>, 138>;
@group(0) @binding(3) var motion_tex: texture_2d<f32>;
// The Sun's glare in the lens (sun_glare.wgsl, in front of this file) and the share of the disc in sight.
@group(0) @binding(4) var<uniform> glare: GlareParams;
@group(0) @binding(5) var sun_vis: texture_2d<f32>;
// The sky's picture with the sums of its light under it, and the rooms' (room_probes.rs), read once a frame for the
// colour of the light where the eye is (exposure.rs `Falls`). They follow the counts, as the numbers they are.
@group(0) @binding(6) var sky_tex: texture_2d<f32>;
@group(0) @binding(7) var rooms_tex: texture_2d<f32>;
const SUN_SUM: i32 = 100;
const MOON_SUM: i32 = 201;

fn tell(first: u32, c: vec3<f32>) {
    atomicStore(&bins[first], bitcast<u32>(c.x));
    atomicStore(&bins[first + 1u], bitcast<u32>(c.y));
    atomicStore(&bins[first + 2u], bitcast<u32>(c.z));
}

const EYE: vec3<f32> = vec3<f32>(0.2126, 0.7152, 0.0722);

fn bin_of(nits: f32) -> u32 {
    let stops = log2(max(nits, 1.0e-30)) - meter.m.y;
    return select(0u, min(1u + u32(max(stops, 0.0) * meter.m.z), BINS - 1u), stops > 0.0);
}

@compute @workgroup_size(8, 8)
fn cs_meter(@builtin(global_invocation_id) id: vec3<u32>) {
    if (all(id == vec3<u32>(0u))) {
        tell(BINS + 1u, textureLoad(sky_tex, vec2<i32>(0, SUN_SUM), 0).rgb);
        tell(BINS + 4u, textureLoad(sky_tex, vec2<i32>(0, MOON_SUM), 0).rgb);
        var room = vec3<f32>(0.0);
        if (meter.room.x >= 0.0) { room = textureLoad(rooms_tex, vec2<i32>(meter.room.xy), 0).rgb; }
        tell(BINS + 7u, room);
    }
    let size = textureDimensions(scene_tex);
    let p = id.xy * STRIDE + vec2<u32>(STRIDE / 2u);
    if (p.x >= size.x || p.y >= size.y) { return; }
    // From ONE in the middle to ONE * edge in the corners.
    let c = (vec2<f32>(p) / vec2<f32>(size)) * 2.0 - 1.0;
    let w = ONE * mix(1.0, meter.m.w, smoothstep(0.0, 1.0, min(dot(c, c) * 0.5, 1.0)));
    atomicAdd(&bins[BINS], u32(w + 0.5));
    let mark = textureLoad(motion_tex, vec2<i32>(p), 0).w;
    if (mark > 2.5 && mark < 4.5) { return; }
    let texel = textureLoad(scene_tex, vec2<i32>(p), 0);
    // A NaN fails every comparison, so it counts as black.
    let light = select(vec3<f32>(0.0), texel.rgb, texel.rgb > vec3<f32>(0.0));
    let seen = select(1.0, clamp(texel.a, 0.0, 1.0), texel.a == texel.a);
    // What the Sun's light spread inside the lens adds here.
    var veil = 0.0;
    if (glare.view.w > 0.5) {
        veil = dot(sun_glare_at(glare, (vec2<f32>(p) + 0.5) / vec2<f32>(size)), EYE) * textureLoad(sun_vis, vec2<i32>(0, 0), 0).r * meter.m.x;
    }
    let nits = min(dot(light, EYE), 1.0e9) * meter.m.x * select(1.0, meter.n.y, mark > 4.5) + veil;
    atomicAdd(&bins[bin_of(nits)], u32(w * seen + 0.5));
    // Empty sky counts for next to nothing, and is as bright as the veil over it.
    atomicAdd(&bins[bin_of(veil)], u32(w * (1.0 - seen) * meter.n.x + 0.5));
}
