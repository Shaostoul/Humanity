// SKIN UP CLOSE (2026-12-25, docs/design/surface-finishes.md): pores, the fine net of lines between them, and the
// creases of the lips. A texel of a skin's picture is 0.37 mm on the face, a pore is 0.2 to 0.4 mm across, so the
// picture cannot hold them and a face from half a metre was as smooth as wax. They are worked out here from chance
// numbers, where a pixel is fine enough to show them; past that the skin is as much rougher as they made it, so a face
// does not begin to shine as one walks away. Only the shine sees them whole: light that went into the skin comes out up
// to a few millimetres off and has all but forgotten them.
//
// What each measures, and where on the face how many pores are, is `relief` in
// data/materials/surface_finishes.ron. src/renderer/skin_relief_tests.rs holds this text and checks its numbers.

// How many millimetres of skin lie across the whole width of a skin's picture, about (790 to 1,300 over the face).
const SKIN_PICTURE_MM: f32 = 1000.0;
// How far a slope of the relief still turns the light that went in.
const SKIN_RELIEF_INSIDE: f32 = 0.35;
// The square of each kind's slope, averaged over the skin, over the square of how deep it is for its width.
const SKIN_PORES_ROUGH: f32 = 0.314;
const SKIN_LINES_ROUGH: f32 = 0.324;
const SKIN_CREASES_ROUGH: f32 = 1.75;

// Three chance numbers for a cell, 0 to 1 (the mixer of `lattice_hash`).
fn three_by_chance(c: vec2<i32>) -> vec3<f32> {
    var h = bitcast<u32>(c.x) * LATTICE_HASH_KX + bitcast<u32>(c.y) * LATTICE_HASH_KY;
    h = (h ^ (h >> 16u)) * LATTICE_HASH_M1;
    h = (h ^ (h >> 15u)) * LATTICE_HASH_M2;
    h = h ^ (h >> 16u);
    return vec3<f32>(vec3<u32>(h & 1023u, (h >> 10u) & 1023u, (h >> 20u) & 1023u)) / 1023.0;
}

// One pore at the most in each cell, never over its edge, so one look finds it. `it` = how far apart, how wide, how deep
// (mm), `many` = 0 to 1, `px` = a pixel, mm: a pore under two pixels wide is drawn that wide and as much shallower, or it is
// one pixel that glitters. Comes back as the slope both ways and how deep in a pore this is, 0 to 1.
fn skin_pores(p: vec2<f32>, it: vec3<f32>, many: f32, px: f32) -> vec3<f32> {
    let row = floor(p.y / it.x);
    let q = vec2<f32>(p.x / it.x + f32(i32(row) & 1) * 0.5, p.y / it.x);
    let cell = vec2<i32>(i32(floor(q.x)), i32(row));
    let a = three_by_chance(cell);
    let b = three_by_chance(cell + vec2<i32>(91, -37));
    let size = 0.45 + 0.55 * a.z * a.z;
    let own = 0.5 * it.y * size;
    let r = max(own, 1.1 * px);
    let edge = r / it.x;
    // Rounder or longer, one way or the other.
    let squeeze = vec2<f32>(1.0) + 0.7 * max(vec2<f32>(b.y * 2.0 - 1.0, 1.0 - b.y * 2.0), vec2<f32>(0.0));
    let at = (q - floor(q) - mix(vec2<f32>(edge), vec2<f32>(1.0 - edge), a.xy)) * it.x * squeeze / r;
    let k = max(1.0 - dot(at, at), 0.0);
    let share = size * smoothstep(0.0, 0.4, many * 1.2 - b.x) * (own * own) / (r * r);
    return vec3<f32>(at * squeeze * (4.0 * it.z * share * k / r), k * k * share);
}

// The net of fine lines: each point's cell is the nearest of the chance places about it, and a line runs between two.
fn skin_lines(p: vec2<f32>, it: vec3<f32>) -> vec2<f32> {
    let q = p / it.x;
    let cell = vec2<i32>(floor(q));
    let here = q - floor(q);
    var first = vec3<f32>(0.0, 0.0, 9.0);
    var second = vec3<f32>(0.0, 0.0, 9.0);
    for (var j = -1; j <= 1; j = j + 1) {
        for (var i = -1; i <= 1; i = i + 1) {
            let to = vec2<f32>(vec2<i32>(i, j)) + 0.12 + 0.76 * three_by_chance(cell + vec2<i32>(i + 500, j + 900)).xy - here;
            let far = dot(to, to);
            if (far < first.z) {
                second = first;
                first = vec3<f32>(to, far);
            } else if (far < second.z) {
                second = vec3<f32>(to, far);
            }
        }
    }
    let between = second.xy - first.xy;
    let l = max(length(between), 1.0e-4);
    let t = min((second.z - first.z) / (2.0 * l) * it.x / it.y, 1.0);
    return -between / l * (2.0 * it.z / it.y * (1.0 - t) * t / (t + 0.25));
}

// The lips' creases run up and down (the picture's x), wander, and come in two sizes.
fn lip_creases(p: vec2<f32>, it: vec3<f32>) -> vec3<f32> {
    var slope = 0.0;
    var deep = 0.0;
    for (var i = 0; i < 2; i = i + 1) {
        let f = select(1.0, 0.52, i == 1);
        let apart = it.x * f;
        let half = 0.5 * it.y * f;
        let q = p.y / apart + 0.22 * sin(p.x * 1.1 + p.y * 0.6) + 0.12 * sin(p.x * 2.7 - p.y * 1.3 + f * 9.0);
        let c = i32(floor(q)) + 7000 + 600 * i;
        let a = three_by_chance(vec2<i32>(c, 77));
        let strong = three_by_chance(vec2<i32>(c, i32(floor(p.x / 4.5 + a.y)))).y;
        let edge = half / apart;
        let t = (q - floor(q) - mix(edge, 1.0 - edge, a.x)) * apart / half;
        let k = max(1.0 - t * t, 0.0);
        slope = slope + 4.0 * it.z * f * (0.35 + 0.65 * strong) / half * t * k;
        deep = max(deep, 0.5 * k * k * f * strong);
    }
    return vec3<f32>(0.0, slope, deep);
}

// How much of `row`'s place on the picture this is: its middle, how far to either side of the face's middle, and its reach.
fn skin_place(uv: vec2<f32>, row: vec4<f32>, full: f32, none: f32) -> f32 {
    return 1.0 - smoothstep(full, none, length(vec2<f32>(uv.x - row.x, abs(uv.y - material.finish[2].w) - row.y) / row.zw));
}

// HOW THE SKIN IS AT A PLACE (2026-12-28). A face is not one colour and not one shine: the nose and the ears are redder, the sockets
// of the eyes darker, the nose and the forehead shine by their oil; on dark skin the cheekbones are darker and not redder. Each place
// is an ellipse on the skins' picture, with what was measured there (`places` in the file; surface_finishes.rs `Place::rows`).
struct SkinHere {
    // What its colour is times.
    tint: vec3<f32>,
    // How much of it is lip, and how many pores there are.
    lips: f32,
    many: f32,
    // How many times the whole face's shine, oil and roughness.
    shine: f32,
    oil: f32,
    rough: f32,
};

fn skin_here(uv: vec2<f32>) -> SkinHere {
    var out = SkinHere(vec3<f32>(1.0), 0.0, material.finish[2].z, 1.0, 1.0, 1.0);
    // The body gives much less oil than the face, and its skin is duller (two numbers in one, `Body::number`). The head has the lower end of
    // the picture to itself; down the neck it goes over into the body, where the picture's two pieces meet.
    let head = step(0.665, uv.x) * step(abs(uv.y - material.finish[2].w), 0.29) * (1.0 - smoothstep(0.935, 0.975, uv.x));
    out.oil = mix(fract(material.finish[0].y), 1.0, head);
    out.rough = mix(floor(material.finish[0].y) / 64.0, 1.0, head);
    let places = i32(material.finish[0].w);
    for (var i = 0; i < places; i = i + 1) {
        let row = material.finish[6 + 2 * i];
        let on = skin_place(uv, row, select(0.45, 0.75, i == 0), select(1.25, 1.05, i == 0));
        if (on <= 0.0) {
            continue;
        }
        let has = material.finish[7 + 2 * i];
        let shares = u32(has.w + 0.5);
        let steps = vec4<f32>(vec4<u32>(shares >> 18u, (shares >> 12u) & 63u, (shares >> 6u) & 63u, shares & 63u));
        out.tint = out.tint * mix(vec3<f32>(1.0), has.rgb, on);
        out.many = max(out.many, steps.x / 15.0 * on);
        out.shine = out.shine * mix(1.0, steps.y / 31.0, on);
        out.oil = out.oil * mix(1.0, steps.z / 31.0, on);
        out.rough = out.rough * mix(1.0, steps.w / 31.0, on);
        if (i == 0) {
            out.lips = on;
        }
    }
    out.many = out.many * (1.0 - out.lips);
    return out;
}

// Blotches: blood, pigment and oil lie unevenly in any skin, in patches of a few millimetres in patches of a few times that.
// Three numbers, -1 to 1, mostly near 0.
fn skin_blotches(p: vec2<f32>) -> vec3<f32> {
    var sum = vec3<f32>(0.0);
    for (var i = 0; i < 2; i = i + 1) {
        let q = p * select(1.0, 3.3, i == 1);
        let cell = floor(q);
        let f = q - cell;
        let t = f * f * (vec2<f32>(3.0) - 2.0 * f);
        let c = vec2<i32>(cell) + vec2<i32>(3000 + 700 * i, 1000);
        sum = sum + (mix(mix(three_by_chance(c), three_by_chance(c + vec2<i32>(1, 0)), t.x),
            mix(three_by_chance(c + vec2<i32>(0, 1)), three_by_chance(c + vec2<i32>(1, 1)), t.x), t.y) * 2.0 - 1.0) * select(0.6, 0.4, i == 1);
    }
    return sum;
}

// The slope both ways, how deep in a pore or a crease, and how much of the slopes' square this pixel is too large to show.
fn skin_relief(uv: vec2<f32>, px: f32, many: f32, lips: f32) -> vec4<f32> {
    let pores = material.finish[3];
    let lines = material.finish[4];
    let creases = material.finish[5];
    let wide = vec3<f32>(pores.y, lines.y * 1.35, creases.y);
    let shown = vec3<f32>(1.0) - smoothstep(0.3 * wide, 0.8 * wide, vec3<f32>(px));
    let steep = vec3<f32>(pores.z / pores.y, lines.z / lines.y, creases.z / creases.y);
    let have = vec3<f32>(many, 1.0 - lips, lips);
    let lost = dot(have * (vec3<f32>(1.0) - shown), steep * steep * vec3<f32>(SKIN_PORES_ROUGH, SKIN_LINES_ROUGH, SKIN_CREASES_ROUGH));
    let p = uv * SKIN_PICTURE_MM;
    var out = vec3<f32>(0.0);
    if (shown.x * many > 0.0) {
        out = skin_pores(p, pores.xyz, many, px) * shown.x;
    }
    if (shown.y * have.y > 0.0) {
        out = out + vec3<f32>(skin_lines(p, lines.xyz) * (shown.y * have.y), 0.0);
    }
    if (shown.z * lips > 0.0) {
        out = out + lip_creases(p, creases.xyz) * (shown.z * lips);
    }
    return vec4<f32>(out, lost);
}

fn skin_look(uv: vec2<f32>, uv_dx: vec2<f32>, uv_dy: vec2<f32>, wp_dx: vec3<f32>, wp_dy: vec3<f32>, seen: Finished) -> Finished {
    var out = seen;
    let is = skin_here(uv);
    let apart = floor(material.finish[5].w);
    let blotch = skin_blotches(uv * SKIN_PICTURE_MM / max(apart, 1.0));
    // Blood takes green most and then blue, pigment blue most.
    out.albedo = out.albedo * is.tint * exp(-blotch.x * material.finish[3].w * vec3<f32>(0.1, 1.0, 0.8) - blotch.y * material.finish[4].w * vec3<f32>(0.5, 0.8, 1.0));
    g_beside = clamp(out.albedo, vec3<f32>(0.0), vec3<f32>(1.0)) * SKIN_BESIDE;
    out.back = out.back * is.shine;
    out.roughness = clamp(out.roughness * is.rough, 0.05, 1.0);
    g_oil = vec2<f32>(clamp(g_oil.x * is.oil * (1.0 + blotch.z * fract(material.finish[5].w)), 0.01, 0.9), clamp(g_oil.y * is.rough, 0.05, 1.0));
    // Nothing of any depth in the file, or left out by the showcase: nothing to work out.
    if (material.finish[3].z + material.finish[4].z + material.finish[5].z <= 0.0) {
        return out;
    }
    let relief = skin_relief(uv, max(length(uv_dx), length(uv_dy)) * SKIN_PICTURE_MM, is.many, is.lips);
    // The picture's own two ways over the skin, from what one pixel across and one down change.
    let hand = sign(uv_dx.x * uv_dy.y - uv_dx.y * uv_dy.x);
    let along_u = (wp_dx * uv_dy.y - wp_dy * uv_dx.y) * hand;
    let along_v = (wp_dy * uv_dx.x - wp_dx * uv_dy.x) * hand;
    let lean = along_u * (relief.x / max(length(along_u), 1.0e-12)) + along_v * (relief.y / max(length(along_v), 1.0e-12));
    out.normal = normalize(seen.normal - lean);
    g_soft_lean = (seen.normal - out.normal) * (1.0 - SKIN_RELIEF_INSIDE);
    out.albedo = out.albedo * (vec3<f32>(1.0) - relief.z * vec3<f32>(0.05, 0.09, 0.11));
    // Little light comes back out of a pore, so a shine has holes in it.
    out.back = out.back * (1.0 - 0.7 * relief.z);
    let rough = vec2<f32>(out.roughness, g_oil.y);
    let square = rough * rough;
    let rougher = sqrt(sqrt(square * square + vec2<f32>(relief.w)));
    out.roughness = rougher.x;
    g_oil.y = rougher.y;
    return out;
}
