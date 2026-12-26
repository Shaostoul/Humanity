// ── LEAVES AND GRASS IN THE LIGHT (2026-12-25, renderer/leaves.rs, docs/design/lighting.md section 2.4e) ──
//
// A leaf is a thin sheet. What falls on its near side it sends back, and what falls on its far side comes through it, as evenly
// spread and about as strong. Until now only a little of the Sun's did, so a leaf seen from its shaded side was all but black
// under a sky full of light, and a lawn a flat green. Three things, each its own bit of camera.leaves[0].w
// (data/lighting/leaves.ron says how much of each, and which level of Settings has which):
//   LEAF_THROUGH  the light on a leaf's far side comes through it: the key light's, the sky's and the ground's, every lamp's
//   LEAF_SHADE    a leaf deep in a plant sees less of the sky and of the ground (renderer/leaf_depth.rs told its corners how much),
//                 and grass beside a wall or under a tree less than grass in the open
//   LEAF_SHEEN    leaves shine as their skin does, and each blade of a lawn by the way its own face looks
// The class entries (90-fragment-main.wgsl) say what a fragment is with `leaf_is` and `blade_is`, and frag_tail
// (80-fragment-shared.wgsl) and the streets' lamps (87) light it so.
const LEAF_THROUGH: u32 = 1u;
const LEAF_SHADE: u32 = 2u;
const LEAF_SHEEN: u32 = 4u;
fn leaves_have(part: u32) -> bool {
    return (u32(camera.leaves[0].w) & part) != 0u;
}

// Whether this is grass: a lawn's blades and petals, or the planet's (type 23).
fn is_grass(material_type: f32) -> bool {
    return material_type >= 22.5 && material_type < 23.5;
}

// What of the light on its far side this fragment passes on, by colour, over pi as its own colour is (0: it is no leaf).
var<private> g_through: vec3<f32> = vec3<f32>(0.0);
// The way its near side looks: a leaf's own direction. A blade of a lawn is lit as the ground under it is, and this is its own.
var<private> g_leaf_n: vec3<f32> = vec3<f32>(0.0);
// How much of the overhead (x) and of the sunlit ground (yzw) it sees, before it and behind it.
var<private> g_open: vec4<f32> = vec4<f32>(RING_PLANT_SEEN);
var<private> g_open_back: vec4<f32> = vec4<f32>(RING_PLANT_SEEN);
// The same where it was told, 1 where it was not: what is left of a room's light and of a planet's sky, from above and from below.
var<private> g_deep: vec2<f32> = vec2<f32>(1.0);
// How rough the skin is that shines by g_leaf_n and not by the direction it is lit by (0: none, all shine by that one).
var<private> g_blade: f32 = 0.0;

// What a leaf or a petal of this colour passes on. A green leaf's green comes from what it takes out of the light, twice as much
// out of what goes through it, so that is yellower; a petal is the same from both sides. Never more than is left of the light.
fn leaf_passes(albedo: vec3<f32>) -> vec3<f32> {
    let green = clamp((albedo.g / max(max(albedo.r, albedo.b), 1.0e-4) - 1.0) * 5.0, 0.0, 1.0);
    return min(albedo * mix(vec3<f32>(camera.leaves[1].z), camera.leaves[0].rgb, green), max(vec3<f32>(0.95) - albedo, vec3<f32>(0.0)));
}

// This fragment is a leaf, its near side looking along `n`; `told` are its corners' four numbers (`leaf_depth::tell`; 0: not told).
fn leaf_is(n: vec3<f32>, albedo: vec3<f32>, told: vec4<f32>) {
    g_leaf_n = n;
    if (leaves_have(LEAF_THROUGH)) {
        g_through = leaf_passes(albedo);
    }
    if (told.x > 0.0 && leaves_have(LEAF_SHADE)) {
        g_open = told.xyyy;
        g_open_back = told.zwww;
        g_deep = told.xy;
    }
}

// This fragment is a blade of a lawn, lit by `n` as the ground is; `own` is its own direction, w = 1 where it was told.
fn blade_is(n: vec3<f32>, own: vec4<f32>, albedo: vec3<f32>) {
    leaf_is(n, albedo, vec4<f32>(0.0));
    if (own.w > 0.5) {
        g_leaf_n = normalize(own.xyz);
        if (leaves_have(LEAF_SHEEN)) {
            g_blade = camera.leaves[1].y;
        }
    }
}

// The key light through a leaf where LEAF_THROUGH is off: a lobe about the light's own way, a part of it from square behind,
// both small (BUG-060), times its shade.
fn leaf_glow(p: vec3<f32>, n: vec3<f32>, v: vec3<f32>, albedo: vec3<f32>, lobe: f32, square: f32) -> vec3<f32> {
    let sun_l = normalize(body_sun_dir());
    let trans = pow(max(dot(v, -normalize(sun_l + n * 0.4)), 0.0), 1.6);
    let backlit = max(-dot(n, sun_l), 0.0);
    let through = (trans * lobe + backlit * square) * clamp(body_sun().w * 0.4, 0.0, 1.0);
    // Nothing comes through with the light behind the eye, so its shade is not asked for.
    if (through <= 0.0) {
        return vec3<f32>(0.0);
    }
    return albedo * g_key.rgb * through * sun_shadow(p, dot(n, sun_l));
}

// The shine alone of the skin whose own way is g_leaf_n, under one light.
fn blade_shine(l: vec3<f32>, colour: vec3<f32>, strength: f32, v: vec3<f32>, f0: vec3<f32>) -> vec3<f32> {
    return evaluate_light(l, colour, strength, g_leaf_n, v, vec3<f32>(0.0), 0.0, g_blade, f0);
}
