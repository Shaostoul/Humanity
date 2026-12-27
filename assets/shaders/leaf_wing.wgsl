// THE WING: what a big leaf shows on top of its colored fields (big_leaves.wgsl puts this file before itself). A butterfly's wing made
// of circuits, in layers, each for a distance of its own (docs/design/mothership-master-plan.md 1.34):
//
//   from afar     each field runs from one of its crown's colors to the next, and the film's skin has a color that goes by
//                 the angle to the star and to the eye, as on a butterfly's wing, so that a sheen wanders over the flower
//   from 30 km    scales in three sizes, each leaning its own way a little, so that they glint one after another; some fields are
//                 six-sided cells instead; veins of gold that branch; at the edge the panels it steers with
//   from 3 km     the veins end in circuits with round pads, and light runs along them to the ship
//   from 300 m    rails with their lamps, sensors, mended places, and each square's number
//
// A layer fades into its average before a pixel is as large as its parts, so nothing shimmers. `leaves.wing[1].w` is the setting:
// 0 Simplified (what is seen from afar, and the number), 1 Detailed (and the scales, the veins and the panels), 2 Full (all of it).

struct Wing {
    // The film's color here, and what part of each color its skin throws back.
    glass: vec3<f32>,
    skin: vec3<f32>,
    // How it leans, and how much of the leaning is smaller than a pixel.
    lean: vec2<f32>,
    rough: f32,
    // How much of the pixel is gold, and how much light runs along it there.
    gold: f32,
    pulse: f32,
    // The number, the gold line round it, the black scales round both.
    number: f32,
    line: f32,
    cloud: f32,
    // A steering panel, and how milky it is now: 0 clear, 1 white.
    panel: f32,
    milky: f32,
    // Small things on it: how much they cover, their color, the light of a lamp.
    thing: f32,
    thing_color: vec3<f32>,
    lamp: f32,
};

// Lines `every` metres apart, `half` to each side: how much of the pixel they cover, and all of them together from afar.
fn wing_lines(x: f32, every: f32, half: f32, foot: f32) -> f32 {
    return mix(covers(from_mark(x, every), half, foot), 2.0 * half / every, smoothstep(0.3, 0.9, foot / every));
}

// How much of a layer whose parts are `size` large is still drawn.
fn wing_shown(size: f32, foot: f32) -> f32 {
    return 1.0 - smoothstep(0.10, 0.42, foot / size);
}

// ONE SCALE of a wing: they lie in rows like shingles, the lip of each over the root of the next two.
struct Scale {
    id: vec2<i32>,
    middle: vec2<f32>,
    // From its middle, 1 at its rim.
    at: vec2<f32>,
    // 0 at its root to 1 at its lip; metres from the lip that ends here or lies over it.
    along: f32,
    lip: f32,
    under: bool,
};

// `p`: metres across the leaf and along it. A scale is `wide` and 1.4 times as long.
fn wing_scale(p: vec2<f32>, wide: f32) -> Scale {
    let q = vec2<f32>(p.x, p.y / 1.4) / wide;
    let row = i32(floor(q.y * 2.0));
    var s: Scale;
    var shift = 0.5 * f32(row & 1);
    var col = i32(floor(q.x - shift + 0.5));
    var middle = vec2<f32>(f32(col) + shift, 0.5 * f32(row));
    var at = (q - middle) * 2.0;
    let off = length(at);
    s.lip = (1.0 - off) * 0.5 * wide;
    s.under = off > 1.0;
    s.id = vec2<i32>(col, row);
    if (s.under) {
        // Not under the lip of this row: a scale of the next one, near its root.
        shift = 0.5 * f32((row + 1) & 1);
        col = i32(floor(q.x - shift + 0.5));
        middle = vec2<f32>(f32(col) + shift, 0.5 * f32(row + 1));
        at = (q - middle) * 2.0;
        s.id = vec2<i32>(col, row + 1);
    }
    s.middle = middle * vec2<f32>(wide, 1.4 * wide);
    s.at = at;
    s.along = clamp(0.5 + 0.5 * at.y, 0.0, 1.0);
    return s;
}

// A six-sided cell `wide` metres across: how far from its edge, and which it is.
fn wing_cell(p: vec2<f32>, wide: f32) -> vec3<f32> {
    let r = vec2<f32>(1.0, 1.7320508);
    let q = p / wide;
    let ia = floor(q / r + 0.5);
    let ib = floor((q - 0.5 * r) / r + 0.5);
    let a = q - ia * r;
    let b = q - 0.5 * r - ib * r;
    let first = dot(a, a) < dot(b, b);
    let v = abs(select(b, a, first));
    let edge = 0.5 - max(v.x, 0.5 * v.x + 0.8660254 * v.y);
    let id = select(ib * 2.0 + 1.0, ia * 2.0, first);
    return vec3<f32>(edge * wide, id);
}

// What part of red, green and blue a skin `nm` thin throws back: the light from its face and from its back meet, and by the way they
// have gone one color is stronger and another gone. `slant`: the mean of the cosines to the star and to the eye.
fn wing_skin(nm: f32, slant: f32) -> vec3<f32> {
    let n = 1.56;
    let inside = sqrt(1.0 - (1.0 - slant * slant) / (n * n));
    let way = 2.0 * n * nm * inside;
    return 0.5 + 0.5 * cos(6.2831853 * way / vec3<f32>(612.0, 540.0, 456.0));
}

// How far a place is from the nearest stroke of the leaf's number, metres. `p` from its middle, upright.
fn number_off(p: vec2<f32>, n: u32, tall: f32) -> f32 {
    let q = p / tall;
    if (n < 10u) {
        return digit(q, n) * tall;
    }
    return min(digit(q + vec2<f32>(0.40, 0.0), n / 10u), digit(q - vec2<f32>(0.40, 0.0), n % 10u)) * tall;
}

// `upright`: how to turn metres across and along the leaf so that its number stands: right, then up.
fn wing_of(s: Seen, f: Film, slant: f32, right: vec2<f32>, up: vec2<f32>) -> Wing {
    let c = leaves.crowns[s.which.x];
    let leaf = i32(s.which.y);
    let level = leaves.wing[1].w;
    let own = s.on.x;
    let half = max(s.on.z, 0.01);
    let d = abs(s.on.y);
    let p = vec2<f32>(s.on.y, own);
    let foot = f.foot;
    let field = c.afar.w;
    let clock = leaves.wing[4];
    var w: Wing;
    w.thing_color = vec3<f32>(0.5);

    // FROM AFAR: the field's color runs to the next one, and is deeper toward its foot.
    let afar = smoothstep(0.35, 1.2, foot / leaves.parts.x);
    let up_field = f.into / field;
    let runs = mix(f.glass * mix(0.62, 1.30, up_field), f.other * mix(0.8, 1.2, up_field), 0.6 * up_field * up_field);
    w.glass = mix(runs, f.glass, afar);
    // The skin's thickness goes by the field and swells slowly along the leaf.
    let nm = leaves.wing[1].xy;
    var thick = 0.5 + 0.30 * sin(own / 1900.0 + f32(leaf) * 1.3) + 0.14 * sin(d / 310.0 + own / 700.0) + 0.18 * (f.luck.z - 0.5) * (1.0 - afar);

    // THE NUMBER stands in the middle of the leaf in a cloud of black scales. They thin out one by one.
    let tall = c.out.y;
    let from_middle = p - vec2<f32>(0.0, leaves.stripe_b.w * c.glows.w);
    let n = u32(leaf) + 1u;
    let reach = clock.w;
    let in_number = max(abs(from_middle.x), abs(from_middle.y)) < tall * (1.0 + reach);
    let thin = 0.085 * tall;
    if (in_number) {
        let off = number_off(vec2<f32>(dot(from_middle, right), dot(from_middle, up)), n, tall) - thin;
        w.number = covers(off + thin, thin, foot);
        w.line = covers(abs(off - 0.045 * tall), 0.009 * tall, foot) * (1.0 - w.number);
        w.cloud = 1.0 - smoothstep(0.12, reach, off / tall);
    }

    // THE SCALES, three sizes on each other. One of them is black when its own number is under the cloud's share at its middle.
    var bright = 1.0;
    if (level > 0.5) {
        let six = f.luck.z < 0.26;
        for (var k = 0; k < 3; k++) {
            let wide = leaves.wing[0][k];
            let shown = wing_shown(wide, foot);
            if (shown <= 0.0 || (k == 2 && level < 1.5)) {
                w.rough += leaves.wing[0].w * leaves.wing[0].w * 0.35;
                continue;
            }
            let sc = wing_scale(p, wide);
            let own_luck = any_of(sc.id.x + 4096 * k, sc.id.y, leaf + 911);
            if (in_number && k > 0) {
                let m = sc.middle - vec2<f32>(0.0, leaves.stripe_b.w * c.glows.w);
                let there = number_off(vec2<f32>(dot(m, right), dot(m, up)), n, tall) - thin;
                let share = 1.0 - smoothstep(0.12, reach, there / tall);
                let whole = select(0.0, 1.0, own_luck.x < share);
                w.cloud = mix(w.cloud, whole, shown * select(1.0, 0.35, k == 2));
            }
            // Darker under the lip over it, a bright rim, and each a little brighter or darker than the next.
            let shade = select(0.0, exp(sc.lip / (0.09 * wide)), sc.under);
            let rim = select(covers(sc.lip, 0.018 * wide, foot), 0.0, sc.under);
            let strong = select(1.0, 0.45, six) * shown * select(0.75, 1.0, k == i32(f.luck.x * 2.99));
            bright *= 1.0 + strong * (0.42 * (sc.along - 0.5) - 0.55 * shade + 0.45 * rim + 0.42 * (own_luck.y - 0.5));
            w.lean += ((own_luck.xy - 0.5) * 2.0 + 0.5 * sc.at) * leaves.wing[0].w * shown;
            w.rough += leaves.wing[0].w * leaves.wing[0].w * 0.35 * (1.0 - shown);
            thick += 0.16 * (own_luck.z - 0.5) * shown;
        }
        // One field in four is made of six-sided cells.
        let wide = leaves.wing[0].y * 1.3;
        let shown = wing_shown(wide, foot);
        if (six && shown > 0.0) {
            let cell = wing_cell(p, wide);
            let own_luck = any_of(i32(cell.y), i32(cell.z), leaf + 77);
            bright *= mix(1.0, (0.72 + 0.62 * own_luck.x) * (1.0 - 0.75 * covers(cell.x, 0.030 * wide, foot)) + 0.5 * covers(abs(cell.x - 0.12 * wide), 0.010 * wide, foot), shown);
            w.lean += (own_luck.yz - 0.5) * 2.0 * leaves.wing[0].w * shown;
        }
    }
    w.glass *= bright;
    w.skin = wing_skin(mix(nm.x, nm.y, clamp(thick, 0.0, 1.0)), slant) * leaves.wing[1].z;

    // THE GOLD: the lines between the fields have a core of it; from the rows branch veins, from those circuits.
    let core = max(covers(min(f.into, field - f.into) * 0.72, 4.5, foot), 0.0);
    w.gold = core;
    w.pulse = core * pow(0.5 + 0.5 * sin(6.2831853 * (d / 1500.0 + clock.x + f.luck_row)), 24.0);
    if (level > 0.5) {
        let every = leaves.wing[2].w;
        let slanted = (d + 0.30 * f.into) / every;
        let vein = i32(floor(slanted));
        let side = select(0, 512, s.on.y > 0.0);
        let own_luck = any_of(vein + side, f.row, leaf + 13);
        // It wanders a little on its way, as a leaf's does.
        let x = (slanted - f32(vein) - 0.5) * every - 0.10 * every * sin(f.into / 95.0 + 6.0 * own_luck.x);
        let tapers = clamp(1.0 - f.into / (field * (0.55 + 0.4 * own_luck.y)), 0.0, 1.0);
        let shown = wing_shown(every, foot);
        let branch = mix(0.03, covers(abs(x), 0.4 + 2.6 * tapers, foot), shown) * smoothstep(0.0, 0.05, tapers);
        w.pulse = max(w.pulse, branch * shown * pow(0.5 + 0.5 * sin(6.2831853 * (f.into / 700.0 + 2.0 * clock.x + own_luck.z)), 18.0));
        w.gold = max(w.gold, branch);
        // CIRCUITS: from the vein to both sides, straight, a bend of 45 degrees, straight, and a round pad.
        let apart = 0.25 * every;
        let fine = wing_shown(apart, foot) * smoothstep(0.0, 0.05, tapers);
        if (fine > 0.0) {
            let k = i32(floor(f.into / apart));
            let luck = any_of(k, vein + side, select(leaf, leaf + 64, x > 0.0));
            let q = vec2<f32>(abs(x), f.into - (f32(k) + 0.5) * apart);
            let long = every * (0.14 + 0.30 * luck.x);
            let bend = (luck.y - 0.5) * 0.7 * apart;
            let turn = 0.4 * long;
            let pad = vec2<f32>(long, bend);
            var off = min(stroke(q, vec2<f32>(0.0, 0.0), vec2<f32>(turn, 0.0)), stroke(q, vec2<f32>(turn + abs(bend), bend), pad));
            off = min(off, stroke(q, vec2<f32>(turn, 0.0), vec2<f32>(turn + abs(bend) + 0.01, bend)));
            let ring = length(q - pad);
            let trace = max(covers(off, 0.32, foot), max(covers(ring, 1.7, foot) * (1.0 - covers(ring, 0.7, foot)), covers(abs(ring - 2.7), 0.16, foot)));
            w.gold = max(w.gold, trace * fine);
            w.pulse = max(w.pulse, trace * fine * pow(0.5 + 0.5 * sin(6.2831853 * (q.x / 90.0 + 3.0 * clock.x + luck.z)), 10.0));
        }

        // THE PANELS IT STEERS WITH, along its edge: milky they take the light's whole push, clear they let it by (the sail of
        // IKAROS, 2010, turned itself so). They switch in slow waves that go round the flower.
        let from_rim = half - d - leaves.parts.z - 14.0;
        let panel = leaves.wing[3];
        if (from_rim > 0.0 && from_rim < panel.x && half > 4.0 * panel.x) {
            let along = own / panel.y;
            let own_panel = any_of(i32(floor(along)), side, leaf + 5);
            let gap = min(min(from_rim, panel.x - from_rim), (0.5 - abs(fract(along) - 0.5)) * panel.y);
            w.panel = mix(0.86, 1.0 - covers(gap, 2.2, foot), wing_shown(panel.y, foot));
            let wave = 0.5 + 0.5 * sin(6.2831853 * (own / panel.z - clock.y + f32(leaf) / 13.0) + (own_panel.x - 0.5) * 1.1 * wing_shown(panel.y, foot));
            w.milky = smoothstep(0.32, 0.68, wave);
        }
    }

    // FROM NEAR: rails for the machines that mend it, with lamps; sensors; mended places; a number in each square of strong tape.
    if (level > 1.5 && foot < 1.2) {
        let tape = leaves.film.y;
        let shown = 1.0 - smoothstep(0.5, 1.2, foot);
        let rail = from_mark(s.on.y - 6.5 * tape, 13.0 * tape);
        let tie = covers(from_mark(own, 2.4), 0.05, foot) * step(rail, 0.95);
        w.thing = max(covers(abs(rail - 0.8), 0.07, foot), 0.7 * tie) * shown;
        w.thing_color = vec3<f32>(0.62, 0.64, 0.68);
        let lamp = length(vec2<f32>(rail - 1.25, from_mark(own, 4.0 * tape)));
        w.lamp = (covers(lamp, 0.16, foot) + 0.10 * exp(-lamp * lamp / 0.9)) * shown;
        let square = vec2<i32>(floor(p / tape));
        let in_square = p - vec2<f32>(square) * tape;
        let luck = any_of(square.x, square.y, leaf + 301);
        let puck = length(vec2<f32>(from_mark(p.x, 4.0 * tape), from_mark(p.y, 4.0 * tape)));
        let sensor = max(covers(puck, 0.42, foot) * (1.0 - 0.7 * covers(abs(puck - 0.27), 0.03, foot)), 0.0);
        w.thing = max(w.thing, sensor * shown);
        if (luck.x < 0.035) {
            // Mended: a sheet of newer film, taped down all round, not quite straight.
            let v = in_square - vec2<f32>(6.0) + (luck.yz - 0.5) * 3.0;
            let turned = vec2<f32>(v.x * 0.995 + v.y * 0.1, v.y * 0.995 - v.x * 0.1);
            let edge = 2.1 - max(abs(turned.x), abs(turned.y) * 0.8);
            w.glass *= mix(1.0, 1.30, step(0.0, edge) * shown);
            w.thing = max(w.thing, covers(abs(edge), 0.09, foot) * shown * 0.9);
        }
        // Column and row, four figures half a metre tall, in the corner of the square.
        let v = (in_square - vec2<f32>(0.75, 0.75)) / 0.5;
        let place = i32(floor(v.x / 0.75));
        if (place >= 0 && place < 5 && place != 2 && abs(v.y) < 0.6 && foot < 0.10) {
            let told = u32(select(square.y, abs(square.x), place < 2));
            let ten = place == 0 || place == 3;
            let figure = select(told % 10u, (told / 10u) % 10u, ten);
            let ink = covers(digit(vec2<f32>(v.x - (f32(place) + 0.5) * 0.75, v.y), figure) * 0.5, 0.035, foot);
            w.thing = max(w.thing, ink);
            w.thing_color = mix(w.thing_color, vec3<f32>(0.92, 0.93, 0.95), ink);
        }
    }
    // Nothing of it goes over the number or the black scales round it.
    let plain = (1.0 - w.number) * (1.0 - w.cloud);
    w.gold *= mix(plain, 1.0, 0.25 * (1.0 - w.number));
    w.pulse *= plain;
    w.cloud *= (1.0 - w.number) * (1.0 - w.line);
    return w;
}
