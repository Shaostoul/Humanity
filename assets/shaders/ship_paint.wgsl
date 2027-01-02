// THE SHIP'S PAINT (2027-01-01, docs/design/ship-looks.md): one painter for every look. A look is a file, data/patterns/<name>.ron: a
// ground and a list of layers, each of one of the kinds below with its own sizes in metres, colors and finish. This file knows no look by
// name. It stands before the shader of whoever wears the paint (big_leaves.wgsl), which declares `paint`.
//
// THE RULE that lets one picture hold from 30 km off to a hand's breadth: each layer knows how large its pieces are, and before a pixel is
// as large as one, the layer has become its own average. So nothing flickers, and nothing is worked out that nobody can see.
//
// NEAR BY, 14 km along a petal, a 32-bit number goes in steps of a millimetre. So a place comes as whole metres (integers) and the rest,
// and each layer divides the whole ones by its size in integers (`piece_of`).

const PAINT_LAYERS: u32 = 20u;
// So many parts a metre is counted in.
const PAINT_UNIT: i32 = 65536;
const PAINT_TAU: f32 = 6.2831853;

// LOCKSTEP: src/renderer/ship_paint.rs `Layer`.
struct PaintLayer {
    // Its kind (0 wash, 1 cells, 2 light net, 3 points); how large its pieces are, metres; how much of it is laid on, 0 to 1; what
    // share of its pieces is there.
    what: vec4<f32>,
    // How rough, how much metal, how much pearl (under 0: as it was); how much it glows.
    finish: vec4<f32>,
    // How far its lines are bent; how far its pieces stand from a plain grid; how high they are; how deep the water is, or how large a
    // point is in its square.
    own: vec4<f32>,
    // How much one piece differs from the next in tone, and in the pearl's color; how fast it moves; its own number.
    more: vec4<f32>,
    // The line between two pieces: its color and half its width, metres.
    line: vec4<f32>,
    // Rays round a piece's middle: their color, and how many.
    ray: vec4<f32>,
    // The middle's color; and what the layer follows: 0 the sheet it is on, 1 all petals as one flower pressed flat. For a wash: the way
    // it runs, 0 along the sheet, 1 across it, 2 outward over the whole flower, 3 round it.
    mouth: vec4<f32>,
    // Its color from afar, and how much of it is laid on there.
    afar: vec4<f32>,
    // Its colors; the first one's w is how many there are. The second's and the third's w: how far out it is whole, and where it is gone,
    // metres; twice the same is everywhere. The fourth's: which ground its pieces make, 1 to 4. The fifth's: on which ground alone it lies
    // (minus: where that is not); 0 for none. The sixth's: how much light there is in the crack beside a round piece.
    colors: array<vec4<f32>, 6>,
};

struct ShipPaint {
    // What lies under every layer: its color and how rough it is.
    ground: vec4<f32>,
    // How much clear coat lies over all; how much of the ground is pearl; how many layers; the clock, seconds.
    all: vec4<f32>,
    layers: array<PaintLayer, 20>,
};

// Where on the ship a pixel is.
struct PaintPlace {
    // Across the sheet and along it: whole metres, and the rest, metres.
    base: vec2<i32>,
    off: vec2<f32>,
    // The same place on the flower pressed flat, metres from its middle; how far out that is, metres, and how far round, in turns. (A drum
    // is unrolled: metres round it and along it, and the farther aft the farther out.)
    whole: vec2<f32>,
    out: f32,
    round: f32,
    // 0 at the sheet's foot to 1 at its end; 0 at its middle line to 1 at its edge.
    along: f32,
    aside: f32,
    // How many metres a pixel spans.
    foot: f32,
};

// How many metres a pixel spans on a sheet, from its metres across and along it: on a slanting one between the two ways.
fn paint_foot(off: vec2<f32>) -> f32 {
    let one = length(vec2<f32>(dpdx(off.x), dpdy(off.x)));
    let other = length(vec2<f32>(dpdx(off.y), dpdy(off.y)));
    let most = max(one, other);
    return max(1.1 * sqrt(most * max(min(one, other), most / 12.0)), 1.0e-6);
}

// What the paint is like at a place, whatever light falls on it.
struct Coat {
    color: vec3<f32>,
    rough: f32,
    metal: f32,
    pearl: f32,
    // How far its pearl's color is turned.
    turn: f32,
    glow: vec3<f32>,
    // How it leans, across and along (how high it rises for each metre), and how its clear skin does.
    leans: vec2<f32>,
    skin: vec2<f32>,
    // How much of both is too fine to be seen: the mean of its squares.
    unseen: vec2<f32>,
    // How much of each of the four grounds there is here, which round pieces make and other layers lie on.
    grounds: vec4<f32>,
    // The net of light before this one: how large it is (0: there was none), how its waves lean, and how much light it gathers here.
    net: vec4<f32>,
};

// One coat with `share` of another laid over it.
fn coat_over(a: Coat, b: Coat, share: f32) -> Coat {
    return Coat(mix(a.color, b.color, share), mix(a.rough, b.rough, share), mix(a.metal, b.metal, share), mix(a.pearl, b.pearl, share),
        mix(a.turn, b.turn, share), mix(a.glow, b.glow, share), mix(a.leans, b.leans, share), mix(a.skin, b.skin, share), mix(a.unseen, b.unseen, share),
        mix(a.grounds, b.grounds, share), b.net);
}

// How much of a layer there is so far out.
// LOCKSTEP: src/engine/ship_paint.rs `reaches`.
fn paint_reaches(n: u32, out_m: f32) -> f32 {
    let whole = paint.layers[n].colors[1].w;
    let gone = paint.layers[n].colors[2].w;
    if (whole == gone) {
        return 1.0;
    }
    let t = clamp((out_m - whole) / (gone - whole), 0.0, 1.0);
    return 1.0 - t * t * (3.0 - 2.0 * t);
}

// Which piece of a layer a place is in, and where in it, 0 to 1 each way.
struct PaintPiece {
    i: vec2<i32>,
    f: vec2<f32>,
};

fn piece_of(n: u32, p: PaintPlace) -> PaintPiece {
    let size = paint.layers[n].what.y;
    if (paint.layers[n].mouth.w > 0.5) {
        let q = p.whole / size;
        let i = floor(q);
        return PaintPiece(vec2<i32>(i), q - i);
    }
    let one = max(i32(round(size * f32(PAINT_UNIT))), 1);
    let all = p.base * PAINT_UNIT;
    let i = all / vec2<i32>(one);
    let f = (vec2<f32>(all - i * one) + p.off * f32(PAINT_UNIT)) / f32(one);
    let more = floor(f);
    return PaintPiece(i + vec2<i32>(more), f - more);
}

fn paint_bits(c: vec2<i32>, k: i32) -> u32 {
    var h = bitcast<u32>(c.x) * 374761393u + bitcast<u32>(c.y) * 668265263u + bitcast<u32>(k) * 1274126177u;
    h = (h ^ (h >> 13u)) * 1103515245u;
    h = (h ^ (h >> 16u)) * 2246822519u;
    return h ^ (h >> 15u);
}

// The same for four places at once: the corners of a square, or a row of cells.
fn paint_bits4(x: vec4<i32>, y: vec4<i32>, k: i32) -> vec4<u32> {
    var h = bitcast<vec4<u32>>(x) * 374761393u + bitcast<vec4<u32>>(y) * 668265263u + bitcast<u32>(k) * 1274126177u;
    h = (h ^ (h >> vec4<u32>(13u))) * 1103515245u;
    h = (h ^ (h >> vec4<u32>(16u))) * 2246822519u;
    return h ^ (h >> vec4<u32>(15u));
}

// Two numbers of a piece's own, 0 to 1.
fn paint_luck2(c: vec2<i32>, k: i32) -> vec2<f32> {
    let h = paint_bits(c, k);
    return vec2<f32>(f32(h & 0xffffu), f32(h >> 16u)) / 65536.0;
}

// Soft hills, 0 to 1; and `times` of them on each other, each turned a little and 2.24 times finer. The turn is of whole numbers, so
// that it holds for the piece and for the rest alike.
fn paint_corners(i: vec2<i32>, k: i32) -> vec4<u32> {
    return paint_bits4(vec4<i32>(i.x) + vec4<i32>(0, 1, 0, 1), vec4<i32>(i.y) + vec4<i32>(0, 0, 1, 1), k);
}

fn paint_between(corners: vec4<f32>, u: vec2<f32>) -> f32 {
    let two = mix(corners.xz, corners.yw, u.x);
    return mix(two.x, two.y, u.y);
}

fn paint_noise(p: PaintPiece, k: i32) -> f32 {
    return paint_between(vec4<f32>(paint_corners(p.i, k) >> vec4<u32>(8u)) / 16777216.0, p.f * p.f * (3.0 - 2.0 * p.f));
}

// The same place among hills 2.24 times finer.
fn paint_finer(p: PaintPiece) -> PaintPiece {
    let f = vec2<f32>(2.0 * p.f.x + p.f.y, 2.0 * p.f.y - p.f.x);
    let more = floor(f);
    return PaintPiece(vec2<i32>(2 * p.i.x + p.i.y, 2 * p.i.y - p.i.x) + vec2<i32>(more), f - more);
}

fn paint_hills(at: PaintPiece, k: i32, times: i32) -> f32 {
    var p = at;
    var sum = 0.0;
    var share = 0.5;
    for (var o = 0; o < times; o = o + 1) {
        sum = sum + share * paint_noise(p, k + o);
        p = paint_finer(p);
        share = share * 0.5;
    }
    return sum;
}

// Two heights of hills that have nothing to do with each other, for the price of one; and three times of them on each other.
fn paint_noise2(p: PaintPiece, k: i32) -> vec2<f32> {
    let h = paint_corners(p.i, k);
    let u = p.f * p.f * (3.0 - 2.0 * p.f);
    return vec2<f32>(paint_between(vec4<f32>(h >> vec4<u32>(16u)), u), paint_between(vec4<f32>(h & vec4<u32>(0xffffu)), u)) / 65536.0;
}

fn paint_hills2(p: PaintPiece, k: i32) -> vec2<f32> {
    let finer = paint_finer(p);
    return 0.5 * paint_noise2(p, k) + 0.25 * paint_noise2(finer, k + 1) + 0.125 * paint_noise2(paint_finer(finer), k + 2);
}

// How much of a layer with pieces of `size` metres is still drawn; and 1 inside, 0 outside, with an edge one pixel wide.
fn paint_seen(size: f32, foot: f32) -> f32 {
    return 1.0 - smoothstep(0.16, 0.5, foot / size);
}

fn paint_within(d: f32, foot: f32) -> f32 {
    return clamp(0.5 - d / max(foot, 1.0e-6), 0.0, 1.0);
}

// A layer's color, `t` of the way from its first to its last.
fn paint_ramp(n: u32, t: f32) -> vec3<f32> {
    let steps = paint.layers[n].colors[0].w - 1.0;
    let q = clamp(t, 0.0, 1.0) * steps;
    let first = min(floor(q), max(steps - 1.0, 0.0));
    let next = min(first + 1.0, max(steps, 0.0));
    return mix(paint.layers[n].colors[u32(first)].rgb, paint.layers[n].colors[u32(next)].rgb, smoothstep(0.0, 1.0, q - first));
}

// Lays a color on, `t` of it, with the layer's finish.
fn paint_lay(c: ptr<function, Coat>, n: u32, color: vec3<f32>, t: f32) {
    let finish = paint.layers[n].finish;
    (*c).color = mix((*c).color, color, t);
    (*c).rough = mix((*c).rough, finish.x, select(0.0, t, finish.x >= 0.0));
    (*c).metal = mix((*c).metal, finish.y, select(0.0, t, finish.y >= 0.0));
    (*c).pearl = mix((*c).pearl, finish.z, select(0.0, t, finish.z >= 0.0));
    (*c).glow = mix((*c).glow, color * finish.w, t);
}

// A COLOR THAT RUNS from one to the next.
fn paint_wash(c: ptr<function, Coat>, n: u32, p: PaintPlace) {
    let way = paint.layers[n].mouth.w;
    var t = p.along;
    if (way > 2.5) {
        t = fract(p.round);
    } else if (way > 1.5) {
        t = (p.out - 2400.0) / 12500.0;
    } else if (way > 0.5) {
        t = p.aside;
    }
    let q = p.whole / paint.layers[n].what.y;
    let i = floor(q);
    t = t + paint.layers[n].own.x * (paint_hills(PaintPiece(vec2<i32>(i), q - i), i32(paint.layers[n].more.w), 4) - 0.47);
    paint_lay(c, n, paint_ramp(n, t), paint.layers[n].what.z);
}

// CELLS: the nearest of scattered points, how far the border to the next is, and which way that one lies.
//
// WHAT MAKES THEM CHEAP (2027-01-02; before, a petal that filled the picture cost 8 ms): the points are worked out in rows of four, each once;
// and the borders, the dear half, only where a layer has a piece to draw. Of the 4 by 4 squares looked at, whatever lies farther off is more
// than a third of a square beyond every border that counts.

// A row of four points, from the place.
struct PaintRow {
    x: vec4<f32>,
    y: vec4<f32>,
};

fn paint_row(first: vec2<i32>, f: vec2<f32>, row: i32, k: i32, loose: f32) -> PaintRow {
    let h = paint_bits4(vec4<i32>(first.x) + vec4<i32>(0, 1, 2, 3), vec4<i32>(first.y + row), k);
    let start = 0.5 - 0.5 * loose;
    return PaintRow(vec4<f32>(0.0, 1.0, 2.0, 3.0) + (start - f.x) + vec4<f32>(h & vec4<u32>(0xffffu)) * (loose / 65536.0),
        vec4<f32>(f32(row) + start - f.y) + vec4<f32>(h >> vec4<u32>(16u)) * (loose / 65536.0));
}

// The nearest point so far.
struct PaintNearest {
    square: f32,
    to: vec2<f32>,
    i: vec2<i32>,
};

fn paint_nearer(r: PaintRow, row: i32, so_far: PaintNearest) -> PaintNearest {
    let d = r.x * r.x + r.y * r.y;
    let least = min(min(d.x, d.y), min(d.z, d.w));
    if (least >= so_far.square) {
        return so_far;
    }
    let it = select(vec4<f32>(0.0), vec4<f32>(1.0), d == vec4<f32>(least));
    return PaintNearest(least, vec2<f32>(dot(r.x, it), dot(r.y, it)), vec2<i32>(i32(dot(vec4<f32>(0.0, 1.0, 2.0, 3.0), it) + 0.5), row));
}

// The nearest border so far: how far, and which way from the nearest point the one beyond it lies.
fn paint_border(r: PaintRow, mine: vec2<f32>, so_far: vec3<f32>) -> vec3<f32> {
    let x = r.x - mine.x;
    let y = r.y - mine.y;
    let square = x * x + y * y;
    let one = inverseSqrt(max(square, vec4<f32>(1.0e-9)));
    let d = select(0.5 * ((r.x + mine.x) * x + (r.y + mine.y) * y) * one, vec4<f32>(9.0), square < vec4<f32>(1.0e-8));
    let least = min(min(d.x, d.y), min(d.z, d.w));
    if (least >= so_far.x) {
        return so_far;
    }
    let it = select(vec4<f32>(0.0), one, d == vec4<f32>(least));
    return vec3<f32>(least, dot(x, it), dot(y, it));
}

const PAINT_GROUNDS: vec4<u32> = vec4<u32>(1u, 2u, 3u, 4u);

// Round pieces make a ground: `on` is how much of it is here.
fn paint_makes(c: ptr<function, Coat>, n: u32, on: f32) {
    let which = PAINT_GROUNDS == vec4<u32>(u32(paint.layers[n].colors[3].w));
    (*c).grounds = max((*c).grounds, select(vec4<f32>(0.0), vec4<f32>(on), which));
}

// How much of a layer there is here, by the ground it keeps to. LOCKSTEP: src/engine/ship_paint.rs `from_afar`.
fn paint_kept(c: Coat, n: u32) -> f32 {
    let on = paint.layers[n].colors[4].w;
    if (on == 0.0) {
        return 1.0;
    }
    let there = dot(c.grounds, select(vec4<f32>(0.0), vec4<f32>(1.0), PAINT_GROUNDS == vec4<u32>(u32(abs(on)))));
    return select(1.0 - there, there, on > 0.0);
}

// Stones, heads of coral, tiles, cracks: cells with a color and a tone of their own, a round top, a line between them, and rays round
// their middle.
fn paint_cells(c: ptr<function, Coat>, n: u32, p: PaintPlace) {
    let size = paint.layers[n].what.y;
    let amount = paint.layers[n].what.z;
    let seen = paint_seen(size, p.foot);
    let afar = paint.layers[n].afar;
    let high = paint.layers[n].own.z;
    if (seen < 1.0) {
        paint_lay(c, n, afar.rgb, afar.w * (1.0 - seen));
        (*c).unseen.x = (*c).unseen.x + (1.0 - seen) * high * high * 3.0;
        // Round pieces cover four fifths of their share. LOCKSTEP: src/engine/ship_paint.rs `ROUND`.
        paint_makes(c, n, paint.layers[n].what.w * 0.8 * (1.0 - seen));
    }
    if (seen <= 0.0) {
        return;
    }
    let seed = i32(paint.layers[n].more.w);
    let line = paint.layers[n].line;
    let roundness = paint.layers[n].own.w;
    var q = piece_of(n, p);
    let warp = paint.layers[n].own.x;
    if (warp > 0.0) {
        let fine = vec2<f32>(2.0) * q.f;
        let more = floor(fine);
        let twice = PaintPiece(2 * q.i + vec2<i32>(more), fine - more);
        let f = q.f + warp * (paint_hills2(twice, seed + 51) - 0.44);
        let over = floor(f);
        q = PaintPiece(q.i + vec2<i32>(over), f - over);
    }
    // The squares round the place, two to each side of it. The nearest point is in the three rows round its own; the fourth is for borders.
    let first = select(vec2<i32>(-2), vec2<i32>(-1), q.f >= vec2<f32>(0.5));
    let corner = vec2<i32>(q.i.x + first.x, q.i.y);
    let f = vec2<f32>(q.f.x - f32(first.x), q.f.y);
    let loose = paint.layers[n].own.y;
    let low = paint_row(corner, f, -1, seed, loose);
    let own = paint_row(corner, f, 0, seed, loose);
    let high_row = paint_row(corner, f, 1, seed, loose);
    let nearest = paint_nearer(high_row, 1, paint_nearer(low, -1, paint_nearer(own, 0, PaintNearest(1.0e9, vec2<f32>(0.0), vec2<i32>(0)))));
    let d = sqrt(nearest.square);
    let from_middle = -nearest.to;
    let luck = paint_luck2(corner + nearest.i, seed + 13);
    var there = select(0.0, 1.0, luck.x < paint.layers[n].what.w);
    (*c).turn = (*c).turn + seen * (luck.y - 0.5) * paint.layers[n].more.y;
    // A ROUND piece ends where its own half width does, if none stands nearer, and is darker toward its edge.
    let ends = select(9.0, roundness * 0.62 * (0.75 + 0.5 * luck.y) - d, roundness > 0.0);
    if (line.w <= 0.0 && there * paint_within(-ends * size, p.foot) <= 0.0) {
        return;
    }
    var border = vec3<f32>(9.0, 1.0, 0.0);
    if (high != 0.0 || line.w > 0.0 || roundness > 0.0) {
        let far = select(-2i, 2i, q.f.y >= 0.5);
        border = paint_border(own, nearest.to, paint_border(low, nearest.to, paint_border(high_row, nearest.to, border)));
        border = paint_border(paint_row(corner, f, far, seed, loose), nearest.to, border);
    }
    var edge = border.x;
    var outward = border.yz;
    var tone = 1.0;
    if (roundness > 0.0) {
        if (ends < edge) {
            edge = ends;
            outward = from_middle / max(d, 1.0e-4);
        }
        there = there * paint_within(-edge * size, p.foot);
        tone = mix(paint.layers[n].colors[5].w, 1.15, sqrt(clamp(edge * 3.2, 0.0, 1.0)));
        paint_makes(c, n, seen * there);
    }
    if (paint.layers[n].colors[0].w > 0.5) {
        paint_lay(c, n, paint_ramp(n, luck.y) * tone, seen * amount * there);
    }
    (*c).color = (*c).color * (1.0 + seen * there * (fract(luck.y * 7.7) - 0.5) * paint.layers[n].more.x);
    if (high != 0.0) {
        let u = clamp(edge * 2.2, 0.0, 1.0);
        (*c).leans = (*c).leans - seen * there * high * 4.4 * (1.0 - u) * outward;
    }
    let ray = paint.layers[n].ray;
    if (ray.w > 0.5) {
        let turn = atan2(from_middle.y, from_middle.x);
        let k = 0.5 + 0.5 * cos(turn * ray.w + luck.y * 9.0);
        let end = 0.30 + 0.10 * k;
        let laid = seen * amount * there;
        (*c).color = mix((*c).color, ray.rgb, laid * 0.8 * smoothstep(0.13, 0.17, d) * (1.0 - smoothstep(end, end + 0.05, d)) * (0.2 + 0.8 * k));
        (*c).color = mix((*c).color, paint.layers[n].mouth.rgb, laid * (1.0 - smoothstep(0.09, 0.13, d)));
        let off = (d - 0.27) / 0.08;
        (*c).leans = (*c).leans - laid * 2.5 * 0.10 * k * off / 0.08 * 0.8 * exp(-off * off) * from_middle / max(d, 1.0e-4);
    }
    if (line.w > 0.0) {
        let off = border.x * size;
        let on = seen * paint_within(off - line.w, max(p.foot, line.w * 0.25));
        (*c).color = mix((*c).color, line.rgb, on);
        let u = clamp(off / (2.0 * line.w), 0.0, 1.0);
        (*c).leans = (*c).leans - seen * paint_seen(2.0 * line.w, p.foot) * 1.5 * u * (1.0 - u) * 2.0 * border.yz;
    }
}

// THE NET OF LIGHT that the sun draws on the ground under waves: every wave is a lens (our own pool's sum, moving_water/40-look.wgsl).
// The waves' ways are whole 64ths of a turn for each piece, so that they hold for the piece and for the rest alike.
// Three waves at once: across, along, how far on each is, in turns, how high, for waves of its length. To `bends` they add how the sheet of
// water is curved (across, along, and both), to `slope` how it leans.
fn paint_waves(i: vec2<i32>, f: vec2<f32>, time: f32, x: vec3<f32>, y: vec3<f32>, on: vec3<f32>, tall: vec3<f32>, bends: ptr<function, vec3<f32>>, slope: ptr<function, vec2<f32>>) {
    let kx = x * (PAINT_TAU / 64.0);
    let ky = y * (PAINT_TAU / 64.0);
    let square = kx * kx + ky * ky;
    let high = tall / square;
    let whole = (vec3<i32>(x) * i.x + vec3<i32>(y) * i.y) & vec3<i32>(63);
    // Short waves go slower, as on deep water.
    let g = PAINT_TAU * ((vec3<f32>(whole) + x * f.x + y * f.y) / 64.0 + on) + time * sqrt(sqrt(square));
    let up = sin(g) * high;
    let lean = cos(g) * high;
    *bends = *bends - vec3<f32>(dot(kx * kx, up), dot(ky * ky, up), dot(kx * ky, up));
    *slope = *slope + vec2<f32>(dot(kx, lean), dot(ky, lean));
}

fn paint_net(c: ptr<function, Coat>, n: u32, p: PaintPlace, now: f32) {
    let size = paint.layers[n].what.y;
    let waves = paint.layers[n].own.z;
    // The lines of light are a third of a wave wide.
    let seen = paint_seen(size * 0.35, p.foot);
    (*c).unseen.y = (*c).unseen.y + (1.0 - seen) * waves * waves * 0.10;
    if (seen <= 0.0) {
        return;
    }
    // Of a net far larger than the picture one sees no lines, so it changes less, and in the end not at all.
    let larger = (*c).net;
    let wide = p.foot / size;
    let moves = smoothstep(0.00001, 0.0001, wide);
    let there = select(1.0, larger.w, larger.x > 0.0);
    if (moves <= 0.0) {
        (*c).net = vec4<f32>(size, 0.0, 0.0, mix(there, 0.3, 0.75));
        return;
    }
    let q = piece_of(n, p);
    // The waves of the next larger net bend this one, as every wave does to the light under it, so that no two places of it are alike.
    let f = q.f + paint.layers[n].own.x * min(larger.x / size, 8.0) * larger.yz;
    let time = now * paint.layers[n].more.z;
    var bends = vec3<f32>(0.0);
    var slope = vec2<f32>(0.0);
    paint_waves(q.i, f, time, vec3<f32>(37.0, -49.0, 24.0), vec3<f32>(15.0, 18.0, -59.0), vec3<f32>(0.13, 0.71, 0.38), vec3<f32>(1.20, 1.02, 1.31), &bends, &slope);
    paint_waves(q.i, f, time, vec3<f32>(20.0, -71.0, 98.0), vec3<f32>(73.0, -52.0, 16.0), vec3<f32>(0.92, 0.24, 0.55), vec3<f32>(0.95, 1.12, 1.26), &bends, &slope);
    paint_waves(q.i, f, time, vec3<f32>(-70.0, 4.0, 100.0), vec3<f32>(89.0, -125.0, 92.0), vec3<f32>(0.06, 0.83, 0.47), vec3<f32>(0.98, 1.09, 1.17), &bends, &slope);
    let deep = paint.layers[n].own.w;
    let bent = abs((1.0 + deep * bends.x) * (1.0 + deep * bends.y) - deep * deep * bends.z * bends.z);
    // Thin lines, each with a soft end to how bright it gets. (Cut off at a height, as until 2027-01-01, they ran together into flat patches.)
    let gathers = 1.0 / max(bent, 0.05);
    let net = gathers / (1.0 + gathers / 6.0) - 0.82;
    // A finer one is bright where the larger gathers light.
    let large = moves * mix(0.3, 1.0, smoothstep(0.0002, 0.003, wide));
    let amount = seen * paint.layers[n].what.z * large * mix(1.0 - min(paint.layers[n].more.x, 1.0), 1.0, there);
    (*c).net = vec4<f32>(size, moves * slope, mix(there, mix(0.3, clamp((net + 0.3) / 1.4, 0.0, 1.0), moves), 0.75 * seen));
    (*c).color = max((*c).color * (1.0 + amount * select(0.55, 0.75, net > 0.0) * net), vec3<f32>(0.0)) + amount * 0.05 * max(net, 0.0) * paint.layers[n].colors[0].rgb;
    (*c).glow = (*c).glow + amount * max(net, 0.0) * paint.layers[n].finish.w * paint.layers[n].colors[0].rgb;
    (*c).skin = (*c).skin + seen * moves * waves * slope;
}

// POINTS here and there: bubbles, drops, lights.
fn paint_points(c: ptr<function, Coat>, n: u32, p: PaintPlace) {
    let size = paint.layers[n].what.y;
    let large = size * paint.layers[n].own.w;
    let seen = clamp(2.5 * large / p.foot, 0.0, 1.0);
    if (seen < 0.02) {
        return;
    }
    let seed = i32(paint.layers[n].more.w);
    let q = piece_of(n, p);
    let high = paint.layers[n].own.z;
    // A point stands well within its square, so only the four squares nearest to a place can show one there.
    let first = select(vec2<i32>(-1), vec2<i32>(0), q.f >= vec2<f32>(0.5));
    let four = paint_corners(q.i + first, seed);
    let lucky = vec4<f32>(four & vec4<u32>(0xffffu)) / 65536.0 <= vec4<f32>(paint.layers[n].what.w);
    if (!any(lucky)) {
        return;
    }
    for (var k = 0; k < 4; k = k + 1) {
        if (!lucky[k]) {
            continue;
        }
        let o = first + vec2<i32>(k & 1, k >> 1u);
        let luck = vec2<f32>(0.0, f32(four[k] >> 16u) / 65536.0);
        let r = large * (0.35 + 0.65 * luck.y);
        let to = (q.f - vec2<f32>(o) - 0.15 - 0.7 * paint_luck2(q.i + o, seed + 2)) * size;
        let d = length(to);
        let on = seen * paint_within(d - r, max(p.foot, r * 0.1));
        if (on > 0.0) {
            paint_lay(c, n, paint_ramp(n, fract(luck.y * 7.7)), on * paint.layers[n].what.z);
            // A round drop: it leans the more the nearer its edge is. Smaller than a dot of the screen it leans every way at once, so not at
            // all: each one was a black speck there, up to 400 metres off.
            let inside = to * min(1.0, 0.97 * r / max(d, 1.0e-6));
            (*c).skin = mix((*c).skin, -high * inside / sqrt(r * r - dot(inside, inside)), on * paint_seen(r, p.foot) * select(0.0, 1.0, high > 0.0));
        }
    }
}

fn paint_at(p: PaintPlace) -> Coat {
    var c = Coat(paint.ground.rgb, paint.ground.w, 0.0, paint.all.y, 0.0, vec3<f32>(0.0), vec2<f32>(0.0), vec2<f32>(0.0), vec2<f32>(0.0), vec4<f32>(0.0), vec4<f32>(0.0));
    let count = min(u32(paint.all.z), PAINT_LAYERS);
    for (var n = 0u; n < count; n = n + 1u) {
        let there = paint_reaches(n, p.out) * paint_kept(c, n);
        if (there <= 0.002) {
            continue;
        }
        let before = c;
        let kind = u32(paint.layers[n].what.x);
        if (kind == 0u) {
            paint_wash(&c, n, p);
        } else if (kind == 1u) {
            paint_cells(&c, n, p);
        } else if (kind == 2u) {
            paint_net(&c, n, p, paint.all.w);
        } else {
            paint_points(&c, n, p);
        }
        if (there < 1.0) {
            c = coat_over(before, c, there);
        }
    }
    return c;
}

// What a surface of this roughness mirrors of the star, for light as `star_light` gives it, which is the light on a place over pi.
fn paint_mirror(n: vec3<f32>, to_eye: vec3<f32>, star: vec3<f32>, rough: f32, straight: vec3<f32>) -> vec3<f32> {
    let lit = max(dot(n, star), 0.0);
    let halfway = normalize(star + to_eye);
    let a = max(rough * rough, 0.0008);
    let h = max(dot(n, halfway), 0.0);
    let v = max(dot(n, to_eye), 1.0e-3);
    let d = h * h * (a * a - 1.0) + 1.0;
    let spread = a * a / max(d * d, 1.0e-9);
    let shade = 0.5 / max(lit * (v * (1.0 - a) + a) + v * (lit * (1.0 - a) + a), 1.0e-4);
    let edge = pow(1.0 - max(dot(halfway, to_eye), 0.0), 5.0);
    return (straight + (1.0 - straight) * edge) * min(spread * shade, 4000.0) * lit;
}

// The colors of a thin clear skin, as on a soap bubble or in mother of pearl, by how thick it is in turns of the light. It knows nothing of a
// ship: seen more aslant the same skin is thicker, so whoever uses it adds that to `turns`.
fn thin_skin(turns: f32) -> vec3<f32> {
    return 0.5 + 0.5 * cos(PAINT_TAU * (vec3<f32>(turns) - vec3<f32>(0.0, 0.33, 0.67)));
}

// What share of the star's light here (over pi, as `star_light` gives it) a painted place sends to the eye. `face` is turned to the eye;
// `mirrored`: what stands round about as a smooth face sees it.
fn paint_lit(c: Coat, face: vec3<f32>, across: vec3<f32>, along: vec3<f32>, to_eye: vec3<f32>, star: vec3<f32>, mirrored: vec3<f32>) -> vec3<f32> {
    let n = normalize(face - across * c.leans.x - along * c.leans.y);
    let skin = normalize(face - across * c.skin.x - along * c.skin.y);
    let sunny = smoothstep(-0.02, 0.02, dot(face, star));
    let turned = c.turn + 1.1 * (1.0 - max(dot(skin, to_eye), 0.0));
    let color = mix(c.color, c.color * (0.55 + 0.9 * thin_skin(turned)), c.pearl);
    let straight = mix(vec3<f32>(0.04), color, c.metal);
    // What leans too finely to be seen makes the face rougher instead.
    let rough = clamp(sqrt(c.rough * c.rough + 2.0 * sqrt(c.unseen.x) * 0.5), 0.05, 1.0);
    var seen = color * (1.0 - c.metal) * max(dot(n, star), 0.0) + paint_mirror(n, to_eye, star, rough, straight);
    let clear = paint.all.x;
    if (clear > 0.0) {
        let smooth_skin = clamp(sqrt(0.0016 + sqrt(c.unseen.y)), 0.04, 0.6);
        let edge = 0.02 + 0.98 * pow(1.0 - max(dot(skin, to_eye), 0.0), 5.0);
        seen = seen * (1.0 - clear * edge) + clear * paint_mirror(skin, to_eye, star, smooth_skin, vec3<f32>(0.02));
        seen = seen + clear * edge * mirrored;
    }
    return seen * sunny + (1.0 - sunny) * clear * 0.02 * mirrored;
}
