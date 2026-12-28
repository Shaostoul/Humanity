// WHAT ELSE LIES IN A BED OF STONES, and what each stone is made of (2026-12-26, docs/design/surface-marks.md, "Layers of
// the mosaic"; src/engine/path_art.rs packs data/marks/paths.ron's `among` for it): thin strips of gold along the pattern, leaves,
// flowers, fish and jewels cut from glass, small tiles for the ground, and stones of glass, agate, gold or pearl, each with a
// drawing of its own inside. Worked out where they lie, like the stones. A layer that Settings > Graphics > Surface marks leaves
// out has no rows here and costs nothing.
//
// THE ROWS from PATH_AMONG on, after the first ones of all (87-path-stones.wgsl):
//   0  how large a tile is (0: none), how many of them are gold, the first row of the tables below (0: none),
//      how wide a strip of gold is (0: none)
//   1  a strip's color by day; 2 what it sends
//   3  the tiles' average color
//   4 to 7  a color of tiles, and up to which die it is taken
// The tables: a row for each pattern, by its number (its first piece, how many, after how many halves of the bed's width they come
// again, where the first round begins), one more for each (how much of the ground they cover, by color), then the pieces: where one is, across and along (halves of the bed's width), its size, and
// its shape * 8 + color + turn (a part of a whole one).
const PATH_AMONG: u32 = 4u;
// How far from a pattern's shapes the strips run, in halves of the bed's width. One line and a thin one: two, or broader ones, made
// strong stripes of the whole bed (the test that counts them).
const PATH_STRIP: f32 = 0.12;

// What one stone is made of at a spot: what it sends, its color by day, whether it is metal, how rough, and how its face leans.
struct StoneLook {
    sends: vec3<f32>,
    day: vec3<f32>,
    metal: f32,
    rough: f32,
    lean: vec2<f32>,
}

// How deep into a dip of width 1 a number is: 1 at 0, 0 from there on.
fn art_near(x: f32, from_m: f32, to_m: f32) -> f32 {
    return 1.0 - smoothstep(from_m, to_m, x);
}

// A stone's own drawing. `v`: the spot from its middle, 1 at its rim; `off`: how far out that is by its outline; `own`: three
// numbers of its own; `sends` and `day` its colors, `other` a second color of what it is made of; `pale`: the brightest color of
// its town; `fine`: how much of the drawing a pixel can show (0: its average).
//   1 glass, with swirls and bubbles   2 agate, in bands   3 a cut gem, in facets   4 hammered metal   5 pearl   6 speckled
//   7 a dark crust with light in its cracks
fn stone_look(look: u32, v: vec2<f32>, off: f32, own: vec3<f32>, sends: vec3<f32>, day: vec3<f32>, other: vec3<f32>, pale: vec3<f32>, fine: f32) -> StoneLook {
    var out = StoneLook(sends, day, 0.0, 0.35, vec2<f32>(0.0));
    let s = own.z * 37.0;
    let light_of = max(dot(sends, vec3<f32>(0.2126, 0.7152, 0.0722)), 1.0e-9);
    if (look == 1u) {
        let w = value_noise(vec2<f32>(v.x * 1.5 + s, v.y * 1.5 + v.x + 9.0));
        let swirl = smoothstep(0.42, 0.5, w) - smoothstep(0.56, 0.66, w);
        let q = v * 3.1 + vec2<f32>(s, 0.0);
        let cell = floor(q);
        let b = length(q - cell - 0.5);
        let bubble = select(0.0, 0.9 * (smoothstep(0.13, 0.2, b) - smoothstep(0.24, 0.32, b)) + 0.5 * art_near(b, 0.05, 0.13), lattice_hash(vec2<i32>(cell) + vec2<i32>(7, -5)) > 0.62);
        let k = 0.72 + 0.55 * swirl + 0.5 * smoothstep(0.55, 0.98, off) + bubble;
        out.sends = sends * mix(1.0, k, fine);
        out.day = day * mix(1.0, 0.72 + 0.53 * k, fine);
        out.rough = 0.07;
    } else if (look == 2u) {
        let at = off * (2.6 + 1.6 * own.x) + (value_noise(vec2<f32>(v.x * 1.7 + s, v.y * 1.7)) - 0.5) * 1.1;
        let band = 0.5 + 0.5 * cos(at * 6.2831853);
        let thin = 0.5 + 0.5 * cos(at * 31.0);
        let light = max(dot(pale, vec3<f32>(0.2126, 0.7152, 0.0722)), 1.0e-9);
        out.sends = mix(sends, pale * (light_of / light), fine * 0.55 * (1.0 - band)) * mix(1.0, 0.3 + 1.25 * band * (0.8 + 0.4 * thin), fine);
        out.day = mix(day, other, fine * 0.75 * (1.0 - band) * (0.7 + 0.3 * thin));
        out.rough = 0.12;
    } else if (look == 3u) {
        // Six to eight faces round a flat one, each as bright as it happens to be, and bright edges between them.
        let many = 6.0 + floor(own.x * 3.0);
        let a = atan2(v.y, v.x + 1.0e-6) * 0.15915494 * many + own.y;
        let face = floor(a);
        let to_mid = abs(a - face - 0.5);
        let rim = 0.5 + 0.1 * to_mid;
        let flat_one = off < rim;
        let shade = select(lattice_hash(vec2<i32>(i32(face - floor(face / many) * many), i32(s) + 3)), 0.62, flat_one);
        let edge = max(art_near(abs(off - rim), 0.0, 0.055), select(smoothstep(0.46, 0.5, to_mid) * 0.9, 0.0, flat_one));
        let turn = (face + 0.5 - own.y) / many * 6.2831853;
        out.sends = sends * mix(1.0, 0.42 + 0.95 * shade + 0.9 * edge, fine);
        out.day = day * mix(1.0, 0.55 + 0.9 * shade, fine) + vec3<f32>(0.25 * edge * fine);
        out.rough = 0.05;
        out.lean = select(vec2<f32>(cos(turn), sin(turn)) * (0.75 * fine), vec2<f32>(0.0), flat_one);
    } else if (look == 4u) {
        // Its light is the town's, thrown back: it sends next to none.
        let q = v * 2.6 + vec2<f32>(s, 3.0);
        let h = value_noise(q);
        out.sends = other * (light_of * 0.05);
        out.day = other * (0.8 + 0.2 * own.y);
        out.metal = 1.0;
        out.rough = 0.22;
        out.lean = vec2<f32>(value_noise(q + vec2<f32>(0.156, 0.0)) - h, value_noise(q + vec2<f32>(0.0, 0.156)) - h) * (9.0 * fine);
    } else if (look == 5u) {
        let at = off * 0.55 + 0.35 * v.x + 0.25 * v.y + own.x + 0.5 * value_noise(vec2<f32>(v.x * 1.3 + s, v.y * 1.3));
        let hue = vec3<f32>(0.62) + 0.38 * cos(vec3<f32>(0.0, 2.0943951, 4.1887902) + at * 6.2831853);
        let light = dot(hue, vec3<f32>(0.2126, 0.7152, 0.0722));
        out.sends = mix(sends, hue * (light_of / light), 0.62 * fine) * mix(1.0, 1.15 - 0.45 * off * off, fine);
        out.day = mix(mix(other, day + 0.25, 0.45), hue, 0.35 * fine);
        out.rough = 0.18;
    } else if (look == 6u) {
        let fleck = smoothstep(0.52, 0.62, value_noise(vec2<f32>(v.x * 4.2 + s, v.y * 4.2)));
        let speck = smoothstep(0.7, 0.78, value_noise(vec2<f32>(v.x * 9.0 + s, v.y * 9.0 + 5.0)));
        out.sends = sends * mix(1.0, 1.45 - 1.25 * fleck, fine);
        out.day = mix(mix(day, other, fleck * fine), vec3<f32>(0.8, 0.78, 0.72), speck * 0.8 * fine);
        out.rough = 0.6;
    } else if (look == 7u) {
        let deep = abs(value_noise(vec2<f32>(v.x * 2.1 + s, v.y * 2.1)) - 0.5) + 0.35 * abs(value_noise(vec2<f32>(v.x * 4.7 + s, v.y * 4.7 + 3.0)) - 0.5);
        let crack = art_near(deep, 0.05, 0.16);
        out.sends = sends * mix(0.57, 0.22 + 2.6 * crack, fine);
        out.day = day * mix(0.6, 0.35 + 0.8 * crack, fine);
        out.rough = 0.75;
    }
    return out;
}

// What a stone of the kind in row `kind` is made of, by a die `pick`: the row of the table that takes it, or 0 for plain ones.
fn stone_made(kind: u32, pick: f32) -> u32 {
    let table = path_row(kind).w;
    if (table <= 0.0) {
        return 0u;
    }
    let first = kind + u32(table);
    for (var i = 0u; i < 12u; i = i + 1u) {
        if (pick <= path_row(first + 2u * i).y) {
            return first + 2u * i;
        }
    }
    return first;
}

// A tile of the ground, or the joint beside it.
struct PathTile {
    color: vec3<f32>,
    // How much of the spot is gold.
    gold: f32,
    rough: f32,
    lean: vec2<f32>,
}

// The tile at `at` metres across and along the bed, for a pixel that takes in `wide`. They lie in rows across it, each row moved
// along by its own number, and no two quite alike.
fn path_tile(among: u32, at: vec2<f32>, wide: f32, seed: vec2<i32>) -> PathTile {
    let how = path_row(among);
    let average = path_row(among + 3u).rgb;
    let seen = 1.0 - smoothstep(0.3, 0.9, wide / how.x);
    if (seen <= 0.0) {
        return PathTile(average, 0.0, 0.7, vec2<f32>(0.0));
    }
    let row = floor(at.y / how.x);
    let x = at.x / how.x + lattice_hash(vec2<i32>(i32(row), 77) + seed);
    let n = vec2<i32>(i32(floor(x)), i32(row)) + seed * 3;
    let dice = path_two(lattice_hash(n));
    let more = path_two(lattice_hash(n + vec2<i32>(-311, 173)));
    let u = vec2<f32>(fract(x), fract(at.y / how.x)) - 0.5;
    let inside = 0.5 - max(abs(u.x + (dice.y - 0.5) * 0.1), abs(u.y + (more.y - 0.5) * 0.08));
    let soft = max(wide / how.x, 0.03);
    let on = smoothstep(0.065 - soft, 0.065 + soft, inside);
    let is_gold = dice.x < how.y;
    var color = path_row(among + 7u).rgb;
    for (var i = 4u; i < 7u; i = i + 1u) {
        let c = path_row(among + i);
        if (more.x <= c.w) {
            color = c.rgb;
            break;
        }
    }
    color = select(color, path_row(among + 1u).rgb, is_gold) * (0.75 + 0.5 * dice.y);
    let gold = select(0.0, on * seen, is_gold);
    return PathTile(
        mix(average, mix(average * 0.32, color, on), seen),
        gold,
        mix(0.7, mix(0.95, select(0.5, 0.25, is_gold), on), seen),
        (vec2<f32>(dice.y, more.y) - 0.5) * (0.16 * on * seen),
    );
}

// How far a spot is from a pattern's strips, metres, beyond their own width (under 0 on one): `off` is how far it is from the
// pattern, in halves of the bed's width.
fn path_strip(off: f32, half: f32, wide: f32) -> f32 {
    return abs(off - PATH_STRIP) * half - 0.5 * wide;
}

// How gold is beaten at a spot, metres: how its face leans, and how much of its light it sends there, 1 on average. A pixel `px` wide
// that takes in more than a dent sees none.
fn art_beaten(at: vec2<f32>, px: f32) -> vec3<f32> {
    let seen = 1.0 - smoothstep(0.003, 0.012, px);
    if (seen <= 0.0) {
        return vec3<f32>(0.0, 0.0, 1.0);
    }
    let q = at / 0.011;
    let h = value_noise(q);
    let lean = vec2<f32>(value_noise(q + vec2<f32>(0.2, 0.0)) - h, value_noise(q + vec2<f32>(0.0, 0.2)) - h) * (3.5 * seen);
    return vec3<f32>(lean, mix(1.0, 0.45 + 1.1 * smoothstep(0.2, 0.8, h), seen));
}

// How much of a pixel `px` wide a thing covers whose edge is `m` metres off (under 0 inside it), `thin` metres wide.
fn art_covers(m: f32, thin: f32, px: f32) -> f32 {
    return clamp(0.5 - m / px, 0.0, 1.0) * min(thin / px, 1.0);
}

// A shape cut from glass, as large as 1 from its middle to its furthest point, +y its length: how far off its edge is (under 0
// inside), where in the part of it a spot is, and which part (0 round, 1 a leaf's blade, 2 a petal, 3 a heart, 4 scales, 5 wings).
fn art_shape(shape: u32, q: vec2<f32>) -> vec4<f32> {
    let r = length(q);
    if (shape == 1u) {
        let t = clamp(q.y * 0.5 + 0.5, 0.0, 1.0);
        let w = 0.46 * pow(max(sin(3.1415927 * pow(t, 0.8)), 0.0), 0.8);
        return vec4<f32>(max(abs(q.x) - w, abs(q.y) - 1.0) * 0.9, q.x / max(w, 0.05), q.y, 1.0);
    } else if (shape == 2u) {
        // Six petals round a heart.
        if (r < 0.3) {
            return vec4<f32>(r - 0.27, q / 0.27, 3.0);
        }
        let a = atan2(q.y, q.x + 1.0e-6) * 0.95492966;
        let f = (a - floor(a + 0.5)) * 1.0471976;
        let p = vec2<f32>(sin(f), cos(f)) * r;
        let t = clamp((p.y - 0.3) / 0.7, 0.0, 1.0);
        let w = 0.27 * pow(max(sin(3.1415927 * pow(t, 1.25) * 0.93 + 0.12), 0.0), 0.6);
        return vec4<f32>(max(max(abs(p.x) - w, 0.33 - p.y), p.y - 1.0) * 0.95, p.x / max(w, 0.05), t * 2.0 - 1.0, 2.0);
    } else if (shape == 3u) {
        // A star of eight points, long ones and short ones by turns, round a heart.
        if (r < 0.22) {
            return vec4<f32>(r - 0.19, q / 0.19, 3.0);
        }
        let a = atan2(q.y, q.x + 1.0e-6) * 1.2732395;
        let ray = floor(a + 0.5);
        let f = a - ray;
        let long = select(1.0, 0.7, abs(ray - 2.0 * floor(ray * 0.5)) > 0.5);
        let edge = mix(long, 0.36, abs(f) * 2.0);
        return vec4<f32>(max((r - edge) * 0.55, 0.24 - r), f * 2.0, r / long * 2.0 - 1.0, 2.0);
    } else if (shape == 4u) {
        // A fish that swims toward +y.
        let body = (length(vec2<f32>(q.x / 0.34, (q.y - 0.24) / 0.74)) - 1.0) * 0.34;
        let back = -q.y - 0.36;
        let tail = max(abs(q.x) - back * 0.75, back - 0.62 + 0.4 * abs(q.x)) * 0.78;
        return vec4<f32>(min(body, tail), q.x / 0.34, q.y, 4.0);
    } else if (shape == 5u) {
        // A butterfly: two pairs of wings and a thin body.
        let x = abs(q.x);
        let thin = max(x - 0.055, abs(q.y) - 0.55);
        let a = vec2<f32>(0.8 * (x - 0.5) + 0.6 * (q.y - 0.36), -0.6 * (x - 0.5) + 0.8 * (q.y - 0.36));
        let b = vec2<f32>(0.8 * (x - 0.36) - 0.6 * (q.y + 0.38), 0.6 * (x - 0.36) + 0.8 * (q.y + 0.38));
        let upper = (length(a / vec2<f32>(0.5, 0.32)) - 1.0) * 0.32;
        let lower = (length(b / vec2<f32>(0.4, 0.27)) - 1.0) * 0.27;
        let wing = max(min(upper, lower), 0.085 - x);
        return vec4<f32>(min(wing, thin), select(b, a, upper < lower) * 2.0, select(5.0, 3.0, thin < wing));
    }
    return vec4<f32>(r - 1.0, q, 0.0);
}

// What of the cut pieces is at a spot: how much of it one covers, how much of the ground they leave to the stones, and that one's
// light, color, and lean.
struct PathPiece {
    cover: f32,
    leaves: f32,
    is: StoneLook,
}

// The pieces of a pattern from so far that `melts` of them is only their average: how much of the ground all of them cover, by the
// town's four colors, is the row after the five patterns' own.
fn path_pieces_far(row: u32, m: PathMix, melts: f32) -> PathPiece {
    let each = path_row(row + 5u);
    let total = max(each.x + each.y + each.z + each.w, 1.0e-5);
    var sends = vec3<f32>(0.0);
    var day = vec3<f32>(0.0);
    for (var i = 0u; i < 4u; i = i + 1u) {
        let dye = path_dye(m, piece_pick(i));
        let part = select(select(each.z, each.w, i == 3u), select(each.x, each.y, i == 1u), i < 2u);
        sends = sends + dye.sends * part;
        day = day + dye.day * part;
    }
    return PathPiece(total * melts, 1.0 - total * melts, StoneLook(sends * (0.7 / total), day / total, 0.0, 0.2, vec2<f32>(0.0)));
}

// A piece's color by its number: 0 the street's own there, 1 a third on round the palette, 2 and 3 the two of its loose stones.
fn piece_pick(color: u32) -> vec2<f32> {
    return select(vec2<f32>(f32(color) - 1.0, 0.5), vec2<f32>(0.0, 0.3333 * f32(color)), color < 2u);
}

// The piece at `q` (halves of the bed's width, `half` metres each) of the pattern in row `row` of the tables from `top` on, for a
// pixel `px` metres wide. `ground`: what the stones there are, whose colors they have; `fine`: whether they have drawings of
// their own.
fn path_piece(top: u32, row: u32, q: vec2<f32>, half: f32, px: f32, ground: PathMix, fine: bool) -> PathPiece {
    var out = PathPiece(0.0, 1.0, StoneLook(vec3<f32>(0.0), vec3<f32>(0.0), 0.0, 0.1, vec2<f32>(0.0)));
    let table = path_row(row);
    if (table.y <= 0.0) {
        return out;
    }
    // The palette runs along the bed for them, so that one lies in one color from end to end.
    var m = ground;
    let rounds = half * path_row(ground.palette).y;
    m.at = q.y * rounds;
    // Too small to see one by one, they are their average.
    let melts = smoothstep(0.03, 0.09, px / half);
    if (melts > 0.0) {
        out = path_pieces_far(row, m, melts);
    }
    if (px > 0.12 * half) {
        return out;
    }
    let turn = floor((q.y - table.w) / table.z);
    let side = 1.0 - 2.0 * abs(turn - 2.0 * floor(turn * 0.5));
    let at = vec2<f32>(q.x * side, q.y - table.w - turn * table.z);
    var best = 1.0e9;
    var is = vec4<f32>(0.0);
    var what = 0.0;
    var number = 0u;
    var seen = 0.0;
    let first = top + u32(table.x);
    for (var i = 0u; i < u32(table.y); i = i + 1u) {
        let piece = path_row(first + i);
        let d = at - piece.xy;
        if (dot(d, d) > (piece.z + 0.03) * (piece.z + 0.03)) {
            continue;
        }
        let a = fract(piece.w) * 6.2831853;
        let cs = cos(a);
        let sn = sin(a);
        let shape = art_shape(u32(piece.w) / 8u, vec2<f32>(cs * d.x - sn * d.y, sn * d.x + cs * d.y) / piece.z);
        let off = shape.x * piece.z * half;
        if (off < best) {
            best = off;
            m.at = (table.w + turn * table.z + piece.y) * rounds;
            is = shape;
            what = piece.w;
            number = i;
            seen = 1.0 - smoothstep(0.25, 0.6, px / (piece.z * half));
        }
    }
    if (seen <= 0.0 || best > 0.02) {
        return out;
    }
    let covers = art_covers(best, 1.0, px) * seen;
    out.leaves = out.leaves * mix(1.0, smoothstep(0.0, 0.012, best - 0.004), seen);
    if (covers <= 0.0) {
        return out;
    }
    let far = out;
    let color = u32(what) & 3u;
    let dye = path_dye(m, piece_pick(color));
    let sends = dye.sends;
    let day = dye.day;
    let light = path_dye(m, piece_pick(3u));
    let pale = light.sends;
    let t = select(0.0, 1.0 - smoothstep(0.004, 0.012, px), fine);
    let own = vec3<f32>(lattice_hash(vec2<i32>(i32(number), i32(turn))), lattice_hash(vec2<i32>(i32(number) + 91, i32(turn))), lattice_hash(vec2<i32>(i32(turn), i32(number) - 57)));
    let v = is.yz;
    let rim = 1.0 - smoothstep(0.001, 0.010, -best);
    let part = u32(is.w);
    if (part == 1u) {
        // Veins, brighter than the blade by night and darker by day.
        let vein = art_near(abs(v.x), 0.05, 0.13);
        let ribs = smoothstep(0.8, 0.97, abs(fract(v.y * 3.2 - abs(v.x) * 0.9) - 0.5) * 2.0);
        out.is.sends = sends * (0.55 + 0.4 * rim + t * (0.75 * vein + 0.45 * ribs));
        out.is.day = day * (0.75 + 0.5 * value_noise(vec2<f32>(v.x * 2.0, v.y * 3.0 + own.x * 9.0))) * (1.0 - 0.45 * t * max(vein, 0.6 * ribs));
        out.is.lean = vec2<f32>(v.x * 0.45, 0.0);
    } else if (part == 2u) {
        // Petals and rays, paler toward the heart, with fine lines along them.
        let lines = 0.5 + 0.5 * cos(v.x * 9.0);
        let deep = 0.55 * t * (0.5 - 0.5 * v.y);
        out.is.sends = mix(sends, pale, deep) * (0.3 * rim + mix(0.8, (0.45 + 0.75 * (0.5 + 0.5 * v.y)) * (0.8 + 0.35 * lines), t));
        out.is.day = mix(day, light.day, 0.9 * deep) * (0.85 + 0.25 * lines * t);
        out.is.lean = vec2<f32>(v.x * 0.4, 0.0);
    } else if (part == 4u) {
        // Scales in rows, each moved by half a scale, a dark eye, and lines on the tail.
        let line = floor(v.y * 9.0);
        let scale = vec2<f32>(fract(v.x * 3.0 + 0.5 * line) - 0.5, fract(v.y * 9.0));
        let edge = smoothstep(0.32, 0.5, length(vec2<f32>(scale.x, scale.y * 0.55)));
        let tail = smoothstep(-0.36, -0.44, v.y);
        let drawn = mix(edge, 0.5 + 0.5 * cos(v.x * 21.0), tail);
        let eye = art_near(length(vec2<f32>(abs(v.x) * 0.34 - 0.13, v.y - 0.66)), 0.035, 0.06);
        out.is.sends = mix(sends, pale, 0.5 * t * art_near(abs(v.x), 0.0, 0.6)) * (0.35 * rim + mix(0.85, 0.5 + 0.8 * drawn, t)) * (1.0 - 0.95 * eye * t);
        out.is.day = mix(day, light.day, 0.45 * drawn * t) * (1.0 - 0.95 * eye * t);
        out.is.lean = vec2<f32>(v.x * 0.55, 0.0) + scale * (0.2 * t);
    } else if (part == 5u) {
        // Wings: veins from the body out, and a pale spot near each tip.
        let veins = smoothstep(0.75, 0.98, abs(fract(atan2(v.y, v.x + 2.6) * 6.0) - 0.5) * 2.0);
        let spot = length(v - vec2<f32>(0.42, 0.0));
        let ring = art_near(spot, 0.16, 0.24);
        out.is.sends = mix(sends, pale, ring * t) * (0.45 * rim + mix(0.8, 0.6 + 0.6 * veins, t));
        out.is.day = mix(day * (1.0 - 0.4 * veins * t), light.day, ring * t);
        out.is.lean = v * 0.15;
    } else {
        // Round ones and hearts are gems, and some of the round ones are agate.
        let made = select(3u, 2u, part == 0u && own.x > 0.55);
        out.is = stone_look(made, v, min(length(v), 1.0), own, select(sends, pale, part == 3u), select(day, light.day, part == 3u), vec3<f32>(0.8, 0.72, 0.58), pale, t);
    }
    out.is.sends = out.is.sends * 0.7;
    // Its lean back into the bed's own way, turned as the piece is, and as its half of the pattern.
    let a = fract(what) * 6.2831853;
    let l = vec2<f32>(cos(a) * out.is.lean.x + sin(a) * out.is.lean.y, cos(a) * out.is.lean.y - sin(a) * out.is.lean.x);
    out.is.lean = vec2<f32>(l.x * side, l.y);
    // What of the average lies beside it.
    out.cover = covers + (1.0 - covers) * far.cover;
    let mine = covers / out.cover;
    out.is.sends = mix(far.is.sends, out.is.sends, mine);
    out.is.day = mix(far.is.day, out.is.day, mine);
    out.is.metal = out.is.metal * mine;
    out.is.rough = mix(far.is.rough, out.is.rough, mine);
    out.is.lean = out.is.lean * mine;
    return out;
}
