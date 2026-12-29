// ── LINES THAT SHOW THE WAY ── (2026-12-24, src/engine/way_lines.rs, docs/design/surface-marks.md)
// A bundle of thin lines on the sidewalks, over the stones, each with a thin dark outline and a look of its own. No picture and no
// list of lines: each piece of street between two crossings has one number that says which lines lie on it and which
// way they lead. 87-path-stones.wgsl finds the piece a spot is on.
//
// The rows, from `ways` on:   how many lines; how far a swell of light has come, 0 to 1; how far apart names stand; (0)
//   then for each line        what it sends; its look | its color by day; how much brighter the swell is
//                             | its name's row from here; how many dots that is long (0: none); (0); (0)
//                             | how far across a town's own street it lies, across any other avenue, and across a street
//                             round the ring; (0)
//   then the names            24 dots a row, six to a number, 16 shades each: along the line column by column, and each
//                             column from the letters' tops down
// A ring's, from `table` on:  how many pairs of rows of homes; (0); (0); (0)
//   then two pieces a row     first the Main streets', one after the other, then block by block those round the ring
// A piece is two numbers of three bytes, a byte for each line, the first the lowest: 0 not there, 1 on through it, 2 back
// through it, or to a door at one of WAY_DOORS places along it: from 3 on by its start, then as many by its end, then by both.
const WAY_DOORS: u32 = 84u;

// The looks are drawn on a band 12.4 cm wide and laid so many times as large, with a dark outline this wide, which tells
// them from the stones round them. How far from its middle anything of a line reaches: its names on their dark plates do.
// Seen from higher up or further off, where a pixel takes in WAY_FROM.x to WAY_FROM.y of the ground, each grows into a bolder one
// that can still be told from the others: so many times as large, every stroke of it that much wider on both sides
// (WAY_BOLD), and that far does it reach.
const WAY_SCALE: f32 = 0.62;
const WAY_RIM: f32 = 0.011;
const WAY_REACH: f32 = 0.07;
const WAY_BOLD: vec3<f32> = vec3<f32>(1.12, 0.009, 0.115);
const WAY_FROM: vec2<f32> = vec2<f32>(0.008, 0.018);
// How large the dot is that a line ends with at its door.
const WAY_END: f32 = 0.05;

// How far across a kind of street line `n` lies: a town's own (0), any other avenue (1) or one round the ring (2).
fn way_lane(ways: u32, n: u32, kind: u32) -> f32 {
    return path_row(ways + 4u + 4u * n)[kind];
}

// The two numbers of one piece.
fn way_piece(table: u32, i: u32) -> vec2<u32> {
    let two = path_row(table + 1u + i / 2u);
    return vec2<u32>(select(two.xy, two.zw, i % 2u == 1u));
}

// What line `n` is on a piece.
fn way_code(piece: vec2<u32>, n: u32) -> u32 {
    return (select(piece.x, piece.y, n > 2u) >> (8u * (n % 3u))) & 255u;
}

// How far along a piece the door is that a line's `code` leads to, as a share.
fn way_door(code: u32) -> f32 {
    return (f32((code - 3u) % WAY_DOORS) + 0.5) / f32(WAY_DOORS);
}

// Which way a line leads that is `code` on a piece, at the share `t` of it: 1 on, -1 back, 0 it is not there.
fn way_leads(code: u32, t: f32) -> f32 {
    if (code < 3u) {
        return select(f32(code), -1.0, code == 2u);
    }
    let by = (code - 3u) / WAY_DOORS;
    if (t < way_door(code)) {
        return select(1.0, 0.0, by == 1u);
    }
    return select(-1.0, 0.0, by == 0u);
}

// `apart` changed a little, so that a whole number of them goes into a piece `long`.
fn way_apart(long: f32, apart: f32) -> f32 {
    return long / max(floor(long / apart + 0.5), 1.0);
}

// How far `p` is from the line between two points.
fn way_stroke(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let d = b - a;
    return length(p - a - d * clamp(dot(p - a, d) / dot(d, d), 0.0, 1.0));
}

// How far a spot is from what a line of this look is drawn with, below 0 inside, before it is made smaller: `u` to the side of its middle and `s` along
// it, on a piece `long`. By their numbers: a band with arrowheads, a vine, a bolt of lightning, rails, dashes with little houses.
fn way_shape(look: u32, u: f32, s: f32, long: f32) -> f32 {
    if (look == 1u) {
        // The leaves take turns, left and right, so there is an even number of them.
        let lap = 0.5 * way_apart(long, 0.26);
        let stem = 0.02 * sin(s * 6.2831853 / way_apart(long, 1.25));
        let j = floor(s / lap);
        let side = 1.0 - 2.0 * abs(j - 2.0 * floor(j * 0.5));
        let leaf = vec2<f32>((u - stem) * side - 0.032, s - (j + 0.5) * lap);
        let turned = vec2<f32>(leaf.x + leaf.y, leaf.y - leaf.x) * 0.7071;
        return min(abs(u - stem) - 0.007, (length(turned / vec2<f32>(0.036, 0.014)) - 1.0) * 0.014);
    }
    if (look == 2u) {
        // Each stroke goes on past where the next begins, and a short one leads back to there.
        let lap = way_apart(long, 0.27);
        let p = vec2<f32>(u, s - floor(s / lap) * lap);
        let start = vec2<f32>(-0.044, 0.0);
        let tip = vec2<f32>(0.044, 1.25 * lap);
        let next = vec2<f32>(0.0, lap);
        let here = min(way_stroke(p, start, tip), way_stroke(p, tip, start + next));
        return min(here, min(way_stroke(p, start - next, tip - next), way_stroke(p, tip - next, start))) - 0.0095;
    }
    if (look == 3u) {
        let lap = way_apart(long, 0.11);
        let tie = max(abs(s - (floor(s / lap) + 0.5) * lap) - 0.011, abs(u) - 0.052);
        return min(abs(abs(u) - 0.034) - 0.007, tie);
    }
    let lap = way_apart(long, select(1.6, 0.99, look == 4u));
    let a = s - (floor(s / lap) + 0.5) * lap + 0.085;
    if (look == 4u) {
        // Dashes, and between them a house with a door, whose roof is ahead.
        let dash = lap / 9.0;
        let walls = max(max(abs(u) - 0.044, abs(a - 0.045) - 0.045), -max(abs(u) - 0.012, a - 0.05));
        let roof = max(0.09 - a, (abs(u) - 0.062 * (1.0 - (a - 0.09) / 0.08)) * 0.79);
        let dashes = max(abs(u) - 0.02, abs(s - (floor(s / dash) + 0.5) * dash) - 0.036);
        return min(max(dashes, 0.125 - abs(a - 0.085)), min(walls, roof));
    }
    return min(abs(u) - 0.018, max(-a, (abs(u) - 0.062 * (1.0 - a / 0.17)) * 0.94));
}

// Half as wide as a plain band would be that covers as much as that look does where it is bold.
fn way_half(look: u32) -> f32 {
    var half = array<f32, 5>(0.0317, 0.0294, 0.0313, 0.0457, 0.0286);
    return half[min(look, 4u)];
}

// How large a dot of a name is, metres, and how many it is high.
const WAY_DOT: f32 = 0.0037;
const WAY_DOTS: i32 = 32;

// One dot of the name at `name`, 0 to 1.
fn way_dot(name: u32, long: i32, x: i32, y: i32) -> f32 {
    if (x < 0 || y < 0 || x >= long || y >= WAY_DOTS) {
        return 0.0;
    }
    let i = u32(x * WAY_DOTS + y);
    let four = path_row(name + i / 24u);
    let k = (i / 6u) % 4u;
    let six = u32(select(select(four.x, four.y, k == 1u), select(four.z, four.w, k == 3u), k > 1u));
    return f32((six >> (4u * (i % 6u))) & 15u) / 15.0;
}

// How much of a pixel `px` wide a name's letters cover at `x` metres along it and `up` from its middle.
fn way_name(name: u32, long: i32, x: f32, up: f32, px: f32) -> f32 {
    let p = vec2<f32>(x, 0.5 * f32(WAY_DOTS) * WAY_DOT - up) / WAY_DOT - 0.5;
    let c = vec2<i32>(floor(p));
    let f = p - floor(p);
    let above = mix(way_dot(name, long, c.x, c.y), way_dot(name, long, c.x + 1, c.y), f.x);
    let below = mix(way_dot(name, long, c.x, c.y + 1), way_dot(name, long, c.x + 1, c.y + 1), f.x);
    let v = mix(above, below, f.y);
    // Close by, their edges are as sharp as the pixels and not as the dots.
    return clamp(0.5 + (v - 0.5) * max(WAY_DOT / px, 1.0), 0.0, 1.0);
}

// How far beyond its outline a line keeps the ground clear of its own color, and from where on it does not: metres.
const WAY_CLEAR: vec2<f32> = vec2<f32>(0.035, 0.06);

// Whether two colors look alike, however bright each is.
fn way_alike(a: vec3<f32>, b: vec3<f32>) -> f32 {
    return smoothstep(0.93, 0.975, dot(a, b) / max(length(a) * length(b), 1.0e-9));
}

// `laid` with line `n` on it; `wide`: how much a pixel takes in, across the line and along it. `off`: how far the spot is from
// its door, where that is near. `up`: how far to the left of whoever walks along the line, where its names have their tops; they
// stand up to `until` metres along.
fn way_draw(ways: u32, n: u32, u: f32, s: f32, long: f32, wide: vec2<f32>, off: f32, up: f32, until: f32, part: f32, laid: PathLaid) -> PathLaid {
    var out = laid;
    let night = path_row(ways + 1u + 4u * n);
    let day = path_row(ways + 2u + 4u * n);
    let look = u32(night.w);
    let px = max(wide.x, 0.6 * wide.y);
    let bold = smoothstep(WAY_FROM.x, WAY_FROM.y, px);
    var cover = 0.0;
    var dark = 0.0;
    // How near the line's outline a spot is, beyond it.
    var beside = 0.0;
    if (bold > 0.0) {
        // Still further off even that is a band as wide as it is on average, and its outline.
        let plain = smoothstep(0.03, 0.09, px);
        let half = way_half(look);
        if (plain < 1.0) {
            let shape = min(way_shape(look, u / WAY_BOLD.x, s / WAY_BOLD.x, long / WAY_BOLD.x) * WAY_BOLD.x - WAY_BOLD.y, off - WAY_END);
            cover = clamp(0.5 - shape / px, 0.0, 1.0);
            dark = clamp(0.5 - (shape - WAY_RIM) / px, 0.0, 1.0);
            beside = 1.0 - smoothstep(WAY_CLEAR.x, WAY_CLEAR.y, shape - WAY_RIM);
        }
        cover = mix(cover, road_box(u, -half, half, wide.x), plain);
        dark = mix(dark, road_box(u, -half - 1.6 * WAY_RIM, half + 1.6 * WAY_RIM, wide.x), plain);
    }
    if (bold < 1.0) {
        var close = 0.0;
        let shape = min(way_shape(look, u / WAY_SCALE, s / WAY_SCALE, long / WAY_SCALE) * WAY_SCALE, off - WAY_END);
        var drawn = clamp(0.5 - shape / px, 0.0, 1.0);
        var round_it = clamp(0.5 - (shape - WAY_RIM) / px, 0.0, 1.0);
        close = 1.0 - smoothstep(WAY_CLEAR.x, WAY_CLEAR.y, shape - WAY_RIM);
        let name = path_row(ways + 3u + 4u * n);
        if (until > 0.0 && name.y > 0.0) {
            // Each line's stand a little further on than its neighbor's.
            let apart = way_apart(long, path_row(ways).z);
            let name_long = name.y * WAY_DOT;
            let starts = (floor(s / apart) + 0.5) * apart - 0.5 * name_long + 0.32 * (f32(n) - 2.0);
            let x = s - starts;
            if (x > -0.05 && x < name_long + 0.05 && starts + name_long + 0.1 < until) {
                drawn = way_name(ways + u32(name.x), i32(name.y), x, up, px);
                // On a plate with round ends.
                let past = vec2<f32>(max(abs(x - 0.5 * name_long) - 0.5 * name_long, 0.0), u);
                round_it = clamp(0.5 - (length(past) - WAY_REACH + 0.5 * px) / px, 0.0, 1.0);
                close = 1.0 - smoothstep(WAY_CLEAR.x, WAY_CLEAR.y, length(past) - WAY_REACH);
            }
        }
        cover = mix(drawn, cover, bold);
        dark = mix(round_it, dark, bold);
        beside = mix(close, beside, bold);
    }
    let gone = part * (1.0 - smoothstep(0.12, 0.5, max(wide.x, 0.3 * wide.y)));
    let rim = dark * 0.9 * gone;
    cover = cover * gone;
    // The swell: it comes and goes within a fifth of its time.
    let beat = pow(0.5 + 0.5 * cos((s / way_apart(long, 12.0) - path_row(ways).y) * 6.2831853), 12.0);
    // No stone in the line's own color lies right beside it: where the ground looks like it there is only sand.
    let quiet = beside * gone * max(way_alike(laid.sends, night.rgb), way_alike(laid.on.albedo, day.rgb));
    let ground = mix(laid.on.albedo, vec3<f32>(0.24, 0.20, 0.145), 0.85 * quiet);
    out.on.albedo = mix(mix(ground, vec3<f32>(0.022, 0.024, 0.028), rim), day.rgb, cover);
    out.on.metallic = laid.on.metallic * (1.0 - rim);
    out.on.roughness = mix(laid.on.roughness, 0.62, rim);
    out.on.f0 = mix(laid.on.f0, vec3<f32>(0.04), rim);
    out.lean = laid.lean * (1.0 - rim);
    out.sends = laid.sends * ((1.0 - rim) * (1.0 - 0.94 * quiet)) + night.rgb * (cover * (1.0 + day.w * beat));
    return out;
}

// Where a spot of a crossing lies on the way from arm `a` of it to arm `b`: to the side, along, how long that way is, and
// how much its side lies along the Main street (0 where the way itself does, 1 where it crosses it). The arms: 0 and 1 the Main street before and after it, 2 and 3 the other street. `x` runs with the Main street
// and `y` with the other; `lane`: how far across the first the line lies, and across the second; `size` the crossing's.
fn way_turn(x: f32, y: f32, size: vec2<f32>, lane: vec2<f32>, a: u32, b: u32) -> vec4<f32> {
    if (a < 2u && b < 2u) {
        return vec4<f32>(y - lane.x, select(size.y - x, x, a == 0u), size.y, 0.0);
    }
    if (a > 1u && b > 1u) {
        return vec4<f32>(x - lane.y, select(size.x - y, y, a == 2u), size.x, 1.0);
    }
    // Round a corner, from the Main street's arm to the other's.
    let r = 0.35;
    let before = min(a, b) == 0u;
    let under = max(a, b) == 2u;
    let q = vec2<f32>(select(x - lane.y, lane.y - x, before), select(y - lane.x, lane.x - y, under));
    let first = select(size.y - lane.y, lane.y, before) - r;
    let last = select(size.x - lane.x, lane.x, under) - r;
    let bend = r * 1.5707963;
    let long = first + bend + last;
    var on = vec2<f32>(-q.x, first + bend + q.y - r);
    var aside = 1.0;
    if (q.x < r && q.y < r) {
        let v = q - r;
        on = vec2<f32>(length(v) - r, first + r * clamp(atan2(-v.x, -v.y), 0.0, 1.5707963));
        aside = clamp(-v.x / max(length(v), 1.0e-4), 0.0, 1.0);
    } else if (q.x >= q.y) {
        on = vec2<f32>(-q.y, first + r - q.x);
        aside = 0.0;
    }
    return vec4<f32>(on.x, select(long - on.y, on.y, a < 2u), long, aside);
}

// `laid` with the lines that lie here. `kind`: an avenue (0; `own`: a town's), a street round the ring (1) or where they cross (2); `at` across it
// and along it from its start, and `size` how wide and long it is; `nth` of its kind it is, along the ring and round it, where
// there are so many `around`.
fn way_lines(ways: u32, table: u32, kind: u32, own: bool, at: vec2<f32>, size: vec2<f32>, nth: vec2<f32>, around: f32, steps: vec2<f32>, part: f32, laid: PathLaid) -> PathLaid {
    if (part <= 0.0 || max(steps.x, 0.3 * steps.y) >= 0.5) {
        return laid;
    }
    var out = laid;
    let head = path_row(ways);
    let pairs = u32(path_row(table).x);
    let blocks = u32(around);
    if (nth.x < 0.0 || nth.x > f32(pairs) - select(0.0, 1.0, kind == 0u)) {
        return laid;
    }
    let which = vec2<u32>(nth);
    let wide = max(steps, vec2<f32>(0.0015));
    let others = blocks * pairs + which.y * (pairs + 1u) + which.x;
    if (kind < 2u) {
        let lies = way_piece(table, select(others, which.y * pairs + which.x, kind == 0u));
        if (lies.x + lies.y == 0u) {
            return laid;
        }
        for (var n = 0u; n < u32(head.x); n = n + 1u) {
            let code = way_code(lies, n);
            let u = at.x - way_lane(ways, n, select(2u, select(1u, 0u, own), kind == 0u));
            if (code == 0u || abs(u) > WAY_BOLD.z + wide.x) {
                continue;
            }
            let leads = way_leads(code, at.y / size.y);
            var off = 9.0;
            var until = size.y;
            if (code > 2u) {
                let door = way_door(code) * size.y;
                off = length(vec2<f32>(u, at.y - door));
                until = select(size.y - door, door, leads > 0.0);
            }
            if (leads != 0.0 || off < WAY_REACH) {
                // Round the ring is to the right of along it, seen from above.
                let up = select(u, -u, (kind == 0u) == (leads > 0.0));
                out = way_draw(ways, n, u, select(size.y - at.y, at.y, leads > 0.0), size.y, wide, off, up, until, part, out);
            }
        }
        return out;
    }
    // The four pieces that meet here: the Main street's before and after, then the other street's.
    var before = vec2<u32>(0u);
    if (which.x > 0u) {
        before = way_piece(table, which.y * pairs + which.x - 1u);
    }
    var after = vec2<u32>(0u);
    if (which.x < pairs) {
        after = way_piece(table, which.y * pairs + which.x);
    }
    let left = way_piece(table, blocks * pairs + ((which.y + blocks - 1u) % blocks) * (pairs + 1u) + which.x);
    let right = way_piece(table, others);
    if (before.x + before.y + after.x + after.y + left.x + left.y + right.x + right.y == 0u) {
        return laid;
    }
    for (var n = 0u; n < u32(head.x); n = n + 1u) {
        // Which way it leads in each, 1: away from here.
        let away = vec4<f32>(-way_leads(way_code(before, n), 1.0), way_leads(way_code(after, n), 0.0), -way_leads(way_code(left, n), 1.0), way_leads(way_code(right, n), 0.0));
        let lane = vec2<f32>(way_lane(ways, n, select(1u, 0u, own)), way_lane(ways, n, 2u));
        // The arm it leaves by; the others bring it here.
        var on = 4u;
        if (away.x > 0.0) { on = 0u; }
        if (away.y > 0.0) { on = 1u; }
        if (away.z > 0.0) { on = 2u; }
        if (away.w > 0.0) { on = 3u; }
        if (on > 3u) {
            continue;
        }
        // The nearest of the ways through.
        var best = vec4<f32>(9.0, 0.0, 1.0, 0.0);
        for (var a = 0u; a < 4u; a = a + 1u) {
            let comes = select(select(away.x, away.y, a == 1u), select(away.z, away.w, a == 3u), a > 1u) < 0.0;
            if (comes && a != on) {
                let way = way_turn(at.y, at.x, size, lane, a, on);
                if (abs(way.x) < abs(best.x)) {
                    best = way;
                }
            }
        }
        // A pixel reaches further along the street than across it: this far to the line's side, and along the line.
        let turned = vec2<f32>(sqrt(1.0 - best.w * best.w), best.w);
        let px = vec2<f32>(length(turned * wide), length(turned.yx * wide));
        if (abs(best.x) < WAY_BOLD.z + px.x) {
            out = way_draw(ways, n, best.x, best.y, best.z, px, 9.0, 0.0, 0.0, part, out);
        }
    }
    return out;
}
