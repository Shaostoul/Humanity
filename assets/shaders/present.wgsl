// THE PRESENT PASS: the last thing between the scene target and the display
// (HDR scene target; docs/design/hdr-scene-target.md).
//
// Every scene pass draws into the renderer's scene target; this full-screen
// pass copies it into the display target (the swapchain, a camera screen's
// texture, a hi-res capture target), and egui draws over the result.
//
// WHAT IT DOES, BY INCREMENT.
// 1 and 2: a passthrough. The scene target was in the display format, so the
//    copy was bit-exact: textureLoad (no sampler, no filtering, the texel at
//    this pixel's own integer coordinate) written back with no blend, alpha
//    included.
// 3: the scene target is Rgba16Float, so the scene passes blend at full
//    precision and only this write quantises. `flags.x` clamps rgba to 0..1
//    first: additive star sums, the aurora's One+One and additive particles
//    can now exceed 1 in the target, where an 8-bit target clamped every
//    write. A NaN from any pass is written as 0 rather than left to the
//    hardware's conversion.
// 4: THE ONE DITHER, before the 8-bit write. See `dither`.
// 5 and 6 (this file now, 2026-12-22): THE ONE TONE CURVE. The scene target
//    holds light; this pass adds the Sun's glare to it, puts it through
//    `tone_curve` (pbr/07-tone-curve.wgsl, compiled in front of this file by
//    renderer/scene_target.rs), dithers and writes. No scene shader applies
//    a curve of its own any more.
// 7 (2026-12-23): THE LOOK somebody chose for the picture, on the light just
//    before the curve. See `looked`.
// 8 (2026-12-23): HDR DISPLAYS. `fs_bright` shows the same light a second time,
//    on a display that has room above white. See `shown_on`.

struct PresentParams {
    // x: the dither's code count: 255 for an 8-bit output, 1023 for a 10-bit
    //    one, 0 for no dither (switched off with the showcase key
    //    `present_dither`, or an output that does not quantise).
    // y: 1 when the output encodes sRGB on write (an *Srgb format), 0 when it
    //    stores the value as written.
    // z: the share of each pixel's light that lands around it (the glow,
    //    bloom.wgsl), 0 while Settings has it off. w: a pixel's
    //    brightness times this is its nits times what the eye is used to, 0: no colour
    //    fades (renderer/eye_night.rs).
    flags: vec4<f32>,
    // What an eye used to this light's colour makes of red, green and blue (renderer/eye_white.rs), a row each.
    // w: red, green and blue of a white thing in the dark.
    white: array<vec4<f32>, 3>,
    // One over the light of a white page where the eye is; w: one over how far its colour is from the screen's
    // white, squared, 0 where it is that white.
    page: vec4<f32>,
    // x: the light from which on an eye closes down on a thing by itself, 0: never; y: how much of each doubling past
    // that is left (renderer/eye_own.rs). z: the share of a colour that stays however dark it is (eye_night.rs).
    own: vec4<f32>,
    // x: the light under which, by day, it opens for a thing by itself, 0: never; y: how much of each halving under that is
    // left; z: the most it lifts, times.
    dark: vec4<f32>,
};

@group(0) @binding(0) var scene_tex: texture_2d<f32>;
@group(0) @binding(1) var<uniform> params: PresentParams;

// ── THE SUN'S GLARE (2026-10-21, renderer/sun_disc.rs and sun_glare.rs) ──
//
// A camera's aperture diffracts part of the Sun's light into a halo round it.
// It happens in the camera, so it is added here, over the finished frame (walls,
// hull and terrain in front of the Sun are veiled by it too, as in a photograph),
// once the scene is complete. Its strength is the light of the part of the disc
// nobody hides: `sun_vis` holds that share (the depth taps of sun_vis.wgsl), the
// rest (the Sun's irradiance through the air and the clouds, times the far-field
// constant lambda / (pi^3 D)) is in `glare.amp`, per channel.
//
// The radiance at angle theta from the Sun's centre, for a limb-darkened disc of
// angular radius r convolved with the ring-averaged Airy pattern, is
//   amp * h(r / theta) / theta^3,   h(s) = (1 + B s^2 + C s^4) / (1 - s^2)^P,
// the closed form sun_disc::disc_glare checks against the brute-force
// convolution. It is LIGHT, so it is added to the scene's light, before the
// tone curve. With no glare the branch is skipped outright.
@group(0) @binding(2) var<uniform> glare: GlareParams;
@group(0) @binding(3) var sun_vis: texture_2d<f32>;

// THE GLOW ROUND BRIGHT LIGHTS (renderer/bloom.rs, bloom.wgsl): the scene's own
// light spread as a lens and an eye spread it, at half size. A view with no
// glow of its own (a camera screen, a map) has a single black pixel here.
@group(0) @binding(4) var bloom_tex: texture_2d<f32>;
@group(0) @binding(5) var bloom_smp: sampler;

// ── THE LOOK OF THE PICTURE (2026-12-23, renderer/picture_look.rs, docs/design/picture-looks.md) ──
//
// How a photographer would finish it: a colour for the dark parts and one for the
// bright, the contrast, and how strong the colours are. On light, before the tone
// curve, so a lamp still goes to white and a brighter display shows the same look.
struct Look {
    // rgb: what the dark parts are multiplied by; w: the contrast.
    dark: vec4<f32>,
    // rgb: the bright parts; w: how strong the colours are.
    bright: vec4<f32>,
    // x: how much of the look is laid on, 0 leaves the picture as it is; y: middle grey.
    lay: vec4<f32>,
};
@group(0) @binding(6) var<uniform> look: Look;

fn looked(light: vec3<f32>) -> vec3<f32> {
    // How the eye weighs red, green and blue (ITU-R BT.709).
    let weights = vec3<f32>(0.2126, 0.7152, 0.0722);
    let was = dot(light, weights);
    if (look.lay.x <= 0.0 || was <= 1.0e-7) {
        return light;
    }
    // From dark to bright over three doublings of the light either side of middle grey.
    let t = smoothstep(-3.0, 3.0, log2(was / look.lay.y));
    let c = light * mix(look.dark.rgb, look.bright.rgb, t);
    let y = max(dot(c, weights), 1.0e-7);
    // Contrast turns about middle grey, on the brightness alone, so no hue shifts with it.
    let wide = pow(y / look.lay.y, look.dark.w - 1.0);
    let done = mix(vec3<f32>(y), c, look.bright.w) * wide;
    return mix(light, max(done, vec3<f32>(0.0)), look.lay.x);
}

// WHAT AN EYE USED TO THIS LIGHT MAKES OF A COLOUR (renderer/eye_white.rs). The light where the eye is becomes white, but
// only for what is lit by it: under amber lamps not even paper sends back more than a little blue. What has more than that
// has a lamp of its own, and the part of the eye that looks at it is used to that one: a lit window across a dark amber
// street is the colour it is, and not blue. A strong paint in that room holds no more blue than the page does, but it is far
// brighter than anything that light can light.
fn as_used_to(light: vec3<f32>) -> vec3<f32> {
    let whitened = max(vec3<f32>(dot(params.white[0].xyz, light), dot(params.white[1].xyz, light), dot(params.white[2].xyz, light)), vec3<f32>(0.0));
    if (params.page.w <= 0.0) {
        return whitened;
    }
    // How many times that page's light it is, in doublings, and the way from the page's colour to the screen's white.
    let page = log2(params.page.rgb);
    let over = log2(max(light, vec3<f32>(1.0e-12))) + page;
    let away = page - vec3<f32>((page.r + page.g + page.b) / 3.0);
    // How far along that way its colour is (a street lamp's paper is a third of it, and that is enough to tell its light from the
    // night's), and how much of what the page's light lacks it has: all of it at eight times.
    let lacks = max(away, vec3<f32>(0.0));
    let more = dot(over, lacks) / max(lacks.r + lacks.g + lacks.b, 1.0e-6);
    let whiter = smoothstep(0.1, 0.6, dot(over, away) * params.page.w) * smoothstep(1.0, 3.0, more);
    // And how much brighter than the page it is, in doublings.
    let weights = vec3<f32>(0.2126, 0.7152, 0.0722);
    let brighter = log2(max(dot(light, weights), 1.0e-12) / dot(1.0 / params.page.rgb, weights));
    return mix(whitened, light, max(whiter, smoothstep(5.0, 7.0, brighter)));
}

// One triangle that covers the whole target: (-1,-1), (3,-1), (-1,3).
@vertex
fn vs_main(@builtin(vertex_index) vi: u32) -> @builtin(position) vec4<f32> {
    let x = f32((vi << 1u) & 2u) * 2.0 - 1.0;
    let y = f32(vi & 2u) * 2.0 - 1.0;
    return vec4<f32>(x, y, 0.0, 1.0);
}

// The strong per-pixel hash the cloud passes use (45-cloud-temporal.wgsl
// `pcg2d_hash`, v0.1237), copied because this shader is its own module.
// Uniform in [0, 1).
fn present_hash(v_in: vec2<u32>) -> f32 {
    var v = v_in * vec2<u32>(1664525u, 1013904223u);
    v.x = v.x + v.y * 1664525u;
    v.y = v.y + v.x * 1013904223u;
    v = v ^ (v >> vec2<u32>(16u));
    v.x = v.x + v.y * 1664525u;
    v.y = v.y + v.x * 1013904223u;
    v = v ^ (v >> vec2<u32>(16u));
    return f32(v.x ^ v.y) * (1.0 / 4294967296.0);
}

// The sRGB transfer pair (IEC 61966-2-1), what an *Srgb target applies on
// write and on read.
fn srgb_encode(v: vec3<f32>) -> vec3<f32> {
    let hi = 1.055 * pow(max(v, vec3<f32>(0.0031308)), vec3<f32>(1.0 / 2.4)) - 0.055;
    return select(v * 12.92, hi, v > vec3<f32>(0.0031308));
}

fn srgb_decode(e: vec3<f32>) -> vec3<f32> {
    let hi = pow((max(e, vec3<f32>(0.04045)) + 0.055) / 1.055, vec3<f32>(2.4));
    return select(e / 12.92, hi, e > vec3<f32>(0.04045));
}

// ── THE ONE DITHER (increment 4, 2026-09-27) ──
//
// A slow dark gradient quantised at the write lands in flat rings one display
// level apart, and the eye reads each ring as a hard edge (the operator's
// banding report of 2026-09-24: the aurora's diffuse glow drew as nested
// ellipses). Adding noise of about one level before the write turns each hard
// ring edge into a fine grain whose AVERAGE is the true value.
//
// TRIANGULAR noise (the sum of two uniforms, -1 to +1 level), the standard
// choice: unlike one uniform it leaves no noise level visibly tied to the
// signal. One value for all three channels, so it adds no colour speckle.
// SPATIAL ONLY, keyed on the pixel and never on the frame, so a parked frame
// and every capture of it stay deterministic.
//
// It works in CODE units, where the write will land: encode (sRGB outputs),
// add the noise, decode, and let the hardware encode again. The aurora's own
// `srgb_dither` (deleted in the same commit) linearised the same thing, one
// code at value v being about v^0.5833 / 112.1 in linear; doing it exactly
// costs two pow per channel on one full-screen pass and is right at every
// value, including the ends.
//
// THE ENDS. Triangular noise of one level at black would lift an eighth of
// pure-black pixels to code 1 (the half that goes negative is clamped, the
// half that goes up is not), a mean shift of 0.125 code on every black sky.
// So within 0.6 code of either end the amplitude narrows to `c + 0.4` (or its
// mirror at white). The noise then never goes below -0.4 code, so nothing is
// clamped and nothing biased, and exact black reaches at most 0.4 code, which
// every GPU rounds back to 0: 0.4 and not 0.5, because the float to 8-bit
// conversion may round a value within a tenth of a code of the half either
// way (Direct3D allows 0.6 ULP; this GPU turned a clamped black into code 1
// with the margin at 0.5, the GPU test caught it). Black stays exactly black,
// white exactly white, and the mean error inside that last 0.6 code is 0.08
// code at worst. Everywhere else the mean is exact.
fn dither(v: vec3<f32>, pix: vec2<u32>, levels: f32, srgb: bool) -> vec3<f32> {
    let e = select(v, srgb_encode(v), srgb);
    let c = e * levels;
    let n = present_hash(pix + vec2<u32>(0x2C1Bu, 0x7F4Du))
        + present_hash(pix + vec2<u32>(0x91E3u, 0x0A57u)) - 1.0;
    let room = min(c, vec3<f32>(levels) - c) + vec3<f32>(0.4);
    let amp = clamp(room, vec3<f32>(0.0), vec3<f32>(1.0));
    let d = (c + n * amp) / levels;
    return select(d, srgb_decode(d), srgb);
}

// ── A DISPLAY WITH ROOM ABOVE WHITE (2026-12-23, renderer/hdr_display.rs, docs/design/hdr-display.md) ──
//
// Up to white paper in the noon Sun the picture is the one every display shows, so nothing in it
// changes place or colour. Above that the one tone curve presses everything there is into its last
// quarter; here it goes on rising as steeply as it did, and bends toward the brightest the display
// can show, `peak` times white, which nothing quite reaches.
const BRIGHT_FROM: f32 = 0.8;
// What the tone curve shows there, and how steeply it rises (hdr_display_tests.rs checks both).
const BRIGHT_SHOWN: f32 = 0.752307;
const BRIGHT_RISE: f32 = 0.312463;

// What a display shows for `light`, in shares of white. `peak` 1 or less is an ordinary display.
fn shown_on(light: vec3<f32>, peak: f32) -> vec3<f32> {
    let usual = tone_curve(light);
    let room = peak - BRIGHT_SHOWN;
    let up = max(light - vec3<f32>(BRIGHT_FROM), vec3<f32>(0.0)) * BRIGHT_RISE;
    let bright = vec3<f32>(BRIGHT_SHOWN) + up * room / (up + vec3<f32>(max(room, 0.01)));
    return select(usual, bright, (light > vec3<f32>(BRIGHT_FROM)) & vec3<bool>(peak > 1.0));
}

// How much of a pixel's color stays at night because so much of its light is the northern lights' (2026-12-27): `mark`, the picture's fourth
// number, says how much. LOCKSTEP: pbr/95-emission-pass.wgsl.
const KEEPS_COLOR_BY: f32 = 1024.0;
fn keeps_color(mark: f32, light: vec3<f32>) -> f32 {
    let theirs = max(abs(mark) - 1.0, 0.0) / KEEPS_COLOR_BY;
    return clamp(theirs / max(dot(light, vec3<f32>(0.2126, 0.7152, 0.0722)), 1.0e-9), 0.0, 1.0);
}

// COLOURS FADE IN THE DARK (2026-12-23, renderer/eye_night.rs). `light` as rods alone see it, which know no colour, and
// `seen` as the cones do, mixed by how much the cones still count at this brightness: CIE 191:2010.
// `keeps`: the share of its color it keeps however dark it is.
fn by_night(light: vec3<f32>, seen: vec3<f32>, keeps: f32) -> vec3<f32> {
    if (params.flags.w <= 0.0) {
        return seen;
    }
    // The middle between how bright this is and what the eye is used to, as a power of two; or its own, where that is more: the
    // part of an eye that looks at a lit thing is used to that thing.
    let y = max(dot(light, vec3<f32>(0.2126, 0.7152, 0.0722)), 1.0e-12);
    let bright = max(0.5 * log2(y * params.flags.w), log2(y * params.own.w));
    let cones = clamp(0.7670 + 0.3334 * 0.30103 * bright, max(params.own.z, keeps), 1.0);
    // The rods' answer to each colour of a screen, for white of one (Filament, ColorGrading.cpp).
    let rods = dot(light, vec3<f32>(0.0179, 0.5965, 0.3856));
    return mix(rods * vec3<f32>(params.white[0].w, params.white[1].w, params.white[2].w), seen, cones);
}

// WHAT IS MUCH BRIGHTER THAN THE REST (2026-12-24, renderer/eye_own.rs): how much of its light is shown. The few cells that
// look at a lit window from a dark street close down by themselves, so the room in it keeps its things and its colours.
// `keeps` is what is left of each doubling past where it begins.
const OWN_WEIGHTS: vec3<f32> = vec3<f32>(0.2126, 0.7152, 0.0722);
// How far round a spot those cells look, as a share of the picture's height, and in how many places.
const OWN_ROUND: f32 = 0.05;
const OWN_LOOKS: i32 = 12;
// So many times brighter or darker than what is round it a thing keeps all of the difference: the lamp in the
// room is white, and the chair in front of it dark.
const OWN_APART: f32 = 3.0;
// From so many times where the dark begins nothing is lifted; the lift fades out from half of it.
const OWN_LIT: f32 = 1.2;

// The scene's light at a place in the picture: from the glow's own picture where there is one, which is smoother.
fn own_light(uv: vec2<f32>) -> f32 {
    if (params.flags.z > 0.0 && textureDimensions(bloom_tex).x > 1u) {
        return dot(textureSampleLevel(bloom_tex, bloom_smp, uv, 0.0).rgb, OWN_WEIGHTS);
    }
    let size = vec2<f32>(textureDimensions(scene_tex));
    let at = vec2<i32>(clamp(uv * size, vec2<f32>(0.0), size - vec2<f32>(1.0)));
    return dot(light_out(textureLoad(scene_tex, at, 0).rgb), OWN_WEIGHTS);
}

// `veil`: the Sun's glare here, which is in `light` and in no picture that is looked up, so it stands for what is round the spot too.
fn own_share(light: vec3<f32>, veil: f32, uv: vec2<f32>, does: f32) -> f32 {
    let y = dot(light, OWN_WEIGHTS);
    // The most it can be taken for is OWN_APART times itself, or that part of it, so nearly every pixel is done here.
    let closes = params.own.x > 0.0 && y * OWN_APART > params.own.x;
    let opens = params.dark.x > 0.0 && y < params.dark.x * OWN_LIT;
    if (!closes && !opens) {
        return 1.0;
    }
    let begins = select(params.dark.x, params.own.x, closes);
    let size = vec2<f32>(textureDimensions(scene_tex));
    let wide = OWN_ROUND * vec2<f32>(size.y / size.x, 1.0);
    // In doublings, and only of what is bright itself: the dark wall beside a window does not count, or the
    // window would have a bright rim. Nor does the sky beside a dark roof. The spot itself counts for a little, for when it is
    // alone. Under a sixteenth of where the dark begins all is as black.
    let least = select(begins / 16.0, 1.0e-9, closes);
    var sum = vec2<f32>(log2(max(y, least)), 1.0) * 0.1;
    // The brightest of the looks, and what it counts for.
    var top = vec2<f32>(-1.0e9, 0.0);
    for (var i = 0; i < OWN_LOOKS; i = i + 1) {
        // Spread evenly over a disc, each a golden angle on from the last.
        let turn = f32(i) * 2.39996;
        let off = vec2<f32>(cos(turn), sin(turn)) * sqrt((f32(i) + 0.5) / f32(OWN_LOOKS));
        let here = own_light(uv + off * wide) + veil;
        let there = max(here, least);
        let bright = smoothstep(0.5, 1.5, there / begins);
        // What is darker than the spot itself does not open it: each look that met a dark number painted on a lit wall printed a pale copy of it
        // beside it, a ring of them (2027-01-01); and where the first look fell into black space the sea was lifted at a stroke.
        let paler = 1.0 - smoothstep(0.0, 0.5, log2(max(y, least) / there));
        let look = vec2<f32>(log2(there), select((1.0 - bright) * paler, bright, closes));
        sum = sum + vec2<f32>(look.x, 1.0) * look.y;
        top = select(top, look, look.x > top.x);
    }
    // The brightest look does not count: the Sun or a lamp is smaller than the gaps between them, and each look that met it
    // printed a dark copy of it, a dozen round the Sun (2026-12-26).
    if (closes) {
        sum = sum - vec2<f32>(top.x, 1.0) * top.y;
    }
    let round = clamp(exp2(sum.x / sum.y), y / OWN_APART, y * OWN_APART);
    if (closes) {
        // With a kink where it begins the Sun's glow was a flat disc with an edge (2026-12-26), so the glare gets it rounded off.
        let over = round / begins;
        let power = does * (params.own.y - 1.0);
        let rounded = pow(1.0 + pow(over, 4.0), 0.25 * power);
        return mix(pow(max(over, 1.0), power), rounded, clamp(veil / max(y, 1.0e-9), 0.0, 1.0));
    }
    let dim = 1.0 - smoothstep(0.5, OWN_LIT, y / begins);
    return min(pow(max(begins / max(round, least), 1.0), does * dim * (1.0 - params.dark.y)), params.dark.z);
}

// The finished frame's light at a pixel: the scene, the glow, the Sun's glare and the look.
// `does`: how much of what an eye does by itself, part by part, is left to the picture, 0 to 1.
fn light_at(frag: vec2<f32>, does: f32) -> vec3<f32> {
    // frag is the pixel CENTRE (x + 0.5); truncation gives the pixel's own
    // integer coordinate. The scene target and the display target are always
    // the same size (the renderer resizes them together, and an off-screen
    // view's scratch is made at the view's size).
    let pix = vec2<u32>(frag);
    let texel = textureLoad(scene_tex, vec2<i32>(pix), 0);
    // NaN fails every comparison, so `t == t` is false only for NaN: written as
    // 0 rather than left to the hardware's conversion. Blending can still add
    // light past what one shader may write, so the range is closed here too
    // (an infinity through the curve would be a NaN).
    let known = select(vec4<f32>(0.0), texel, texel == texel);
    var light = light_out(known.rgb);
    if (params.flags.z > 0.0 && textureDimensions(bloom_tex).x > 1u) {
        let uv = frag / vec2<f32>(textureDimensions(scene_tex));
        // A share leaves the pixel and the same share of what is round it lands.
        light = mix(light, textureSampleLevel(bloom_tex, bloom_smp, uv, 0.0).rgb, params.flags.z);
    }
    var veil = vec3<f32>(0.0);
    if (glare.view.w > 0.5) {
        veil = sun_glare_at(glare, frag / vec2<f32>(textureDimensions(scene_tex))) * textureLoad(sun_vis, vec2<i32>(0, 0), 0).r;
        light = light + veil;
    }
    let seen = as_used_to(light);
    // Not the stars (alpha 0): a black sky is as dark as it is.
    let own = own_share(light, dot(veil, OWN_WEIGHTS), frag / vec2<f32>(textureDimensions(scene_tex)), does);
    return looked(by_night(light, seen, keeps_color(known.a, light)) * select(own, mix(1.0, own, clamp(known.a, 0.0, 1.0)), own > 1.0));
}

@fragment
fn fs_main(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    var shown = shown_on(light_at(frag.xy, 1.0), 1.0);
    if (params.flags.x > 0.5) {
        shown = dither(shown, vec2<u32>(frag.xy), params.flags.x, params.flags.y > 0.5);
    }
    // The scene's alpha says how much of a pixel is something other than stars
    // (exposure_meter.wgsl); the picture shown is opaque.
    return vec4<f32>(shown, 1.0);
}

// x: the display's brightest, in shares of white; y: the number white is written as.
@group(1) @binding(0) var<uniform> display: vec4<f32>;

// The world on an HDR display: linear light, no code to round to and so no dither.
@fragment
fn fs_bright(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    // It shows a lit window really brighter than the street, so the eyes in front of it do half of the closing down.
    return vec4<f32>(shown_on(light_at(frag.xy, 0.5), display.x) * display.y, 1.0);
}
