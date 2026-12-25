// ── STONES LAID IN A PATH ── (2026-12-24, src/renderer/path_stones.rs, docs/design/surface-marks.md)
// Pebbles that glow at night, worked out from the place itself: a net of small squares, a stone in some of
// them. How thick they lie is the pattern; what each is comes from its square's own number. No picture.
//
// NEAR, each stone is drawn, never narrower than a pixel and as much dimmer. FAR, where a square is smaller
// than a pixel, a pixel holds many: it takes their average, and a chance of being brighter or dimmer than that
// which shrinks as more stones share it, so the path glimmers and never flickers. (The idea of counting glints:
// Zirr and Kaplanyan 2016, "Real-time Rendering of Procedural Multiscale Materials".) Both give the same light.
//
// The rows lie at the end of the marks' buffer (87-marks.wgsl; its first row's z and w: how many paths, and where
// they start), PATH_ROWS for each:
//   0  where it starts, in the render frame; half its width      1  its turn: +Y up, +Z along
//   2  its length; the pattern; how bold it is drawn; proud       3  square, least and most stone, glow
//   4  thinnest, thickest, (spare)                                5  the bed's color; how much it hides
//   6  a stone's color by day; (spare)                            7  of an average square: stone, light, spread
//   8  the average glow color; (spare)                            9..12  a glow color; up to which share
const PATH_ROWS: u32 = 13u;
// How thick a regular pattern lies on average, 0 to 1 (a test measures it).
const PATH_MEAN: f32 = 0.37;

struct PathLaid {
    on: Covered,
    sends: vec3<f32>,
    lean: vec3<f32>,
}

// What the stones at a spot send (rgb, a share of the brightest), how much of the ground they cover, and how
// their round tops lean, across and along.
struct PathLight {
    sent: vec4<f32>,
    lean: vec2<f32>,
}

struct PathStone {
    r: f32,
    squash: f32,
    turn: f32,
    bright: f32,
    color: vec3<f32>,
}

fn path_row(i: u32) -> vec4<f32> {
    return bitcast<vec4<f32>>(surface_marks[i]);
}

// The glow color of a square whose number is `pick`.
fn path_color(at: u32, pick: f32) -> vec3<f32> {
    var k = 0u;
    while (k < 3u && pick > path_row(at + 9u + k).w) {
        k = k + 1u;
    }
    return path_row(at + 9u + k).rgb;
}

// What the stone of a square is like (`means` in path_stones.rs adds up the same sums).
fn path_stone(at: u32, c: vec2<i32>, sizes: vec2<f32>) -> PathStone {
    let a = lattice_hash(c + vec2<i32>(101, -37));
    let b = lattice_hash(c + vec2<i32>(-59, 211));
    let g = lattice_hash(c + vec2<i32>(13, 401));
    let color = path_color(at, lattice_hash(c + vec2<i32>(307, 17)));
    return PathStone(mix(sizes.x, sizes.y, a * a * a) * 0.5 + 0.0015 * b, 0.65 + 0.35 * b, b * 43.98, mix(0.18, 1.0, g * g), color);
}

// How thick they lie at `p` (metres from the middle and from the start), 0 to about 1. `half` is the path's half
// width; `wide` how much of the path a pixel takes in, across and along: finer than that melts into the average.
fn path_pattern(pattern: u32, p: vec2<f32>, half: f32, wide: vec2<f32>, bold: f32) -> f32 {
    if (pattern == 0u) {
        // Drifts: thick in the middle, which wanders, and in patches.
        let off = (p.x - (value_noise(vec2<f32>(p.y / 19.0, 3.5)) - 0.5) * 2.0) / half;
        let big = mix(value_noise(vec2<f32>(p.x / 1.2 + 9.2, p.y / 5.0)), 0.5, smoothstep(0.4, 1.6, max(wide.x / 1.2, wide.y / 5.0)));
        let small = mix(value_noise(vec2<f32>(p.x / 0.45 + 31.7, p.y / 1.85)), 0.5, smoothstep(0.4, 1.6, max(wide.x / 0.45, wide.y / 1.85)));
        return exp(-off * off * 2.6) * mix(0.2, 1.6, smoothstep(0.3, 0.72, big * 0.6 + small * 0.4));
    }
    // The others are drawn for a path 4.2 m wide and grow with it. Their bands lie 0.93 m apart there, so at most
    // five pairs of light and dark cross the view of a person looking down at them.
    let s = half / 2.1;
    let q = p / s;
    var phase = 0.0;
    var fine = max(wide.x, wide.y);
    if (pattern == 1u) {
        // Swirls: the nearest whorl's one arm, a turn further out each round, and not quite true.
        let j = floor(q.y / 4.4);
        var near = 1.0e9;
        var d = vec2<f32>(0.0);
        var hand = 1.0;
        for (var k = -1; k <= 1; k = k + 1) {
            let i = j + f32(k);
            let side = 1.0 - 2.0 * abs(i - 2.0 * floor(i * 0.5));
            let e = vec2<f32>(q.x - 0.75 * side, q.y - (i + 0.5) * 4.4);
            if (dot(e, e) < near) {
                near = dot(e, e);
                d = e;
                hand = side;
            }
        }
        let waver = value_noise(vec2<f32>(q.x * 0.9 + 7.0, q.y * 0.55)) + value_noise(vec2<f32>(q.x * 2.1 + 3.0, q.y * 1.3)) * 0.5 - 0.75;
        phase = sqrt(near) * 6.756 - atan2(d.y, d.x) * hand + 0.6 * waver;
    } else {
        // Waves: long bands that sway from side to side.
        phase = (q.x + 0.45 * sin(q.y * 1.178) + 0.2 * sin(q.y * 2.88 + 1.0)) * 6.756;
        fine = max(wide.x, wide.y * 0.6);
    }
    let band = smoothstep(0.52, 0.9, 0.5 + 0.5 * cos(phase));
    return mix(PATH_MEAN, band, bold * (1.0 - smoothstep(0.25, 0.8, fine / (0.93 * s))));
}

// The chance that a square at `p` holds a stone: the pattern, thinned out over the last 1.5 m at each end.
fn path_share(at: u32, p: vec2<f32>, half: f32, wide: vec2<f32>) -> f32 {
    let a2 = path_row(at + 2u);
    let a4 = path_row(at + 4u);
    let ends = smoothstep(0.0, 1.5, p.y) * smoothstep(0.0, 1.5, a2.x - p.y);
    return clamp(mix(a4.x, a4.y, path_pattern(u32(a2.y), p, half, wide, a2.z)), 0.0, 0.95) * ends;
}

// The light of the stones at `p`. `dx` and `dy`: how far one pixel to the right and one down reach on the path;
// `steep`: how straight down it is seen, 0 to 1.
fn path_light(at: u32, p: vec2<f32>, half: f32, dx: vec2<f32>, dy: vec2<f32>, steep: f32) -> PathLight {
    let wide = sqrt(dx * dx + dy * dy);
    let share = path_share(at, p, half, wide);
    if (share <= 0.001) {
        return PathLight(vec4<f32>(0.0), vec2<f32>(0.0));
    }
    let a3 = path_row(at + 3u);
    let cell = a3.x;
    let means = path_row(at + 7u).xyz;
    let far = smoothstep(0.45, 1.0, max(wide.x, wide.y) / cell);
    var out = vec4<f32>(0.0);
    var lean = vec2<f32>(0.0);
    if (far < 1.0) {
        // The pixel as an ellipse on the ground (metres squared), added to each stone's own.
        let px = vec3<f32>(wide.x * wide.x, wide.y * wide.y, dx.x * dx.y + dy.x * dy.y) * 0.16;
        let first = vec2<i32>(floor(p / cell - 0.5));
        for (var k = 0; k < 4; k = k + 1) {
            let c = first + vec2<i32>(k & 1, k >> 1u);
            if (lattice_hash(c) >= share) {
                continue;
            }
            let s = path_stone(at, c, a3.yz);
            let nudge = vec2<f32>(lattice_hash(c + vec2<i32>(3, 71)), lattice_hash(c + vec2<i32>(91, 5))) - 0.5;
            let d = p - (vec2<f32>(c) + 0.5 + nudge * 0.5) * cell;
            let cs = cos(s.turn);
            let sn = sin(s.turn);
            let long2 = s.r * s.r;
            let short2 = long2 * s.squash * s.squash;
            let xx = long2 * cs * cs + short2 * sn * sn + px.x;
            let yy = long2 * sn * sn + short2 * cs * cs + px.y;
            let xy = (short2 - long2) * cs * sn + px.z;
            let det = xx * yy - xy * xy;
            // As much of its light as it had before it was widened, whatever the softness of its edge.
            let keeps = long2 * s.squash / sqrt(det);
            let soft = clamp(1.3 * (1.0 - keeps), 0.12, 1.0);
            let off2 = (yy * d.x * d.x - 2.0 * xy * d.x * d.y + xx * d.y * d.y) / det * (1.0 - soft + 0.3 * soft * soft);
            let cover = (1.0 - smoothstep(1.0 - soft, 1.0, sqrt(off2))) * keeps * (1.0 - far);
            out = out + vec4<f32>(s.color * (cover * s.bright * (1.15 - 0.3 * min(off2, 1.0))), cover);
            lean = lean + d / s.r * (cover * 0.6 * (1.0 - soft));
        }
    }
    if (far > 0.0) {
        // Squares doubled across and along on their own until one is about a pixel, blended between sizes.
        let level = max(log2(1.5 * wide / cell), vec2<f32>(0.0));
        let step0 = floor(level);
        let f = level - step0;
        let together = (f.x * f.x + (1.0 - f.x) * (1.0 - f.x)) * (f.y * f.y + (1.0 - f.y) * (1.0 - f.y));
        let average = path_row(at + 8u).rgb;
        for (var k = 0; k < 4; k = k + 1) {
            let up = vec2<f32>(f32(k & 1), f32(k >> 1u));
            let w = mix(1.0 - f.x, f.x, up.x) * mix(1.0 - f.y, f.y, up.y);
            let l = step0 + up;
            let c = vec2<i32>(floor(p / (cell * exp2(l)))) + vec2<i32>(l) * vec2<i32>(4099, 8209);
            let n = max(share * exp2(l.x + l.y), 0.001);
            // Many small lights together: most near the average, a few far over it, and the average kept.
            let spread = log(1.0 + means.z / (n * together));
            let chance = sqrt(-2.0 * log(max(lattice_hash(c), 1.0e-6))) * cos(6.2831853 * lattice_hash(c + vec2<i32>(7919, -104)));
            let light = min(exp(sqrt(spread) * chance - 0.5 * spread), 24.0) * w * far * share * means.y;
            let color = mix(average, path_color(at, lattice_hash(c + vec2<i32>(312, 26))), 1.0 / sqrt(1.0 + n));
            out = out + vec4<f32>(color * light, 0.0);
        }
        out.w = out.w + far * share * means.x;
    }
    // They stand a little out of the bed, so the flatter they are seen, the more of the view is stone.
    let proud = min(1.0 + path_row(at + 2u).w * (1.0 / max(steep, 0.04) - 1.0), 1.0 / max(share * means.x * 1.6, 0.12));
    return PathLight(vec4<f32>(out.rgb * proud, min(out.w * proud, 1.0)), lean);
}

// `base` with the path that lies here, what its stones send out and how they lean. `flat_n` is the mesh's own
// normal, `view` the way to the eye; `dx` and `dy` how far one pixel to the right and one down reach.
fn path_stones(p: vec3<f32>, flat_n: vec3<f32>, view: vec3<f32>, dx: vec3<f32>, dy: vec3<f32>, base: Covered) -> PathLaid {
    var out = PathLaid(base, vec3<f32>(0.0), vec3<f32>(0.0));
    let have = surface_marks[0];
    for (var i = 0u; i < have.z; i = i + 1u) {
        let at = have.w + i * PATH_ROWS;
        let start = path_row(at);
        let turn = path_row(at + 1u);
        let back = vec4<f32>(-turn.xyz, turn.w);
        let l = cover_turned(back, p - start.xyz);
        let long = path_row(at + 2u).x;
        // It lies IN the ground: 6 cm above and below it, on what faces straight up.
        if (abs(l.x) > start.w || l.z < 0.0 || l.z > long || abs(l.y) > 0.06 || cover_turned(back, flat_n).y < 0.9) {
            continue;
        }
        let gx = cover_turned(back, dx).xz;
        let gy = cover_turned(back, dy).xz;
        let a3 = path_row(at + 3u);
        let bed = path_row(at + 5u);
        let s = path_light(at, l.xz, start.w, gx, gy, abs(cover_turned(back, view).y));
        let wide = max(sqrt(gx * gx + gy * gy), vec2<f32>(0.02));
        let edge = smoothstep(0.0, wide.x, start.w - abs(l.x)) * smoothstep(0.0, wide.y, min(l.z, long - l.z));
        let hides = bed.w * edge;
        let stone = s.sent.w * edge;
        out.on.albedo = mix(mix(base.albedo, bed.rgb, hides), path_row(at + 6u).rgb, stone);
        out.on.metallic = base.metallic * (1.0 - hides);
        out.on.roughness = mix(mix(base.roughness, 0.9, hides), 0.4, stone);
        out.on.f0 = mix(base.f0, vec3<f32>(0.04), hides);
        out.sends = s.sent.rgb * (a3.w * edge);
        out.lean = cover_turned(turn, vec3<f32>(s.lean.x, 0.0, s.lean.y));
        return out;
    }
    return out;
}
