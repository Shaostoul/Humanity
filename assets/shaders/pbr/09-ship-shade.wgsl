// THE SHADE OF THE SHIP'S OUTSIDE (2026-12-26, renderer/ship_shade.rs, docs/design/sun-cascades.md section 6).
//
// The hull, the still rings, the armor and the big leaves shade each other over kilometres, and the views round the eye end after
// a few hundred metres. So one view more, from the star over the whole ship, 34 m a pixel and finer: how far off the first solid
// thing is, and in the atlas's second texture what the leaves' film lets through and how far off the nearest of it is.
//
// This part asks nothing but the shadow atlas (group 0, bindings 8 to 11) and has no switch of its own, so the shaders of the hull and
// the leaves, which are not the megashader, take it as it is. The megashader asks it in `sun_shadow_offset`.
//
// The table's third row: the view's first row (0: none this frame), metres a pixel, how much of a leaf may lie before a place and
// still be the place itself (metres), how far the ship's middle is along the star's direction.
const SHIP_SHADE_ROW: u32 = 2u;
// The Sun's radius over its distance (local_shadows::SUN_SLOPE): an edge 10 km off is blurred over 93 m.
const SHIP_SUN_SLOPE: f32 = 0.00465;
const SHIP_SHADE_LOOKS: u32 = 12u;

// What a place gets of the star: rgb what the leaves in front of it let through, w how much of the star is seen past what is solid.
// `n` is the way its face looks (zero: a place without one).
fn ship_shade_parts(p: vec3<f32>, n: vec3<f32>) -> vec4<f32> {
    let told = shadow_table[SHIP_SHADE_ROW];
    if (told.x < 0.5) {
        return vec4<f32>(1.0);
    }
    let row = u32(told.x + 0.5);
    let rect = shadow_table[row + 4u];
    let star = shadow_table[row + 5u].xyz;
    let deep = shadow_table[row + 6u].w;
    let faces = dot(n, n) > 0.5;
    let facing = select(1.0, dot(n, star), faces);
    // Off its own surface: a pixel and a half toward the star, and out along the face, the more the more it slants.
    let at = p + star * (told.y * 1.5) + n * (told.y * (0.5 + 1.5 * sqrt(max(1.0 - facing * facing, 0.0))));
    let ndc = shadow_table[row].xyz * at.x + shadow_table[row + 1u].xyz * at.y + shadow_table[row + 2u].xyz * at.z + shadow_table[row + 3u].xyz;
    if (max(abs(ndc.x), abs(ndc.y)) > 1.0 || ndc.z <= 0.0 || ndc.z >= 1.0) {
        return vec4<f32>(1.0);
    }
    let dims = f32(textureDimensions(shadow_atlas).x);
    let pixel = 1.0 / dims;
    let lo = rect.xy + vec2<f32>(1.5 * pixel);
    let hi = rect.xy + vec2<f32>(rect.z - 1.5 * pixel);
    let uv = rect.xy + vec2<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5) * rect.z;
    // How the face's own depth goes over the map, so that a wide look does not find the face itself.
    var tilt = vec2<f32>(0.0);
    if (faces) {
        let half_side = told.y * rect.z * dims * 0.5;
        let across = half_side * half_side * vec2<f32>(
            dot(n, vec3<f32>(shadow_table[row].x, shadow_table[row + 1u].x, shadow_table[row + 2u].x)),
            dot(n, vec3<f32>(shadow_table[row].y, shadow_table[row + 1u].y, shadow_table[row + 2u].y)));
        tilt = across / (deep * max(facing, 0.05)) * vec2<f32>(2.0, -2.0) / rect.z;
    }
    // First what stands nearer the star, as far round as the Sun's edge could be seen past a thing at the view's very front; then as far
    // round as past what was found (Fernando 2005, "Percentage-Closer Soft Shadows", SIGGRAPH sketches).
    let blur = SHIP_SUN_SLOPE * deep / told.y * pixel;
    let look = max(blur * ndc.z, pixel);
    var arm = vec2<f32>(1.0, 0.0);
    var found = 0.0;
    var ahead = 0.0;
    for (var k = 0u; k < SHIP_SHADE_LOOKS; k = k + 1u) {
        let q = clamp(uv + arm * (look * sqrt((f32(k) + 0.5) / f32(SHIP_SHADE_LOOKS))), lo, hi);
        let nearer = min(ndc.z + dot(tilt, q - uv), 1.0) - textureLoad(shadow_atlas, vec2<i32>(q * dims), 0, 0);
        if (nearer > 0.0) {
            found = found + 1.0;
            ahead = ahead + nearer;
        }
        // The next a golden angle on.
        arm = vec2<f32>(-0.7373688 * arm.x - 0.6754903 * arm.y, 0.6754903 * arm.x - 0.7373688 * arm.y);
    }
    var solid = 1.0;
    if (found > 0.5) {
        let wide = clamp(blur * ahead / found, pixel, look);
        arm = vec2<f32>(1.0, 0.0);
        var lit = 0.0;
        for (var k = 0u; k < SHIP_SHADE_LOOKS; k = k + 1u) {
            let q = clamp(uv + arm * (wide * sqrt((f32(k) + 0.5) / f32(SHIP_SHADE_LOOKS))), lo, hi);
            lit = lit + textureSampleCompareLevel(shadow_atlas, shadow_atlas_samp, q, 0, min(ndc.z + dot(tilt, q - uv), 1.0));
            arm = vec2<f32>(-0.7373688 * arm.x - 0.6754903 * arm.y, 0.6754903 * arm.x - 0.7373688 * arm.y);
        }
        solid = lit / f32(SHIP_SHADE_LOOKS);
    }
    // The leaves, from the four pixels round the place, each on its own: a leaf farther from the star than the place is behind it.
    let film_dims = f32(textureDimensions(shadow_transmit).x);
    let t = uv * film_dims - vec2<f32>(0.5);
    let first = vec2<i32>(floor(t));
    let f = fract(t);
    let film_lo = vec2<i32>(rect.xy * film_dims);
    let film_hi = vec2<i32>((rect.xy + vec2<f32>(rect.z)) * film_dims) - vec2<i32>(1);
    let along = told.w - dot(p, star);
    var film = vec3<f32>(0.0);
    for (var k = 0u; k < 4u; k = k + 1u) {
        let o = vec2<i32>(i32(k & 1u), i32(k >> 1u));
        let s = textureLoad(shadow_transmit, clamp(first + o, film_lo, film_hi), 0);
        let share = select(1.0 - f.x, f.x, o.x == 1) * select(1.0 - f.y, f.y, o.y == 1);
        film = film + share * select(vec3<f32>(1.0), s.rgb, along > s.a + told.z);
    }
    return vec4<f32>(film, solid);
}

// How much of the star's light comes to a place on the ship's outside, by color; 1 where nothing is in the way.
fn ship_shade(p: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    let parts = ship_shade_parts(p, n);
    return parts.rgb * parts.w;
}

// The same past what is solid alone: for a leaf, which would find itself among the leaves.
fn ship_shade_solid(p: vec3<f32>, n: vec3<f32>) -> f32 {
    return ship_shade_parts(p, n).w;
}
