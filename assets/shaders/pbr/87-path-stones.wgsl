// ── STONES LAID IN THE SIDEWALKS ── (2026-12-24, src/engine/path_stones.rs, docs/design/surface-marks.md)
// Pebbles that glow at night, in every sidewalk of a ring at once. No picture and no list: the ring's streets
// stand on a regular lattice, as its lamps do (87-street-lamps.wgsl), so a spot itself says which sidewalk it is
// on and which stone. How thick they lie is the pattern; what each is comes from its square's own number.
//
// NEAR, each stone is drawn, never narrower than a pixel and as much dimmer. FURTHER, where a square is smaller
// than a pixel, a pixel holds many: it takes their average and a chance of being brighter or dimmer, less of it
// the more stones share it. (The idea of counting glints: Zirr and Kaplanyan 2016, "Real-time Rendering of
// Procedural Multiscale Materials".) FAR, and overhead, a sidewalk is thinner than a pixel: the pixel takes as
// much of it as it covers. All of them give the same light, so nothing shimmers and nothing steps.
//
// The rows lie at the end of the marks' buffer (87-marks.wgsl; its first row's z: 1 when there are any, w: where
// they start). Metres along the ring and round it are measured from the eye:
//   0  the eye, in the render frame; how far it is from the axis    1  along the ring; how many rings
//   2  straight down at the eye; the row of the lines that show the way (87-way-lines.wgsl; 0: none)
//   then for each ring    its two ends, its floor's radius, its streets' row | its blocks, its towns, their row; the
//                         table of its lines (0: none, it is too far away)
//                         | round it: to the middle of the nearest town's own street, from one of those to the next, how
//                         long a block is, half of what those streets are wider than the others
//                         | along it: to the middle of the nearest street round it, how far apart those lie; which one
//                         that is, and which avenue the town's own is
//   for each ring's five  half its width and length; its sidewalks, from this row up to that
//   kinds of street       | its paint, from this row up to that; (0); (0)
//   for each sidewalk     how far across its street its middle is; half its width; its pattern (-1: its town's)
//   for each paint        87-road-paint.wgsl
//   for each town         its stones' row; its pattern; the thinnest and the thickest they lie
//   for each kind         square, least and most stone, glow | the bed's color, how much it hides
//   of stones             | their average color by day, how proud | of an average square: stone, light, light with its
//                         halo, spread | the average glow color | four glow colors, each up to which share
//                         | the same four by day
const PATH_HEAD: u32 = 3u;
const PATH_RING: u32 = 4u;
// The light a stone throws on the bed: how bright beside its own, how far it reaches (in squares), and how much
// of all the light the bed takes up and spreads. path_stones.rs has the same three.
const PATH_HALO: f32 = 0.3;
const PATH_HALO_WIDE: f32 = 0.2;
const PATH_BED: f32 = 0.18;
// A stone starts small where the pattern begins to have it, and is whole this much of a share further on.
const PATH_EASE: f32 = 0.1;
// The regular patterns' bands lie 0.93 m times these apart: the swirls', the waves'. A whorl stands so many times the first
// from the next and is gone from the one to the other of the last two, or a view would be full of strong stripes (a test
// looks at them, and a denser one failed it).
const PATH_SIZE: f32 = 0.65;
const PATH_WAVES: f32 = 0.85;
const PATH_GAP: f32 = 6.6;
const PATH_WHORL: vec2<f32> = vec2<f32>(1.3, 2.0);
// A sunflower or a mandala again every so many times half the sidewalk's width.
const PATH_HEADS: f32 = 3.2;

struct PathLaid {
    on: Covered,
    sends: vec3<f32>,
    lean: vec3<f32>,
    // A reflector's part (87-road-paint.wgsl).
    gives_back: f32,
}

// What the stones at a spot send (rgb, a share of the brightest), how much of the ground they cover, and how
// their round tops lean, across and along the sidewalk.
struct PathLight {
    sent: vec4<f32>,
    lean: vec2<f32>,
    // Their color by day, and how rough they are.
    day: vec4<f32>,
    // How much darker the bed is right beside one, where little of the sky reaches it.
    shade: f32,
}

struct PathStone {
    r: f32,
    squash: f32,
    turn: f32,
    bright: f32,
    color: vec3<f32>,
    day: vec3<f32>,
}

fn path_row(i: u32) -> vec4<f32> {
    return bitcast<vec4<f32>>(surface_marks[i]);
}

// Which of its kind's colors a square has whose number is `pick`.
fn path_color(kind: u32, pick: f32) -> u32 {
    var k = 0u;
    while (k < 3u && pick > path_row(kind + 5u + k).w) {
        k = k + 1u;
    }
    return k;
}

// What the stone of a square is like (`sums` in path_stones.rs adds up the same).
fn path_stone(kind: u32, c: vec2<i32>, sizes: vec2<f32>) -> PathStone {
    let a = lattice_hash(c + vec2<i32>(101, -37));
    let b = lattice_hash(c + vec2<i32>(-59, 211));
    let g = lattice_hash(c + vec2<i32>(13, 401));
    let color = path_color(kind, lattice_hash(c + vec2<i32>(307, 17)));
    return PathStone(mix(sizes.x, sizes.y, a * a * a) * 0.5 + 0.0015 * b, 0.65 + 0.35 * b, b * 43.98, mix(0.18, 1.0, g * g), path_row(kind + 5u + color).rgb, path_row(kind + 9u + color).rgb);
}

// The light of a stone's halo beside its own, all of each added up.
fn path_halo(r: f32, squash: f32, wide: f32) -> f32 {
    return PATH_HALO * (0.6667 * r * wide + wide * wide * 0.16667) / (r * r * squash);
}

// Sunflowers, eight petals round a heart whose seeds lie where eight arms one way cross five the other, or mandalas, a star of
// six rays and six petals between them; one after the other down the middle, with loose stones round them. Broad shapes with
// room between: many edges side by side are strong stripes, which can harm people, and a test counts them. `q` and `wide` in
// halves of the sidewalk's width.
fn path_heads(petals: bool, q: vec2<f32>, wide: f32) -> f32 {
    let j = floor(q.y / PATH_HEADS);
    let d = vec2<f32>(q.x, q.y - (j + 0.5) * PATH_HEADS);
    let r = length(d) / 0.94;
    // Every other one turns the other way.
    let a = atan2(d.y, d.x) * (1.0 - 2.0 * abs(j - 2.0 * floor(j * 0.5)));
    let lobe = 0.5 + 0.5 * cos(select(8.0, 6.0, petals) * a);
    var lies = 0.0;
    if (petals) {
        let star = smoothstep(0.0, 0.09, 0.2 + 0.44 * lobe - r);
        lies = max(star, smoothstep(0.0, 0.09, 0.98 * pow(max(1.0 - lobe, 1.0e-4), 0.22) - r) * smoothstep(0.0, 0.08, r - 0.5 - 0.34 * lobe));
    } else {
        let l = log(max(r, 0.05));
        let seeds = 0.82 + 0.09 * (cos(8.0 * a - 5.0 * l) + cos(5.0 * a + 8.0 * l));
        // Narrower toward the tip.
        let t = clamp((r - 0.55) / 0.4, 0.0, 1.0);
        lies = max(seeds * (1.0 - smoothstep(0.39, 0.45, r)), smoothstep(0.0, 0.22, lobe - 0.12 - 0.8 * t * t) * smoothstep(0.52, 0.58, r));
    }
    lies = lies * (1.0 - smoothstep(0.94, 0.99, r));
    let loose = 0.16 * (0.5 + value_noise(vec2<f32>(q.x / 0.45 + 31.7, q.y / 1.1)));
    let clear = 0.3 + 0.7 * smoothstep(1.0, 1.12, r);
    return mix(loose * clear + lies * (1.0 - loose), select(0.26, 0.245, petals), smoothstep(0.1, 0.32, wide));
}

// How thick they lie at `p` (metres from the middle and along), 0 to about 1. `half` is the sidewalk's half
// width; `wide` how much of it a pixel takes in, across and along: finer than that melts into the average.
fn path_pattern(pattern: u32, p: vec2<f32>, half: f32, wide: vec2<f32>) -> f32 {
    if (pattern == 0u) {
        // Drifts: thick in the middle, which wanders, and in patches.
        let off = p.x / half - (value_noise(vec2<f32>(p.y / 19.0, 3.5)) - 0.5) * 0.7;
        let big = mix(value_noise(vec2<f32>(p.x / 1.2 + 9.2, p.y / 5.0)), 0.5, smoothstep(0.4, 1.6, max(wide.x / 1.2, wide.y / 5.0)));
        let small = mix(value_noise(vec2<f32>(p.x / 0.45 + 31.7, p.y / 1.85)), 0.5, smoothstep(0.4, 1.6, max(wide.x / 0.45, wide.y / 1.85)));
        return mix(exp(-off * off * 2.6), 0.5, smoothstep(0.5, 2.0, wide.x / half)) * mix(0.2, 1.6, smoothstep(0.3, 0.72, big * 0.6 + small * 0.4));
    }
    if (pattern > 2u) {
        return path_heads(pattern == 4u, p / half, max(wide.x, wide.y) / half);
    }
    let size = select(PATH_WAVES, PATH_SIZE, pattern == 1u);
    let q = p / size;
    // What is left between the bands' own, on average and where a whorl ends.
    let mean = select(0.35, 0.37, pattern == 1u);
    var loose = mean;
    var there = 1.0;
    var phase = 0.0;
    var fine = max(wide.x, wide.y);
    if (pattern == 1u) {
        // Swirls: the nearest whorl's one arm, a turn further out each round, and not quite true. Loose stones between.
        let j = floor(q.y / PATH_GAP);
        var near = 1.0e9;
        var d = vec2<f32>(0.0);
        var hand = 1.0;
        for (var k = -1; k <= 1; k = k + 1) {
            let i = j + f32(k);
            let side = 1.0 - 2.0 * abs(i - 2.0 * floor(i * 0.5));
            let e = vec2<f32>(q.x - 0.55 * side, q.y - (i + 0.5) * PATH_GAP);
            if (dot(e, e) < near) {
                near = dot(e, e);
                d = e;
                hand = side;
            }
        }
        let waver = value_noise(vec2<f32>(q.x * 0.9 + 7.0, q.y * 0.55)) + value_noise(vec2<f32>(q.x * 2.1 + 3.0, q.y * 1.3)) * 0.5 - 0.75;
        there = 1.0 - smoothstep(PATH_WHORL.x, PATH_WHORL.y, sqrt(near));
        loose = mean * (0.5 + value_noise(vec2<f32>(p.x / 0.45 + 31.7, p.y / 1.1)));
        phase = sqrt(near) * 6.756 - atan2(d.y, d.x) * hand + 0.6 * waver;
    } else {
        // Waves: long bands that sway from side to side.
        phase = (q.x + 0.45 * sin(q.y * 1.178) + 0.2 * sin(q.y * 2.88 + 1.0)) * 6.756;
        fine = max(wide.x, wide.y * 0.6);
    }
    return mix(mix(loose, smoothstep(0.52, 0.9, 0.5 + 0.5 * cos(phase)), there), mean, smoothstep(0.25, 0.8, fine / (0.93 * size)));
}

// The chance that a square at `p` (from the sidewalk's own middle) holds a stone: its town's pattern from thinnest to
// thickest, thinned out over the last 1.5 m at each end. `half` is half its width and length, `seed` its own number.
fn path_share(town: vec4<f32>, pattern: u32, p: vec2<f32>, half: vec2<f32>, wide: vec2<f32>, seed: f32) -> f32 {
    let thick = path_pattern(pattern, vec2<f32>(p.x, p.y + half.y + 97.3 * seed), half.x, wide);
    return clamp(mix(town.z, town.w, thick), 0.0, 0.95) * smoothstep(0.0, 1.5, half.y - abs(p.y) + 0.02);
}

// The net lies askew, so that its rows do not run along the street.
fn path_askew(v: vec2<f32>) -> vec2<f32> {
    return vec2<f32>(0.8 * v.x - 0.6 * v.y, 0.6 * v.x + 0.8 * v.y);
}

// The light of the stones at `at`, where a square holds one by the chance `share`. `dx` and `dy`: how far one pixel
// to the right and one down reach on the ground; `steep`: how straight down it is seen, 0 to 1.
fn path_light(kind: u32, share: f32, at: vec2<f32>, dx_at: vec2<f32>, dy_at: vec2<f32>, steep: f32, seed: vec2<i32>) -> PathLight {
    if (share <= 0.001) {
        return PathLight(vec4<f32>(0.0), vec2<f32>(0.0), vec4<f32>(0.0), 0.0);
    }
    let size = path_row(kind);
    let sums = path_row(kind + 3u);
    let average = path_row(kind + 4u).rgb;
    let cell = size.x;
    let p = path_askew(at);
    let dx = path_askew(dx_at);
    let dy = path_askew(dy_at);
    let wide = sqrt(dx * dx + dy * dy);
    let across = max(wide.x, wide.y) / cell;
    let far = smoothstep(0.45, 1.0, across);
    let plain = smoothstep(3.0, 8.0, across);
    var out = vec4<f32>(0.0);
    var lean = vec2<f32>(0.0);
    var day = vec4<f32>(0.0);
    var shade = 0.0;
    if (far < 1.0) {
        // The pixel as an ellipse on the ground (metres squared), added to each stone's own.
        let px = vec3<f32>(wide.x * wide.x, wide.y * wide.y, dx.x * dx.y + dy.x * dy.y) * 0.16;
        let first = vec2<i32>(floor(p / cell - 0.5));
        for (var k = 0; k < 4; k = k + 1) {
            let here = first + vec2<i32>(k & 1, k / 2);
            let c = here + seed;
            let has = clamp((share + min(share, PATH_EASE * 0.5) - lattice_hash(c)) / PATH_EASE, 0.0, 1.0);
            if (has <= 0.0) {
                continue;
            }
            let s = path_stone(kind, c, size.yz);
            let r = s.r * sqrt(has);
            let nudge = vec2<f32>(lattice_hash(c + vec2<i32>(3, 71)), lattice_hash(c + vec2<i32>(91, 5))) - 0.5;
            let d = p - (vec2<f32>(here) + 0.5 + nudge * 0.66) * cell;
            let cs = cos(s.turn);
            let sn = sin(s.turn);
            let long2 = r * r;
            let short2 = long2 * s.squash * s.squash;
            let xx = long2 * cs * cs + short2 * sn * sn + px.x;
            let yy = long2 * sn * sn + short2 * cs * cs + px.y;
            let xy = (long2 - short2) * cs * sn + px.z;
            let det = xx * yy - xy * xy;
            // As much of its light as it had before it was widened, whatever the softness of its edge.
            let keeps = long2 * s.squash / sqrt(det);
            let soft = clamp(1.3 * (1.0 - keeps), 0.12, 1.0);
            let sharp = 1.0 - soft;
            let grow = sharp + 0.3 * soft * soft;
            // Not quite round: three gentle corners of its own.
            let e = d / max(length(d), 1.0e-6);
            let corners = (lattice_hash(c + vec2<i32>(17, -9)) - 0.5) * e.x * (4.0 * e.x * e.x - 3.0) + (lattice_hash(c + vec2<i32>(-23, 31)) - 0.5) * e.y * (3.0 - 4.0 * e.y * e.y);
            let off2 = (yy * d.x * d.x - 2.0 * xy * d.x * d.y + xx * d.y * d.y) / det * grow * (1.0 + 0.32 * sharp * corners);
            let off = sqrt(off2);
            let cover = (1.0 - smoothstep(sharp, 1.0, off)) * keeps * (1.0 - far);
            // Its light on the bed round it, which goes into the stone's own as the pixel grows past both.
            let halo_wide = PATH_HALO_WIDE * cell;
            let away = 1.0 - clamp((off - 1.0) * r * sqrt(s.squash) / halo_wide, 0.0, 1.0);
            let halo = select(0.0, PATH_HALO * has * away * away * sharp * sharp * (1.0 - far), off > sharp);
            let beside = 1.0 - clamp((off - 1.0) * 2.2, 0.0, 1.0);
            shade = max(shade, select(0.0, 0.5 * has * beside * beside * sharp * sharp * (1.0 - far), off > sharp));
            let whole = 1.0 + path_halo(s.r, s.squash, halo_wide) * (1.0 - sharp * sharp / grow);
            let own = cover * (1.0 + (0.2 - 0.4 * min(off2, 1.0)) * sharp) * whole;
            out = out + vec4<f32>(s.color * (s.bright * (own + halo)), cover);
            // Glass and glaze: one in twenty is polished, and glints as you pass.
            day = day + vec4<f32>(s.day, 0.35 - select(0.0, 0.2 * sharp, s.bright > 0.93)) * cover;
            lean = lean + d / r * (cover * sharp * (0.22 + 0.68 * off2));
        }
        out = out + vec4<f32>(average * (PATH_BED * share * sums.y * (1.0 - far)), 0.0);
    }
    if (far > 0.0) {
        let mean = far * share * sums.z;
        if (plain >= 1.0) {
            out = out + vec4<f32>(average * mean, 0.0);
        } else {
            // Squares doubled across and along on their own until one is about a pixel, blended between sizes.
            let level = max(log2(1.5 * wide / cell), vec2<f32>(0.0));
            let step0 = floor(level);
            let f = level - step0;
            let together = (f.x * f.x + (1.0 - f.x) * (1.0 - f.x)) * (f.y * f.y + (1.0 - f.y) * (1.0 - f.y));
            for (var k = 0; k < 4; k = k + 1) {
                let up = vec2<f32>(f32(k & 1), f32(k / 2));
                let l = step0 + up;
                let c = vec2<i32>(floor(p / (cell * exp2(l)))) + vec2<i32>(l) * vec2<i32>(4099, 8209) + seed;
                let n = max(share * exp2(l.x + l.y), 0.001);
                // Many small lights together: most near the average, a few far over it, and the average kept.
                let spread = log(1.0 + sums.w / (n * together)) * (1.0 - plain);
                let chance = sqrt(-2.0 * log(max(lattice_hash(c), 1.0e-6))) * cos(6.2831853 * lattice_hash(c + vec2<i32>(7919, -104)));
                let bright = min(exp(sqrt(spread) * chance - 0.5 * spread), 24.0) * mix(1.0 - f.x, f.x, up.x) * mix(1.0 - f.y, f.y, up.y);
                let color = mix(average, path_row(kind + 5u + path_color(kind, lattice_hash(c + vec2<i32>(312, 26)))).rgb, (1.0 - plain) / sqrt(1.0 + n));
                out = out + vec4<f32>(color * (bright * mean), 0.0);
            }
        }
        out.w = out.w + far * share * sums.x;
        day = day + vec4<f32>(path_row(kind + 2u).rgb, 0.45) * (far * share * sums.x);
    }
    // They stand a little out of the bed, so the flatter they are seen, the more of the view is stone.
    let proud = min(1.0 + path_row(kind + 2u).w * (1.0 / max(steep, 0.04) - 1.0), 1.0 / max(share * sums.x * 1.6, 0.12));
    return PathLight(vec4<f32>(out.rgb * proud, min(out.w * proud, 1.0)), vec2<f32>(0.8 * lean.x + 0.6 * lean.y, 0.8 * lean.y - 0.6 * lean.x), day / max(out.w, 1.0e-5), shade);
}

// The grains of sand, or of a road's chippings, at `at` metres: 1 on average, and gone before a pixel would lose them.
fn path_grain(at: vec2<f32>, steps: vec2<f32>) -> f32 {
    let wide = max(steps.x, steps.y);
    if (wide >= 0.02) {
        return 1.0;
    }
    let fine = (value_noise(at * 290.0) - 0.5) * 0.6 * (1.0 - smoothstep(0.0015, 0.004, wide));
    let coarse = (value_noise(at * 57.0 + vec2<f32>(17.0, 5.0)) - 0.5) * 0.3 * (1.0 - smoothstep(0.006, 0.02, wide));
    return 1.0 + fine + coarse;
}

// How much of a pixel `wide` metres wide lies past an edge `x` metres behind its middle. A pixel is a tent, twice as wide
// at its foot, so that the pixels in a row share out a thing between them and none of it is lost or doubled.
fn path_edge(x: f32, wide: f32) -> f32 {
    let c = clamp(x / wide, -1.0, 1.0);
    return 0.5 + c - 0.5 * c * abs(c);
}

// How much of it a strip covers that reaches `half` to each side of its middle and lies again every `apart` metres; `x`
// is from the middle of one. Only the nearest are asked: 7 km round the ring, sums from the first one on lose the metres.
fn path_covers(x: f32, half: f32, apart: f32, wide: f32) -> f32 {
    let y = abs(x - floor(x / apart + 0.5) * apart);
    var part = path_edge(y + half, wide) - path_edge(y - half, wide);
    if (y + half + wide > apart) {
        part = part + path_edge(y - apart + half, wide) - path_edge(y - apart - half, wide);
        part = part + path_edge(y + apart + half, wide) - path_edge(y + apart - half, wide);
    }
    return mix(part, 2.0 * half / apart, smoothstep(0.5, 1.0, wide / apart));
}

// The streets nearest a spot of a ring's floor.
struct PathStreets {
    // Whether the avenue is a town's own street, which is wider.
    own: bool,
    // How far the spot is from the middle of the avenue; of the stretch of it between two crossings; of the street round the
    // ring; and of the stretch of that between two avenues.
    across: f32,
    stretch: f32,
    crossing: f32,
    block: f32,
    // How far apart they lie, along the ring and round it.
    apart: vec2<f32>,
    // Which street round the ring and which avenue; and which street and which avenue the two stretches start at.
    nth: vec4<f32>,
}

// Those nearest `at` (along the ring and round it, from the eye), by the ring's two rows. With what a town's own street is wider
// than the others left out of its middle, every block round the ring is as long as the next (`WaysRound::evened`).
fn path_streets(about: vec4<f32>, on: vec4<f32>, at: vec2<f32>) -> PathStreets {
    let group = floor((at.y - about.x) / about.y + 0.5);
    let u = at.y - about.x - group * about.y;
    let v = u - clamp(u, -about.w, about.w);
    let nth = floor(v / about.z + 0.5);
    let own = about.w > 0.0 && nth == 0.0;
    // The town's own avenue, by its number round the ring.
    let first = on.w + group * floor((about.y - 2.0 * about.w) / about.z + 0.5);
    // Past the middle of the town's own street the next block is the nearer one, before it the one before.
    let e = u - select(-about.w, about.w, u >= 0.0);
    let block = select(min(floor(e / about.z), -1.0), max(floor(e / about.z), 0.0), u >= 0.0);
    let w = at.x - on.x;
    let crossing = floor(w / on.y + 0.5);
    let stretch = floor(w / on.y);
    return PathStreets(
        own,
        select(v - nth * about.z, u, own),
        w - (stretch + 0.5) * on.y,
        w - crossing * on.y,
        e - (block + 0.5) * about.z,
        vec2<f32>(on.y, about.z),
        vec4<f32>(on.z + crossing, first + nth, on.z + stretch, first + block),
    );
}

// `base` with the sidewalk that lies here, what its stones send out and how they lean. `flat_n` is the mesh's own
// normal, `view` the way to the eye; `dx` and `dy` how far one pixel to the right and one down reach.
fn path_stones(p: vec3<f32>, flat_n: vec3<f32>, view: vec3<f32>, dx: vec3<f32>, dy: vec3<f32>, base: Covered) -> PathLaid {
    var out = PathLaid(base, vec3<f32>(0.0), vec3<f32>(0.0), 0.0);
    let have = surface_marks[0];
    if (have.z == 0u) {
        return out;
    }
    let top = have.w;
    let eye = path_row(top);
    let along = path_row(top + 1u);
    let down = path_row(top + 2u);
    let q = p - eye.xyz;
    let round0 = cross(down.xyz, along.xyz);
    let x = dot(q, round0);
    let y = dot(q, down.xyz) + eye.w;
    let r = max(sqrt(x * x + y * y), 1.0e-3);
    let fall = (round0 * x + down.xyz * y) / r;
    if (dot(flat_n, fall) > -0.9) {
        return out;
    }
    let a = dot(q, along.xyz);
    // On the floor, whose plates are flat, and which far away is drawn a little off its place.
    let slack = min(0.3 + 0.002 * length(q), 4.0);
    for (var i = 0u; i < u32(along.w); i = i + 1u) {
        let ring_at = top + PATH_HEAD + PATH_RING * i;
        let ring = path_row(ring_at);
        if (a < ring.x || a > ring.y || abs(ring.z - r) > slack) {
            continue;
        }
        let more = path_row(ring_at + 1u);
        let side = cross(fall, along.xyz);
        let at = vec2<f32>(a, ring.z * atan2(x, y));
        let gx = vec2<f32>(dot(dx, along.xyz), dot(dx, side));
        let gy = vec2<f32>(dot(dy, along.xyz), dot(dy, side));
        let near = path_streets(path_row(ring_at + 2u), path_row(ring_at + 3u), at);
        for (var k = 0u; k < 3u; k = k + 1u) {
            // The nearest street of each kind: an avenue, one round the ring, and where the two cross, which is seen as the
            // avenue is. Across it, then along it.
            let runs_along = k != 1u;
            let s = top + u32(ring.w) + 2u * select(2u, k + select(1u, 0u, near.own) + select(0u, 1u, k == 2u), runs_along);
            let size = path_row(s);
            let l = select(vec2<f32>(near.across, select(near.stretch, near.crossing, k == 2u)), vec2<f32>(near.crossing, near.block), k == 1u);
            let apart = select(near.apart, near.apart.yx, runs_along);
            let gx_on = select(gx, gx.yx, runs_along);
            let gy_on = select(gy, gy.yx, runs_along);
            let steps = sqrt(gx_on * gx_on + gy_on * gy_on);
            let wide = max(steps, vec2<f32>(0.02));
            // Most of a floor is homes: no street within the pixel's reach.
            if (abs(l.x) > size.x + wide.x || abs(l.y) > size.y + wide.y) {
                continue;
            }
            let long_part = path_covers(l.y, size.y, apart.y, wide.y);
            let paints = path_row(s + 1u);
            let which = select(near.nth.xy, near.nth.zw, vec2<bool>(k == 0u, k == 1u));
            // Round the ring they come round again.
            let block = which.y - floor(which.y / more.x) * more.x;
            // A town reaches halfway to the next one's middle street.
            let t = floor((block + select(0.5, 0.0, runs_along)) / more.x * more.y + 0.5);
            let town = path_row(top + u32(more.z) + u32(t - floor(t / more.y) * more.y));
            let kind = top + u32(town.x);
            let bed = path_row(kind + 1u);
            let seed = vec2<i32>(i32(which.x), i32(block));
            for (var j = u32(paints.x); j < u32(paints.y); j = j + 4u) {
                out = road_paint(top + j, l + size.xy, 2.0 * size.y, wide, lattice_hash(seed), length(q), abs(dot(fall, view)), out);
            }
            let grain = path_grain(l, steps);
            out.on.albedo = out.on.albedo * grain;
            for (var j = u32(size.z); j < u32(size.w); j = j + 1u) {
                let walk = path_row(top + j);
                let middle = walk.x - size.x;
                let part = path_covers(l.x - middle, walk.y, apart.x, wide.x) * long_part;
                if (part <= 0.0) {
                    continue;
                }
                let half = vec2<f32>(walk.y, size.y);
                let p_on = clamp(vec2<f32>(l.x - middle, l.y), -half, half);
                let pattern = u32(select(walk.z, town.y, walk.z < 0.0));
                let share = path_share(town, pattern, p_on, half, steps, lattice_hash(seed * vec2<i32>(7, 1) + vec2<i32>(i32(j), 0)));
                let light = path_light(kind, share, p_on, gx_on, gy_on, abs(dot(fall, view)), seed * vec2<i32>(16384, 65536) + vec2<i32>(i32(j) * 100003, 0));
                let hides = bed.w * part;
                let stone = light.sent.w * part;
                out.on.albedo = mix(mix(out.on.albedo, bed.rgb * (grain * (1.0 - light.shade)), hides), light.day.rgb, stone);
                out.on.metallic = out.on.metallic * (1.0 - hides);
                out.on.roughness = mix(mix(out.on.roughness, 0.9, hides), light.day.w, stone);
                out.on.f0 = mix(out.on.f0, vec3<f32>(0.04), hides);
                out.sends = out.sends + light.sent.rgb * (path_row(kind).w * part);
                out.lean = out.lean + (select(along.xyz, side, runs_along) * light.lean.x + select(side, along.xyz, runs_along) * light.lean.y) * part;
            }
            if (more.w > 0.0) {
                out = way_lines(top + u32(down.w), top + u32(more.w), k, near.own, l + size.xy, 2.0 * size.xy, vec2<f32>(which.x, block), more.x, steps, long_part, out);
            }
        }
        return out;
    }
    return out;
}
