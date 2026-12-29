// ── WHAT RAIN AND SNOW LEAVE ON THINGS ── (2026-12-22, humanity_systems::ground_cover, docs/design/open-sky.md)
// On a planet, near the player: a surface the sky can reach straight down gets wet in the rain (darker and
// smoother, for its pores fill with water), its hollows fill into puddles, and snow settles on what faces
// up. Under a roof it stays dry (`open_over`, 83-open-sky.wgsl). camera.ground_cover = how wet (0 to 1),
// how full the hollows are (0 to 1), snow in metres, and how hard it rains now (0 to 1); camera.cover_place
// = the eye in the planet's own frame, every 64 m the same (w = 1 where any of this is on);
// camera.cover_turn = the turn from here into that frame.

// Fresh snow sends back nearly all of the light, a little less of the red (linear).
const SNOW_ALBEDO: vec3<f32> = vec3<f32>(0.82, 0.86, 0.90);
// How big a glittering flake is drawn, metres, how many in a hundred spots have none, and how nearly it has to send the light's source
// itself to the eye to be seen (the cosine of the angle it may be off by).
const FLAKE_M: f32 = 0.006;
const FLAKE_RARE: f32 = 0.7;
const FLAKE_SEEN: f32 = 0.997;
// The rings of the drops in a puddle: how far apart they fall, how often, and how steep the water gets.
const DROP_CELL_M: f32 = 0.16;
const DROP_EVERY_S: f32 = 0.55;
const DROP_STEEP: f32 = 0.22;

struct Covered {
    albedo: vec3<f32>,
    normal: vec3<f32>,
    metallic: f32,
    roughness: f32,
    // How much of what the surface itself sends out is still seen (snow lies over a lit panel).
    shows: f32,
    // A film of water sends back 2% straight on, as water does.
    f0: vec3<f32>,
}

// How much of its snow a surface keeps. A far tree is one flat card that counts as facing up (it is lit as a whole crown): covered whole, the
// far forest was one gray band behind the snowy trees near by (2026-12-26). Its snow lies on the tops of its branches and leaves the rest.
var<private> g_snow_kept: f32 = 1.0;

// Where on a far tree's picture snow lies, 0 to 1. `at`: across it and up it, 0 to 1 each; `above`: how solid the picture is a little higher up.
fn snow_on_card(at: vec2<f32>, above: f32) -> f32 {
    // Boughs: wider than high, a crown has some nine across and sixteen up; more lies on the upper ones.
    let bough = value_noise(vec2<f32>(at.x * 9.0, at.y * 16.0)) * 0.7 + value_noise(vec2<f32>(at.x * 23.0 + 7.0, at.y * 37.0)) * 0.3;
    let lies = smoothstep(0.53, 0.65, bough + 0.4 * (at.y - 0.5));
    return max(lies, 1.0 - smoothstep(0.2, 0.7, above));
}

// `v` turned by the quaternion `q`.
fn cover_turned(q: vec4<f32>, v: vec3<f32>) -> vec3<f32> {
    return v + 2.0 * cross(q.xyz, cross(q.xyz, v) + q.w * v);
}

// The lean of the water where the drops of the rain land, as a slope along x and y of the ground's own
// plane: each cell has a drop of its own time and place, and its ring runs out and fades.
fn drop_rings(at: vec2<f32>, clock: f32) -> vec2<f32> {
    var lean = vec2<f32>(0.0);
    for (var k = 0u; k < 2u; k = k + 1u) {
        let p = at / DROP_CELL_M + vec2<f32>(f32(k) * 17.31, f32(k) * 9.17);
        let cell = floor(p);
        let beat = clock / DROP_EVERY_S + hash21(cell + 3.7);
        let turn = fract(beat);
        let dropped = vec2<f32>(hash21(cell + floor(beat) % 61.0), hash21(cell.yx + 11.3 + floor(beat) % 53.0));
        let away = fract(p) - (0.3 + 0.4 * dropped);
        let r = length(away);
        // The ring's edge runs from the drop to the cell's side.
        let ring = (r - turn * 0.3) * 40.0;
        lean = lean + away / max(r, 1.0e-3) * sin(ring) * exp(-ring * ring * 0.08) * (1.0 - turn);
    }
    return lean * DROP_STEEP;
}

// Something closed stands over `p`.
fn under_a_roof(p: vec3<f32>, up: vec3<f32>) -> bool {
    return HAS_SHADOW_ATLAS && shadow_table[1].x > 0.5 && open_over(p + up * 0.3) < 0.5;
}

// How the flake at the spot `k` lies, each its own way: like a little mirror, seen where it stands square to `between`, half way from the
// light to the eye. Every other one is snow like the snow round it and lies as `over` does (turned as well, it was a dark speck).
fn flake_lies(k: vec2<f32>, over: vec3<f32>, between: vec3<f32>) -> vec3<f32> {
    let way = vec3<f32>(hash21(k + 31.1), hash21(k + 57.3), hash21(k + 83.9)) - 0.5;
    let own = normalize(over + way * 1.3);
    return select(over, own, dot(own, between) > FLAKE_SEEN);
}

// The surface as the weather leaves it. `p` is the place, `up` straight up, `flat_n` the mesh's own normal
// (the bumps of `normal` are what the water and the snow lie over), `holds` is `cover_holds`.
fn ground_cover(p: vec3<f32>, flat_n: vec3<f32>, up: vec3<f32>, frag_xy: vec2<f32>, footprint: f32, holds: f32, trodden: f32, base: Covered) -> Covered {
    var out = base;
    let cover = camera.ground_cover;
    let rise = dot(flat_n, up);
    // The underside of a thing stays dry, and a wall gets what the wind drives onto it.
    let faces = smoothstep(-0.2, 0.5, rise);
    if (holds <= 0.0 || faces <= 0.0) {
        return out;
    }
    // What fell today, and what has lain for weeks (84-lasting-snow.wgsl).
    on_planet_here(p, up, flat_n);
    var deep = cover.z;
    if (holds < 1.5 && g_on_planet.w > 0.0) {
        deep = deep + lasting_snow(g_on_planet.xyz, g_on_planet.w, g_on_planet_n, footprint);
    }
    if (cover.x + deep <= 0.0) {
        return out;
    }
    // Under the sea nothing settles, and all of it is wet.
    if (camera.sea_more.z > 0.5 && sea_depth(p) > 0.0) {
        return out;
    }
    // The edge of the dry under a roof is soft: the drops slant by up to 0.3 m, each pixel its own way.
    var chance = 0.5;
    if (taa_hashed()) {
        chance = taa_hash_threshold(frag_xy);
    }
    let side = normalize(cross(up, select(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), abs(up.x) > 0.9)));
    let round = cross(up, side);
    let slant = (side * cos(chance * 6.2831853) + round * sin(chance * 6.2831853)) * 0.3 * sqrt(fract(chance * 7.0));
    var open = 1.0;
    if (HAS_SHADOW_ATLAS && shadow_table[1].x > 0.5) {
        open = open_over(p + flat_n * 0.15 + up * 0.1 + slant);
    }
    let reached = open * faces;
    if (reached <= 0.0) {
        return out;
    }
    let pt = camera.cover_place.xyz + cover_turned(camera.cover_turn, p - camera.view_pos.xyz);
    // How the ground rolls: hollows of about 2 m and 0.5 m, gone where a pixel is wider than they are.
    var rolls = 0.65 * mix(0.5, micro_noise(pt / 2.0, 32.0), detail_octave_fade(2.0, footprint)) + 0.35 * mix(0.5, micro_noise(pt / 0.5, 128.0), detail_octave_fade(0.5, footprint));
    // Between raised stones and clods it is lower still, so water and snow gather there first and the stones'
    // tops stand out of both (89-surface-relief.wgsl).
    rolls = clamp(rolls + (0.5 - g_relief_low.x) * 0.3 * g_relief_low.y, 0.0, 1.0);

    // WET. A rough thing is full of pores; filled with water they trap the light, so it darkens, and
    // the film over it is smoother than it was. A smooth thing or a metal has none and only shines more.
    let wet = cover.x * reached;
    let pores = clamp((base.roughness - 0.45) / 0.4, 0.0, 1.0) * (1.0 - base.metallic);
    out.albedo = base.albedo * mix(1.0, mix(1.0, 0.45, pores), wet);
    out.roughness = mix(base.roughness, max(base.roughness * mix(0.7, 0.45, pores), 0.08), wet);

    // PUDDLES lie on what is as good as level: still water, its own flat face, and the rings of the drops.
    let level = smoothstep(0.985, 0.998, rise);
    let brim = cover.y * 0.62;
    let pool = level * wet * smoothstep(brim, brim - 0.06, rolls) * step(0.001, cover.y);
    if (pool > 0.0) {
        var still = up;
        if (cover.w > 0.0 && footprint < 0.03) {
            let e = cover_turned(camera.cover_turn, side);
            let f = cover_turned(camera.cover_turn, round);
            let lean = drop_rings(vec2<f32>(dot(pt, e), dot(pt, f)), camera.sun_color.w) * cover.w * (1.0 - smoothstep(0.01, 0.03, footprint));
            still = normalize(up - side * lean.x - round * lean.y);
        }
        out.normal = normalize(mix(out.normal, still, pool));
        out.roughness = mix(out.roughness, 0.05, pool);
        out.metallic = base.metallic * (1.0 - pool);
        out.f0 = mix(base.f0, vec3<f32>(0.02), pool);
    }

    // SNOW lies on what faces up, first in the hollows, and hides what is under it once it is a few
    // centimetres deep. It slides off what is steeper than about 50 degrees.
    if (deep > 0.0 && holds < 1.5) {
        let lies = deep * smoothstep(0.55, 0.8, dot(normalize(mix(flat_n, base.normal, 0.5)), up)) * open * (1.0 - 0.6 * trodden);
        let white = smoothstep(0.0, 0.02, lies - 0.03 * rolls) * g_snow_kept;
        out.albedo = mix(out.albedo, SNOW_ALBEDO * (0.94 + 0.06 * rolls), white);
        out.normal = normalize(mix(out.normal, normalize(mix(base.normal, flat_n, 0.7)), white));
        out.roughness = mix(out.roughness, 0.75, white);
        out.metallic = out.metallic * (1.0 - white);
        out.f0 = mix(out.f0, vec3<f32>(0.02), white);
        out.shows = out.shows * (1.0 - white);
        // Here and there a flake lies like a little mirror and sends the Sun straight to the eye, another one with every step.
        if (white > 0.5 && footprint < FLAKE_M) {
            let flake = floor(pt / FLAKE_M);
            let k = flake.xy + flake.z * vec2<f32>(17.17, 5.31);
            if (hash21(k + 0.7) > FLAKE_RARE + (1.0 - FLAKE_RARE) * smoothstep(0.3, 1.0, footprint / FLAKE_M)) {
                let own = flake_lies(k, out.normal, normalize(g_key_dir + normalize(camera.view_pos.xyz - p)));
                if (any(own != out.normal)) {
                    out.normal = own;
                    out.roughness = 0.16;
                    out.f0 = vec3<f32>(0.04);
                }
            }
        }
    }
    return out;
}

// Whether water and snow stay on a surface of this kind (1) or it has none to show (0): not the sea and
// the clouds, not a screen, nor what is seen through; people and what they wear get wet and stay unsnowed
// (2: water only), since they move.
fn cover_holds(material_type: f32, out_alpha: f32, screen: bool) -> f32 {
    if (is_sky_body() || screen || out_alpha < 0.999 || (material_type >= 14.5 && material_type < 17.5)) {
        return 0.0;
    }
    return select(1.0, 2.0, material_type >= 24.5 && material_type < 26.5);
}
