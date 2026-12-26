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
//   LEAF_VEINS    a leaf and a petal have their kind's own ribs and veins (renderer/leaf_pictures.rs): less light comes through a
//                 rib, more through what lies between, and they stand out
// The class entries (90-fragment-main.wgsl) say what a fragment is with `leaf_is` and `blade_is`, and frag_tail
// (80-fragment-shared.wgsl) and the streets' lamps (87) light it so.
const LEAF_THROUGH: u32 = 1u;
const LEAF_SHADE: u32 = 2u;
const LEAF_SHEEN: u32 = 4u;
const LEAF_VEINS: u32 = 8u;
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
// Whether this is a plant of a bed or a flower among the blades, which the grass's own entry draws too (type 23).
var<private> g_planted: bool = false;

// THE BARK OF WOOD THAT HAS NO PICTURE OF ITS OWN: a garden's trees and bushes (type 20; a forest tree's is type 22). Furrows a
// centimetre and a half apart that branch and join at every size, about six times as long as wide, and finer ones on the ridges between
// them. What is finer than a pixel is its own mean, so a trunk is as light from afar as close by, and that is the
// colour it was given. The means are of the functions below (leaves_tests.rs works them out).
const BARK_WIDE: f32 = 0.673;
const BARK_FINE: f32 = 0.59;
const BARK_HIGH: f32 = 0.549;
struct Bark {
    // How high it stands, 0 in a furrow and 1 on a ridge; what of its colour it has there; how steep it is, each way of the plant's own.
    high: f32,
    shade: f32,
    slope: vec3<f32>,
};
fn bark_field(p: vec2<f32>) -> f32 {
    return value_noise(p) * 0.5 + value_noise(p * vec2<f32>(2.3, 2.1) + vec2<f32>(9.0, 4.0)) * 0.31
        + value_noise(p * vec2<f32>(5.1, 4.3) + vec2<f32>(2.0, 8.0)) * 0.19;
}
// At metres round the stem and along it. `keeps`: how much of the wide furrows and of the fine ones is as wide as a pixel.
fn bark_high(at: vec2<f32>, keeps: vec2<f32>) -> f32 {
    let off = (value_noise(vec2<f32>(at.x * 16.0 + 3.0, at.y * 6.0)) - 0.5) * 1.6;
    let wide = smoothstep(0.0, 0.24, abs(bark_field(vec2<f32>(at.x * 70.0 + off, at.y * 11.0)) * 2.0 - 1.0));
    let fine = smoothstep(0.0, 0.31, abs(bark_field(vec2<f32>(at.x * 147.0 + 40.0, at.y * 28.6 + off)) * 2.0 - 1.0));
    return mix(BARK_WIDE, wide, keeps.x) * (0.55 + 0.45 * mix(BARK_FINE, fine, keeps.y));
}
// `p` and `n` in the plant's own measures, its trunk along y; `pixel` is how wide a pixel is there, metres. Seen from the side it looks to,
// and near a corner between two sides both.
fn bark_at(p: vec3<f32>, n: vec3<f32>, pixel: f32) -> Bark {
    let keeps = 1.0 - smoothstep(vec2<f32>(0.002, 0.001), vec2<f32>(0.007, 0.0035), vec2<f32>(pixel));
    if (keeps.x <= 0.0) {
        return Bark(BARK_HIGH, 1.0, vec3<f32>(0.0));
    }
    let faces_x = smoothstep(0.42, 0.58, abs(n.x) / max(abs(n.x) + abs(n.z), 1.0e-4));
    let apart = max(pixel, 0.0012);
    var bark = Bark(0.0, 0.0, vec3<f32>(0.0));
    for (var side = 0; side < 2; side = side + 1) {
        let along_z = side == 0;
        let share = select(1.0 - faces_x, faces_x, along_z);
        if (share <= 0.0) {
            continue;
        }
        let at = vec2<f32>(select(p.x, p.z + 7.0, along_z), p.y);
        let high = bark_high(at, keeps);
        bark.high = bark.high + share * high;
        if (keeps.y > 0.0) {
            // A furrow is three or four millimetres deep.
            let deep = share * keeps.y * 0.0035 / apart;
            let over = (bark_high(at + vec2<f32>(apart, 0.0), keeps) - high) * deep;
            let up = (bark_high(at + vec2<f32>(0.0, apart), keeps) - high) * deep;
            bark.slope = bark.slope + vec3<f32>(select(over, 0.0, along_z), up, select(0.0, over, along_z));
            let grain = fbm(vec2<f32>(at.x * 220.0, at.y * 90.0));
            bark.shade = bark.shade + share * (grain - 0.469) * 0.42 * keeps.y;
        }
    }
    bark.shade = (0.45 + 0.75 * bark.high) / (0.45 + 0.75 * BARK_HIGH) * (1.0 + bark.shade);
    return bark;
}

// How green a leaf of this colour is: 1 a leaf, 0 a petal or a leaf of another colour.
fn leaf_green(albedo: vec3<f32>) -> f32 {
    return clamp((albedo.g / max(max(albedo.r, albedo.b), 1.0e-4) - 1.0) * 5.0, 0.0, 1.0);
}

// WHAT A LEAF SENDS BACK AND PASSES ON of the light that falls on one side of it, where it is `thick` (1: an ordinary leaf, an
// ordinary petal). A green leaf's green comes from what it takes out of the light, twice as much out of what goes through it,
// so that is yellower; a petal is the same from both sides. The two never come to more than the light there is: a white petal
// that lets much through sends less back. Each layer more takes the same share again (Beer and Lambert's law), so a rib is
// dark with the light behind it, and what lies between bright.
struct LeafShares {
    sends: vec3<f32>,
    passes: vec3<f32>,
};
fn leaf_shares(albedo: vec3<f32>, thick: f32) -> LeafShares {
    let one = albedo * mix(vec3<f32>(camera.leaves[1].z), camera.leaves[0].rgb, leaf_green(albedo));
    let both = albedo + one;
    let share = min(1.0, 0.95 / max(max(both.r, max(both.g, both.b)), 1.0e-4));
    let passes = one * share * pow(clamp(one, vec3<f32>(1.0e-3), vec3<f32>(0.9)), vec3<f32>(thick - 1.0));
    return LeafShares(albedo * share, min(passes, vec3<f32>(0.95) - albedo * share));
}

// ── ITS KIND'S PICTURE ── All kinds lie side by side in one picture, each LEAF_PX a side (renderer/leaf_pictures.rs): r how thick it is
// there, a quarter of it; g and b how steep its upper face is along and across, 0 to 1 for -1 to 1 of its lengths on the whole of
// it; a how far it is to its outline, in quarters of its length. It is bound where a textured material has its colours.
const LEAF_PX: f32 = 256.0;
struct LeafLook {
    // How thick it is here, 1 an ordinary leaf.
    thick: f32,
    // The way its skin looks here, ribs and all.
    n: vec3<f32>,
    // How far it is to its outline, in lengths of the leaf, 0.25 at most: for what follows a leaf's edge.
    inside: f32,
    // Whether its kind has a picture; if not, it is an ordinary leaf, looks as its face does, and is far from any edge.
    told: bool,
};
// `spot` as `LeafCorner` has it, `p` where it is and `n` the way its face looks. The slopes go on in the mesh's own directions, worked out from
// how the place on the leaf changes from pixel to pixel (Mikkelsen, "Bump Mapping Unparametrized Surfaces on the GPU", 2010), so
// no corner carries them.
fn leaf_look(spot: vec3<f32>, p: vec3<f32>, n: vec3<f32>) -> LeafLook {
    let px = dpdx(p);
    let py = dpdy(p);
    let sx = dpdx(spot.xy);
    let sy = dpdy(spot.xy);
    let kinds = vec2<f32>(textureDimensions(albedo_texture)) / LEAF_PX;
    if (spot.z < 0.5 || spot.z > 254.5 || kinds.x < 1.0 || !leaves_have(LEAF_VEINS)) {
        return LeafLook(1.0, n, 0.25, false);
    }
    let k = round(spot.z) - 1.0;
    let row = floor(k / kinds.x);
    // The smaller copy whose dots are as large as the screen's, and half a dot of the next one from the kind's edge, so that no
    // neighbour shows; the smallest is one dot a kind.
    let lod = clamp(0.5 * log2(max(max(dot(sx, sx), dot(sy, sy)) * LEAF_PX * LEAF_PX, 1.0e-6)), 0.0, 8.0);
    let edge = 0.5 * exp2(ceil(lod)) / LEAF_PX;
    let at = (vec2<f32>(k - row * kinds.x, row) + clamp(spot.yx, vec2<f32>(edge), vec2<f32>(1.0 - edge))) / kinds;
    let c = textureSampleLevel(albedo_texture, albedo_sampler, at, lod);
    // The ways along and across it, by how fast each grows.
    let r1 = cross(py, n);
    let r2 = cross(n, px);
    let det = dot(px, r1);
    let along = sx.x * r1 + sy.x * r2;
    let across = sx.y * r1 + sy.y * r2;
    let steep = length(along);
    if (steep <= 0.0 || abs(det) <= 0.0) {
        return LeafLook(c.r * 4.0, n, c.a * 0.25, true);
    }
    // Its underside is turned over: a rib that is sunk above stands out below. From above, across is to the right of along.
    let over = sign(dot(cross(across, along), n));
    let slope = (along * (c.g * 2.0 - 1.0) + across * (c.b * 2.0 - 1.0)) * (sign(det) / steep);
    return LeafLook(c.r * 4.0, normalize(n - slope * over), c.a * 0.25, true);
}
// Whether this dot lies beyond its leaf's outline. A leaf's mesh goes round its teeth, which only its kind's picture has. Where a dot of the
// picture is larger than a tooth, the smaller copies' mean leaves nothing to cut, and the edge is smooth.
fn leaf_is_cut(look: LeafLook) -> bool {
    return look.told && look.inside < 0.001;
}
// A rib's own colour: paler and a little yellower than the leaf it runs through, which has more green in it; a petal's veins are
// deeper in the petal's colour.
fn leaf_vein(albedo: vec3<f32>, thick: f32) -> vec3<f32> {
    return mix(albedo, mix(albedo * albedo, albedo * 1.45 + vec3<f32>(0.03, 0.05, 0.01), leaf_green(albedo)), leaf_rib(thick) * 0.6);
}
// How much of a rib it is there, by how thick it is: 1 the middle rib.
fn leaf_rib(thick: f32) -> f32 {
    return clamp((thick - 1.2) * 0.5, 0.0, 1.0);
}
// This fragment is a leaf `thick` here, its near side looking along `n`; `told` are its corners' four numbers (`leaf_depth::tell`; 0: not
// told). Gives the colour it sends back.
fn leaf_is(n: vec3<f32>, albedo: vec3<f32>, thick: f32, told: vec4<f32>) -> vec3<f32> {
    g_leaf_n = n;
    var sends = albedo;
    if (leaves_have(LEAF_THROUGH)) {
        let shares = leaf_shares(albedo, thick);
        g_through = shares.passes;
        sends = shares.sends;
    }
    if (told.x > 0.0 && leaves_have(LEAF_SHADE)) {
        g_open = told.xyyy;
        g_open_back = told.zwww;
        g_deep = told.xy;
    }
    return sends;
}

// This fragment is a blade of a lawn, lit by `n` as the ground is; `own` is its own direction, w = 1 where it was told.
fn blade_is(n: vec3<f32>, own: vec4<f32>, albedo: vec3<f32>) -> vec3<f32> {
    let sends = leaf_is(n, albedo, 1.0, vec4<f32>(0.0));
    if (own.w > 0.5) {
        g_leaf_n = normalize(own.xyz);
        if (leaves_have(LEAF_SHEEN)) {
            g_blade = camera.leaves[1].y;
        }
    }
    return sends;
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
