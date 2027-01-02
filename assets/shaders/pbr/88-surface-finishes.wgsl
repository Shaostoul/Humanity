// ── FINISHES: SKIN, CLOTH, CLEAR COATS, EYES AND HAIR (2026-12-23, renderer roadmap rung 4) ──
//
// How a surface takes light past its colour and its gloss (docs/design/surface-finishes.md, renderer/surface_finishes.rs,
// data/materials/surface_finishes.ron). Light that lands on skin comes out again a little way off, so its shade has
// no hard edge and the edge is red. Cloth is a field of fibres that catch light where you look along them.
// Paint, varnish and the wet of an eye are a clear layer with a reflection of its own. A material that
// names no finish (kind 0) runs none of this. Hair names none: it is known by its own material (type 26).

const FINISH_SKIN: f32 = 1.0;
const FINISH_CLOTH: f32 = 2.0;
const FINISH_COAT: f32 = 3.0;
const FINISH_EYE: f32 = 4.0;

// How fast the surface bends, one over metres (frag_prologue).
var<private> g_bend: f32 = 0.0;
// How much the mesh's normal turns inside a pixel, squared, both ways of the screen together (frag_prologue).
var<private> g_turns: f32 = 0.0;
var<private> g_finish: bool = false;
// How far light spreads in it over how tightly it bends there, red, green and blue; 0 = it does not.
var<private> g_soft: vec3<f32> = vec3<f32>(0.0);
// How far, metres, for what comes through thin parts.
var<private> g_spread: vec3<f32> = vec3<f32>(0.0);
// Skin's second, sharper highlight: its share and its roughness.
var<private> g_oil: vec2<f32> = vec2<f32>(0.0);
// Cloth's shine along the fibres, and how rough they lie.
var<private> g_sheen: vec4<f32> = vec4<f32>(0.0);
// A clear layer: how much of it there is, its roughness and what it reflects head on, and which way it faces.
var<private> g_coat: vec3<f32> = vec3<f32>(0.0);
var<private> g_coat_n: vec3<f32> = vec3<f32>(0.0);
// Shade is looked up this far out from the surface, and as if it faced the light at least this much: soft
// light goes past where the surface turns from the lamp, and there it would shade itself.
var<private> g_soft_out: f32 = 0.0;
var<private> g_soft_low: f32 = -1.0;
// How the skin lies for the light that went in, less how it lies for its shine, which sees every pore (88-skin-relief.wgsl).
var<private> g_soft_lean: vec3<f32> = vec3<f32>(0.0);
// Hair: which way its strands run here, and how wide each of their three lobes is (0: this is no hair). Set where the
// strands' picture is read (90-fragment-main.wgsl).
var<private> g_strand: vec3<f32> = vec3<f32>(0.0);
var<private> g_strand_wide: vec3<f32> = vec3<f32>(0.0);

struct Finished {
    albedo: vec3<f32>,
    normal: vec3<f32>,
    roughness: f32,
    // What it throws back head on, if it is no metal.
    back: f32,
};

// Take up the material's finish. Changes the colour and the facing of an eye and, from close, of skin.
fn finish_look(uv: vec2<f32>, uv_dx: vec2<f32>, uv_dy: vec2<f32>, wp_dx: vec3<f32>, wp_dy: vec3<f32>,
    n: vec3<f32>, v: vec3<f32>, albedo: vec3<f32>, roughness: f32) -> Finished {
    var out = Finished(albedo, n, roughness, 0.04);
    let kind = material.finish[0].x;
    g_finish = true;
    g_coat = material.finish[0].yzw;
    g_coat_n = n;
    if (kind == FINISH_COAT && material.finish[1].x > 0.5) {
        // A HELMET: the right half of its picture says how each place shines (scripts/gen-helmet.js: how much has no coat, how rough
        // the coat is, what it throws back head on; white, as a picture not there yet is, is no coat). Its pale shell takes
        // the colour of the suit; the frame, the metal and the black mirror of the visor stay.
        let how = textureSampleGrad(albedo_texture, albedo_sampler, character_uv(uv) + vec2<f32>(0.5, 0.0),
            vec2<f32>(uv_dx.x * 0.5, uv_dx.y), vec2<f32>(uv_dy.x * 0.5, uv_dy.y)).rgb;
        g_coat = vec3<f32>(1.0 - how.r, max(how.g, 0.03), how.b);
        if (material.finish[3].w > 0.5) {
            let light = dot(albedo, vec3<f32>(0.2126, 0.7152, 0.0722));
            out.albedo = mix(albedo, min(material.finish[3].rgb * light / 0.79, vec3<f32>(0.9)), smoothstep(0.45, 0.6, light));
        }
        return out;
    }
    if (kind == FINISH_CLOTH) {
        let c = material.finish[2];
        let own = dot(albedo, vec3<f32>(0.2126, 0.7152, 0.0722));
        g_sheen = vec4<f32>(vec3<f32>(c.x + c.y * own), c.z);
    }
    if (kind == FINISH_EYE) {
        out = eye_look(uv, uv_dx, uv_dy, wp_dx, wp_dy, n, v);
    } else if (kind == FINISH_SKIN) {
        // (Skin has no clear coat; what stands there is its body's, `skin_here`.)
        g_coat = vec3<f32>(0.0);
        g_spread = material.finish[1].xyz;
        g_oil = vec2<f32>(material.finish[1].w, material.finish[2].x);
        out.back = material.finish[2].y;
        g_soft = bent_spread(g_spread * g_bend);
        g_soft_out = 0.004;
        g_soft_low = 0.05;
        out = skin_look(uv, uv_dx, uv_dy, wp_dx, wp_dy, out);
    }
    return out;
}

// How lit a place is that faces the light by `c`, where light spreads `s` before it comes out: the flat
// edge of light through Burley's profile (Christensen 2015, eq. 1), which is c where it is lit, a little
// past the edge too, and as much less in the full light as went there. Tested against the profile itself
// laid over a ball (surface_finishes_tests.rs).
fn soft_edge(c: f32, s: vec3<f32>) -> vec3<f32> {
    let x = abs(c) / max(s, vec3<f32>(1.0e-5));
    let past = 0.1565 * exp(-x / 0.71) + 0.6393 * exp(-x / 2.55);
    return max(c, 0.0) * (vec3<f32>(1.0) - 7.0 * s * s) + s * past;
}

// `soft_edge` holds for a spread up to 0.15 of what the skin bends round. A brow's ridge, a lid and the wings of a nose bend tighter
// than that for red: with this in its place it stays within 0.02 of the profile up to 0.3. (Cut off at 0.15, the red stopped at the
// edge of the Sun's light over the brows, and what lay below looked like a dark olive smear, seen 2026-12-28.)
fn bent_spread(s: vec3<f32>) -> vec3<f32> {
    let k = s / 0.21;
    return s / pow(vec3<f32>(1.0) + k * k * k, vec3<f32>(1.0 / 3.0));
}

// What part of the light that goes in on the far side of something `t` metres thick comes out on this one:
// the share of the same profile that lies further off than that.
fn soft_through(t: f32, d: vec3<f32>) -> vec3<f32> {
    let x = t / max(d, vec3<f32>(1.0e-6));
    return 0.25 * exp(-x) + 0.75 * exp(-x / 3.0);
}

// Fibres standing every way out of a cloth (Estevez and Kulla 2017, "Production Friendly Microfacet Sheen
// BRDF", with Neubelt and Pettineo's visibility, 2013: as Filament writes both).
fn cloth_lobe(nh: f32, nl: f32, nv: f32, a: f32) -> f32 {
    let sin2 = max(1.0 - nh * nh, 0.0078125);
    return (2.0 + 1.0 / a) * pow(sin2, 0.5 / a) / (2.0 * PI) / (4.0 * max(nl + nv - nl * nv, 0.001));
}

// The same under light from everywhere, fitted (surface_finishes_tests.rs adds the lobe up and compares).
fn cloth_all_round(nv: f32, a: f32) -> f32 {
    let q = sqrt(nv);
    return 0.5504 - 0.2761 * q - 0.0982 * nv + (0.124 - 0.2793 * q + 0.113 * nv) / a;
}

// ── HAIR ── (Karis 2016, "Physically Based Hair Shading in Unreal": Marschner's strand of 2003 in closed form.)
// Each strand is a clear, tinted cylinder with scales that lean toward its tip. Light comes off its surface, goes
// straight through it, or goes in, off the far side and out again. Until 2026-12-25 only the Sun did that, so by a
// lamp and in the shade hair was matt.
fn strand_fresnel(c: f32) -> f32 {
    return 0.0465 + 0.9535 * pow(clamp(1.0 - c, 0.0, 1.0), 5.0);
}

// How much light reaches this place in the hair from where: yzw is the way it is most open, as long as how much more arrives
// from there than the x that comes from the other side, past the hairs and the head between (crates/humanity-animation/src/hair_light.rs). x below 0: not told (a card, a brow, a lash).
var<private> g_through: vec4<f32> = vec4<f32>(-1.0, 0.0, 0.0, 0.0);
// How far toward a light its shade is looked up, metres: past the person's own hair and head, which g_through knows better than
// a shadow picture, where every strip is a wall.
var<private> g_through_out: f32 = 0.0;
// What one hair takes of the light in the hair those numbers were kept for. LOCKSTEP with hair_light.rs TAKES.
const HAIR_TAKES: f32 = 0.4;

// How much more of the light the hair one sees gets than the mean of its cell.
const HAIR_SEEN: f32 = 1.7;

// A hair has more pigment at its root than at its tip, which has been in the light and washed for years, and one hair more than the
// next. (More pigment is a power of its colour: darker and deeper at once. Fair hair shows it, black hair hardly.)
fn hair_tone(c: vec3<f32>, along: f32, own: f32) -> vec3<f32> {
    let much = 0.1 * clamp(4.0 * dot(c, vec3<f32>(0.2126, 0.7152, 0.0722)), 0.2, 1.0);
    return pow(max(c, vec3<f32>(1.0e-4)), vec3<f32>(1.0 + much * (1.0 - 1.8 * clamp(along, 0.0, 1.0)) + 1.4 * much * (own - 0.5)));
}

fn hair_told(told: vec4<f32>) {
    g_through = told;
    g_through_out = 0.3;
}

// How much of a light in the way `l` gets here, in the hair the numbers were kept for. LOCKSTEP with hair_light.rs `from`.
fn hair_reached(l: vec3<f32>) -> f32 {
    let more = length(g_through.yzw);
    return clamp(g_through.x + more * smoothstep(-0.5, 0.5, dot(g_through.yzw, l) / max(more, 1.0e-4)), 0.0, 1.0);
}

// How much of a light gets here, by colour: the lighter the hair, the more each strand passes on, and the more of its colour
// the light has. (`tint` is what a whole head of it looks like, after many strands: one alone passes about its eighth root.
// The fourth made dark blond hair copper, seen 2026-12-26.)
fn hair_lets(open: f32, tint: vec3<f32>) -> vec3<f32> {
    let times = -log(0.95 * pow(clamp(tint, vec3<f32>(1.0e-4), vec3<f32>(1.0)), vec3<f32>(0.125))) / HAIR_TAKES;
    return pow(vec3<f32>(max(open, 1.0e-4)), times) * smoothstep(0.0, 0.2, open);
}

// The same for the light from all round. (The outermost strands see half of it: the head has the other.) Whatever the
// hair's colour: black hair is seen by what its strands mirror, and that comes straight, not through its fellows. (It was dimmed
// as if it came through them, and an afro at 20:00 was a hole in the picture, seen 2026-12-26.)
fn hair_open() -> f32 {
    return hair_lets(clamp(HAIR_SEEN * (2.0 * g_through.x + length(g_through.yzw)), 0.0, 1.0), vec3<f32>(0.4)).x;
}

// `outside` is how much of the light comes straight, for what the strands mirror; `through` what has come by other strands,
// for what goes on through them.
fn strand_lobes(l: vec3<f32>, v: vec3<f32>, tint: vec3<f32>, outside: vec3<f32>, through: vec3<f32>) -> vec3<f32> {
    let si = clamp(dot(l, g_strand), -1.0, 1.0);
    let so = clamp(dot(v, g_strand), -1.0, 1.0);
    let coco = sqrt((1.0 - si * si) * (1.0 - so * so));
    // Round the strand from the light to the eye, and how far both lean along it.
    let phi = clamp((dot(l, v) - si * so) / max(coco, 1.0e-4), -1.0, 1.0);
    let half_phi = sqrt(0.5 + 0.5 * phi);
    let lean = max(sqrt(clamp(0.5 + 0.5 * (coco + si * so), 0.0, 1.0)), 0.05);
    // The scales' tilt moves the first lobe toward the root and the others toward the tip.
    let off = (vec3<f32>(si + so) - vec3<f32>(-0.12, 0.06, 0.18)) / g_strand_wide;
    let along = exp(-0.5 * off * off) / (g_strand_wide * 2.5066);
    let r = 0.25 * half_phi * strand_fresnel(sqrt(clamp(0.5 + 0.5 * dot(l, v), 0.0, 1.0)));
    let bend = 1.0 / (1.19 / lean + 0.36 * lean);
    let h = min(half_phi * (1.0 + bend * (0.6 - 0.8 * phi)), 1.0);
    let into = 1.0 - strand_fresnel(lean * sqrt(1.0 - h * h));
    let tt = into * into * exp(-3.65 * phi - 3.98) * pow(tint, vec3<f32>(0.5 * sqrt(1.0 - h * h * bend * bend) / lean));
    let back = strand_fresnel(0.5 * lean);
    let trt = (1.0 - back) * (1.0 - back) * back * exp(17.0 * phi - 16.78) * pow(tint, vec3<f32>(0.8 / lean));
    return (vec3<f32>(along.x * r) + along.z * trt) * outside + along.y * tt * through;
}

// One light on a head of hair: what its strands throw on among each other comes out softly, past the edge of the
// shade too; and each strand's own shine. Hair that is not told how much light reaches it (g_through) lets none shine through
// from behind the head, where not every lamp's shadow is known.
fn hair_light(l: vec3<f32>, color: vec3<f32>, strength: f32, n: vec3<f32>, v: vec3<f32>, albedo: vec3<f32>) -> vec3<f32> {
    let nl = dot(n, l);
    let si = dot(l, g_strand);
    let round = sqrt(max(1.0 - si * si, 0.0));
    let tint = max(albedo, vec3<f32>(1.0e-4));
    if (g_through.x >= 0.0) {
        // The numbers are the mean of all the hair in 6 mm, and what one sees of it is its outside. (Taken as they are, every
        // coil of an afro lay in the shade of the ones behind it, and by lamplight it was a black shape, seen 2026-12-26.)
        let open = min(HAIR_SEEN * hair_reached(l), 1.0);
        let lets = hair_lets(open, tint);
        // Among strands light turns a little at each, so what they throw on wraps half way round.
        let soft = max(nl + 0.5, 0.0) / 2.25;
        let shine = strand_lobes(l, v, tint, vec3<f32>(open), lets) * round;
        // The colour they chose is the whole head's, after all its strands: tinted here once more, blond came out copper.
        return (albedo / PI * (soft * dot(lets, vec3<f32>(0.3333))) + shine) * (color * strength);
    }
    let soft = max(nl + 0.25, 0.0) / 1.5625;
    let known = vec3<f32>(smoothstep(-0.7, -0.1, nl));
    return (albedo / PI * soft + strand_lobes(l, v, tint, known, known) * round) * (color * strength);
}

// How rough a mirror is that spreads what stands round it as the strands do. The first lobe's width is of two angles
// added, twice a facet's lean, and side by side the strands are round.
fn hair_rough() -> f32 {
    return min(sqrt(0.1 + 0.7 * g_strand_wide.x), 1.0);
}

// One light on a surface with a finish: the lamp stands at `lamp`, `dist` off, `panel` its shape
// (shiny_lamp), all 0 for the Sun.
fn finish_light(p: vec3<f32>, flat_n: vec3<f32>, l: vec3<f32>, color: vec3<f32>, strength: f32, n: vec3<f32>,
    v: vec3<f32>, albedo: vec3<f32>, metallic: f32, roughness: f32, f0: vec3<f32>, ao: f32,
    lamp: vec3<f32>, dist: f32, panel: vec4<f32>) -> vec3<f32> {
    if (g_strand_wide.x > 0.0) {
        return hair_light(l, color, strength, n, v, albedo);
    }
    let h = normalize(v + l);
    let nl = dot(n, l);
    let hv = max(dot(h, v), 0.0);
    var out = vec3<f32>(0.0);
    if (g_sheen.w > 0.0) {
        let nv = max(dot(n, v), 0.001);
        let lit = max(nl, 0.0);
        let left = 1.0 - g_sheen.r * cloth_all_round(nv, g_sheen.w);
        out = (albedo * left / PI + g_sheen.rgb * cloth_lobe(max(dot(n, h), 0.0), lit, nv, g_sheen.w)) * (color * strength * lit);
    } else {
        out = evaluate_light(l, color, strength, n, v, albedo * select(1.0, 0.0, g_soft_low > 0.0), metallic, roughness, f0) * (1.0 - g_oil.x);
        if (g_oil.x > 0.0) {
            out = out + evaluate_light(l, color, strength, n, v, vec3<f32>(0.0), metallic, g_oil.y, f0) * g_oil.x;
        }
        if (g_soft_low > 0.0) {
            out = out + (vec3<f32>(1.0) - fresnel_schlick(hv, f0)) * albedo / PI * color * strength * soft_edge(dot(n + g_soft_lean, l), g_soft);
        }
    }
    if (g_coat.x > 0.0) {
        let clear = vec3<f32>(g_coat.z);
        out = out * (vec3<f32>(1.0) - fresnel_schlick(hv, clear) * g_coat.x);
        out = out + shiny_lamp(p, flat_n, g_coat_n, v, vec3<f32>(0.0), 0.0, g_coat.y, clear, ao, lamp, l, dist, color, strength, panel) * g_coat.x;
    }
    return out;
}

// ── LIGHT ON A FACE ── (2026-12-28; the operator: "closer to photorealistic looking".) Each place on a head is told which part of
// the world it sees past the face's own nose and brows, the collar, the hat and the hair, as a cone (skin_light.rs says how).
// A shadow picture has steps and shows the 6 mm faces a head is made of, and it is taken from one point, where aboard the light is
// a strip half the sky long; the cone has neither. What is further off than `skin_reach` still comes from the pictures.
// LOCKSTEP with skin_light.rs: SELF_M, LOWER_M, `reach`, EDGE, `sees`; with animation.rs: SCALP_DEEP_M.
const SKIN_SELF: f32 = 0.36;
const SKIN_LOWER: f32 = 0.14;
const SKIN_EDGE: f32 = 0.25;
const SKIN_SCALP_M: f32 = 0.02;
// The strip is taken as this many places along it, each beside its middle by turns.
const SKIN_STRIP: i32 = 6;
// The way it is most open, how much of the light goes by the cone (0: none of it), and the cosine of how wide it is.
var<private> g_cone: vec4<f32> = vec4<f32>(0.0, 1.0, 0.0, 0.0);
// What of the light its own face keeps from a place comes to it off the skin beside, by colour (SKIN_BESIDE of the skin's own).
var<private> g_beside: vec3<f32> = vec3<f32>(0.0);
var<private> g_cone_cos: f32 = -2.0;
// WHERE THE TOLD SHADE ENDS, on the chest and the back, the pictures take over: both answers are worked out in full and then mixed by
// the share. (Until 2027-01-01 the share moved the place the picture was asked about, so at one share it came out past the jaw all at once: dark
// islands with hard edges on a chest far too light, BUG-933.) Ways that lean apart within a triangle are a little short between its
// corners: from this long on it is all told.
const SKIN_ALL: f32 = 0.85;
// The light in a fold has been on skin before and is redder for it.
var<private> g_fold: vec3<f32> = vec3<f32>(1.0);

// How far toward a light the pictures are asked from for this place: past the whole head, which stands the further over it the lower it is.
fn skin_reach() -> f32 {
    return SKIN_SELF + (1.0 - g_cone.w) * SKIN_LOWER;
}

// Take up what a corner of a head's skin or of its eyes was told: whether it was.
fn skin_told(told: vec4<f32>) -> bool {
    let long = length(told.yzw);
    let eye = material.finish[0].x == FINISH_EYE;
    // (The showcase's `skin_light` 0, where each kind of finish has a lane to spare.)
    let off = select(material.finish[0].z, material.finish[23].x, eye) > 0.5;
    if (long <= 0.01 || off || (material.finish[0].x != FINISH_SKIN && !eye)) {
        return false;
    }
    g_cone = vec4<f32>(normalize((obj_model() * vec4<f32>(told.yzw, 0.0)).xyz), min(long / SKIN_ALL, 1.0));
    g_cone_cos = told.x;
    return true;
}

// How far inside the hairline of grown hair a corner of the scalp was told it lies, metres.
fn skin_inside(told: vec4<f32>) -> f32 {
    return clamp((length(told.yzw) - 1.0) / 0.8, 0.0, 1.0) * SKIN_SCALP_M;
}

// Half of what the skin beside throws back goes to the place in the fold, the other half out into the open (an estimate).
const SKIN_BESIDE: f32 = 0.5;

// How much of a light in the way `l` gets past the face to this place, by colour: under the skin it goes on into the shade, the
// red furthest. For a light whose picture is asked about from `skin_reach` on.
fn skin_cone(l: vec3<f32>) -> vec3<f32> {
    let edge = vec3<f32>(SKIN_EDGE) + g_soft;
    let seen = smoothstep(vec3<f32>(g_cone_cos) - edge, vec3<f32>(g_cone_cos) + edge, vec3<f32>(dot(g_cone.xyz, l)));
    return mix(seen, vec3<f32>(1.0), g_beside);
}

// The same for a light without a picture: as much of it as is told.
fn skin_sees(l: vec3<f32>) -> vec3<f32> {
    if (g_cone.w <= 0.0) {
        return vec3<f32>(1.0);
    }
    return mix(vec3<f32>(1.0), skin_cone(l), g_cone.w);
}

// How much of all round comes in by a cone of cosine `c` whose way leans from the skin's own by cosine `d`, each way by how squarely its
// light falls: also where the skin's horizon cuts the cone (Lagarde and de Rousiers 2014, "Moving Frostbite to PBR", 4.7.2: a sphere
// light at the horizon). Past a half it is all but the cone opposite. LOCKSTEP with skin_light.rs `cap_open`.
fn cap_open(c: f32, d: f32) -> f32 {
    let e = min(abs(c), 0.9999);
    let f = select(d, -d, c < 0.0);
    let s2 = 1.0 - e * e;
    let s = sqrt(s2);
    let t = sqrt(max(1.0 - f * f, 1.0e-6));
    let x = e / s;
    let y = clamp(-x * f / t, -1.0, 1.0);
    let q = t * sqrt(1.0 - y * y);
    let cut = ((f * acos(y) - x * q) * s2 + atan2(q, x)) / PI;
    let part = select(select(cut, 0.0, f <= -s), s2 * f, f >= s);
    return select(part, 1.0 - part, c < 0.0);
}

// How much it sees of all round it, each way by how squarely the light from there falls on it. The cone's edge is soft: a little narrower and
// a little wider, and half of each. (Until 2027-01-01 a cone the skin's own horizon cuts counted too little, and one level with it
// nothing: a black line under every jaw, BUG-939.)
const SKIN_SPREAD: f32 = 0.112;
fn skin_open(n: vec3<f32>) -> f32 {
    let d = dot(n, g_cone.xyz);
    return mix(1.0, clamp(0.5 * (cap_open(g_cone_cos - SKIN_SPREAD, d) + cap_open(g_cone_cos + SKIN_SPREAD, d)), 0.0, 1.0), g_cone.w);
}

// Light from all round that comes into a fold goes from skin to skin (Jimenez and others 2016, "Practical Real-Time Strategies for
// Accurate Indirect Occlusion": the fit of many bounces by the colour). Over what `open` alone leaves.
fn skin_fold(open: f32, albedo: vec3<f32>) -> vec3<f32> {
    let a = 2.0404 * albedo - vec3<f32>(0.3324);
    let b = -4.7951 * albedo + vec3<f32>(0.6417);
    let c = 2.7552 * albedo + vec3<f32>(0.6903);
    return max(vec3<f32>(1.0), (open * a + b) * open + c);
}

// The way the light from all round is asked for: half way from the skin's own to the open side's.
fn skin_looks(n: vec3<f32>) -> vec3<f32> {
    return normalize(mix(n, g_cone.xyz, 0.5 * g_cone.w));
}

// The strip of light over a ring's deck on a face, all its length of it (`ring_along` has the geometry): the parts of it
// this place sees, and its long shine on the skin's two films. `color` is what falls on the floor.
fn skin_strip(p: vec3<f32>, color: vec3<f32>, n: vec3<f32>, v: vec3<f32>, albedo: vec3<f32>, roughness: f32, f0: vec3<f32>) -> vec3<f32> {
    let strip = camera.ring_shade[2];
    let along = normalize(camera.ring_light[1].xyz);
    let to_axis = camera.ring_light[0].xyz - p;
    let t = -dot(to_axis, along);
    let to = to_axis + along * t;
    let r = max(length(to), 1.0);
    let up = to / r;
    let side = cross(up, along) * (0.5 * strip.w / r);
    // Its two ends as sines from overhead: by the sine each part of it sends as much.
    let a = (strip.x - t) / r;
    let b = (strip.y - t) / r;
    let s0 = a * inverseSqrt(1.0 + a * a);
    let s1 = b * inverseSqrt(1.0 + b * b);
    var soft = vec3<f32>(0.0);
    var floor_gets = 0.0;
    for (var k = 0; k < SKIN_STRIP; k++) {
        let s = mix(s0, s1, (f32(k) + 0.5) / f32(SKIN_STRIP));
        let c = sqrt(max(1.0 - s * s, 0.0));
        let l = normalize(up * c + along * s + side * select(-1.0, 1.0, (k & 1) == 1));
        soft = soft + soft_edge(dot(n + g_soft_lean, l), g_soft) * skin_cone(l);
        floor_gets = floor_gets + c;
    }
    let whole = max(0.5 * (asin(s1) - asin(s0) + s1 * sqrt(max(1.0 - s1 * s1, 0.0)) - s0 * sqrt(max(1.0 - s0 * s0, 0.0))), 1.0e-3);
    var out = (vec3<f32>(1.0) - fresnel_schlick(max(dot(n, v), 0.0), f0)) * albedo / PI * color * soft / max(floor_gets, 1.0e-3);
    out = out + strip_shine(up, along, vec3<f32>(s0, s1, whole), color, n, v, roughness, f0) * (1.0 - g_oil.x);
    if (g_oil.x > 0.0) {
        out = out + strip_shine(up, along, vec3<f32>(s0, s1, whole), color, n, v, g_oil.y, f0) * g_oil.x;
    }
    if (g_coat.x > 0.0) {
        let clear = vec3<f32>(g_coat.z);
        out = out * (vec3<f32>(1.0) - fresnel_schlick(max(dot(g_coat_n, v), 0.0), clear) * g_coat.x);
        out = out + strip_shine(up, along, vec3<f32>(s0, s1, whole), color, g_coat_n, v, g_coat.y, clear) * g_coat.x;
    }
    return out;
}

// The strip's shine on one film, `ends` being its two ends and all of it as skin_strip has them.
fn strip_shine(up: vec3<f32>, along: vec3<f32>, ends: vec3<f32>, color: vec3<f32>, n: vec3<f32>, v: vec3<f32>, roughness: f32, f0: vec3<f32>) -> vec3<f32> {
    // The place along it that is nearest to the mirrored way, and how much more of it the lobe takes in than of one point.
    // (GGX added up along a line: pi times its width there. The floor's light is what the strip is measured by.)
    let mirrored = reflect(-v, n);
    let high = dot(mirrored, up);
    let far = dot(mirrored, along);
    var s = far / max(length(vec2<f32>(high, far)), 1.0e-4);
    s = clamp(select(sign(far), s, high > 0.0), ends.x, ends.y);
    let c = sqrt(max(1.0 - s * s, 0.0));
    let l = up * c + along * s;
    let h = normalize(l + v);
    let nh = clamp(dot(n, h), 0.0, 1.0);
    let square = roughness * roughness;
    let by = PI * sqrt(square * square + 1.0 - nh * nh) * c / ends.z;
    return evaluate_light(l, color * skin_sees(l), min(by, 1.0), n, v, vec3<f32>(0.0), 0.0, roughness, f0);
}

// The Sun (or the Moon, or a ring's sunline) through a thin part: an ear, a nostril, a finger against the
// light. How thick it is there is how far this place lies behind the nearest thing in the near view of the
// shadows, 1.6 cm a texel. (Jimenez and others 2010, "Real-Time Realistic Skin Translucency".)
fn finish_through(p: vec3<f32>, l: vec3<f32>, color: vec3<f32>, strength: f32, n: vec3<f32>, albedo: vec3<f32>) -> vec3<f32> {
    // As much goes in on the far side as faces the light there: like the near side turned about.
    let behind = max(-dot(n, l), 0.0);
    let near = u32(shadow_table[0].z + 0.5);
    if (g_spread.x <= 0.0 || behind <= 0.0 || near == 0u) {
        return vec3<f32>(0.0);
    }
    // (A head close by has a finer one.)
    let head = head_view_at(p);
    let row = select(u32(shadow_table[0].y + 0.5) + (near - 1u) * SHADOW_VIEW_ROWS, u32(head.x), head.y > 0.5);
    let there = behind_what(row, p - n * 0.001, vec2<f32>(0.0));
    if (there.x <= 0.0 || there.y > 0.95) {
        return vec3<f32>(0.0);
    }
    return albedo / PI * color * strength * behind * soft_through(there.x, g_spread);
}

// What a clear layer or skin's oil mirrors of the world round it. Where the reflections pass follows it is left the
// surface, as any glossy one (`surf_ambient`), so an eye has the room's window in it and a cheek the lawn's light;
// where it does not (a mirror's own picture, a camera's screen, the setting off) the bare room or the deck does.
fn finish_mirror(p: vec3<f32>, flat_n: vec3<f32>, n: vec3<f32>, v: vec3<f32>, roughness: f32, f0: vec3<f32>, ao: f32,
    indirect: vec3<f32>, under_sky: bool, room: i32, deck: vec4<f32>, follows: bool) -> vec3<f32> {
    if (follows) {
        return surf_ambient(p, flat_n, n, v, vec3<f32>(0.0), 0.0, roughness, f0, ao, indirect, under_sky, room, deck);
    }
    return shiny_ambient(p, flat_n, n, v, vec3<f32>(0.0), 0.0, roughness, f0, ao, indirect, room, deck);
}

// The light from all round. `chalk` is what the surface would send back with no finish. Until 2026-12-25 skin's
// shine was the light on it over again, the same whichever way it was seen from, and a face in the shade was flat.
fn finish_ambient(chalk: vec3<f32>, p: vec3<f32>, flat_n: vec3<f32>, n: vec3<f32>, v: vec3<f32>, roughness: f32,
    f0: vec3<f32>, ao: f32, indirect: vec3<f32>, under_sky: bool, room: i32, deck: vec4<f32>, follows: bool) -> vec3<f32> {
    var out = chalk;
    let nv = clamp(dot(n, v), 0.001, 1.0);
    if (g_sheen.w > 0.0) {
        let s = g_sheen.rgb * cloth_all_round(nv, g_sheen.w);
        out = out * (1.0 - s.r) + s * indirect * ao;
    } else if (g_oil.x > 0.0) {
        // Its two films as one, as rough as both together.
        let r = mix(roughness, g_oil.y, g_oil.x);
        let e = env_brdf(r, nv);
        out = out * (vec3<f32>(1.0) - f0 * e.x - vec3<f32>(e.y)) * g_fold;
        // (What it mirrors stands where the mirrored way goes, past the nose or not.)
        out = out + skin_sees(reflect(-v, n)).g * finish_mirror(p, flat_n, n, v, r, f0, ao, indirect, under_sky, room, deck, follows);
    } else if (g_strand_wide.x > 0.0) {
        // Off the outside of the strands. (`n` stands square to them, so what is mirrored lies on their cone.)
        let r = hair_rough();
        let e = env_brdf(r, nv);
        out = out * (1.0 - f0.x * e.x - e.y);
        // What is mirrored is dimmed as much as the rest and no more: a flat floor in a corner mirrors the corner (shiny_open),
        // a strand among others the open side.
        out = out + ao * finish_mirror(p, flat_n, n, v, r, f0, 1.0, indirect, under_sky, room, deck, follows);
    }
    if (g_coat.x > 0.0) {
        let e = env_brdf(g_coat.y, clamp(dot(g_coat_n, v), 0.001, 1.0));
        out = out * (1.0 - (g_coat.z * e.x + e.y) * g_coat.x);
        out = out + skin_sees(reflect(-v, g_coat_n)).g * finish_mirror(p, flat_n, g_coat_n, v, g_coat.y, vec3<f32>(g_coat.z), ao, indirect, under_sky, room, deck, follows) * g_coat.x;
        g_surf_seen = g_surf_seen * g_coat.x;
    }
    return out;
}

// ── AN IRIS ── (2026-12-25; the operator: "the iris look rather simple instead of high res".) Everybody's own, worked out
// here from a number and the colour they chose, so it is as fine as the screen shows it, at any size of the pupil,
// and there is no picture to load. From the pupil out: a brown ruff, fibres that run outward and wander, the
// collarette (a raised zigzag a third of the way out, often of another colour), openings beside it where the fibres
// part, specks of pigment, folds round the rim from opening and closing, and a dark rim that melts into the white.
// Which iris this is: a person's number twice, and one more for the other eye, whose fibres are its own.
var<private> g_iris: i32 = 0;

// A pattern round a ring that meets itself: `turn` is 0 to 1 once round, with `k` cells round it, `y` goes outward.
fn ring_noise(turn: f32, k: i32, y: f32, which: i32) -> f32 {
    let x = turn * f32(k);
    let i = floor(x);
    let j = floor(y);
    let f = vec2<f32>(x - i, y - j);
    let u = f * f * (3.0 - 2.0 * f);
    let a = ((i32(i) % k) + k) % k;
    let b = (a + 1) % k;
    let c = vec2<i32>(g_iris * 1024, i32(j) + which * 64);
    return mix(mix(lattice_hash(c + vec2<i32>(a, 0)), lattice_hash(c + vec2<i32>(b, 0)), u.x),
        mix(lattice_hash(c + vec2<i32>(a, 1)), lattice_hash(c + vec2<i32>(b, 1)), u.x), u.y);
}
fn ridge(v: f32) -> f32 {
    return 1.0 - abs(2.0 * v - 1.0);
}
// Threads, `k` cells round, as sharp as `power`; their average where they are finer than a pixel.
fn iris_threads(turn: f32, k: i32, y: f32, which: i32, power: f32, average: f32, px_turn: f32) -> f32 {
    let fine = smoothstep(0.35, 0.9, px_turn * f32(k));
    if (fine >= 1.0) {
        return average;
    }
    return mix(pow(ridge(ring_noise(turn, k, y, which)), power), average, fine);
}

struct Iris {
    // How high it stands, how much of a pale thread is here, how far inside the collarette, how open.
    high: f32,
    thread: f32,
    inner: f32,
    hole: f32,
    // Beside the collarette's own line, `t` from it.
    off: f32,
}

// At `turn` round and `t` out, 0 the pupil's edge and 1 the rim. A pixel is `px_turn` wide and `px_t` high there.
fn iris_at(turn: f32, t: f32, px_turn: f32, px_t: f32) -> Iris {
    var o: Iris;
    let line = 0.33 + 0.10 * (ring_noise(turn, 16, 0.5, 1) - 0.5) + 0.08 * (ring_noise(turn, 44, 0.5, 2) - 0.5);
    let to = turn + 0.010 * (ring_noise(turn, 14, t * 3.0, 3) - 0.5) + 0.004 * (ring_noise(turn, 38, t * 7.0, 4) - 0.5);
    let s = 0.22 * iris_threads(to, 26, t * 1.2, 5, 1.6, 0.58, px_turn) + 0.30 * iris_threads(to, 70, t * 1.6, 6, 2.2, 0.47, px_turn)
        + 0.28 * iris_threads(to + 0.0024 * t, 150, t * 2.4, 7, 1.8, 0.54, px_turn) + 0.20 * iris_threads(to, 330, t * 4.0, 8, 1.0, 0.67, px_turn);
    let soft = max(px_t, 0.0);
    o.thread = s;
    o.off = t - line;
    o.inner = 1.0 - smoothstep(-0.03 - soft, 0.03 + soft, o.off);
    var z = s * (0.55 + 0.45 * smoothstep(0.0, 0.2, t));
    let edge = 0.045 + soft;
    z = z + 0.55 * (0.045 / edge) * exp(-o.off * o.off / (edge * edge)) * (0.5 + 0.8 * ring_noise(turn, 60, t * 5.0, 9));
    z = z - o.inner * 0.16;
    // Openings where the fibres part: large ones just outside the line, small ones inside it.
    let beside = (o.off - 0.10) / 0.13;
    let large = smoothstep(0.60, 0.74, ring_noise(to, 26, t * 3.2, 10)) * exp(-beside * beside) * (1.0 - smoothstep(0.3, 0.8, px_turn * 26.0));
    let small = 0.5 * smoothstep(0.66, 0.78, ring_noise(to, 60, t * 7.0, 11)) * o.inner * (1.0 - smoothstep(0.3, 0.8, px_turn * 60.0));
    o.hole = large;
    z = z - 0.8 * large - 0.6 * small;
    for (var k = 0; k < 3; k = k + 1) {
        let here = smoothstep(0.42, 0.60, ring_noise(turn, 7, 0.5, 12 + k));
        let w = 0.014 + soft;
        let fold = (t - 0.66 - 0.10 * f32(k) - 0.02 * (ring_noise(turn, 9, 0.5, 15 + k) - 0.5)) / w;
        z = z - 0.20 * (0.014 / w) * here * exp(-fold * fold);
    }
    o.high = z;
    return o;
}

// Its colour, and how its relief leans it, round and outward. `q` is the place on it, millimetres from its middle.
fn iris_look(q: vec2<f32>, pupil: f32, rim: f32, tint: vec3<f32>, px: f32, lean: ptr<function, vec2<f32>>) -> vec3<f32> {
    let r = max(length(q), 1.0e-3);
    let turn = atan2(q.y, q.x) / 6.2831853 + 0.5;
    let wide = rim - pupil;
    let t = (r - pupil) / wide;
    let px_turn = px / (6.2831853 * r);
    let px_t = px / wide;
    let i = iris_at(turn, t, px_turn, px_t);
    let e = max(0.004, 0.5 * px_t);
    let e_turn = e * wide / (6.2831853 * r);
    let per_mm = 1.0 / (e * wide);
    *lean = vec2<f32>(iris_at(turn + e_turn, t, px_turn, px_t).high - i.high, iris_at(turn, t + e, px_turn, px_t).high - i.high) * per_mm;

    // Everybody's own: how far the colour inside the line goes to gold, how many specks, how deep the openings, how dark the rim.
    let own = vec4<f32>(lattice_hash(vec2<i32>(g_iris >> 1u, 9001)), lattice_hash(vec2<i32>(g_iris >> 1u, 9002)), lattice_hash(vec2<i32>(g_iris >> 1u, 9003)), lattice_hash(vec2<i32>(g_iris >> 1u, 9004)));
    let grey = dot(tint, vec3<f32>(0.2126, 0.7152, 0.0722));
    let under = tint * 0.60;
    let pale = mix(tint, vec3<f32>(grey), 0.12) * 1.75;
    let gold = pale * vec3<f32>(1.25, 0.80, 0.42);
    var c = mix(under, pale, clamp(i.thread * 1.3 - 0.12, 0.0, 1.0));
    c = mix(c, tint * 0.30, 0.45 * smoothstep(0.55, 1.0, t));
    let near = i.off / 0.10;
    c = mix(c, gold, (0.15 + 0.85 * own.x * own.x) * clamp(i.inner * 0.85 + 0.5 * exp(-near * near), 0.0, 1.0) * (0.55 + 0.45 * ring_noise(turn, 40, t * 4.0, 18)));
    let speck = value_noise(q * 2.2 + vec2<f32>(f32(g_iris % 64) * 17.0, 3.0)) * 0.75 + ring_noise(turn, 120, t * 14.0, 19) * 0.25;
    c = mix(c, pale * vec3<f32>(0.42, 0.24, 0.12), smoothstep(0.66, 0.86, speck) * own.y * 0.8 * (1.0 - smoothstep(0.12, 0.45, px)));
    c = mix(c, tint * 0.10, (0.35 + 0.5 * own.z) * i.hole);
    c = c * (0.45 + 0.95 * clamp(i.high, -0.4, 1.3));
    // The rim, and the ruff round the pupil.
    c = c * (1.0 - (0.70 + 0.2 * own.w) * smoothstep(0.78, 1.0, r / rim + 0.03 * (ring_noise(turn, 30, 0.5, 20) - 0.5)));
    let beads = r - pupil * (1.0 + 0.02 * (ring_noise(turn, 90, 0.5, 21) - 0.5));
    let ruff = (beads - 0.07) / (0.08 + 0.5 * px);
    c = mix(c, vec3<f32>(0.030, 0.016, 0.009) * (0.5 + 1.1 * ring_noise(turn, 130, 0.5, 22)), 0.9 * (0.08 / (0.08 + 0.5 * px)) * exp(-ruff * ruff));
    let blur = 0.05 + 0.5 * px;
    return c * smoothstep(-blur, blur, beads);
}

// The white is never white: fine vessels run in from the corners, and beside the iris it is greyer.
fn eye_white(mm: vec2<f32>, off: f32, rim: f32, white: vec3<f32>, px: f32) -> vec3<f32> {
    let own = 0.5 + lattice_hash(vec2<i32>(g_iris >> 1u, 9005));
    let at = mm * vec2<f32>(0.52, 0.72) + vec2<f32>(f32(g_iris % 64) * 31.0, 0.0);
    let bend = value_noise(at * 0.55 + 7.0) * 2.6;
    let large = pow(ridge(value_noise(at + vec2<f32>(bend, bend * 0.6))), 22.0);
    let small = pow(ridge(value_noise(at * 2.3 + vec2<f32>(bend * 1.4, 5.0))), 18.0);
    let far = smoothstep(1.05, 1.75, off / rim);
    // Finer than a pixel they are a blush.
    let red = mix(large * 0.36 + small * 0.20, 0.07, smoothstep(0.15, 0.6, px)) * own * (0.2 + 0.8 * far);
    return white * (vec3<f32>(1.0) - red * vec3<f32>(0.22, 0.75, 0.75)) * (1.0 - 0.22 * (1.0 - smoothstep(0.98, 1.35, off / rim)));
}

// How far `m` lies above a lid's edge, millimetres: the edge is flat at its furthest point and falls away to the corner.
fn lid_off(m: vec2<f32>, most: vec2<f32>, corner: vec2<f32>, power: f32) -> f32 {
    let s = clamp((m.x - most.x) / (corner.x - most.x), 0.0, 1.2);
    let fall = pow(s, power - 1.0) * (corner.y - most.y);
    let slope = power * fall / (corner.x - most.x);
    return (m.y - most.y - fall * s) / sqrt(1.0 + slope * slope);
}

// An eye's own picture. The uv is the ball laid flat round its front (scripts/gen-makehuman-body.js), so how far
// out a point lies says how far round the ball it is; a near person's x goes to the nose on both eyes
// (crates/humanity-animation/src/eyes.rs).
fn eye_look(uv: vec2<f32>, uv_dx: vec2<f32>, uv_dy: vec2<f32>, wp_dx: vec3<f32>, wp_dy: vec3<f32>,
    n: vec3<f32>, v: vec3<f32>) -> Finished {
    let ball = material.finish[2].x; // millimetres, like every length here
    let iris = material.finish[2].y;
    let cornea = material.finish[2].z;
    let tint = material.finish[4].rgb;
    let flat = uv - vec2<f32>(0.5);
    let off = length(flat);
    let away = off * 2.0 * PI;
    let across = ball * sin(min(away, PI * 0.5));
    let toward = flat / max(off, 1.0e-6);
    let px = max(length(uv_dx), length(uv_dy)) * 2.0 * PI * ball;
    // Where the ball goes as the flat map goes out from the middle (the map's own two ways, from what one
    // pixel across and one down change; both times the same number, which falls out).
    let along_u = wp_dx * uv_dy.y - wp_dy * uv_dx.y;
    let along_v = wp_dy * uv_dx.x - wp_dx * uv_dy.x;
    var out_n = (along_u * toward.x + along_v * toward.y) * sign(uv_dx.x * uv_dy.y - uv_dx.y * uv_dy.x);
    out_n = out_n - n * dot(out_n, n);
    out_n = out_n / max(length(out_n), 1.0e-9);
    let ahead = normalize(n * cos(away) - out_n * sin(away));
    let outward = normalize(n * sin(away) + out_n * cos(away));
    // The map of one of the two eyes lies the other way round.
    let hand = select(-1.0, 1.0, dot(cross(along_u, along_v), n) > 0.0);
    let side = cross(ahead, outward) * hand;
    g_iris = i32(material.finish[4].w) * 2 + select(0i, 1i, hand > 0.0);

    // The cornea bulges: a smaller ball, met with the white over a millimetre.
    let on = 1.0 - smoothstep(iris - 0.6, iris + 0.6, across);
    let lean = min(across / cornea, 0.95);
    let dome = normalize(ahead * sqrt(1.0 - lean * lean) + outward * lean);
    g_coat_n = normalize(mix(n, dome, on));

    // What is seen through it lies further in, and the look bends on its way (Snell).
    let bent = refract(-v, dome, 1.0 / material.finish[2].w);
    let deep = max(sqrt(max(cornea * cornea - across * across, 0.0)) - sqrt(max(cornea * cornea - iris * iris, 0.0)), 0.0) + 0.3;
    let run = deep / max(-dot(bent, ahead), 0.2);
    let q = vec2<f32>(across + dot(bent, outward) * run, dot(bent, side) * run);
    let r = max(length(q), 1.0e-3);

    // The pupil, between its two sizes in surface_finishes.ron by how bright what the eyes see is: half way at 1
    // candela a square metre, a dim room (one unit of light here is white paper of 16,300).
    let bright = log2(max(camera.exposure.y, 1.0e-9)) * 0.30103 + 4.2;
    let pupil = mix(material.finish[3].w, material.finish[1].w, 0.5 + 0.5 * tanh(0.4 * bright)) * 0.5;

    let arc = flat * 2.0 * PI * ball;
    var colour = eye_white(arc, across, iris, material.finish[3].rgb, px);
    var facing = n;
    if (on > 0.0) {
        var raised = vec2<f32>(0.0);
        let seen = iris_look(toward * q.x + vec2<f32>(-toward.y, toward.x) * q.y, pupil, iris, tint, px, &raised);
        // The iris is a shallow dish: light from one side lights the other. Its fibres stand up from it.
        let outer = (outward * q.x + side * q.y) / r;
        let around = (side * q.x - outward * q.y) / r;
        let dish = normalize(ahead - outer * (0.25 * smoothstep(0.0, 1.0, r) + 0.1 * raised.y) - around * 0.1 * raised.x);
        colour = mix(colour, seen, on);
        facing = normalize(mix(n, dish, on));
    }

    // Between the lids, where their opening is known (a near person's): the upper lid and its lashes keep the light
    // off, the lower one a little; tears stand along the lower lid and catch the light from above; and in the corner
    // by the nose the eye is pink.
    let nose = material.finish[5].xy * ball;
    if (nose.x > 0.0) {
        // The ball turns behind them: from here on, measured from straight ahead of the head. (`hand` is 1 on the
        // person's right eye, whose nose is to their left.)
        let turned = material.finish[7].xyz * ball;
        let place = arc + vec2<f32>(turned.x * hand + turned.z, turned.y);
        let far = material.finish[5].zw * ball;
        let up = material.finish[6].xy * ball;
        let low = material.finish[6].zw * ball;
        let under = max(-lid_off(place, up, select(far, nose, place.x > up.x), 2.6), 0.0);
        let over = max(lid_off(place, low, select(far, nose, place.x > low.x), 3.2), 0.0);
        let bed = place - nose + vec2<f32>(1.2, 0.0);
        let pink = 1.0 - smoothstep(0.8, 2.1, length(bed * vec2<f32>(0.8, 1.1)));
        let fold = 0.4 * (1.0 - smoothstep(1.5, 5.0, nose.x - place.x));
        colour = mix(colour, material.finish[3].rgb * vec3<f32>(0.92, 0.66, 0.62), fold * (1.0 - pink));
        colour = mix(colour, vec3<f32>(0.46, 0.18, 0.15) * (0.75 + 0.5 * value_noise(place * 2.6)), 0.9 * pink);
        let lash = exp(-under / 2.3);
        // (Where the eye is told what it sees, the lid is in that, and this is the lashes' part alone.)
        colour = colour * (1.0 - mix(0.72, 0.4, g_cone.w) * lash) * (1.0 - 0.35 * exp(-over / 0.9));
        let thin = max(0.2, 0.5 * px);
        let tears = 0.2 / thin * exp(-(over - 0.2) * (over - 0.2) / (thin * thin));
        g_coat_n = normalize(g_coat_n + (outward * toward.y + side * toward.x) * 0.9 * tears);
        g_coat.x = g_coat.x * (1.0 - 0.7 * exp(-under / 1.2));
    }

    g_spread = material.finish[1].xyz * (1.0 - on);
    g_soft = bent_spread(g_spread * g_bend);
    g_soft_out = 0.004;
    g_soft_low = 0.05;
    return Finished(colour, facing, 0.6, 0.0);
}
