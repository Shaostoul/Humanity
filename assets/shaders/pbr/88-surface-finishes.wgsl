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

// Take up the material's finish. Changes the colour and the facing of an eye alone.
fn finish_look(uv: vec2<f32>, uv_dx: vec2<f32>, uv_dy: vec2<f32>, wp_dx: vec3<f32>, wp_dy: vec3<f32>,
    n: vec3<f32>, v: vec3<f32>, albedo: vec3<f32>, roughness: f32) -> Finished {
    var out = Finished(albedo, n, roughness, 0.04);
    let kind = material.finish[0].x;
    g_finish = true;
    g_coat = material.finish[0].yzw;
    g_coat_n = n;
    if (kind == FINISH_CLOTH) {
        let c = material.finish[2];
        let own = dot(albedo, vec3<f32>(0.2126, 0.7152, 0.0722));
        g_sheen = vec4<f32>(vec3<f32>(c.x + c.y * own), c.z);
    }
    if (kind == FINISH_EYE) {
        out = eye_look(uv, uv_dx, uv_dy, wp_dx, wp_dy, n, v);
    } else if (kind == FINISH_SKIN) {
        g_spread = material.finish[1].xyz;
        g_oil = vec2<f32>(material.finish[1].w, material.finish[2].x);
        out.back = material.finish[2].y;
        g_soft = min(g_spread * g_bend, vec3<f32>(0.15));
        g_soft_out = 0.004;
        g_soft_low = 0.05;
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

fn strand_lobes(l: vec3<f32>, v: vec3<f32>, tint: vec3<f32>) -> vec3<f32> {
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
    return vec3<f32>(along.x * r) + along.y * tt + along.z * trt;
}

// One light on a head of hair: what its strands throw on among each other comes out softly, past the edge of the
// shade too (a quarter of the way round, as much less in the full light); and each strand's own shine. Nothing shines
// through from behind the head, where not every lamp's shadow is known.
fn hair_light(l: vec3<f32>, color: vec3<f32>, strength: f32, n: vec3<f32>, v: vec3<f32>, albedo: vec3<f32>) -> vec3<f32> {
    let nl = dot(n, l);
    let si = dot(l, g_strand);
    let soft = max(nl + 0.25, 0.0) / 1.5625;
    let shine = strand_lobes(l, v, max(albedo, vec3<f32>(1.0e-4))) * sqrt(max(1.0 - si * si, 0.0)) * smoothstep(-0.7, -0.1, nl);
    return (albedo / PI * soft + shine) * (color * strength);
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
            out = out + (vec3<f32>(1.0) - fresnel_schlick(hv, f0)) * albedo / PI * color * strength * soft_edge(nl, g_soft);
        }
    }
    if (g_coat.x > 0.0) {
        let clear = vec3<f32>(g_coat.z);
        out = out * (vec3<f32>(1.0) - fresnel_schlick(hv, clear) * g_coat.x);
        out = out + shiny_lamp(p, flat_n, g_coat_n, v, vec3<f32>(0.0), 0.0, g_coat.y, clear, ao, lamp, l, dist, color, strength, panel) * g_coat.x;
    }
    return out;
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
    let there = behind_what(u32(shadow_table[0].y + 0.5) + (near - 1u) * SHADOW_VIEW_ROWS, p - n * 0.001, vec2<f32>(0.0));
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
        out = out * (vec3<f32>(1.0) - f0 * e.x - vec3<f32>(e.y));
        out = out + finish_mirror(p, flat_n, n, v, r, f0, ao, indirect, under_sky, room, deck, follows);
    } else if (g_strand_wide.x > 0.0) {
        // Off the outside of the strands. (`n` stands square to them, so what is mirrored lies on their cone.)
        let r = hair_rough();
        let e = env_brdf(r, nv);
        out = out * (1.0 - f0.x * e.x - e.y);
        out = out + finish_mirror(p, flat_n, n, v, r, f0, ao, indirect, under_sky, room, deck, follows);
    }
    if (g_coat.x > 0.0) {
        let e = env_brdf(g_coat.y, clamp(dot(g_coat_n, v), 0.001, 1.0));
        out = out * (1.0 - (g_coat.z * e.x + e.y) * g_coat.x);
        out = out + finish_mirror(p, flat_n, g_coat_n, v, g_coat.y, vec3<f32>(g_coat.z), ao, indirect, under_sky, room, deck, follows) * g_coat.x;
        g_surf_seen = g_surf_seen * g_coat.x;
    }
    return out;
}

// ── AN EYE ──
// The ball is generated (scripts/gen-makehuman-body.js), its uv the ball laid flat round its front: the way
// out from the middle, half a unit to the back. Everything on it is worked out here: the white, the edge of
// the iris, the iris set back behind the clear dome of the cornea, and the pupil, wide in the dark.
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
    // Where the ball goes as the flat map goes out from the middle (the map's own two ways, from what one
    // pixel across and one down change; both times the same number, which falls out).
    let det = uv_dx.x * uv_dy.y - uv_dx.y * uv_dy.x;
    var out_n = ((wp_dx * uv_dy.y - wp_dy * uv_dx.y) * toward.x + (wp_dy * uv_dx.x - wp_dx * uv_dy.x) * toward.y) * sign(det);
    out_n = out_n - n * dot(out_n, n);
    out_n = out_n / max(length(out_n), 1.0e-9);
    let ahead = normalize(n * cos(away) - out_n * sin(away));
    let outward = normalize(n * sin(away) + out_n * cos(away));

    // The cornea bulges: a smaller ball, met with the white over a millimetre.
    let on = 1.0 - smoothstep(iris - 0.6, iris + 0.6, across);
    let lean = min(across / cornea, 0.95);
    let dome = normalize(ahead * sqrt(1.0 - lean * lean) + outward * lean);
    g_coat_n = normalize(mix(n, dome, on));

    // What is seen through it lies further in, and the look bends on its way (Snell).
    let bent = refract(-v, dome, 1.0 / material.finish[2].w);
    let deep = max(sqrt(max(cornea * cornea - across * across, 0.0)) - sqrt(max(cornea * cornea - iris * iris, 0.0)), 0.0) + 0.3;
    let run = deep / max(-dot(bent, ahead), 0.2);
    let q = vec2<f32>(across + dot(bent, outward) * run, dot(bent, cross(ahead, outward)) * run);
    let r = length(q);
    let way = (toward * q.x + vec2<f32>(-toward.y, toward.x) * q.y) / max(r, 1.0e-4);

    // The pupil, between its two sizes in surface_finishes.ron by how bright what the eyes see is: half way at 1
    // candela a square metre, a dim room (one unit of light here is white paper of 16,300).
    let bright = log2(max(camera.exposure.y, 1.0e-9)) * 0.30103 + 4.2;
    let pupil = mix(material.finish[3].w, material.finish[1].w, 0.5 + 0.5 * tanh(0.4 * bright)) * 0.5;

    // Its fibres run out from the pupil, and a ruff goes round a third of the way.
    let fine = 1.0 - smoothstep(0.1, 0.5, max(length(wp_dx), length(wp_dy)) * 1000.0);
    let threads = mix(0.5, value_noise(way * 19.0 + vec2<f32>(r * 0.35)) * 0.65 + value_noise(way * 47.0 - vec2<f32>(r * 0.2)) * 0.35, fine);
    let ruff = exp(-pow((r - mix(pupil, iris, 0.35)) / 0.6, 2.0));
    var colour = tint * (0.55 + 0.9 * threads + 0.25 * ruff);
    colour = colour * (1.0 - 0.75 * smoothstep(iris - 1.1, iris, r));
    colour = colour * smoothstep(pupil - 0.12, pupil + 0.12, r);

    // The iris is a shallow dish: light from one side lights the other.
    let dish = normalize(ahead - (outward * q.x + cross(ahead, outward) * q.y) / max(r, 0.01) * 0.25 * smoothstep(0.0, 1.0, r));
    g_spread = material.finish[1].xyz * (1.0 - on);
    g_soft = min(g_spread * g_bend, vec3<f32>(0.15));
    g_soft_out = 0.004;
    g_soft_low = 0.05;
    return Finished(mix(material.finish[3].rgb, colour, on), normalize(mix(n, dish, on)), 0.6, 0.0);
}
