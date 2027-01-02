// THE SHIP'S OUTSIDE IN BARE METAL (2026-12-27: "Let's stick to the least painted surface of the mothership exterior for now. I actually
// want to see how these natural materials look in-game now."; data/ship/outside_look.ron `natural.metal`; ship_outside.wgsl puts this file
// before itself, and its own `hull`, `still` and `bar` are the painted look).
//
// ROLLED STEEL, NEVER FLAT GRAY. What makes bare plate look like steel is all in its real parts:
// - Rolling leaves fine lines along a plate, so the star's reflection is narrow along them and wide across. A field of plates laid
//   crosswise beside one laid lengthwise is dark where the other is bright.
// - Plates of 12 by 2.5 metres, none quite like the next in tone and none quite flat, welded into blocks, and those into the hull.
// - Beside a weld the heat leaves straw yellow, purple and blue.
// Frames, pipes and lids are aluminum. Numbers are cut into the steel; at night a thin line of light runs along their cut.
//
// THE ARMOR IS HEAVY AND LOOKS IT (2026-12-27, asked of the first pictures: "These are steel plates, right? As to offer armor? Or are they solar
// sails too?"). So nothing on it runs like a leaf's veins: outside it is plates in courses, inside girders, brackets and rams.
//
// `ship.bare[1].w` is the setting: 0 Simplified (blocks, frames, pipes), 1 Detailed (and the plates, welds and their colors), 2 Full (and
// the rolling lines, the welds' ripples).

struct Metal {
    color: vec3<f32>,
    // How it leans along its first way and its second, and how rough it is each way.
    leans: vec2<f32>,
    rough: vec2<f32>,
    // A clear coat of glass over it, 0 to 1.
    coat: f32,
    glow: vec3<f32>,
    // How much of it is plain plate, which a painted look covers (ship_paint.wgsl); windows, pipes, numbers and lamps stay bare.
    plain: f32,
};

// How much of a layer whose parts are `size` metres large is still drawn.
fn still_drawn(size: f32, foot: f32) -> f32 {
    return 1.0 - smoothstep(0.12, 0.45, foot / size);
}

// Smooth hills, 0 to 1 high, one for each whole step.
fn hills_at(p: vec2<f32>, own: i32) -> f32 {
    let i = vec2<i32>(floor(p));
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(any_of(i.x, i.y, own).x, any_of(i.x + 1, i.y, own).x, u.x), mix(any_of(i.x, i.y + 1, own).x, any_of(i.x + 1, i.y + 1, own).x, u.x), u.y);
}

// What heat leaves on bare steel, from the seam (0) outward (1): gray, blue, purple, straw yellow, nothing.
fn heat_colors(q: f32) -> vec3<f32> {
    let near = mix(vec3<f32>(0.66, 0.72, 0.80), vec3<f32>(0.40, 0.54, 0.98), smoothstep(0.0, 0.22, q));
    let purple = mix(near, vec3<f32>(0.76, 0.46, 0.74), smoothstep(0.24, 0.46, q));
    let straw = mix(purple, vec3<f32>(1.04, 0.80, 0.46), smoothstep(0.46, 0.68, q));
    return mix(straw, vec3<f32>(1.0), smoothstep(0.70, 1.0, q));
}

// How far `x` is from the nearest mark, and to which side.
fn beside_mark(x: f32, every: f32) -> f32 {
    return (fract(x / every + 0.5) - 0.5) * every;
}

// A soft spot `wide` metres from its middle to where it fades, in pixels `foot` metres large: from farther off it is wider and fainter, and as
// much light in all. `rows_of`: the same for a row of them.
fn soft_spot(q: f32, wide: f32, foot: f32) -> f32 {
    let seen = sqrt(wide * wide + 0.1 * foot * foot);
    return wide / seen * exp(-0.5 * q * q / (seen * seen));
}
fn rows_of(q: f32, every: f32, wide: f32, foot: f32) -> f32 {
    return mix(soft_spot(beside_mark(q, every), wide, foot), 2.5066 * wide / every, smoothstep(0.25, 0.8, foot / every));
}

fn aluminum() -> Metal {
    return Metal(ship.bare[1].rgb, vec2<f32>(0.0), vec2<f32>(0.24, 0.30), 0.0, vec3<f32>(0.0), 0.0);
}

// Steel plate, `at` metres each way, a pixel `foot` metres each way. `crosswise`: rolled along the second way.
fn steel(at: vec2<f32>, foot_each: vec2<f32>, own: i32, crosswise: bool) -> Metal {
    let p = select(at, at.yx, crosswise);
    let foot = max(select(foot_each, foot_each.yx, crosswise), vec2<f32>(1.0e-4));
    let one = max(foot.x, foot.y);
    let level = ship.bare[1].w;
    let differs = ship.bare[2].w;
    let warps = ship.bare[3].z;
    let plate_m = ship.bare[4].xy;
    let block_m = ship.bare[4].zw;
    var color = ship.bare[0].rgb;
    var leans = vec2<f32>(0.0);

    let block = floor(p / block_m);
    let luck_b = any_of(i32(block.x), i32(block.y), own + 5);
    let blocks_seen = still_drawn(0.6 * block_m.y, one);
    color *= 1.0 + 0.8 * differs * (luck_b.x - 0.5) * blocks_seen;
    leans += (luck_b.yz - 0.5) * 0.5 * warps * blocks_seen;

    if (level > 0.5) {
        // The plates, each row half a plate along.
        let row = floor(p.y / plate_m.y);
        let along = p.x + select(0.0, 0.5 * plate_m.x, i32(row) % 2 != 0);
        let plate = vec2<f32>(floor(along / plate_m.x), row);
        let luck = any_of(i32(plate.x), i32(plate.y), own + 17);
        let seen = still_drawn(1.6 * plate_m.y, one);
        color *= 1.0 + differs * (luck.x - 0.5) * seen;
        // It is a little hollow, as every welded plate is, and lies a hair askew.
        let in_plate = vec2<f32>(along, p.y) / plate_m - plate - 0.5;
        leans += ((luck.yz - 0.5) + 2.0 * in_plate) * warps * seen;
        // The welds, first from plate to plate, then from block to block.
        let to_x = beside_mark(along, plate_m.x);
        let to_y = beside_mark(p.y, plate_m.y);
        let to_bx = beside_mark(p.x, block_m.x);
        let to_by = beside_mark(p.y, block_m.y);
        let plate_way = abs(to_x) < abs(to_y);
        let block_way = abs(to_bx) < abs(to_by);
        let e = select(to_y, to_x, plate_way);
        let e_b = select(to_by, to_bx, block_way);
        let foot_e = select(foot.y, foot.x, plate_way);
        let foot_b = select(foot.y, foot.x, block_way);
        let weld = ship.bare[5];
        color *= mix(vec3<f32>(1.0), heat_colors(clamp(abs(e) / weld.y, 0.0, 1.0)), covers(abs(e), weld.y, foot_e));
        color *= mix(vec3<f32>(1.0), heat_colors(clamp(abs(e_b) / weld.w, 0.0, 1.0)), covers(abs(e_b), weld.w, foot_b));
        let bead = covers(abs(e), weld.x, foot_e);
        let bead_b = covers(abs(e_b), weld.z, foot_b);
        color *= 1.0 - 0.25 * max(bead, bead_b);
        // A bead is half round, with a ripple for every second the welder took.
        let near_e = select(0.0, 1.0 - smoothstep(0.3, 1.0, foot_e / weld.x), level > 1.5) * bead;
        let near_b = select(0.0, 1.0 - smoothstep(0.3, 1.0, foot_b / weld.z), level > 1.5) * bead_b;
        let way_e = select(vec2<f32>(0.0, 1.0), vec2<f32>(1.0, 0.0), plate_way);
        let way_b = select(vec2<f32>(0.0, 1.0), vec2<f32>(1.0, 0.0), block_way);
        leans -= way_e * clamp(e / weld.x, -1.0, 1.0) * near_e + way_e.yx * 0.35 * near_e * sin(dot(p, way_e.yx) * TAU / 0.006);
        leans -= way_b * clamp(e_b / weld.z, -1.0, 1.0) * near_b + way_b.yx * 0.35 * near_b * sin(dot(p, way_b.yx) * TAU / 0.02);
    }
    if (level > 1.5) {
        // The rolling's own lines, wide faint ones and fine ones.
        color *= 1.0 + 0.16 * (hills_at(vec2<f32>(p.x / 14.0, p.y / 0.22), own + 29) - 0.5) * still_drawn(0.22, foot.y);
        let lines = still_drawn(0.010, foot.y);
        if (lines > 0.0) {
            leans.y += 0.16 * (hills_at(vec2<f32>(p.x / 0.7, p.y / 0.010), own + 31) - 0.5) * lines;
        }
    }
    var m = Metal(color, leans, ship.bare[3].xy, 0.0, vec3<f32>(0.0), 1.0);
    if (crosswise) {
        m.leans = m.leans.yx;
        m.rough = m.rough.yx;
    }
    return m;
}

fn blend(a: Metal, b: Metal, share: f32) -> Metal {
    return Metal(mix(a.color, b.color, share), mix(a.leans, b.leans, share), mix(a.rough, b.rough, share), mix(a.coat, b.coat, share), mix(a.glow, b.glow, share), mix(a.plain, b.plain, share));
}

// Round pipes of aluminum side by side: `q` metres from one's middle, growing against the way across it; `r` its radius; `first`: they lie
// along the second way.
fn pipe(q: f32, r: f32, foot: f32, first: bool) -> Metal {
    var m = aluminum();
    let lean = clamp(q / r, -0.95, 0.95);
    let slope = lean / sqrt(1.0 - 0.85 * lean * lean) * (1.0 - smoothstep(0.3, 1.2, foot / r));
    m.leans = select(vec2<f32>(0.0, slope), vec2<f32>(slope, 0.0), first);
    // Too far off to see its curve, it is as rough as it is round.
    let wide = mix(0.24, 0.7, smoothstep(0.3, 1.2, foot / r));
    m.rough = select(vec2<f32>(0.24, wide), vec2<f32>(wide, 0.24), first);
    return m;
}

// How far `p` is from the strokes of a number `tall` metres tall, less than 0 in them. `p` to the right and up from its middle.
fn number_gap(p: vec2<f32>, n: u32, tall: f32) -> f32 {
    let q = p / tall;
    if (abs(q.x) > 1.1 || abs(q.y) > 0.9) {
        return tall;
    }
    if (n < 10u) {
        return (digit(q, n) - 0.075) * tall;
    }
    return (min(digit(q + vec2<f32>(0.37, 0.0), n / 10u), digit(q - vec2<f32>(0.37, 0.0), n % 10u)) - 0.075) * tall;
}

// The number of an armor petal and the arrow over it that points to the open bow.
fn petal_mark(p: vec2<f32>, n: u32, tall: f32) -> f32 {
    let tip = p - vec2<f32>(0.0, 1.05 * tall);
    let arrow = min(stroke(tip, vec2<f32>(0.0), vec2<f32>(-0.32, -0.32) * tall), stroke(tip, vec2<f32>(0.0), vec2<f32>(0.32, -0.32) * tall));
    return min(number_gap(p, n, tall), arrow - 0.07 * tall);
}

// A drum's hull: steel under clear glass, which sends the ship's heat into space, in panels between frames with pipes in them. All its plates
// are rolled the way they are bent, round the drum. (With every second panel laid the other way whole squares flashed white beside dark ones,
// like a chessboard, 2026-12-27.)
fn hull_metal(s: Seen, span: vec4<f32>, dark: f32) -> Metal {
    let drum = s.which.y - 1u;
    let ends = ship.drums[drum];
    let length_m = ends.y - ends.x;
    let x = clamp(s.on.w - ends.x, 0.0, length_m);
    let round_m = TAU * ship.sizes.x;
    let arc = s.on.y * round_m;
    let foot = vec2<f32>(max(span.w, 1.0e-4), max(span.y * round_m, 1.0e-4));
    let glow = ship.lit.y * dark;
    let to_end = min(x, length_m - x);
    let edge = ship.sizes.y;
    if (to_end < edge) {
        // ITS TWO ENDS turn past what stands still, so they wear the slanted stripes: a safety mark, the hull's only paint.
        let pairs = max(round(round_m / ship.sizes.z), 1.0);
        let stripes = mix(ship.stripe_b.rgb, ship.stripe_a.rgb, striped(s.on.y * pairs + x / ship.sizes.z, (foot.x + foot.y) / ship.sizes.z));
        return Metal(stripes * 0.8, vec2<f32>(0.0), vec2<f32>(0.6), 0.6, stripes * glow * 0.7, 0.0);
    }
    let n_along = ship.paint.w;
    let n_round = ship.paint_too.w * max(ship.name.x, 1.0);
    let size = vec2<f32>((length_m - 2.0 * edge) / n_along, round_m / n_round);
    let q = vec2<f32>((x - edge) / size.x, arc / size.y);
    let cell = floor(q);
    let in_panel = (q - cell - 0.5) * size;
    let gap = 0.5 * ship.frame.w;
    let to_gap = 0.5 * size - abs(in_panel);
    let sides = sign(in_panel);
    let round_no = i32(cell.y);

    var m = steel(in_panel, foot, 1000 * i32(drum) + 40 * i32(cell.x) + round_no, true);
    m.coat = 1.0;
    // Headers of aluminum carry the heat across the panel, and lift it at its edge.
    let header = max(covers(from_mark(in_panel.x, 60.0), 0.35, foot.x), covers(from_mark(in_panel.y, 130.0), 1.2, foot.y));
    m = blend(m, aluminum(), header);
    let bevel = 2.0;
    let on_x = within_m(to_gap.x - gap - bevel, foot.x);
    let on_y = within_m(to_gap.y - gap - bevel, foot.y);
    m.leans -= vec2<f32>(sides.x * on_x, sides.y * on_y) * 0.55;

    // THE FRAMES between the panels: a trench of dark steel with pipes of aluminum in it.
    let in_x = within_m(to_gap.x - gap, foot.x);
    let in_y = within_m(to_gap.y - gap, foot.y);
    if (in_x + in_y > 0.0) {
        var trench = steel(vec2<f32>(x, arc), foot, 77, false);
        trench.color *= 0.35;
        trench.plain = 0.0;
        let lengthwise = in_y >= in_x;
        let at = select(to_gap.x * sides.x, to_gap.y * sides.y, lengthwise);
        let foot_at = select(foot.x, foot.y, lengthwise);
        let r = 1.15;
        let off = beside_mark(at, 3.1);
        let there = within_m(abs(off) - r, foot_at) * within_m(abs(at) - 1.4 * 3.1, foot_at);
        trench = blend(trench, pipe(off, r, foot_at, !lengthwise), there);
        m = blend(m, trench, max(in_x, in_y));
    }

    // A ROW OF WINDOWS beside a frame that runs round: the repair crews' walk lies behind it.
    let w = ship.bare[7];
    let along = arc + 0.5 * w.z;
    let to_window = vec2<f32>(abs(to_gap.x - gap - 6.0), abs(beside_mark(along, w.z)));
    let foot_w = vec2<f32>(foot.x, min(foot.y, w.z));
    let pane = covers(to_window.x, w.y, foot_w.x) * covers(to_window.y, w.x, foot_w.y);
    m = blend(m, aluminum(), covers(to_window.x, w.y + 0.22, foot_w.x) * covers(to_window.y, w.x + 0.22, foot_w.y));
    m = blend(m, Metal(vec3<f32>(0.02, 0.025, 0.03), vec2<f32>(0.0), vec2<f32>(0.15), 1.0, vec3<f32>(0.0), 0.0), pane);

    // BY NIGHT the steel is dark, and what shines is small: the work lamps in the frames, each with its pool of light on the pipes and the
    // plates beside it, and the windows. The lamps go in slow waves from the petals toward the bow. (55 m of soft light beside every frame
    // looked like a quilted cushion, 2026-12-27.)
    let lamp = ship.bare[6];
    let lives = wave(length_m - x, f32(drum) + 0.37 * f32(round_no % 5));
    let spots = vec2<f32>(
        soft_spot(to_gap.x, lamp.z, foot.x) * rows_of(arc, lamp.x, lamp.z, foot.y),
        soft_spot(to_gap.y, lamp.z, foot.y) * rows_of(x, lamp.x, lamp.z, foot.x));
    let bulbs = vec2<f32>(
        covers(to_gap.x, lamp.y, foot.x) * covers(from_mark(arc, lamp.x), lamp.y, min(foot.y, lamp.x)),
        covers(to_gap.y, lamp.y, foot.y) * covers(from_mark(x, lamp.x), lamp.y, min(foot.x, lamp.x)));
    // From very far their line gets no thinner than a tenth of a pixel, as the petals' lines do not.
    let far = max(vec2<f32>(1.0), 0.08 * foot);
    let lamps = 12.0 * max(bulbs.x * far.x, bulbs.y * far.y) + 0.8 * max(spots.x * far.x, spots.y * far.y) * m.color;
    // Four windows are one room: it is lit or not, and has its own white.
    let window = i32(floor(along / w.z));
    let room = any_of(window / 4, 7 * i32(cell.x) + i32(sides.x), 900 + i32(drum));
    let one_seen = still_drawn(4.0 * w.z, foot.y);
    let on = mix(lamp.w, select(0.0, 1.0, room.x < lamp.w), one_seen) * mix(1.0, 0.7 + 0.6 * any_of(window, 3, 901).x, one_seen);
    let white = mix(ship.bare[2].rgb, vec3<f32>(1.0, 0.92, 0.80), mix(0.5, room.y, one_seen));
    m.glow = (ship.bare[2].rgb * (lamps * lives + 0.01 * m.color) + white * 2.5 * on * pane * far.x) * glow;
    return m;
}

// 1 where `d` metres is under 0, 0 where it is over, with an edge one pixel wide.
fn within_m(d: f32, foot: f32) -> f32 {
    return clamp(0.5 - d / max(foot, 1.0e-4), 0.0, 1.0);
}

// What stands still, and the ends of the drums beside it.
fn still_metal(s: Seen, span: vec4<f32>, dark: f32) -> Metal {
    let kind = s.which.x;
    let own = s.on.x;
    let round_m = TAU * s.on.z;
    let arc = s.on.y * round_m;
    let foot = vec2<f32>(max(span.x, 1.0e-4), max(span.y * round_m, 1.0e-4));
    let glow = ship.lit.y * dark;
    let lights = ship.bare[2].rgb;
    let long = f32(s.which.z);
    // A frame every eighth of a block, about 29 metres.
    let bay = round_m / 512.0;
    let to_bay = beside_mark(arc, bay);
    if (kind == KIND_RING_SLOT) {
        // The magnets: bare copper, one after the other all round.
        let coil = striped(arc / 6.0, foot.y / 6.0);
        return Metal(mix(vec3<f32>(0.05), vec3<f32>(0.90, 0.46, 0.27), coil), vec2<f32>(0.0), vec2<f32>(0.25, 0.4), 0.0, vec3<f32>(1.0, 0.62, 0.30) * glow * 0.15 * coil, 0.0);
    }
    var m = steel(vec2<f32>(own, arc), foot, 300 + i32(kind), true);
    var lamps = 0.05 * m.color;
    if (kind == KIND_RING_RIM) {
        m = aluminum();
        lamps = 0.35 * m.color;
    } else if (kind == KIND_RING_SIDE) {
        // In each large field a round lid: the clamps and the pumps stand behind them.
        let q = vec2<f32>(own - 0.5 * long, (fract(arc / bay) - 0.5) * bay);
        let away = length(q);
        if (s.which.z > 24u && away < 8.0) {
            var lid = aluminum();
            lid.leans = q / max(away, 0.1) * within_m(abs(away - 5.4) - 0.6, max(foot.x, foot.y)) * 0.7;
            m = blend(m, lid, within_m(away - 6.0, max(foot.x, foot.y)));
            m.color *= 1.0 - 0.6 * covers(abs(away - 6.2), 0.2, max(foot.x, foot.y));
        }
        lamps = 0.05 * m.color + 0.6 * covers(abs(beside_mark(arc + 0.5 * bay, bay)), 1.2, foot.y);
    } else if (kind == KIND_DRUM_END) {
        m.color *= 0.7;
        lamps = vec3<f32>(0.25 * covers(abs(to_bay), 0.6, foot.y));
    } else {
        // Its broad face: a rounded edge on both sides, and lamps along them.
        let to_edge = min(own, long - own);
        m.leans.x += select(1.0, -1.0, own > 0.5 * long) * 0.5 * within_m(to_edge - 1.5, foot.x);
        lamps = m.color * (0.05 + 0.5 * exp(-to_edge / 14.0));
    }
    // The frames stand out of it, of steel as well.
    m.leans.y -= 0.6 * clamp(to_bay / 0.6, -1.0, 1.0) * covers(abs(to_bay), 0.6, foot.y);
    m.color *= 1.0 - 0.25 * covers(abs(abs(to_bay) - 0.7), 0.12, foot.y);
    m.glow = lights * lamps * glow;
    return m;
}

// The posts: legs of steel lattice, and polished axles, turned on a lathe in rings.
fn bar_metal(s: Seen, span: vec4<f32>, dark: f32) -> Metal {
    let own = s.on.x;
    let foot = max(span.x, 1.0e-4);
    let glow = ship.lit.y * dark;
    if (s.which.x == KIND_AXLE) {
        let ring = striped(own / 13.0, foot / 13.0);
        var axle = Metal(ship.bare[0].rgb * mix(0.85, 1.35, ring), vec2<f32>(0.0), mix(vec2<f32>(0.30), vec2<f32>(0.10, 0.20), ring), 0.0, vec3<f32>(0.0), 0.0);
        axle.glow = ship.bare[2].rgb * axle.color * glow * 0.3;
        return axle;
    }
    if (s.which.x == KIND_ROD) {
        // Chrome, so that the seal it slides through lasts.
        return Metal(vec3<f32>(0.80, 0.81, 0.83), vec2<f32>(0.0), vec2<f32>(0.10, 0.07), 0.0, vec3<f32>(0.0), 0.0);
    }
    if (s.which.x == KIND_HOUSING) {
        let round_m = TAU * s.on.w;
        let feet = vec2<f32>(foot, max(span.y * round_m, 1.0e-4));
        var tube = steel(vec2<f32>(own, s.on.y * round_m), feet, 640, true);
        tube.color *= 0.62;
        // Rings of aluminum round it, and one at each end.
        let to_end = min(own, s.on.z - own);
        tube = blend(tube, aluminum(), max(covers(abs(beside_mark(own + 11.0, 22.0)), 0.5, foot), within_m(to_end - 1.0, foot)));
        return tube;
    }
    if (s.which.x == KIND_BRACKET) {
        let feet = vec2<f32>(foot, max(span.y * s.on.w, 1.0e-4));
        var plate = steel(vec2<f32>(own, s.on.y * s.on.w), feet, 660, false);
        // Its edges ground round, and a lamp in its middle.
        let to_edge = (1.0 - abs(s.on.y)) * s.on.w;
        plate.leans.y += 0.6 * sign(s.on.y) * within_m(to_edge - 1.2, feet.y);
        let q = vec2<f32>(own - 0.55 * s.on.z, s.on.y * s.on.w);
        let bulb = covers(abs(q.x), 0.6, feet.x) * covers(abs(q.y), 0.6, feet.y);
        plate.glow = ship.bare[2].rgb * glow * (12.0 * bulb + 0.9 * soft_spot(q.x, 9.0, feet.x) * soft_spot(q.y, 9.0, feet.y) * plate.color);
        return plate;
    }
    let wide = 2.0 * s.on.w;
    let a = 0.5 + 0.5 * s.on.y;
    let foot_a = max(span.y * s.on.w, 1.0e-4);
    let t = own / wide;
    let rises = select(1.0 - fract(t), fract(t), i32(floor(t)) % 2 == 0);
    let tube = 0.09 * wide;
    let edges = max(covers(min(a, 1.0 - a) * wide, tube, foot_a), covers(from_mark(own, wide), 0.7 * tube, foot));
    let web = max(edges, covers(abs(a - rises) * wide * 0.7, 0.7 * tube, max(foot, foot_a)));
    var leg = Metal(ship.bare[0].rgb * mix(0.10, 1.1, web), vec2<f32>(0.0), vec2<f32>(0.3, 0.55), 0.0, vec3<f32>(0.0), 0.0);
    leg.glow = ship.bare[2].rgb * glow * 0.30 * web;
    return leg;
}

// Which way `a` and `b` grow on a face that looks along `n`.
fn ways_on(s: Seen, n: vec3<f32>, a: f32, b: f32) -> mat2x3<f32> {
    let px = dpdx(s.at);
    let py = dpdy(s.at);
    let to_x = cross(py, n);
    let to_y = cross(n, px);
    let turned = sign(dot(px, to_x));
    return mat2x3<f32>(normalize((dpdx(a) * to_x + dpdy(a) * to_y) * turned + n * 1.0e-9), normalize((dpdx(b) * to_x + dpdy(b) * to_y) * turned + n * 1.0e-9));
}

// The share of the star that comes past webs `deep` metres high which stand every `every` metres, to a place `x` metres from one. `slant`:
// how far that way a ray moves for each metre it rises. Too far off to see their shadows it is as much as all of them together let past.
fn past_webs(x: f32, every: f32, deep: f32, slant: f32, foot: f32) -> f32 {
    let reach = min(abs(slant) * deep, 1.0e5);
    let part = fract(x / every);
    let to_web = select(part, 1.0 - part, slant > 0.0) * every;
    let near = clamp((to_web - reach) / max(foot, 0.02 * reach + 0.05) + 0.5, 0.0, 1.0);
    return mix(near, 1.0 - min(reach / every, 1.0), smoothstep(0.2, 0.7, foot / every));
}

// And past all the girders on the inside of a petal of armor.
fn past_frames(own: f32, y: f32, half: f32, n: vec3<f32>, ways: mat2x3<f32>, foot: vec2<f32>) -> f32 {
    let star = camera.true_sun.xyz;
    let up = dot(star, n);
    if (up <= 0.0) {
        return 1.0;
    }
    let sizes = ship.bare[8];
    let slant = vec2<f32>(dot(star, ways[0]), dot(star, ways[1])) / max(up, 1.0e-3);
    let low = clamp(half / 160.0, 0.0, 1.0);
    let x = own - ship.bare[9].y;
    // The lattices let half of it through.
    let of_ribs = past_webs(x, sizes.x, sizes.z * low, slant.x, foot.x) * mix(1.0, past_webs(x, 3.0 * sizes.x, sizes.w * low, slant.x, foot.x), 0.5);
    let of_beams = past_webs(y, sizes.y, sizes.z * low, slant.y, foot.y);
    let to_edge = select(half + y, half - y, slant.y > 0.0) - 1.0;
    let reach = min(abs(slant.y) * 0.5 * sizes.w * clamp(half / 60.0, 0.0, 1.0), 1.0e5);
    let of_edge = clamp((to_edge - reach) / max(foot.y, 0.02 * reach + 0.05) + 0.5, 0.0, 1.0);
    return mix(1.0, of_ribs * of_beams, step(0.0, x)) * of_edge;
}

// A lamp every `every` metres along a line `q` metres away: the lamp itself, and its pool of light on what is there.
fn lamp_row(own: f32, every: f32, q: f32, foot: vec2<f32>, color: vec3<f32>) -> vec3<f32> {
    let lamp = ship.bare[6];
    let bulb = covers(abs(q), lamp.y, foot.y) * covers(from_mark(own, every), lamp.y, min(foot.x, every));
    let spot = soft_spot(q, lamp.z, foot.y) * rows_of(own, every, lamp.z, foot.x);
    return (vec3<f32>(12.0 * bulb) + 0.8 * spot * color) * max(1.0, 0.08 * foot.y);
}

// What stands on the inside of a petal of armor (ship_outside.wgsl `vs_frame`).
fn frame_metal(s: Seen, foot: vec2<f32>, glow: f32) -> Metal {
    let kind = s.which.x % FRAME_MAIN;
    let main = s.which.x >= FRAME_MAIN;
    let one = max(foot.x, foot.y);
    let deep = max(s.on.z, 0.01);
    let lights = ship.bare[2].rgb;
    var m = steel(s.on.xy, foot, 700 + i32(s.which.z), false);
    if (kind == FRAME_WEB) {
        var there = 1.0;
        m.color *= 0.75;
        if (main) {
            // A lattice: a bar above and below, and between them posts and slanted ones.
            let t = s.on.x / deep;
            let a = s.on.y / deep;
            let rises = select(1.0 - fract(t), fract(t), i32(floor(t)) % 2 == 0);
            let bars = covers(min(a, 1.0 - a) * deep, 1.7, foot.y);
            let posts = covers(from_mark(s.on.x, deep), 0.8, foot.x);
            let slopes = covers(abs(a - rises) * deep * 0.707, 0.8, one);
            there = 1.0 - (1.0 - bars) * (1.0 - posts) * (1.0 - slopes);
        } else {
            // A plate with round holes in it, each with a collar.
            let r = length(vec2<f32>(beside_mark(s.on.x, 1.7 * deep), s.on.y - 0.5 * deep)) - 0.27 * deep;
            there = 1.0 - within_m(r, one);
            m = blend(m, aluminum(), covers(abs(r - 0.15), 0.15, one));
        }
        if (there <= taa_hash_threshold(s.clip.xy)) {
            discard;
        }
        return m;
    }
    if (kind == FRAME_CUT) {
        // The plate's own edge, an inch thick, as the torch cut it and the wheel ground it: bright.
        return Metal(ship.bare[1].rgb, vec2<f32>(0.0), vec2<f32>(0.12, 0.30), 0.0, vec3<f32>(0.0), 0.0);
    }
    if (kind == FRAME_SIGN) {
        let r = length(s.on.xy);
        if (r > deep) {
            discard;
        }
        // The number stands along its petal, its top toward the foot, as a leaf's does (big_leaves.wgsl).
        let at = -s.on.xy;
        let tall = 1.12 * deep;
        let n = s.which.z + 1u;
        let gap = number_gap(at, n, tall);
        let wall = 0.03 * tall;
        let ink = within_m(gap, one);
        let on_wall = ink * within_m(-gap - wall, one);
        let e = 0.004 * tall;
        let down = vec2<f32>(number_gap(at + vec2<f32>(e, 0.0), n, tall) - gap, number_gap(at + vec2<f32>(0.0, e), n, tall) - gap) / e;
        m.color *= 1.0 - 0.80 * ink * (1.0 - on_wall);
        m.leans = mix(m.leans, down * -0.9, on_wall);
        m.rough = mix(m.rough, vec2<f32>(0.6), ink * (1.0 - on_wall));
        // A ground ring at its edge, and the bolts that hold it.
        m = blend(m, Metal(ship.bare[1].rgb, vec2<f32>(0.0), vec2<f32>(0.18, 0.18), 0.0, vec3<f32>(0.0), 0.0), within_m(deep - 3.0 - r, one));
        let turn = atan2(s.on.y, s.on.x) / TAU * 60.0;
        let bolt = length(vec2<f32>((fract(turn) - 0.5) * TAU * r / 60.0, r - deep + 7.0));
        m = blend(m, aluminum(), within_m(bolt - 1.0, one));
        m.color *= 1.0 - 0.6 * covers(abs(bolt - 1.15), 0.15, one);
        m.glow = lights * (0.9 * on_wall + 0.02 * m.color) * glow;
        return m;
    }
    if (kind == FRAME_FLANGE) {
        m.color *= 1.1;
        return m;
    }
    // The box along the edge: its web, and the lip with the lamps.
    if (kind == FRAME_LIP) {
        m.glow = lights * lamp_row(s.on.x, ship.bare[8].x, s.on.y, foot, m.color) * glow;
    }
    return m;
}

// A petal of armor: heavy steel plate, its rim ground bright, its number and arrow cut into its outer side.
fn petal_metal(s: Seen, outer: bool, length_m: f32, foot: vec2<f32>, glow: f32) -> Metal {
    let half = max(s.on.z, 0.01);
    let own = s.on.x;
    let d = abs(s.on.y);
    let one = max(foot.x, foot.y);
    let side = select(-1.0, 1.0, s.on.y > 0.0);
    var m = steel(vec2<f32>(own, s.on.y), foot, 500 + i32(s.which.z), false);
    if (outer) {
        // THE COURSES, each plate of armor 60 by 90 metres and every row half a plate along: between two of them an open joint, its edges
        // ground round.
        let course = floor(own / 60.0);
        let to_own = beside_mark(own, 60.0);
        let to_side = beside_mark(s.on.y + select(0.0, 45.0, i32(course) % 2 != 0), 90.0);
        let joint = max(covers(abs(to_own), 0.35, foot.x), covers(abs(to_side), 0.35, foot.y));
        m.color *= (1.0 - 0.85 * joint) * (1.0 + 0.10 * (any_of(i32(course), i32(floor(s.on.y / 90.0)), 800 + i32(s.which.z)).x - 0.5));
        m.leans -= vec2<f32>(sign(to_own) * within_m(abs(to_own) - 1.6, foot.x), sign(to_side) * within_m(abs(to_side) - 1.6, foot.y)) * 0.35 * (1.0 - joint) * (1.0 - smoothstep(0.5, 2.0, one));
    } else {
        // Darker close to what stands on it.
        let sizes = ship.bare[8];
        let to_rib = from_mark(own - ship.bare[9].y, sizes.x);
        let to_beam = from_mark(s.on.y, sizes.y);
        m.color *= 1.0 - 0.35 * exp(-min(select(1.0e3, to_rib, own > ship.bare[9].y - 1.0), to_beam) / (0.35 * sizes.z)) * still_drawn(sizes.z, one);
    }
    // Its rim is ground at a slant and polished.
    let rim = within_m(half - d - select(2.5, 6.0, outer), foot.y);
    let ground = Metal(ship.bare[1].rgb, vec2<f32>(0.0, -0.5 * side), vec2<f32>(0.12, 0.22), 0.0, vec3<f32>(0.0), 0.0);
    m = blend(m, ground, rim);

    let tall = ship.more.y;
    let at = vec2<f32>(select(s.on.y, -s.on.y, outer), own - ship.more.z * length_m);
    let n = s.which.z + 1u;
    // From the inside its number stands on a sign of its own, but at the simplest level, which draws none.
    let marked = outer || ship.bare[1].w < 0.5;
    let deep = select(tall, petal_mark(at, n, tall), marked);
    let wall = 0.022 * tall;
    var cut = 0.0;
    if (deep < 0.5 * tall) {
        let ink = within_m(deep, one);
        let e = 0.004 * tall;
        let down = vec2<f32>(petal_mark(at + vec2<f32>(e, 0.0), n, tall) - deep, petal_mark(at + vec2<f32>(0.0, e), n, tall) - deep) / e;
        let on_wall = ink * within_m(-deep - wall, one);
        cut = on_wall;
        m.leans = mix(m.leans, vec2<f32>(down.y, down.x * select(1.0, -1.0, outer)) * 0.9, on_wall);
        // Cut into bare steel its floor is dark; on a painted petal it is white, so that it reads on every color.
        m.color = mix(m.color, select(0.28 * m.color, ship.number.rgb, ship.bare[0].w > 1.5), ink * (1.0 - on_wall));
        m.plain *= 1.0 - ink;
        m.rough = mix(m.rough, vec2<f32>(0.6), ink * (1.0 - on_wall));
    }
    // BY NIGHT it is dark steel: a small lamp at every rib along its edges, and light in the walls of its number.
    m.glow = ship.bare[2].rgb * (lamp_row(own, ship.bare[8].x, half - d - 5.0, foot, m.color) + 0.9 * cut + 0.01 * m.color) * glow;
    return m;
}

// The planet beside the ship in a surface as rough as rolled steel: it fills a small part of what such a mirror gathers. It goes round the
// ship once a day (the camera's row).
fn planet_on(way: vec3<f32>) -> vec3<f32> {
    if (camera.planet_light[0].w <= 0.0) {
        return vec3<f32>(0.0);
    }
    let down = camera.planet_light[0].xyz;
    let day = clamp(0.5 + 0.5 * dot(-down, camera.true_sun.xyz), 0.0, 1.0);
    return vec3<f32>(0.055, 0.070, 0.095) * pow(max(dot(way, down), 0.0), 9.0) * day;
}

// What of a light a plate sends to the eye, its first and second way along the face: a little dull light, and the sheen drawn wide across its
// rolling lines. `way`: to the light, `falls`: how squarely it falls on the plate.
fn off_steel(m: Metal, top: vec3<f32>, first: vec3<f32>, second: vec3<f32>, to_eye: vec3<f32>, way: vec3<f32>, falls: f32) -> vec3<f32> {
    let halfway = normalize(way + to_eye);
    let up = max(dot(halfway, top), 1.0e-3);
    let off = vec2<f32>(dot(halfway, first) + m.leans.x * up, dot(halfway, second) + m.leans.y * up) / (m.rough * up);
    let sheen = exp(-dot(off, off)) / (4.0 * m.rough.x * m.rough.y) * min(sqrt(falls / max(dot(top, to_eye), 0.05)), 2.0);
    let tint = m.color + (vec3<f32>(1.0) - m.color) * pow(1.0 - max(dot(halfway, to_eye), 0.0), 5.0);
    return m.color * 0.30 * falls + tint * sheen;
}

// THE SOFT FLOODLIGHTS (`floods` in data/ship/outside_lamps.ron): a ring of lamps that stands still behind a drum and shines low along the steel
// toward the bow, while the drum turns through their pools. `at`: a place on the hull in the ship's plan; `drum`: its front end and its back end;
// `ring`, `left` and `wide`: the rows of `ship.floods`; `j`: 0 for the nearest lamp, -1 and 1 for those beside it. xyz: the way to the
// lamp; w: its light here, 1 at the brightest place of a pool.
fn flood_from(at: vec3<f32>, drum: vec2<f32>, ring: vec4<f32>, left: f32, wide: f32, j: f32) -> vec4<f32> {
    let here = atan2(at.z, at.y);
    let lamp = ring.z + (round((here - ring.z) / ring.w) + j) * ring.w;
    let along = clamp((drum.y - at.x) / (drum.y - drum.x), 0.0, 1.0);
    let off = (here - lamp) / (wide * (0.55 + 0.45 * along));
    let light = min(along / 0.05, 1.0) * mix(1.0, left, along) * exp2(-off * off);
    return vec4<f32>(normalize(vec3<f32>(ring.x, ring.y * cos(lamp), ring.y * sin(lamp)) - at), light);
}

struct Flood {
    way: vec3<f32>,
    // Across its way and over pi, as `star_light` is used.
    light: vec3<f32>,
};

// How many lamps to each side of the nearest light this place: -1 where none do. Simplified makes do with the nearest.
fn floods_reach(s: Seen) -> i32 {
    if (s.which.y == 0u || ship.floods[(s.which.y - 1u) * 3u].w == 0.0) {
        return -1;
    }
    return select(0, 1, ship.bare[1].w > 0.5);
}

fn flood(s: Seen, n: vec3<f32>, j: i32) -> Flood {
    let of_drum = s.which.y - 1u;
    let light = ship.floods[of_drum * 3u + 1u];
    let p = s.at + camera.view_pos.xyz - ship.now[0][3].xyz;
    let at = vec3<f32>(dot(p, ship.now[0][0].xyz), dot(p, ship.now[0][1].xyz), dot(p, ship.now[0][2].xyz));
    let from_lamp = flood_from(at, ship.drums[of_drum].xy, ship.floods[of_drum * 3u], light.w, ship.floods[of_drum * 3u + 2u].x, f32(j));
    let way = (ship.now[0] * vec4<f32>(from_lamp.xyz, 0.0)).xyz;
    return Flood(way, light.rgb * from_lamp.w / max(dot(n, way), 0.03) / PI);
}

// Bare metal in the star's light: a mirror drawn wide across its rolling lines, a little dull light, the petals and the planet in it, and
// over it the sharp glint of the glass. `a` and `b`: what says how far a place is along its first way and its second.
fn light_of_metal(m: Metal, s: Seen, n: vec3<f32>, shade: vec3<f32>, a: f32, b: f32) -> vec3<f32> {
    let px = dpdx(s.at);
    let py = dpdy(s.at);
    let ways = ways_on(s, n, a, b);
    let first = ways[0];
    let second = ways[1];
    let top = normalize(n - first * m.leans.x - second * m.leans.y);
    let to_eye = -normalize(s.at);
    let star = camera.true_sun.xyz;
    let light = star_light(ship.lit.x) / PI;
    let sunny = smoothstep(0.0, 0.02, dot(n, star));
    let falls = max(dot(top, star), 0.0) * sunny;
    let halfway = normalize(star + to_eye);
    let up = max(dot(halfway, top), 1.0e-3);
    let grazing = pow(1.0 - max(dot(halfway, to_eye), 0.0), 5.0);
    // The star is half a degree wide in it from close by; where a pixel holds many plates, each leaning its own way, it is spread over them.
    let narrow = mix(9000.0, 640.0, smoothstep(0.02, 0.4, max(length(px), length(py))));
    let glass = m.coat * (0.04 + 0.96 * grazing) * narrow / 16.0 * pow(up, narrow) * sunny;
    let aft = dot(s.at + camera.view_pos.xyz - ship.now[0][3].xyz, ship.now[0][0].xyz);
    let mirrored = reflect(-to_eye, top);
    let around = light_of_leaves(normalize(top + 0.9 * mirrored), aft) + planet_on(mirrored);
    var seen = light * ((off_steel(m, top, first, second, to_eye, star, falls) + vec3<f32>(glass)) * shade + m.color * around) + m.glow;
    let reach = floods_reach(s);
    for (var j = -reach; j <= reach; j += 1) {
        let lamp = flood(s, n, j);
        seen += lamp.light * off_steel(m, top, first, second, to_eye, lamp.way, max(dot(top, lamp.way), 0.0));
    }
    return seen;
}

// It, and where the ship is painted the paint on its plates: every weld and joint is seen through it, and every window, pipe and number
// stays as it is. `place`: where on the sheet this is; `dark`: how bright the glow of the dark side is here.
fn shown_metal(m: Metal, s: Seen, n: vec3<f32>, shade: vec3<f32>, a: f32, b: f32, place: PaintPlace, dark: f32) -> FragOut {
    let bare = light_of_metal(m, s, n, shade, a, b);
    let ways = ways_on(s, n, a, b);
    if (ship.bare[0].w < 1.5 || m.plain < 0.01) {
        return drawn(bare, s);
    }
    var coat = paint_at(place);
    coat.leans = coat.leans + vec2<f32>(m.leans.y, m.leans.x);
    coat.skin = coat.skin + vec2<f32>(m.leans.y, m.leans.x);
    // What darkens the steel, a joint or a weld, darkens the paint in it.
    coat.color = coat.color * clamp(dot(m.color, vec3<f32>(1.0)) / dot(ship.bare[0].rgb, vec3<f32>(1.0)), 0.25, 1.15);
    let to_eye = -normalize(s.at);
    let light = star_light(ship.lit.x) / PI;
    let mirrored = planet_on(reflect(-to_eye, n));
    let aft = dot(s.at + camera.view_pos.xyz - ship.now[0][3].xyz, ship.now[0][0].xyz);
    var seen = light * (paint_lit(coat, n, ways[1], ways[0], to_eye, camera.true_sun.xyz, mirrored) * shade + coat.color * light_of_leaves(n, aft));
    seen = seen + m.glow + (0.22 * coat.color + coat.glow) * dark;
    let reach = floods_reach(s);
    for (var j = -reach; j <= reach; j += 1) {
        let lamp = flood(s, n, j);
        seen += lamp.light * paint_lit(coat, n, ways[1], ways[0], to_eye, lamp.way, vec3<f32>(0.0));
    }
    return drawn(mix(bare, seen, m.plain), s);
}
