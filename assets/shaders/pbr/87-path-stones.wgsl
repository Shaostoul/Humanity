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
//   3  the row of plain stones that frames a bed: their color, how wide it is (0: none)
//   4 to 11  what else lies among the stones (87-path-art.wgsl)
//   12 to 15 the stones: square, least and most stone, how many rows on it stands what they are made of (0: nowhere) | the bed's
//            color, how much it hides | how much of the pattern's color the bed takes; how proud they are; the palettes' row, and
//            how many of those are dealt | of a square with a stone: what it covers alone and among others, how bright it is
//            with its halo, spread
//   16 to 21 how far the glows that wait for the dark have come; how many plants the strips have | what each sends, and how much
//            more leaf it has than the average (87-road-paint.wgsl)
//   then for each ring    its two ends, its floor's radius, its streets' row | its blocks, its towns, their row; the
//                         table of its lines (0: none, it is too far away) | how brightly its towns shine: along it to the
//                         row of their centres; what is left far from one; how far one reaches; how much streets differ
//                         | round it: to the middle of the nearest town's own street, from one of those to the next, how
//                         long a block is, half of what those streets are wider than the others
//                         | along it: to the middle of the nearest street round it, how far apart those lie; which one
//                         that is, and which avenue the town's own is
//   for each ring's five  half its width and length; its sidewalks, from this row up to that
//   kinds of street       | its paint, from this row up to that; (0); (0)
//   for each sidewalk     how far across its street its middle is; half its width; its pattern (-1: its town's); (0)
//   for each paint        87-road-paint.wgsl
//   for each town         how far its own palette reaches, the last one (0: it has none); its pattern; the thinnest and the thickest they lie
//   for each palette      how many colors, how much of a round of them a metre is, 1 if it glows by day too | the average glow |
//   (src/engine/          the average color | the glow and the color of most loose stones, then of the others | the glow and the color
//   path_colors.rs)       of each of its own
const PATH_HEAD: u32 = 22u;
const PATH_STONES: u32 = 12u;
const PATH_PALETTE: u32 = 23u;
const PATH_RING: u32 = 5u;
// The light a stone throws on the bed: how bright beside its own, how far it reaches (in squares), and how much
// of all the light the bed takes up and spreads. path_stones.rs has these numbers too, down to PATH_LOOSE.
const PATH_HALO: f32 = 0.3;
const PATH_HALO_WIDE: f32 = 0.15;
// How far from a stone the bed is a little darker, in squares.
const PATH_SHADE_WIDE: f32 = 0.22;
const PATH_BED: f32 = 0.18;
// How bright they are: from this share of the brightest up, most of them dim; and what that is on average.
const PATH_DIM: f32 = 0.14;
const PATH_BRIGHT: f32 = 0.4266667;
// A stone starts small where the pattern begins to have it, and is whole this much of a share further on.
const PATH_EASE: f32 = 0.1;
// Where two stones would lie over each other the ground is shared out between them, with this much sand on each side, in
// squares; and so many take after the others in their square of two by two, so that they lie in twos, threes and fours.
const PATH_GAPS: f32 = 0.032;
// The smallest stones lie up to PATH_LOOSE from their squares' middles, both ways.
const PATH_GROUPS: f32 = 0.6;
const PATH_LOOSE: f32 = 0.38;
// The regular patterns, in halves of a bed's inside. Closer together, a view would be full of strong stripes (a test looks at
// them, and denser ones failed it). The scroll: how far it is from one bend to the next, how far its stem sways, half of how
// wide it is, and the bud in the middle of a curl. A curl comes PATH_CURL of the way nearer to that with every quarter of a turn,
// and ends in it after so many quarters.
const PATH_SCROLL: vec4<f32> = vec4<f32>(3.0, 0.77, 0.15, 0.18);
const PATH_CURL: f32 = 0.66;
const PATH_QUARTERS: f32 = 5.035;
// How far from the middle the waves' two ribbons run.
const PATH_WAVES: f32 = 0.55;
// A sunflower again every so many, and a mandala: closer together, its rings would be strong stripes from 7 m up (a test counts them).
const PATH_HEADS: vec2<f32> = vec2<f32>(5.0, 6.0);
// Sand on each side of the row of stones that frames a bed, metres.
const PATH_JOINT: f32 = 0.004;

struct PathLaid {
    on: Covered,
    sends: vec3<f32>,
    lean: vec3<f32>,
    // A reflector's part (87-road-paint.wgsl).
    gives_back: f32,
}

// What the stones at a spot send (rgb), how much of the ground they cover, and how
// their round tops lean, across and along the sidewalk.
struct PathLight {
    sent: vec4<f32>,
    lean: vec2<f32>,
    // Their color by day, and how rough they are.
    day: vec4<f32>,
    // How much darker the bed is right beside one, where little of the sky reaches it.
    shade: f32,
    // How much of them is metal.
    metal: f32,
    // The average color by day of those that follow the pattern (`PathMean`).
    drawn: vec3<f32>,
}

fn path_row(i: u32) -> vec4<f32> {
    return bitcast<vec4<f32>>(surface_marks[i]);
}

// Two numbers, 0 to 1, from one.
fn path_two(h: f32) -> vec2<f32> {
    let x = h * 4096.0;
    return vec2<f32>(floor(x) / 4096.0, fract(x));
}

// What the ground is like at a spot: the row of the stones, and of the street's palette; how far round the palette its pattern is
// there, and how much of that a pixel takes in (1: all of it); how many of the pattern's stones are its second color, and the share
// that is strewn over the pattern; and how far the glows that wait for the dark have come.
struct PathMix {
    stones: u32,
    palette: u32,
    at: f32,
    blur: f32,
    tone: f32,
    thin: f32,
    woken: f32,
    // The palette's own first three rows, which every color of it asks for.
    head: vec4<f32>,
    sends: vec3<f32>,
    day: vec3<f32>,
}

// Nothing of a pattern yet: that comes with the spot (`at`, `blur`, `tone`).
fn path_mix(stones: u32, palette: u32, thin: f32, woken: f32) -> PathMix {
    return PathMix(stones, palette, 0.0, 0.0, 0.0, thin, woken, path_row(palette), path_row(palette + 1u).rgb, path_row(palette + 2u).rgb);
}

// A color of a palette: what it sends, what it is by day, and how much of its glow has come up.
struct PathDye {
    sends: vec3<f32>,
    day: vec3<f32>,
    up: f32,
}

// Which color a square's stone has, by its two dice: 0 the pattern's own, so far on round the palette, or 1 or 2 of the strewn ones.
fn path_pick(m: PathMix, strewn: bool, dice: vec2<f32>) -> vec2<f32> {
    if (strewn) {
        return vec2<f32>(select(1.0, 2.0, dice.y < 0.3), dice.x);
    }
    return vec2<f32>(0.0, 0.1 * (dice.x - 0.5) + select(0.0, 0.3333, dice.y < m.tone));
}

// That color, where the pattern is so far round the palette.
fn path_dye(m: PathMix, pick: vec2<f32>) -> PathDye {
    let head = m.head;
    // Stone by stone and along the pattern, never all at once and never half of one: a glow as bright as a paint of the opposite color
    // would make gray of it.
    let late = 0.75 * abs(2.0 * fract(m.at) - 1.0) + 0.25 * fract(pick.y * 317.0 + 0.5);
    let up = max(head.z, mix(clamp((1.1 * m.woken - late) * 10.0, 0.0, 1.0), m.woken, m.blur));
    if (pick.x > 0.0) {
        let row = m.palette + 1u + 2u * u32(pick.x);
        return PathDye(path_row(row).rgb * up, path_row(row + 1u).rgb, up);
    }
    let x = fract(m.at + pick.y) * head.x;
    let n = u32(head.x);
    let i = min(u32(x), n - 1u);
    let first = m.palette + 7u + 2u * i;
    let next = select(first + 2u, m.palette + 7u, i + 1u >= n);
    let f = smoothstep(0.15, 0.85, x - f32(i));
    let sends = mix(path_row(first).rgb, path_row(next).rgb, f);
    let day = mix(path_row(first + 1u).rgb, path_row(next + 1u).rgb, f);
    return PathDye(mix(sends, m.sends, m.blur) * up, mix(day, m.day, m.blur), up);
}

// The average color of the stones at a spot, and by day without the strewn ones.
struct PathMean {
    sends: vec3<f32>,
    day: vec3<f32>,
    drawn: vec3<f32>,
}

// Where `share` of the squares hold one. Asked once for a pixel: each color is four rows of the table.
fn path_average(m: PathMix, share: f32) -> PathMean {
    let strewn = min(m.thin / max(share, 1.0e-4), 1.0);
    let one = path_dye(m, vec2<f32>(0.0, 0.0));
    let two = path_dye(m, vec2<f32>(0.0, 0.3333));
    let most = path_dye(m, vec2<f32>(1.0, 0.5));
    let some = path_dye(m, vec2<f32>(2.0, 0.5));
    let drawn = mix(one.day, two.day, m.tone);
    return PathMean(
        mix(mix(one.sends, two.sends, m.tone), mix(most.sends, some.sends, 0.3), strewn),
        mix(drawn, mix(most.day, some.day, 0.3), strewn),
        drawn,
    );
}

// Sunflowers, eight petals round a heart, or mandalas, a star of six rays and six petals between them; one after the other down
// the middle, with loose stones round them. Broad shapes with room between: many edges side by side are strong stripes, which
// can harm people, and a test counts them. `q` and `wide` in halves of the sidewalk's width. Then, as `path_pattern` says it.
fn path_heads(petals: bool, q: vec2<f32>, wide: f32) -> vec4<f32> {
    let every = select(PATH_HEADS.x, PATH_HEADS.y, petals);
    let j = floor(q.y / every);
    let d = vec2<f32>(q.x, q.y - (j + 0.5) * every);
    let r = length(d) / 0.94;
    let lobe = 0.5 + 0.5 * cos(select(8.0, 6.0, petals) * atan2(d.y, d.x));
    var lies = 0.0;
    // The star and the heart have the second color, the petals the first.
    var tone = 0.0;
    if (petals) {
        tone = smoothstep(0.0, 0.09, 0.2 + 0.44 * lobe - r);
        lies = max(tone, smoothstep(0.0, 0.09, 0.98 * pow(max(1.0 - lobe, 1.0e-4), 0.22) - r) * smoothstep(0.0, 0.08, r - 0.5 - 0.34 * lobe));
    } else {
        // The petals are narrower toward the tip.
        let t = clamp((r - 0.46) / 0.49, 0.0, 1.0);
        tone = 1.0 - smoothstep(0.40, 0.46, r);
        lies = max(tone * 0.95, smoothstep(0.0, 0.22, lobe - 0.1 - 0.82 * t * t));
    }
    lies = lies * (1.0 - smoothstep(0.94, 0.99, r));
    let loose = 0.16 * (0.5 + value_noise(vec2<f32>(q.x / 0.45 + 31.7, q.y / 1.1)));
    let clear = 0.3 + 0.7 * smoothstep(1.0, 1.12, r);
    let melts = smoothstep(0.1, 0.32, wide);
    let own = vec2<f32>(loose * clear + lies * (1.0 - loose), tone * smoothstep(0.02, 0.2, lies));
    // The strips of gold: from head to head two arcs that meet in points, round what lies between.
    let on = q.y - floor(q.y / every + 0.5) * every;
    let steep = 0.775 * sin(on * 1.0471976);
    let arc = (abs(q.x) - 0.74 * cos(on * 1.0471976)) / sqrt(1.0 + steep * steep);
    let off = select(PATH_STRIP + arc, 9.0, abs(on) > 1.5);
    // The colors go once round each.
    return vec4<f32>(mix(own, select(vec2<f32>(0.248, 0.152), vec2<f32>(0.206, 0.128), petals), melts), off, atan2(d.y, d.x) * 0.15915494);
}

// How thick they lie at `p` (metres from the middle and along), 0 to about 1, and how many of them have the pattern's second
// color; how far off its shapes the spot is, for the strips of gold that run round them (`path_strip`), in halves; and how far round
// the palette, of which half the sidewalk's width is `rounds`: the colors run along the ribbons and the vine, into each whorl to its bud.
// `half` is the sidewalk's half width; `wide` how much of it a pixel takes in, across and along: finer than that melts into the average.
fn path_pattern(pattern: u32, p: vec2<f32>, half: f32, wide: vec2<f32>, rounds: f32) -> vec4<f32> {
    if (pattern == 0u) {
        // Drifts: thick in the middle, which wanders, and in patches.
        let off = p.x / half - (value_noise(vec2<f32>(p.y / 19.0, 3.5)) - 0.5) * 0.7;
        let big = mix(value_noise(vec2<f32>(p.x / 1.2 + 9.2, p.y / 5.0)), 0.5, smoothstep(0.4, 1.6, max(wide.x / 1.2, wide.y / 5.0)));
        let small = mix(value_noise(vec2<f32>(p.x / 0.45 + 31.7, p.y / 1.85)), 0.5, smoothstep(0.4, 1.6, max(wide.x / 0.45, wide.y / 1.85)));
        // Its colors wander, a little across it too, but not where a pixel takes in all of its width: that would flicker.
        let wanders = 0.35 * (value_noise(vec2<f32>(p.y / 5.0, 71.5)) - 0.5) + 0.1 * p.x / half * (1.0 - smoothstep(0.12, 0.5, max(wide.x, wide.y) / half));
        return vec4<f32>(mix(exp(-off * off * 2.6), 0.5, smoothstep(0.5, 2.0, wide.x / half)) * mix(0.2, 1.6, smoothstep(0.3, 0.72, big * 0.6 + small * 0.4)), 0.0, PATH_STRIP + abs(off) - 0.48, p.y / half * rounds + wanders);
    }
    if (pattern > 2u) {
        return path_heads(pattern == 4u, p / half, max(wide.x, wide.y) / half);
    }
    let q = p / half;
    let fine = max(wide.x, wide.y) / half;
    if (pattern == 1u) {
        // A scroll, with loose stones between: finer than its stem it is their average.
        let vine = path_vine(q);
        let lies = 1.0 - smoothstep(vec2<f32>(-0.07), vec2<f32>(0.07), vine.xy);
        let loose = 0.2 * (0.5 + value_noise(vec2<f32>(p.x / 0.45 + 31.7, p.y / 1.1)));
        let own = vec2<f32>(mix(loose, 1.0, lies.x), lies.y);
        // So is its color: from far off a street has one color across, and they change only along it.
        let melts = smoothstep(0.12, 0.42, fine);
        return vec4<f32>(mix(own, vec2<f32>(0.473, 0.034), melts), vine.z, mix(vine.w, q.y, melts) * rounds);
    }
    // Waves: two ribbons that sway from side to side together, less the nearer they are to the edge, so that neither ever
    // runs into it.
    let there = path_sways(q);
    let ribbon = smoothstep(0.52, 0.9, 0.5 - 0.5 * cos(there * 3.1415927 / PATH_WAVES));
    // The two are half a round apart, until they melt into one.
    let melts = smoothstep(0.28, 0.88, max(wide.x, wide.y * 0.6) / half);
    return vec4<f32>(mix(ribbon, 0.386, melts), 0.0, abs(abs(there) - PATH_WAVES) - 0.13, q.y * rounds + select(0.0, 0.5 * (1.0 - melts), there > 0.0));
}

// Where a spot is across the waves.
fn path_sways(q: vec2<f32>) -> f32 {
    return q.x + (0.3 * sin(q.y * 0.86) + 0.13 * sin(q.y * 2.1 + 1.0)) * (1.0 - min(q.x * q.x, 1.0));
}

// A vine that runs down the middle, as Roman floors have it: its stem sways from side to side, and out of each bend a tendril
// leaves it and curls up inside the next, round a bud. How far from it `q` is (under 0 inside), how far from the bud, how far
// from the stem where no tendril lies, and how far along it that is, from the stem on into the tendril. Nothing of it reaches the edges.
fn path_vine(q: vec2<f32>) -> vec4<f32> {
    let far = PATH_SCROLL.x;
    let i = floor(q.y / far);
    let side = 1.0 - 2.0 * abs(i - 2.0 * floor(i * 0.5));
    let along = q.y - i * far;
    let lap = along / far * 3.1415927;
    let bend = PATH_SCROLL.y * 3.1415927 / far * cos(lap);
    var off = abs(q.x - side * PATH_SCROLL.y * sin(lap)) / sqrt(1.0 + bend * bend) - PATH_SCROLL.z;
    let stem = off;
    var along_it = q.y;
    // Round the middle of the bend, in quarters of a turn from where the tendril leaves the stem, over the open side.
    let c = vec2<f32>(-q.x * side, along - 0.5 * far);
    let r = max(length(c), 1.0e-4);
    let way = atan2(c.x, c.y + 1.0e-5) * 0.63661977;
    let from_stem = way + select(0.0, 4.0, way < 0.0);
    for (var k = 0u; k < 2u; k = k + 1u) {
        let turned = from_stem + 4.0 * f32(k);
        if (turned > PATH_QUARTERS) {
            break;
        }
        let first = max(1.0 - turned, 0.0);
        let runs = PATH_SCROLL.y * pow(PATH_CURL, turned - 1.0) + (0.5 * far - PATH_SCROLL.y / PATH_CURL) * first * first;
        // It begins as a point, and grows thinner until it ends in the bud.
        let half = PATH_SCROLL.z * (1.0 - 0.5 * turned / PATH_QUARTERS) * smoothstep(-0.1, 0.5, turned) * (1.0 - 0.55 * smoothstep(PATH_QUARTERS - 0.9, PATH_QUARTERS, turned));
        let tendril = abs(r - runs) * 0.93 - half;
        if (tendril < off) {
            off = tendril;
            along_it = (i + 1.0) * far + 0.8 * turned;
        }
    }
    let bud = r - PATH_SCROLL.w;
    let nearest = min(off, bud);
    return vec4<f32>(nearest, bud, select(stem, 9.0, nearest < 0.02), select(along_it, (i + 1.0) * far + 0.8 * PATH_QUARTERS, bud < off));
}

// The row of plain stones set round a bed: how much of the pixel `off` its middle they cover, and how light the one there is
// beside the others. `size` is half the bed's width and length, `row` how wide the row is.
fn path_frame(off: vec2<f32>, size: vec2<f32>, row: f32, wide: vec2<f32>, seed: vec2<i32>) -> vec2<f32> {
    let inward = size - abs(off);
    // At the bed's two ends they lie across it.
    let ends = inward.y < inward.x;
    let px = select(wide, wide.yx, ends);
    let along = select(off.y, off.x, ends);
    let long = 1.4 * row;
    let n = floor(along / long);
    let sides = vec2<i32>(i32(n), select(select(11, 12, off.x < 0.0), select(13, 14, off.y < 0.0), ends));
    let alike = smoothstep(0.3, 1.0, px.y / long);
    let lies = road_box(min(inward.x, inward.y), PATH_JOINT, row - PATH_JOINT, px.x) * path_covers(along - 0.5 * long, 0.5 * long - PATH_JOINT, long, px.y);
    return vec2<f32>(lies * (1.0 - smoothstep(0.1, 0.4, px.x)), mix(0.72 + 0.56 * lattice_hash(sides + seed), 1.0, alike));
}

// The chance that a square at `p` (from the sidewalk's own middle) holds a stone: its town's pattern from thinnest to
// thickest, thinned out over the last 1.5 m at each end; and the rest that `path_pattern` says. `half` is half its width and length, `seed` its own number.
fn path_share(town: vec4<f32>, pattern: u32, p: vec2<f32>, half: vec2<f32>, wide: vec2<f32>, seed: f32, rounds: f32) -> vec4<f32> {
    let thick = path_pattern(pattern, vec2<f32>(p.x, p.y + half.y + 97.3 * seed), half.x, wide, rounds);
    return vec4<f32>(clamp(mix(town.z, town.w, thick.x), 0.0, 0.95) * smoothstep(0.0, 1.5, half.y - abs(p.y) + 0.02), thick.yzw);
}

// The net lies askew, so that its rows do not run along the street.
fn path_askew(v: vec2<f32>) -> vec2<f32> {
    return vec2<f32>(0.8 * v.x - 0.6 * v.y, 0.6 * v.x + 0.8 * v.y);
}

// The stone of a square: where the spot is from its middle, how big it is (0: none lies there), how whole, and which color it
// has. All in squares.
struct PathStone {
    from_mid: vec2<f32>,
    big: f32,
    whole: f32,
    color: vec2<f32>,
}

// That of the square `here`, whose own number `seed` moves on, for the spot `on`.
fn path_stone(m: PathMix, share: f32, size: vec4<f32>, on: vec2<f32>, here: vec2<i32>, seed: vec2<i32>) -> PathStone {
    let c = here + seed;
    // Most take after their group.
    let own = path_two(lattice_hash(c + vec2<i32>(61, 7)));
    let shift = path_two(lattice_hash(c + vec2<i32>(-7, 19)));
    // Added first, so that the halves are of numbers over 0.
    let group = (c + vec2<i32>(shift + 0.5) + vec2<i32>(16777216)) / 2 + vec2<i32>(5003, -7001);
    let g = select(c, group, own.x < PATH_GROUPS);
    let h = lattice_hash(g);
    let has = clamp((share + min(share, PATH_EASE * 0.5) - h) / PATH_EASE, 0.0, 1.0);
    let look = path_two(lattice_hash(c + vec2<i32>(101, -37)));
    let nudge = path_two(lattice_hash(c + vec2<i32>(3, 71))) - 0.5;
    // The smaller, the looser, and none reaches further than the four are looked up.
    let r = 0.5 / size.x * mix(size.y, size.z, pow(look.x, 0.65));
    let strewn = h < m.thin + min(m.thin, PATH_EASE * 0.5) - PATH_EASE * 0.5;
    return PathStone(
        on - (vec2<f32>(here) + 0.5 + nudge * (2.0 * min(PATH_LOOSE, 0.85 - r))),
        r * sqrt(has),
        has,
        path_pick(m, strewn, path_two(lattice_hash(g + vec2<i32>(307, 17)))),
    );
}

// The stones at `at`, where a square holds one by the chance `share`. `dx` and `dy`: how far one pixel
// to the right and one down reach on the ground; `steep`: how straight down it is seen, 0 to 1.
fn path_light(m: PathMix, share: f32, at: vec2<f32>, dx_at: vec2<f32>, dy_at: vec2<f32>, steep: f32, seed: vec2<i32>) -> PathLight {
    let average = path_average(m, share);
    if (share <= 0.001) {
        return PathLight(vec4<f32>(0.0), vec2<f32>(0.0), vec4<f32>(0.0), 0.0, 0.0, average.drawn);
    }
    let size = path_row(m.stones);
    let sums = path_row(m.stones + 3u);
    // The more there are, the less ground each has.
    let covers = mix(sums.x, sums.y, share);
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
    var metal = 0.0;
    if (far < 1.0) {
        // The pixel as an ellipse on the ground (squares squared), added to each stone's own.
        let px = vec3<f32>(wide.x * wide.x, wide.y * wide.y, dx.x * dx.y + dy.x * dy.y) * (0.16 / (cell * cell));
        let on = p / cell;
        let first = vec2<i32>(floor(on - 0.5));
        // The four whose squares are nearest, one number of each at a time.
        let s0 = path_stone(m, share, size, on, first, seed);
        let s1 = path_stone(m, share, size, on, first + vec2<i32>(1, 0), seed);
        let s2 = path_stone(m, share, size, on, first + vec2<i32>(0, 1), seed);
        let s3 = path_stone(m, share, size, on, first + vec2<i32>(1, 1), seed);
        let xs = vec4<f32>(s0.from_mid.x, s1.from_mid.x, s2.from_mid.x, s3.from_mid.x);
        let ys = vec4<f32>(s0.from_mid.y, s1.from_mid.y, s2.from_mid.y, s3.from_mid.y);
        let big = vec4<f32>(s0.big, s1.big, s2.big, s3.big);
        let whole = vec4<f32>(s0.whole, s1.whole, s2.whole, s3.whole);
        // How far the spot is inside each one's own part of the ground: to the line between two of them, by the pairs 01 02 03 and 12 13 23.
        let near = xs * xs + ys * ys - big * big;
        let ax = xs.xxx - xs.yzw;
        let ay = ys.xxx - ys.yzw;
        let bx = xs.yyz - xs.zww;
        let by = ys.yyz - ys.zww;
        let ea = (near.yzw - near.xxx) / (2.0 * max(sqrt(ax * ax + ay * ay), vec3<f32>(1.0e-3)));
        let eb = (near.zww - near.yyz) / (2.0 * max(sqrt(bx * bx + by * by), vec3<f32>(1.0e-3)));
        let lies = big > vec4<f32>(0.0);
        let to0 = select(vec4<f32>(9.0), vec4<f32>(9.0, -ea.x, -ea.y, -ea.z), lies.xxxx);
        let to1 = select(vec4<f32>(9.0), vec4<f32>(ea.x, 9.0, -eb.x, -eb.y), lies.yyyy);
        let to2 = select(vec4<f32>(9.0), vec4<f32>(ea.y, eb.x, 9.0, -eb.z), lies.zzzz);
        let to3 = select(vec4<f32>(9.0), vec4<f32>(ea.z, eb.y, eb.z, 9.0), lies.wwww);
        let all_inside = min(min(to0, to1), min(to2, to3));
        // Further outside than this nothing of one is seen, neither of it nor of its light nor of its shade on the bed.
        let out_of_it = -min(across + PATH_HALO_WIDE, select(9.0, PATH_SHADE_WIDE - PATH_GAPS, across < 0.2));
        // The one the spot lies in first, and of most spots no other.
        var left_over = select(vec4<f32>(-99.0), all_inside, lies & (all_inside >= vec4<f32>(out_of_it)));
        for (var turn = 0; turn < 4; turn = turn + 1) {
            let inside = max(max(left_over.x, left_over.y), max(left_over.z, left_over.w));
            if (inside < -50.0) {
                break;
            }
            let k = select(select(select(3, 2, left_over.z >= inside), 1, left_over.y >= inside), 0, left_over.x >= inside);
            let it = vec4<f32>(vec4<i32>(k) == vec4<i32>(0, 1, 2, 3));
            left_over = mix(left_over, vec4<f32>(-99.0), it);
            let r = dot(big, it);
            let d = vec2<f32>(dot(xs, it), dot(ys, it));
            let c = first + vec2<i32>(k & 1, k / 2) + seed;
            let shape = path_two(lattice_hash(c + vec2<i32>(-59, 211)));
            let corner = path_two(lattice_hash(c + vec2<i32>(17, -9))) - 0.5;
            let squash = 0.7 + 0.3 * shape.x;
            let cs = cos(shape.y * 6.2831853);
            let sn = sin(shape.y * 6.2831853);
            let long2 = r * r;
            let short2 = long2 * squash * squash;
            let xx = long2 * cs * cs + short2 * sn * sn + px.x;
            let yy = long2 * sn * sn + short2 * cs * cs + px.y;
            let xy = (long2 - short2) * cs * sn + px.z;
            let det = xx * yy - xy * xy;
            // As much of its light as it had before it was widened, whatever the softness of its edge.
            let keeps = long2 * squash / sqrt(det);
            let soft = clamp(1.3 * (1.0 - keeps), 0.12, 1.0);
            let sharp = 1.0 - soft;
            let grow = sharp + 0.3 * soft * soft;
            // Not quite round: three gentle corners of its own.
            let e = d / max(length(d), 1.0e-6);
            let corners = corner.x * e.x * (4.0 * e.x * e.x - 3.0) + corner.y * e.y * (3.0 - 4.0 * e.y * e.y);
            let off2 = (yy * d.x * d.x - 2.0 * xy * d.x * d.y + xx * d.y * d.y) / det * grow * (1.0 + 0.32 * sharp * corners);
            let off = sqrt(off2);
            // What its neighbors leave it: an edge while there is one to see, and then as much of it as they do on average.
            let left = mix(clamp(0.5 + (inside - PATH_GAPS) / max(across, 0.02), 0.0, 1.0), covers / sums.x, smoothstep(0.2, 0.5, across));
            let cover = (1.0 - smoothstep(sharp, 1.0, off)) * keeps * left * (1.0 - far);
            // Its light on the bed round it, which goes into the stone's own as the pixel grows past both.
            let past = max((off - 1.0) * r * sqrt(squash), PATH_GAPS - inside);
            if (cover <= 0.0 && past >= PATH_SHADE_WIDE) {
                continue;
            }
            let glows = path_two(lattice_hash(c + vec2<i32>(13, 401)));
            let has = dot(whole, it);
            let away = 1.0 - clamp(past / PATH_HALO_WIDE, 0.0, 1.0);
            var halo = select(0.0, PATH_HALO * has * away * away * sharp * sharp * (1.0 - far), past > 0.0);
            let beside = 1.0 - clamp(past / PATH_SHADE_WIDE, 0.0, 1.0);
            shade = max(shade, select(0.0, 0.55 * has * beside * sqrt(beside) * sharp * (1.0 - far), past > 0.0));
            let with_halo = 1.0 + (sums.z / PATH_BRIGHT - 1.0) * (1.0 - sharp * sharp / grow);
            let own = cover * (1.0 + (0.2 - 0.4 * min(off2, 1.0)) * sharp) * with_halo;
            let bright = mix(PATH_DIM, 1.0, glows.x * glows.x);
            let dye = path_dye(m, mix(mix(s0.color, s1.color, it.y), mix(s2.color, s3.color, it.w), it.z + it.w));
            let sends = dye.sends;
            // Glass and glaze, some lighter and some darker: one in twenty is polished, and glints as you pass.
            var is = StoneLook(sends, dye.day * (0.75 + 0.5 * glows.y), 0.0, 0.35 - select(0.0, 0.2 * sharp, glows.x > 0.95), vec2<f32>(0.0));
            var dome = 0.22 + 0.55 * min(off2, 1.0);
            // What it is made of, where that is more than glaze (87-path-art.wgsl).
            let made = stone_made(m.stones, lattice_hash(c + vec2<i32>(-201, 59)));
            if (made > 0u) {
                let how = path_row(made);
                let color_of = path_row(made + 1u);
                let numbers = path_two(lattice_hash(c + vec2<i32>(31, 47)));
                let fine = color_of.w * (1.0 - smoothstep(0.12, 0.45, across / r));
                let v = vec2<f32>(cs * d.x + sn * d.y, (cs * d.y - sn * d.x) / squash) / r;
                is = stone_look(u32(how.x), v, min(off, 1.0), vec3<f32>(numbers, shape.x), sends, is.day, color_of.rgb, path_row(m.palette + 5u).rgb * dye.up, fine);
                is.sends = is.sends * how.w;
                is.lean = vec2<f32>(cs * is.lean.x - sn * is.lean.y, sn * is.lean.x + cs * is.lean.y);
                // Cut faces are flat, and metal lights nothing round it.
                dome = dome * select(1.0, 1.0 - 0.65 * fine, how.x == 3.0);
                halo = halo * select(how.w, 0.05, how.x == 4.0);
            }
            out = out + vec4<f32>((is.sends * own + sends * halo) * bright, cover);
            day = day + vec4<f32>(is.day, is.rough) * cover;
            metal = metal + is.metal * cover;
            // Round on top, and rounded off where it meets a neighbor: toward the one whose part of the ground is nearest.
            let bevel = 1.0 - clamp((inside - PATH_GAPS) / (0.45 * r), 0.0, 1.0);
            let to_it = vec4<f32>(dot(to0, it), dot(to1, it), dot(to2, it), dot(to3, it));
            let n = select(select(select(3, 2, to_it.z <= inside), 1, to_it.y <= inside), 0, to_it.x <= inside);
            let other = vec4<f32>(vec4<i32>(n) == vec4<i32>(0, 1, 2, 3));
            let between = d - vec2<f32>(dot(xs, other), dot(ys, other));
            let edge = select(-between / max(length(between), 1.0e-3), vec2<f32>(0.0), inside >= 9.0);
            lean = lean + (d / r * dome + edge * (0.6 * bevel * bevel) + is.lean) * (cover * sharp);
        }
        out = out + vec4<f32>(average.sends * (PATH_BED * share * covers * sums.z * (1.0 - far)), 0.0);
    }
    if (far > 0.0) {
        let mean = far * share * covers * sums.z * (1.0 + PATH_BED);
        if (plain >= 1.0) {
            out = out + vec4<f32>(average.sends * mean, 0.0);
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
                let dice = path_two(lattice_hash(c + vec2<i32>(312, 26)));
                let strewn = lattice_hash(c + vec2<i32>(-88, 5)) * share < m.thin;
                let color = mix(average.sends, path_dye(m, path_pick(m, strewn, dice)).sends, (1.0 - plain) / sqrt(1.0 + n));
                out = out + vec4<f32>(color * (bright * mean), 0.0);
            }
        }
        let part = far * share * covers;
        out.w = out.w + part;
        day = day + vec4<f32>(average.day, 0.45) * part;
    }
    // They stand a little out of the bed, so the flatter they are seen, the more of the view is stone.
    let proud = min(1.0 + path_row(m.stones + 2u).y * (1.0 / max(steep, 0.04) - 1.0), 1.0 / max(share * covers * 1.2, 0.12));
    return PathLight(vec4<f32>(out.rgb * proud, min(out.w * proud, 1.0)), vec2<f32>(0.8 * lean.x + 0.6 * lean.y, 0.8 * lean.y - 0.6 * lean.x), day / max(out.w, 1.0e-5), shade, metal / max(out.w, 1.0e-5), average.drawn);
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

// How brightly a street shines, 0 to 1, so far `off` the middle of its town's centre: all of it there, further off down to what
// `how` leaves of it, from stretch to stretch more or less. A town's `own` shines twice as far. `street`: its number; how far
// along it, in stretches; and after how many it comes round again (0: never).
fn path_lively(how: vec4<f32>, off: vec2<f32>, own: bool, street: vec3<f32>) -> f32 {
    let far = off * select(vec2<f32>(1.0), vec2<f32>(0.5, 1.0), own) / how.z;
    let first = floor(street.y);
    let past = street.y - first;
    let two = vec2<f32>(first, first + 1.0);
    let n = vec2<i32>(select(two, two - floor(two / max(street.z, 1.0)) * street.z, street.z > 0.0)) + vec2<i32>(i32(street.x) * 1024);
    let kind = select(29, 53, street.z > 0.0);
    let dim = mix(lattice_hash(vec2<i32>(n.x, kind)), lattice_hash(vec2<i32>(n.y, kind)), past * past * (3.0 - 2.0 * past));
    return mix(how.y * (1.0 - select(how.w * dim, 0.0, own)), 1.0, exp(-dot(far, far)));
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
    let frame = path_row(top + 3u);
    // The frame, and the sand between it and the stones.
    let framed = frame.w + select(0.0, 0.02, frame.w > 0.0);
    // What else lies in the beds.
    let among = path_row(top + PATH_AMONG);
    let strip = path_row(top + PATH_AMONG + 2u);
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
        let about = path_row(ring_at + 3u);
        let near = path_streets(about, path_row(ring_at + 4u), at);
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
            // From the middle of the nearest town's centre, along the ring and round it.
            let shines = path_row(ring_at + 2u);
            let centre = vec2<f32>(at.x - shines.x, at.y - about.x - floor((at.y - about.x) / about.y + 0.5) * about.y);
            let paints = path_row(s + 1u);
            let which = select(near.nth.xy, near.nth.zw, vec2<bool>(k == 0u, k == 1u));
            // Round the ring they come round again.
            let block = which.y - floor(which.y / more.x) * more.x;
            // A town reaches halfway to the next one's middle street.
            let place = (block + select(0.5 + l.y / apart.y, 0.0, runs_along)) / more.x * more.y;
            let t = floor(place + 0.5);
            let town = path_row(top + u32(more.z) + u32(t - floor(t / more.y) * more.y));
            let bed = path_row(top + PATH_STONES + 1u);
            let how = path_row(top + PATH_STONES + 2u);
            let ahead = path_row(top + PATH_STONES + 4u);
            // The palettes go round from one street to the next, so that no two side by side have the same.
            let street = select(block, which.x + 3.0, k == 1u);
            let dealt = street - floor(street / max(how.w, 1.0)) * how.w;
            // The first town's palette lies on its own street and on each stretch whose middle is near the town's.
            let mid = centre - select(l, l.yx, runs_along);
            let first = town.x > 0.0 && ((near.own && runs_along) || dot(mid, mid) < town.x * town.x);
            let lively = path_lively(shines, centre, near.own && runs_along, select(
                vec3<f32>(which.x, near.nth.w + near.block / near.apart.y, more.x),
                vec3<f32>(block, near.nth.z + near.stretch / near.apart.x, 0.0),
                runs_along,
            ));
            let sent_before = out.sends;
            let seed = vec2<i32>(i32(which.x), i32(block));
            for (var j = u32(paints.x); j < u32(paints.y); j = j + 4u) {
                out = road_paint(top + j, l + size.xy, 2.0 * size.y, wide, lattice_hash(seed), length(q), abs(dot(fall, view)), out);
            }
            let grain = path_grain(l, steps);
            out.on.albedo = out.on.albedo * grain;
            for (var j = u32(size.z); j < u32(size.w); j = j + 1u) {
                let walk = path_row(top + j);
                let middle = walk.x - size.x;
                // Which sidewalk of its street, for its own numbers: not by its row, which moves with the rest of the file.
                let nth = i32(j - u32(size.z) + 8u * k);
                let part = path_covers(l.x - middle, walk.y, apart.x, wide.x) * long_part;
                if (part <= 0.0) {
                    continue;
                }
                let half = vec2<f32>(walk.y, size.y) - framed;
                let inside = path_covers(l.x - middle, half.x, apart.x, wide.x) * path_covers(l.y, half.y, apart.y, wide.y);
                let p_on = clamp(vec2<f32>(l.x - middle, l.y), -half, half);
                let pattern = u32(select(walk.z, town.y, walk.z < 0.0));
                let number = lattice_hash(seed * vec2<i32>(7, 1) + vec2<i32>(nth, 0));
                let palette = top + u32(how.z) + PATH_PALETTE * u32(select(dealt, how.w, first));
                var stones = path_mix(top + PATH_STONES, palette, town.z, ahead.x);
                let rounds = stones.head.y;
                let reach = max(steps.x, steps.y);
                let lies = path_share(town, pattern, p_on, half, steps, number, half.x * rounds);
                stones.at = lies.w;
                stones.blur = select(smoothstep(0.12, 0.45, reach * rounds), smoothstep(0.1, 0.32, reach / half.x), pattern > 2u);
                stones.tone = lies.y;
                let px = max(max(steps.x, steps.y), 0.0004);
                // Strips of gold and cut pieces take their place from the stones.
                var gold = 0.0;
                var leaves = 1.0;
                if (among.w > 0.0 && px < 0.1) {
                    let m = path_strip(lies.z, half.x, among.w);
                    gold = art_covers(m, among.w, px) * (1.0 - smoothstep(0.04, 0.1, px)) * inside;
                    leaves = mix(smoothstep(0.0, 0.006, m - 0.002), 1.0, smoothstep(0.006, 0.03, px));
                }
                var piece = PathPiece(0.0, 1.0, StoneLook(vec3<f32>(0.0), vec3<f32>(0.0), 0.0, 0.1, vec2<f32>(0.0)));
                if (among.z > 0.0) {
                    var q = vec2<f32>(p_on.x, p_on.y + half.y + 97.3 * number) / half.x;
                    if (pattern == 2u) {
                        q.x = path_sways(q);
                    }
                    piece = path_piece(top, top + u32(among.z) + pattern, q, half.x, px, stones, strip.w > 0.0);
                    piece.cover = piece.cover * inside;
                    gold = gold * (1.0 - piece.cover);
                }
                let light = path_light(stones, lies.x * leaves * piece.leaves, p_on, gx_on, gy_on, abs(dot(fall, view)), seed * vec2<i32>(16384, 65536) + vec2<i32>(nth * 100003, 0));
                let hides = bed.w * part;
                // The sand between the pattern's stones takes some of their color, so the drawing holds together from afar.
                var tile = PathTile(bed.rgb, 0.0, 0.9, vec2<f32>(0.0));
                if (among.x > 0.0) {
                    tile = path_tile(top + PATH_AMONG, vec2<f32>(l.x - middle, l.y + size.y), px, seed);
                    tile.gold = tile.gold * inside;
                    tile.lean = tile.lean * inside;
                }
                let sand = mix(tile.color, light.drawn * 1.15, how.x * max(lies.x - town.z, 0.0) * (1.0 - tile.gold));
                let stone = light.sent.w * inside;
                out.on.albedo = mix(mix(out.on.albedo, sand * (grain * (1.0 - light.shade)), hides), light.day.rgb, stone);
                out.on.metallic = mix(mix(out.on.metallic, tile.gold, hides), light.metal, stone);
                out.on.roughness = mix(mix(out.on.roughness, tile.rough, hides), light.day.w, stone);
                out.on.f0 = mix(out.on.f0, vec3<f32>(0.04), hides);
                var sent = light.sent.rgb * inside + strip.rgb * (0.25 * tile.gold * hides * (1.0 - stone));
                var lean = light.lean * inside + tile.lean * (hides * (1.0 - stone));
                // Over the stones the strips, and over those the pieces.
                out.on.albedo = mix(mix(out.on.albedo, path_row(top + PATH_AMONG + 1u).rgb, gold), piece.is.day, piece.cover);
                out.on.metallic = mix(mix(out.on.metallic, 1.0, gold), piece.is.metal, piece.cover);
                out.on.roughness = mix(mix(out.on.roughness, 0.22, gold), piece.is.rough, piece.cover);
                var beaten = vec3<f32>(0.0, 0.0, 1.0);
                if (gold > 0.0) {
                    beaten = art_beaten(p_on, px);
                }
                sent = mix(mix(sent, strip.rgb * beaten.z, gold), piece.is.sends, piece.cover);
                lean = mix(mix(lean, beaten.xy, gold), piece.is.lean, piece.cover);
                out.sends = out.sends + sent;
                out.lean = out.lean + select(along.xyz, side, runs_along) * lean.x + select(side, along.xyz, runs_along) * lean.y;
                if (frame.w > 0.0) {
                    let row = path_frame(vec2<f32>(l.x - middle, l.y), vec2<f32>(walk.y, size.y), frame.w, max(steps, vec2<f32>(0.001)), seed * 7 + vec2<i32>(0, nth * 31));
                    out.on.albedo = mix(out.on.albedo, frame.rgb * (row.y * grain), row.x);
                    out.on.roughness = mix(out.on.roughness, 0.75, row.x);
                }
            }
            out.sends = mix(sent_before, out.sends, lively);
            if (more.w > 0.0) {
                out = way_lines(top + u32(down.w), top + u32(more.w), k, near.own, l + size.xy, 2.0 * size.xy, vec2<f32>(which.x, block), more.x, steps, long_part, out);
            }
        }
        return out;
    }
    return out;
}
