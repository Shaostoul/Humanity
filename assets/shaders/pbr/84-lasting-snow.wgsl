// ── SNOW CAPS ── (2026-12-26, docs/design/snow.md, crates/humanity-systems/src/lasting_snow.rs, src/engine/lasting_snow.rs)
// How deep snow lies for weeks at a place: from two heights for every 2.5 degrees of the world, on this day of the year, the one it begins to
// show at and the one it covers everything at. The same from orbit down to the ground, since it asks only where a pixel is.
//
// The table is at the end of the marks' buffer (87-marks.wgsl), after the glowing leaves:
//   [0]       the world's radius (as bits), 1 while there is a table
//   [1]       metres of snow by metre of height times the metres between the two heights, the deepest, how ragged, how much lower in the shade
//   [2]       how much of the white a wood keeps
//   [3 ..]    a number for each cell: two heights in quarter metres from 1,000 m under the sea, the lower one in the lower half

// LOCKSTEP with surface_marks.rs `LASTING_SNOW_AT` and lasting_snow.rs `ACROSS`, `DOWN`.
const LASTING_SNOW_AT: u32 = 540928u;
const LASTING_SNOW_ACROSS: i32 = 144;
const LASTING_SNOW_DOWN: i32 = 73;

// Where this pixel is on its planet: straight up there in the planet's own frame, and how far from its middle, metres (0: it is on none that
// has said so, and the eye's own planet is asked, `on_planet_here`). Then the surface's face in that frame.
var<private> g_on_planet: vec4<f32> = vec4<f32>(0.0);
var<private> g_on_planet_n: vec3<f32> = vec3<f32>(0.0);

fn lasting_snow_cell(across: i32, down: i32) -> vec2<f32> {
    let k = u32(clamp(down, 0, LASTING_SNOW_DOWN - 1) * LASTING_SNOW_ACROSS + ((across % LASTING_SNOW_ACROSS) + LASTING_SNOW_ACROSS) % LASTING_SNOW_ACROSS);
    let v = surface_marks[LASTING_SNOW_AT + 3u + k / 4u][k % 4u];
    return vec2<f32>(f32(v & 0xffffu), f32(v >> 16u)) * 0.25 - 1000.0;
}

// The two heights where straight up is `up` in the planet's own frame (the poles are +Y and -Y, east is toward -Z: planet_heightmap.rs).
fn lasting_snow_lines(up: vec3<f32>) -> vec2<f32> {
    let x = (atan2(-up.z, up.x) * 0.15915494 + 0.5) * f32(LASTING_SNOW_ACROSS);
    let y = (0.5 - asin(clamp(up.y, -1.0, 1.0)) * 0.31830987) * f32(LASTING_SNOW_DOWN - 1);
    let i = floor(x);
    let j = min(floor(y), f32(LASTING_SNOW_DOWN - 2));
    let a = i32(i);
    let b = i32(j);
    let above = mix(lasting_snow_cell(a, b), lasting_snow_cell(a + 1, b), x - i);
    let below = mix(lasting_snow_cell(a, b + 1), lasting_snow_cell(a + 1, b + 1), x - i);
    return mix(above, below, y - j);
}

// How deep, metres, at `r` metres from the planet's middle on a face `n`, where a pixel is `footprint` metres wide.
fn lasting_snow(up: vec3<f32>, r: f32, n: vec3<f32>, footprint: f32) -> f32 {
    let head = surface_marks[LASTING_SNOW_AT];
    let radius = bitcast<f32>(head.x);
    let high = r - radius;
    // (Another world's ground: it has no table. And the sea's bed.)
    if (head.y == 0u || r <= 0.0 || high < -450.0 || high > 9500.0) {
        return 0.0;
    }
    let rule = bitcast<vec4<f32>>(surface_marks[LASTING_SNOW_AT + 1u]);
    let lines = lasting_snow_lines(up);
    // Most of the world has none, or lies under it whole.
    let most = rule.z + rule.w;
    if (high < lines.x - most) {
        return 0.0;
    }
    // Its edge goes up and down with the lie of the land, in hollows of 2 km, 500 m and 110 m. What a pixel is too wide to show makes the
    // edge soft there.
    let at = up * r;
    let shown = vec3<f32>(detail_octave_fade(2200.0, footprint), detail_octave_fade(500.0, footprint), detail_octave_fade(110.0, footprint)) * vec3<f32>(0.5, 0.3, 0.2);
    let rough = vec3<f32>(micro_noise(at / 2200.0, 4096.0), micro_noise(at / 500.0, 4096.0), micro_noise(at / 110.0, 4096.0)) * 2.0 - 1.0;
    let soft = 0.6 * rule.z * (1.0 - shown.x - shown.y - shown.z);
    // The side turned to the nearer pole has the Sun for less long. (Not near the equator, where it goes from one side to the other.)
    let pole = vec3<f32>(0.0, 1.0, 0.0) - up * up.y;
    let shade = dot(n, normalize(pole + vec3<f32>(1.0e-5, 0.0, 0.0))) * sign(up.y) * smoothstep(0.17, 0.5, abs(up.y));
    let above = high - lines.x + 1.6 * rule.z * dot(rough, shown) + rule.w * clamp(shade * 2.0, -1.0, 1.0);
    let over = 0.5 * (above + sqrt(above * above + soft * soft));
    return min(over * rule.x / max(lines.y - lines.x, 1.0), rule.y);
}

// The same for what does not say where it is, on the planet the eye is on: grass, trees, stones, walls. `p` in the render frame.
fn on_planet_here(p: vec3<f32>, up: vec3<f32>, n: vec3<f32>) {
    let ball = camera.light6_cone_inner;
    if (g_on_planet.w == 0.0 && camera.cover_place.w > 0.5 && ball.w > 0.0) {
        g_on_planet = vec4<f32>(cover_turned(camera.cover_turn, up), length(p - ball.xyz));
        g_on_planet_n = cover_turned(camera.cover_turn, n);
    }
}

// How much of its snow a wood keeps, seen from so far that its trees are one picture with the ground: a dark green one.
fn lasting_snow_in_wood(albedo: vec3<f32>, footprint: f32) -> f32 {
    let keeps = bitcast<f32>(surface_marks[LASTING_SNOW_AT + 2u].x);
    let wood = (1.0 - smoothstep(0.045, 0.10, dot(albedo, vec3<f32>(0.2126, 0.7152, 0.0722)))) * step(albedo.b, albedo.g);
    return mix(1.0, keeps, wood * smoothstep(4.0, 30.0, footprint));
}
