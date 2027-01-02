// ── HOW MUCH OF THE SKY A PLACE SEES ── (2026-12-22, renderer/open_sky.rs, docs/design/open-sky.md)
// On a planet the light in the shade is the sky's, and until this file every place had all of it: the
// inside of a hut was as bright as its roof. The shadow atlas now holds views of what stands round the
// camera, each looking down along one direction of the sky, and one looking straight down. A surface
// asks each direction it faces whether something stands that way. The ground is asked the same, because
// it sends back what light falls on it: sunlit ground lights the wall over it from below.

// How wide a look around each direction is, metres at most.
const OPEN_WIDEST_M: f32 = 1.5;
// The first look goes straight on but for up to this much, metres: a view's texel is 0.25.
const OPEN_ASIDE_M: f32 = 0.2;
// What a place past the views is given: the whole sky, and ground that the Sun shines on for the most part.
const OPEN_FAR: vec3<f32> = vec3<f32>(1.0, 1.0, 0.7);
// How far out from a wall the ground it sees is asked, and how far apart the places are where it is.
const OPEN_GROUND_OUT_M: f32 = 1.5;
const OPEN_GROUND_CELL_M: f32 = 2.0;
// The two heights a surface asks it at are this far apart, and the first that high over it at most.
const OPEN_GROUND_STEP_M: f32 = 0.8;
// How many spots of a cell are asked for the Sun at each height.
const OPEN_GROUND_SUNS: u32 = 2u;
// Farther from the eye than this a pixel looks along every second direction, and its neighbours and the next frame
// along the others.
const OPEN_ALL_M: f32 = 20.0;

// How much of the light from `o` metres off across the view whose rows start at `v` gets past what stands there
// to `q`: 0 to 1, over the four nearest texels.
fn open_there(v: u32, q: vec3<f32>, o: vec2<f32>) -> f32 {
    let rect = shadow_table[v + 4u];
    let at = shadow_table[v].xyz * q.x + shadow_table[v + 1u].xyz * q.y + shadow_table[v + 2u].xyz * q.z + shadow_table[v + 3u].xyz;
    let size = f32(textureDimensions(shadow_atlas).x);
    let px = (rect.xy + vec2<f32>(at.x * 0.5 + 0.5, 0.5 - at.y * 0.5) * rect.z) * size + vec2<f32>(o.x, -o.y) / -shadow_table[v + 5u].w;
    let lo = rect.xy * size + vec2<f32>(1.0);
    let hi = (rect.xy + vec2<f32>(rect.z)) * size - vec2<f32>(1.0);
    return textureSampleCompareLevel(shadow_atlas, shadow_samp, clamp(px, lo, hi) / size, 0, at.z);
}

// Whether the leading light reaches `p`, in one look at the near sun view and one at the far map.
fn sun_reaches(p: vec3<f32>) -> f32 {
    var lit = 1.0;
    let near = u32(shadow_table[0].z + 0.5);
    if (near > 0u) {
        let v = u32(shadow_table[0].y + 0.5) + (near - 1u) * SHADOW_VIEW_ROWS;
        if (shadow_table[v + 4u].z > 0.0) {
            let there = behind_what(v, p, vec2<f32>(0.0));
            lit = mix(open_there(v, p, vec2<f32>(0.0)), 1.0, step(0.98, there.y));
        }
    }
    if (lit > 0.0 && shadow_u.params.x > 0.5) {
        let lc = shadow_u.light_vp * vec4<f32>(p, 1.0);
        let uv = vec2<f32>(lc.x * 0.5 + 0.5, 0.5 - lc.y * 0.5);
        if (abs(lc.x) < 0.99 && abs(lc.y) < 0.99 && lc.z > 0.001 && lc.z < 0.999) {
            lit = textureSampleCompareLevel(shadow_map, shadow_samp, uv, lc.z - 0.0006);
        }
    }
    return lit;
}

// A look `o` to the side of a direction that stands `low` over the horizon, turned up where it would dip under it.
fn open_over_horizon(o: vec2<f32>, low: f32, dip: f32) -> vec2<f32> {
    return vec2<f32>(o.x, select(o.y, -o.y, low + o.y * dip < 0.0));
}

// `at` metres off a wall that leans out along `lean`: what lies behind the wall it does not see, so the spot moves to
// the wall's own side.
fn before_wall(at: vec3<f32>, lean: vec3<f32>) -> vec3<f32> {
    return at - lean * (2.0 * min(dot(at, lean), 0.0) / max(dot(lean, lean), 1.0e-4));
}

// What a surface at `p` facing `n` sees, straight up being `up`: x = its share of the sky it faces, y =
// the same for the ground it faces, z = how much of that ground the Sun (or the Moon) shines on. Each
// direction is a look for the thing in the way there, and two more, opposite each other, off to the side by as far as
// that thing's distance widens a share of the sky (`shadow_table[1].w`), turned by the pixel's own angle, which
// its neighbours (`quad_mean`) and anti-aliasing average. `every` looks along one direction in so many (the pixel says which): blades of
// grass overlap too often to pay for all.
fn open_sky(p: vec3<f32>, n: vec3<f32>, up: vec3<f32>, frag_xy: vec2<f32>, every: u32) -> vec3<f32> {
    let head = shadow_table[1];
    let count = u32(head.z + 0.5);
    if (count == 0u) {
        return OPEN_FAR;
    }
    let rows = u32(shadow_table[0].y + 0.5);
    let first = rows + (u32(head.y + 0.5) - 1u) * SHADOW_VIEW_ROWS;
    var chance = 0.25;
    if (taa_hashed()) {
        chance = taa_hash_threshold(frag_xy);
    }
    let turn = chance * 6.2831853;
    let start = min(u32(chance * f32(every)), every - 1u);
    var light = 0.0;
    var faced = 0.0;
    var known = 0.0;
    for (var k = start; k < count; k = k + every) {
        let v = first + k * SHADOW_VIEW_ROWS;
        let toward = shadow_table[v + 5u].xyz;
        let w = dot(n, toward);
        if (w <= 0.0) {
            continue;
        }
        faced = faced + w;
        // No tile: nothing stands that way anywhere near.
        if (shadow_table[v + 4u].z <= 0.0) {
            light = light + w;
            known = known + w;
            continue;
        }
        // Off the surface by three quarters of a texel, which is enough for any slope. Never toward the
        // light, which would carry a point beside a thin wall out through it.
        let q = p + n * (-shadow_table[v + 5u].w * 0.75);
        let a = turn + f32(k) * 2.3999632;
        // The views stand upright (open_sky.rs): a look off to the side never dips under the horizon.
        let low = dot(toward, up);
        let dip = head.w * sqrt(max(1.0 - low * low, 0.0));
        // WHAT IS IN THE WAY: straight on, and where nothing is, to either side as far as a thing can matter.
        // Beside an edge one of the two always meets it, so light and shade join there without a step. Straight on but for
        // a chance step to the side: what the two meet is not always as far off as the thing itself, and a plain yes or no
        // drew that difference as a pale patch with sharp edges on a hut's wall (2026-12-23).
        let b = a + 1.9;
        let aside = vec2<f32>(cos(b), sin(b)) * (OPEN_ASIDE_M * sqrt(fract(chance * 3.0 + f32(k) * 0.5698403)));
        let there = behind_what(v, q, open_over_horizon(aside, low, dip / OPEN_WIDEST_M));
        // Past the view's edge a place has the whole share, whatever else is asked.
        if (there.y >= 0.95) {
            light = light + w;
            continue;
        }
        var near = there.x;
        if (near <= 0.0) {
            let o = vec2<f32>(cos(a), sin(a)) * (OPEN_WIDEST_M * sqrt(fract(chance * 7.0 + f32(k) * 0.618034)));
            near = max(behind_what(v, q, open_over_horizon(o, low, dip / OPEN_WIDEST_M)).x, behind_what(v, q, open_over_horizon(-o, low, dip / OPEN_WIDEST_M)).x);
        }
        // HOW MUCH OF THE SHARE IT HIDES: two looks within the share's own width at that distance.
        var open = 1.0;
        if (near > 0.0) {
            let o = vec2<f32>(cos(b), sin(b)) * sqrt(fract(chance * 5.0 + f32(k) * 0.7548777));
            let wide = min(near * head.w, OPEN_WIDEST_M);
            open = 0.5 * (open_there(v, q, open_over_horizon(o, low, dip) * wide) + open_there(v, q, open_over_horizon(-o, low, dip) * wide));
        }
        let past = smoothstep(0.8, 0.95, there.y);
        light = light + w * mix(open, 1.0, past);
        known = known + w * (1.0 - past);
    }
    if (faced <= 0.0) {
        light = 1.0;
        faced = 1.0;
        known = 1.0;
    }
    let sky = light / faced;
    // The ground it faces. A surface that looks straight up faces none.
    let y = dot(n, up);
    if (every > 2u || y > 0.96 || known <= 0.0) {
        return vec3<f32>(sky, mix(OPEN_FAR.y, sky, known / faced), OPEN_FAR.z);
    }
    let lean = n - up * y;
    let side = normalize(cross(up, select(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), abs(up.x) > 0.9)));
    let round = cross(up, side);
    // FROM UNDER A ROOF the ground outside is seen through the same openings as the sky, and no more of it. Without
    // this the spots that fell outside a hut's wall lit its inside as if the wall were not there.
    let roofed = 1.0 - open_over(p + n * 0.3);
    // THE GROUND IS ASKED AT FIXED PLACES, two metres apart and at rest in the world, and a surface takes the four round
    // the spot it faces, each by how near it is. A chance spot for every pixel and frame made grain: the Sun is on it or
    // not, and that is all the light in a hut. Each of the four pixels the card shades together asks one of the four, so
    // `quad_mean` adds them up. Which one goes by odd and even, so that two pixels on either side of a cell's border
    // never both ask the far one.
    let facing = p + lean * OPEN_GROUND_OUT_M;
    let own = vec2<f32>(vec2<u32>(frag_xy) & vec2<u32>(1u));
    let grid = vec2<f32>(dot(facing, side), dot(facing, round)) / OPEN_GROUND_CELL_M;
    let low_node = floor(grid);
    let node = low_node + abs(low_node - 2.0 * floor(low_node * 0.5) - own);
    let near_node = vec2<f32>(1.0) - abs(grid - node);
    let to_node = (side * (node.x - grid.x) + round * (node.y - grid.y)) * OPEN_GROUND_CELL_M + lean * OPEN_GROUND_OUT_M;
    // A ceiling sees the ground under it.
    let base = p + n * 0.2 - up * (2.0 * max(-y, 0.0));
    let middle = base + before_wall(to_node, lean);
    // AT TWO HEIGHTS, at rest too: the Sun's edge crosses a wall slantwise, and would be a line on it.
    let height = dot(p, up) / OPEN_GROUND_STEP_M;
    let level = ceil(height);
    var ground = vec2<f32>(0.0);
    for (var k = 0u; k < 2u; k = k + 1u) {
        let steps = level + f32(k) - height;
        let over = up * (steps * OPEN_GROUND_STEP_M);
        let odd = level + f32(k) - 2.0 * floor((level + f32(k)) * 0.5);
        // What of the sky falls there: other directions of it at each of the four places and both heights.
        let which = u32(own.x + 2.0 * own.y + 4.0 * odd);
        var falls = 0.0;
        var all = 0.0;
        for (var j = 0u; j < 2u; j = j + 1u) {
            let v = first + ((which + 8u * j) * count / 16u) * SHADOW_VIEW_ROWS;
            let low = max(dot(shadow_table[v + 5u].xyz, up), 0.0);
            var open = 1.0;
            if (shadow_table[v + 4u].z > 0.0) {
                open = open_there(v, middle + over, vec2<f32>(0.0));
            }
            falls = falls + low * open;
            all = all + low;
        }
        // And of the Sun, at spots a quarter of a cell off the middle.
        let aside = (side + round * (1.0 - 2.0 * odd)) * (OPEN_GROUND_CELL_M * 0.25);
        var sunny = 0.0;
        for (var j = 0u; j < OPEN_GROUND_SUNS; j = j + 1u) {
            sunny = sunny + sun_reaches(base + before_wall(to_node + aside * (1.0 - 2.0 * f32(j)), lean) + over);
        }
        ground = ground + vec2<f32>(falls / max(all, 1.0e-3), sunny / f32(OPEN_GROUND_SUNS)) * (1.0 - abs(steps - 1.0));
    }
    ground = ground * (4.0 * near_node.x * near_node.y * mix(1.0, sky, roofed * open_over(middle)));
    return mix(OPEN_FAR, vec3<f32>(sky, ground), known / faced);
}

// The mean of `v` over the four pixels the card shades together, which always lie on one triangle: a look taken
// another way in each is worth four. Outside every branch, as the card asks of differences between pixels.
fn quad_mean(v: vec3<f32>, frag_xy: vec2<f32>) -> vec3<f32> {
    let odd = vec2<f32>(vec2<u32>(frag_xy) & vec2<u32>(1u)) * 2.0 - 1.0;
    let x = v - dpdxFine(v) * (0.5 * odd.x);
    return x - dpdyFine(x) * (0.5 * odd.y);
}

fn is_blades(material_type: f32) -> bool {
    return (material_type >= 19.5 && material_type < 20.5) || (material_type >= 22.5 && material_type < 23.5);
}

// Whether a surface has the whole sky whatever stands round it: a crown shades itself (crown_depth_shade,
// 10-lighting-patterns.wgsl), and a body in the sky is not here.
fn has_whole_sky(material_type: f32) -> bool {
    return is_sky_body() || (material_type >= 18.5 && material_type < 23.5 && !is_blades(material_type));
}

// What a surface under a sky sees of it and of the ground (`open_sky`).
fn sees_in_the_open(p: vec3<f32>, n: vec3<f32>, up: vec3<f32>, frag_xy: vec2<f32>, material_type: f32) -> vec3<f32> {
    if (!HAS_SHADOW_ATLAS) {
        return OPEN_FAR;
    }
    if (shadow_table[1].x <= 0.5 || has_whole_sky(material_type)) {
        return OPEN_FAR;
    }
    let far_off = taa_hashed() && length(p - camera.view_pos.xyz) > OPEN_ALL_M;
    return open_sky(p, n, normalize(up), frag_xy, select(select(1u, 2u, far_off), 4u, is_blades(material_type)));
}

// The light in the shade under a sky, over pi: the sky's on a surface facing `n`, and what the ground
// sends back up of the sky's light and of the Sun's, each by how much of it the place sees (`seen`).
fn light_in_the_open(n: vec3<f32>, up_in: vec3<f32>, seen: vec3<f32>, material_type: f32) -> vec3<f32> {
    let whole = sky_ambient(n, up_in);
    if (has_whole_sky(material_type)) {
        return whole;
    }
    let up = normalize(up_in);
    let below = CLOUDY_GROUND * (0.5 - 0.5 * dot(n, up));
    let sky_below = under_clouds(sky_level(), up, g_shade) * below;
    let sun_below = camera.sun_color.rgb * (sun_shown(camera.sun_direction.w) * max(dot(up, normalize(camera.sun_direction.xyz)), 0.0) / PI * g_shade.x * below);
    return max(whole - sky_below, vec3<f32>(0.0)) * seen.x + sky_below * seen.y + sun_below * seen.z;
}
