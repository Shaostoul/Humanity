// ── SURFACE RELIEF ── (2026-12-23, renderer/surface_relief.rs, docs/design/surface-relief.md)
// Stones, bark and the joints between bricks are raised instead of painted on: the line of sight is followed
// down into the surface's own heights to the place it really meets, and everything is drawn as it is there
// (parallax occlusion mapping, Tatarchuk 2006); from there the key light's way out is followed the same way, so
// a stone shades the hollow beside it. The surface's shape does not change, so its outline stays flat.
//
// camera.relief[0] = the most steps down (0: no relief), the least, how far off it reaches in metres, the steps
// of its shade; row 1 and half of row 2 = how deep each ground material goes, metres; relief[2].z = 1 where hard
// edges are soft (2: and time shows, 91-lived-in.wgsl), relief[2].w = the most sizes of bumps.
// material.relief[0] = how deep a joint is (below 0 the lines stand out), how wide an edge rounds, how unevenly
// the plates lie, how high the grain is: all metres.

// How much of the key light the heights round this place let down to it (frag_tail).
var<private> g_relief_lit: f32 = 1.0;
// How low in its own heights this place lies (0 the top, 1 the bottom) and how much of that to believe: water
// gathers in what is low (84-ground-cover.wgsl).
var<private> g_relief_low: vec2<f32> = vec2<f32>(0.5, 0.0);
// How far the nearest joint between plates begins, metres (0 or less in it), and how much of it shows; set where plates are drawn.
var<private> g_joint: vec2<f32> = vec2<f32>(1.0e3, 0.0);

// One line of sight at a surface, in the surface's own frame (a planet's ground is worked out in the planet's).
struct Sight {
    // The mesh's own face, the way to the eye, and the way to the key light.
    n: vec3<f32>,
    v: vec3<f32>,
    l: vec3<f32>,
    // Metres to the eye, and metres one pixel covers.
    far: f32,
    footprint: f32,
    // Where between two steps the first one falls: another every frame, which the anti-aliasing evens out.
    chance: f32,
};

fn relief_on() -> bool {
    return camera.relief[0].x > 0.5;
}

fn sight_at(p: vec3<f32>, flat_n: vec3<f32>, v: vec3<f32>, footprint: f32, frag_xy: vec2<f32>) -> Sight {
    var chance = 0.5;
    if (taa_hashed()) {
        chance = taa_hash_threshold(frag_xy);
    }
    let l = body_sun_dir();
    return Sight(flat_n, v, normalize(l), length(camera.view_pos.xyz - p), footprint, clamp(chance, 0.05, 1.0));
}

// The same line of sight turned into a body's own frame.
fn sight_turned(s: Sight, turn: mat4x4<f32>) -> Sight {
    return Sight(
        normalize((turn * vec4<f32>(s.n, 0.0)).xyz),
        normalize((turn * vec4<f32>(s.v, 0.0)).xyz),
        normalize((turn * vec4<f32>(s.l, 0.0)).xyz),
        s.far, s.footprint, s.chance);
}

// How much of a relief `size` metres deep or wide shows from here: gone past the reach, and gone where a pixel
// is as wide as it.
fn relief_shows(s: Sight, size: f32) -> f32 {
    let reach = camera.relief[0].z;
    return (1.0 - smoothstep(0.6 * reach, reach, s.far)) * (1.0 - smoothstep(0.3, 1.0, s.footprint / max(size, 1.0e-5)));
}

// How far sideways the line of sight goes while it goes `depth` down. Held where it runs almost along the surface.
fn relief_along(s: Sight, depth: f32) -> vec3<f32> {
    let down = dot(s.v, s.n);
    return (s.n * down - s.v) / max(down, 0.12) * depth;
}

// The same for the light's way back up.
fn relief_out(s: Sight, depth: f32) -> vec3<f32> {
    let up = dot(s.l, s.n);
    return (s.l - s.n * up) / max(up, 0.1) * depth;
}

// The steps a line of sight takes: many where it runs along the surface, few straight down.
fn relief_steps(s: Sight) -> i32 {
    return max(i32(mix(camera.relief[0].x, camera.relief[0].y, clamp(dot(s.v, s.n), 0.0, 1.0)) + 0.5), 2);
}

// The most a height stood over the light's way out, as the share of the light left. A sixth of the depth over it
// hides it whole; a light along the surface is the mesh's own affair (its cosine), so the shade fades there.
fn relief_left(over: f32, s: Sight, shows: f32) -> f32 {
    return 1.0 - clamp(over * 6.0, 0.0, 1.0) * smoothstep(0.0, 0.1, dot(s.l, s.n)) * shows;
}

// ── The ground of a planet (20-surface-detail.wgsl): its colour pictures carry their heights ──

struct GroundRelief {
    // How far along the ground the line of sight went before it met it, metres.
    shift: vec3<f32>,
    // How low that is, 0 the top to 1 the bottom; how much of the key light gets there; how much of all this shows.
    low: f32,
    lit: f32,
    shows: f32,
};

fn relief_ground_deep(m: i32) -> f32 {
    return camera.relief[1 + (m >> 2u)][m & 3];
}

// How low the ground is at `p`: of its two commonest materials, `share` the second's.
fn relief_ground_low(p: vec3<f32>, axis: i32, a: i32, b: i32, share: f32, lod: vec2<f32>) -> f32 {
    var uv = p.xy;
    if (axis == 0) {
        uv = p.yz;
    } else if (axis == 1) {
        uv = p.xz;
    }
    var h = textureSampleLevel(ground_tex, ground_samp, uv / GROUND_TILE_M[a], GROUND_COLOR_LAYER[a], lod.x).a;
    if (share > 0.0) {
        h = mix(h, textureSampleLevel(ground_tex, ground_samp, uv / GROUND_TILE_M[b], GROUND_COLOR_LAYER[b], lod.y).a, share);
    }
    return 1.0 - h;
}

fn ground_relief(p: vec3<f32>, s: Sight, axis: i32, a: i32, b: i32, share: f32, gx: vec3<f32>, gy: vec3<f32>) -> GroundRelief {
    var out = GroundRelief(vec3<f32>(0.0), 0.5, 1.0, 0.0);
    let deep = mix(relief_ground_deep(a), relief_ground_deep(b), share);
    let shows = relief_shows(s, deep);
    if (shows <= 0.01) {
        return out;
    }
    let depth = deep * shows;
    // The copy of the picture the sampler's own eightfold filter would read.
    let wide = max(length(gx), length(gy));
    let px = max(max(min(length(gx), length(gy)), wide / 8.0), 1.0e-6) * f32(textureDimensions(ground_tex).x);
    let lod = max(log2(vec2<f32>(px / GROUND_TILE_M[a], px / GROUND_TILE_M[b])), vec2<f32>(0.0));

    let along = relief_along(s, depth);
    let steps = relief_steps(s);
    let dt = 1.0 / f32(steps);
    var t = 0.0;
    var gap = relief_ground_low(p, axis, a, b, share, lod);
    for (var i = 0; i < steps; i = i + 1) {
        let next = min((f32(i) + s.chance) * dt, 1.0);
        let now = relief_ground_low(p + along * next, axis, a, b, share, lod) - next;
        if (now <= 0.0) {
            // Between the last two: where the straight line through both gaps meets the ground.
            t = t + (next - t) * gap / max(gap - now, 1.0e-5);
            break;
        }
        gap = now;
        t = next;
    }
    out.shift = along * t;
    out.low = t;
    out.shows = shows;

    let rungs = i32(camera.relief[0].w);
    if (rungs > 0 && dot(s.l, s.n) > 0.0) {
        let way = relief_out(s, depth) * t;
        var over = 0.0;
        for (var i = 0; i < rungs; i = i + 1) {
            let up = (f32(i) + s.chance) / f32(rungs);
            let low = relief_ground_low(p + out.shift + way * up, axis, a, b, share, lod);
            // What stands over the light's way, less near the end of it: far off it only dims the light's edge.
            over = max(over, (t * (1.0 - up) - low) * (1.0 - 0.5 * up));
        }
        out.lit = relief_left(over, s, shows);
    }
    return out;
}

// ── Bark (type 22): its picture's alpha is its height ──

struct PictureRelief {
    uv: vec2<f32>,
    low: f32,
    lit: f32,
    shows: f32,
};

// How a step in metres along the surface moves the picture's two coordinates: their gradients there (Schueler
// 2013), from what one pixel's step does to both.
struct Ways {
    u: vec3<f32>,
    v: vec3<f32>,
};

fn picture_ways(n: vec3<f32>, wp_dx: vec3<f32>, wp_dy: vec3<f32>, uv_dx: vec2<f32>, uv_dy: vec2<f32>) -> Ways {
    let a = cross(wp_dy, n);
    let b = cross(n, wp_dx);
    let d = dot(n, cross(wp_dx, wp_dy));
    let k = select(0.0, 1.0 / d, abs(d) > 1.0e-14);
    return Ways((a * uv_dx.x + b * uv_dy.x) * k, (a * uv_dx.y + b * uv_dy.y) * k);
}

fn relief_picture_low(uv: vec2<f32>, lod: f32) -> f32 {
    return 1.0 - textureSampleLevel(albedo_texture, albedo_sampler, uv, lod).a;
}

fn picture_relief(uv: vec2<f32>, uv_dx: vec2<f32>, uv_dy: vec2<f32>, ways: Ways, s: Sight, deep: f32) -> PictureRelief {
    var out = PictureRelief(uv, 0.5, 1.0, 0.0);
    let shows = relief_shows(s, deep);
    if (shows <= 0.01) {
        return out;
    }
    let depth = deep * shows;
    let size = vec2<f32>(textureDimensions(albedo_texture, 0));
    let wide = max(length(uv_dx * size), length(uv_dy * size));
    let lod = max(log2(max(max(min(length(uv_dx * size), length(uv_dy * size)), wide / 8.0), 1.0e-6)), 0.0);
    let way = relief_along(s, depth);
    let along = vec2<f32>(dot(way, ways.u), dot(way, ways.v));
    let steps = relief_steps(s);
    let dt = 1.0 / f32(steps);
    var t = 0.0;
    var gap = relief_picture_low(uv, lod);
    for (var i = 0; i < steps; i = i + 1) {
        let next = min((f32(i) + s.chance) * dt, 1.0);
        let now = relief_picture_low(uv + along * next, lod) - next;
        if (now <= 0.0) {
            t = t + (next - t) * gap / max(gap - now, 1.0e-5);
            break;
        }
        gap = now;
        t = next;
    }
    out.uv = uv + along * t;
    out.low = t;
    out.shows = shows;
    let rungs = i32(camera.relief[0].w);
    if (rungs > 0 && dot(s.l, s.n) > 0.0) {
        let back = relief_out(s, depth) * t;
        let up_uv = vec2<f32>(dot(back, ways.u), dot(back, ways.v));
        var over = 0.0;
        for (var i = 0; i < rungs; i = i + 1) {
            let up = (f32(i) + s.chance) / f32(rungs);
            over = max(over, (t * (1.0 - up) - relief_picture_low(out.uv + up_uv * up, lod)) * (1.0 - 0.5 * up));
        }
        out.lit = relief_left(over, s, shows);
    }
    return out;
}

// ── Plates with lines between them: bricks, boards, slabs, panels ──

// A pattern of plates `size` metres each way with lines `line` metres wide, centred on the multiples of the
// size; `running` moves every other row half a plate along.
struct Plates {
    size: vec2<f32>,
    line: vec2<f32>,
    running: f32,
    // How wide an edge rounds, metres.
    edge: f32,
};

// How far into a line a place is, 0 on a plate to 1 at its bottom, and how that changes along both ways, per
// metre; how far the nearest line's edge is, metres; and which plate it is.
struct AtPlates {
    low: f32,
    lean: vec2<f32>,
    off: f32,
    plate: vec2<i32>,
};

fn at_plates(uv: vec2<f32>, p: Plates) -> AtPlates {
    let y = uv.y / p.size.y;
    let row = floor(y);
    let x = uv.x / p.size.x + 0.5 * p.running * (row - 2.0 * floor(row * 0.5));
    let from_line = vec2<f32>(x - floor(x + 0.5), y - floor(y + 0.5)) * p.size;
    // A way with no line has its nearest one nowhere.
    let off = abs(from_line) - 0.5 * p.line + select(vec2<f32>(0.0), vec2<f32>(1.0e4), p.line <= vec2<f32>(0.0));
    let t = clamp(vec2<f32>(0.5) - off / p.edge, vec2<f32>(0.0), vec2<f32>(1.0));
    let low = t * t * (3.0 - 2.0 * t);
    let steep = -6.0 * t * (1.0 - t) / p.edge * sign(from_line);
    var out = AtPlates(low.x, vec2<f32>(steep.x, 0.0), min(off.x, off.y), vec2<i32>(i32(floor(x)), i32(row)));
    if (low.y > low.x) {
        out.low = low.y;
        out.lean = vec2<f32>(0.0, steep.y);
    }
    return out;
}

struct Raised {
    // Where the line of sight meets the surface; how the surface leans there; how much of the sky and of the key
    // light gets to it.
    uv: vec2<f32>,
    normal: vec3<f32>,
    sky: f32,
    lit: f32,
};

// `uv` is metres along the surface each way and `ways` the unit steps of both; `relief` is material.relief.
fn plates_relief(uv: vec2<f32>, ways: Ways, p: Plates, relief: vec4<f32>, s: Sight, normal: vec3<f32>) -> Raised {
    var out = Raised(uv, normal, 1.0, 1.0);
    let deep = abs(relief.x);
    let proud = relief.x < 0.0;
    let gap = max(min(select(1.0e4, p.line.x, p.line.x > 0.0), select(1.0e4, p.line.y, p.line.y > 0.0)), 1.0e-4);
    var lean = vec2<f32>(0.0);
    let shows = relief_shows(s, deep + gap) * select(0.0, 1.0, deep > 0.0);
    var here = at_plates(uv, p);
    if (shows > 0.01) {
        let depth = deep * shows;
        let way = relief_along(s, depth);
        let along = vec2<f32>(dot(way, ways.u), dot(way, ways.v));
        let rungs = select(0, min(i32(camera.relief[0].w), 8), dot(s.l, s.n) > 0.0);
        // Away from every line the plate is flat: nothing to look for, but for the shade of a line that stands out.
        var near = length(along) + p.edge;
        if (proud && rungs > 0) {
            near = near + length(relief_out(s, depth));
        }
        if (here.off < near) {
            let steps = min(relief_steps(s), 16);
            var t = 0.0;
            var over_it = select(here.low, 1.0 - here.low, proud);
            for (var i = 0; i < steps; i = i + 1) {
                let next = min((f32(i) + s.chance) / f32(steps), 1.0);
                let there = at_plates(uv + along * next, p);
                let now = select(there.low, 1.0 - there.low, proud) - next;
                if (now <= 0.0) {
                    t = t + (next - t) * over_it / max(over_it - now, 1.0e-5);
                    break;
                }
                over_it = now;
                t = next;
            }
            out.uv = uv + along * t;
            here = at_plates(out.uv, p);
            lean = here.lean * select(-depth, depth, proud);
            let low = select(here.low, 1.0 - here.low, proud);
            if (!proud) {
                // A slot sees the strip of sky its width leaves open.
                out.sky = mix(1.0, gap / (gap + 2.0 * deep), low * shows);
            }
            if (rungs > 0 && low > 0.02) {
                let back = relief_out(s, depth) * low;
                let up_uv = vec2<f32>(dot(back, ways.u), dot(back, ways.v));
                var over = 0.0;
                for (var i = 0; i < rungs; i = i + 1) {
                    let up = (f32(i) + s.chance) / f32(rungs);
                    let there = at_plates(out.uv + up_uv * up, p);
                    over = max(over, low * (1.0 - up) - select(there.low, 1.0 - there.low, proud));
                }
                out.lit = relief_left(over, s, shows);
            }
        } else if (proud) {
            out.uv = uv + along;
        }
    }
    // No two plates lie quite level: each leans its own way, seen while a plate is a few pixels wide.
    let seen = 1.0 - smoothstep(0.1, 0.35, s.footprint / min(p.size.x, p.size.y));
    if (relief.z > 0.0 && seen > 0.0) {
        let tip = vec2<f32>(lattice_hash(here.plate + vec2<i32>(311, 77)), lattice_hash(here.plate + vec2<i32>(-59, 1013))) - 0.5;
        lean = lean + tip * 2.0 * relief.z / p.size * (1.0 - here.low) * seen;
    }
    if (dot(lean, lean) > 0.0) {
        out.normal = normalize(normal - ways.u * lean.x - ways.v * lean.y);
    }
    if (!proud) {
        g_joint = vec2<f32>(max(here.off, 0.0), shows);
    }
    return out;
}

// The joint between a home's one-metre panels (material type 0), metres wide.
const PANEL_JOINT_M: f32 = 0.006;

// ── The grain of a surface: plaster, stone, wood ──

// How a grain `high` metres leans the surface, along both ways: bumps 25 times as wide as they are high, and
// half of those on them. `q` is the place in metres, `stretch` how much longer the bumps are along each way.
fn grain_lean(q: vec2<f32>, high: f32, stretch: vec2<f32>, footprint: f32) -> vec2<f32> {
    var lean = vec2<f32>(0.0);
    var wide = 25.0 * high;
    var tall = high;
    for (var o = 0; o < 2; o = o + 1) {
        let seen = 1.0 - smoothstep(0.2, 0.6, footprint / wide);
        if (seen > 0.0) {
            let cell = wide * stretch;
            let at = q / cell + vec2<f32>(17.0 * f32(o), 31.0 * f32(o));
            let here = value_noise(at);
            lean = lean + vec2<f32>(value_noise(at + vec2<f32>(0.25, 0.0)) - here, value_noise(at + vec2<f32>(0.0, 0.25)) - here)
                / (0.25 * cell) * tall * seen;
        }
        wide = wide * 0.5;
        tall = tall * 0.5;
    }
    return lean;
}

// The two ways a world-space pattern runs over a face (10-lighting-patterns.wgsl `triplanar_uv`): along the
// world's own axes.
fn axis_ways(n: vec3<f32>) -> Ways {
    let an = abs(n);
    if (an.y > an.x && an.y > an.z) {
        return Ways(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(0.0, 0.0, 1.0));
    }
    if (an.x > an.z) {
        return Ways(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, 0.0, 1.0));
    }
    return Ways(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(0.0, 1.0, 0.0));
}

// ── SOFT EDGES (2026-12-24, renderer/soft_edges.rs) ──
// Each corner of a flat face brings how far it lies from the face's hard edges, so this pixel has its own
// distances, and how fast one grows across the face says how sharp that edge is. Within `soft_m` of an edge the
// surface leans round it, by half the edge's angle at the edge itself, as a real rounded edge does. An edge
// narrower than a pixel keeps its share of the pixel's light. Below 0 is an inner edge, which stays sharp.
// `stretched`: one box stretched to its size, a door or a crate. All its edges are right angles, so a distance that
// does not grow by 2 a metre says how far it was stretched.
fn edge_lean(told: vec4<f32>, told_dx: vec4<f32>, told_dy: vec4<f32>, n: vec3<f32>, p_dx: vec3<f32>, p_dy: vec3<f32>, soft_m: f32, stretched: bool) -> vec3<f32> {
    let a = cross(p_dy, n);
    let b = cross(n, p_dx);
    let area = dot(p_dx, a);
    var lean = vec3<f32>(0.0);
    if (abs(area) < 1.0e-20) {
        return lean;
    }
    let reach = max(soft_m, max(length(p_dx), length(p_dy)));
    for (var i = 0; i < 4; i = i + 1) {
        if (told[i] <= 0.0 || told[i] > 400.0) {
            continue;
        }
        let grows = (a * told_dx[i] + b * told_dy[i]) / area;
        let found = max(length(grows), 1.0e-6);
        let sharp = select(max(found - 1.0, 0.0), 1.0, stretched);
        let near = 1.0 - told[i] / (select(max(found, 1.0), found, stretched) * reach);
        if (near > 0.0) {
            lean = lean - grows / found * (sharp * near);
        }
    }
    return lean * (soft_m / reach);
}

// ── DETAIL AT EVERY SIZE (2026-12-24) ──
// Bumps, smaller bumps on them, and so on, worked out at the pixel: no picture, so nothing repeats. A size fades
// out before it is as small as a pixel, so nothing shimmers. One height drives the lean, the colour and the gloss.

// Smooth noise in space (Perlin 2001, "Noise hardware": simplex noise), about -1 to 1, and which way it grows.
// Its corners are whole numbers, as `lattice_hash`'s are (10-lighting-patterns.wgsl, BUG-103).
struct Simplex {
    // From each of the four corners of the tetrahedron it lies in to this place, and each corner's hash.
    x0: vec3<f32>,
    x1: vec3<f32>,
    x2: vec3<f32>,
    x3: vec3<f32>,
    h: vec4<u32>,
};
fn simplex_at(p: vec3<f32>) -> Simplex {
    let cell = floor(p + dot(p, vec3<f32>(1.0 / 3.0)));
    let x0 = p - cell + dot(cell, vec3<f32>(1.0 / 6.0));
    // Which of the six tetrahedra: the largest of the three first.
    // Three alike: x first, then y, or two of the corners would be wrong.
    let xy = x0.x >= x0.y;
    let yz = x0.y >= x0.z;
    let xz = x0.x >= x0.z;
    let first = vec3<bool>(xy && xz, !xy && yz, !xz && !yz);
    let last = vec3<bool>(!xy && !xz, xy && !yz, xz && yz);
    let i1 = select(vec3<f32>(0.0), vec3<f32>(1.0), first);
    let i2 = select(vec3<f32>(1.0), vec3<f32>(0.0), last);
    // A const: as a let, naga writes it twice once the switches are filled in, and no pipeline is made (validate_wgsl).
    const k = vec3<u32>(0x27D4EB2Du, 0x165667B1u, 0x9E3779B1u);
    // A whole number under four million, added to this, stands in a float's lowest bits.
    let c = bitcast<vec3<u32>>(cell + 12582912.0) * k;
    let base = c.x + c.y + c.z;
    // The far corner: all three of k added up.
    let far = base + 0xDC62CC8Fu;
    let h1 = base + select(select(k.z, k.y, first.y), k.x, first.x);
    let h2 = far - select(select(k.z, k.y, last.y), k.x, last.x);
    var h = vec4<u32>(base, h1, h2, far);
    h = (h ^ (h >> vec4<u32>(15u))) * 0x7FEB352Du;
    return Simplex(x0, x0 - i1 + vec3<f32>(1.0 / 6.0), x0 - i2 + vec3<f32>(1.0 / 3.0), x0 - vec3<f32>(0.5), h);
}
fn simplex_slope(p: vec3<f32>) -> vec4<f32> {
    let s = simplex_at(p);
    // Written out: a loop over the four costs more than what it does.
    return SIMPLEX_TIMES * (simplex_corner(s.h.x, s.x0) + simplex_corner(s.h.y, s.x1) + simplex_corner(s.h.z, s.x2) + simplex_corner(s.h.w, s.x3));
}
// The noise alone, for half of what its slope costs beside it.
fn simplex(p: vec3<f32>) -> f32 {
    let s = simplex_at(p);
    let t = max(vec4<f32>(0.5) - vec4<f32>(dot(s.x0, s.x0), dot(s.x1, s.x1), dot(s.x2, s.x2), dot(s.x3, s.x3)), vec4<f32>(0.0));
    let along = vec4<f32>(dot(way_of(s.h.x), s.x0), dot(way_of(s.h.y), s.x1), dot(way_of(s.h.z), s.x2), dot(way_of(s.h.w), s.x3));
    let t2 = t * t;
    return SIMPLEX_TIMES * dot(t2 * t2, along);
}
// Three numbers from 0 to 1 out of one hash, ten bits each: put straight into a float's own bits, since a graphics card
// turns whole numbers into floats at a quarter of its speed.
fn three_of(h: u32) -> vec3<f32> {
    return bitcast<vec3<f32>>(((vec3<u32>(h, h >> 10u, h >> 20u) & vec3<u32>(1023u)) << vec3<u32>(13u)) | vec3<u32>(0x3F800000u)) - 1.0;
}
// The way a corner of the noise leans: three numbers from -1 to 1. The bits below each one's first nine are the next
// one's too, which nobody can see.
fn way_of(h: u32) -> vec3<f32> {
    return bitcast<vec3<f32>>((vec3<u32>(h >> 9u, h, h << 9u) & vec3<u32>(0x007FFFFFu)) | vec3<u32>(0x40000000u)) - 3.0;
}
fn simplex_corner(h: u32, x: vec3<f32>) -> vec4<f32> {
    let t = max(0.5 - dot(x, x), 0.0);
    let way = way_of(h);
    let t2 = t * t;
    let along = dot(way, x);
    return vec4<f32>(way * (t2 * t2) - x * (8.0 * t2 * t * along), t2 * t2 * along);
}
// What brings it to 1 at its highest (soft_edges_tests.rs holds it).
const SIMPLEX_TIMES: f32 = 66.0;
// The next size is this much smaller: not a whole number, so the sizes never line up.
const FINER: f32 = 2.17;

struct Fine {
    // How the surface leans, metres up a metre along; how high this place is, -1 to 1.
    lean: vec3<f32>,
    high: f32,
    told: vec2<f32>,
};
// What the sizes about 4.5 and 1.8 cm wide are here (-1 to 1), for what time leaves on it; this where it has none.
const NOT_TOLD: f32 = 9.0;

// `high` metres is the largest bumps' height, `widest` metres their width, `falls` how high the next size is beside
// it, `worn` how much smoother the tops are than the hollows. `sizes` is the most of them, `wide` a pixel's width.
fn detail_at(p: vec3<f32>, high: f32, widest: f32, falls: f32, worn: f32, sizes: i32, wide: f32) -> Fine {
    var size = widest;
    var tall = 1.0;
    var all = 0.0;
    var sum = 0.0;
    var lean = vec3<f32>(0.0);
    var rough = 1.0;
    var told = vec2<f32>(NOT_TOLD);
    for (var o = 0; o < sizes; o = o + 1) {
        let seen = 1.0 - smoothstep(0.2, 0.6, wide / size);
        if (seen <= 0.0) {
            break;
        }
        let here = simplex_slope(p / size + vec3<f32>(17.3, 31.7, 47.1) * f32(o));
        let much = tall * seen * rough;
        // Each size is FINER times the next, so just one of them lies in each of these.
        told = select(told, vec2<f32>(here.w * seen), abs(log2(vec2<f32>(0.045, 0.018) / size)) < vec2<f32>(0.5587));
        sum = sum + here.w * much;
        lean = lean + here.xyz * (much / size);
        all = all + tall;
        rough = rough * clamp(1.0 - worn * (0.5 + 0.7 * here.w), 0.0, 1.0);
        size = size / FINER;
        tall = tall * falls;
    }
    return Fine(lean * high, clamp(sum / max(all, 1.0) * 1.6, -1.0, 1.0), told);
}

// A pixel's own place on its mesh and its distances to the face's hard edges, each with its change to the next pixel
// across and down, and the pixel's own size in the world the same way.
struct Near {
    edges: vec4<f32>,
    edges_dx: vec4<f32>,
    edges_dy: vec4<f32>,
    own: vec3<f32>,
    own_dx: vec3<f32>,
    own_dy: vec3<f32>,
    p_dx: vec3<f32>,
    p_dy: vec3<f32>,
    stretched: bool,
};

struct NearLook {
    normal: vec3<f32>,
    albedo: vec3<f32>,
    roughness: f32,
    // How high its bumps stand here, -1 to 1; and those of two sizes alone (Fine `told`).
    high: f32,
    told: vec2<f32>,
};

fn near_on() -> bool {
    return lived_on() || (material.relief[1].x > 0.0 && camera.relief[2].z > 0.5) || (material.relief[1].y > 0.0 && camera.relief[2].w > 0.5);
}

// Whether a thing is drawn larger or smaller than its mesh is.
fn is_stretched(m: mat4x4<f32>) -> bool {
    let long = vec3<f32>(dot(m[0].xyz, m[0].xyz), dot(m[1].xyz, m[1].xyz), dot(m[2].xyz, m[2].xyz));
    return any(abs(long - 1.0) > vec3<f32>(0.001));
}

// `flat_n` is the mesh's own direction here, `normal` the one its pattern has given it.
fn near_look(at: Near, flat_n: vec3<f32>, normal: vec3<f32>, albedo: vec3<f32>, roughness: f32) -> NearLook {
    var out = NearLook(normal, albedo, roughness, 0.0, vec2<f32>(NOT_TOLD));
    let how = material.relief[1];
    if (how.x > 0.0 && camera.relief[2].z > 0.5) {
        out.normal = normalize(out.normal + edge_lean(at.edges, at.edges_dx, at.edges_dy, flat_n, at.p_dx, at.p_dy, how.x, at.stretched));
    }
    if (how.y > 0.0 && camera.relief[2].w > 0.5) {
        let more = material.relief[2];
        let f = detail_at(at.own, how.y, how.z, how.w, more.x, i32(camera.relief[2].w), max(length(at.own_dx), length(at.own_dy)));
        // The slope, turned from the mesh's own ways to the world's: how much it rises to the next pixels.
        let a = cross(at.p_dy, flat_n);
        let b = cross(flat_n, at.p_dx);
        let area = dot(at.p_dx, a);
        if (abs(area) > 1.0e-20) {
            out.normal = normalize(out.normal - (a * dot(f.lean, at.own_dx) + b * dot(f.lean, at.own_dy)) / area);
        }
        out.high = f.high;
        out.told = f.told;
        out.albedo = out.albedo * clamp(1.0 + more.y * f.high, 0.3, 1.8);
        out.roughness = clamp(out.roughness - more.z * f.high, 0.05, 1.0);
    }
    return out;
}
