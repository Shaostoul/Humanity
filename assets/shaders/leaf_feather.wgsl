// THE FEATHER: a big leaf as a peacock's feather with gold (the operator's pick, 2026-12-26; big_leaves.wgsl puts this file before
// itself; docs/design/mothership-master-plan.md 1.34). Its barbs are film whose skin is as thin as light's own waves, so their color
// is made by the angle and not by paint, as a real peacock's is. Its wires are golden tapes 10 to 25 metres wide, its stones film
// folded into facets. The sums are the Orchestrator's (petals-peacock/q.js), carried over to metres on the leaf.
//
// `leaves.gold.w` is the setting: 0 Simplified (color, shaft, eyes, the number), 1 Detailed (and the wires with their drops, the
// scales at the foot, the rims), 2 Full (and each barb, the facets, the beads). A layer becomes its average before a pixel is as
// large as its parts, so nothing shimmers from afar.

struct Feather {
    color: vec3<f32>,
    // 0 film that light goes through, 1 polished gold; how smooth; how high it stands, metres.
    metal: f32,
    gloss: f32,
    high: f32,
    // Light of its own, and how much of the golden glow of the dark side runs here.
    own: vec3<f32>,
    line: f32,
    // Nothing goes through it: gold, stones' settings, the black round the number.
    shut: f32,
    // How a stone's facet leans.
    leans: vec2<f32>,
    // The digit itself.
    number: f32,
    // How much its eye's rings glow at night, and how far the number's own light reaches into the black.
    halo: f32,
    shine: f32,
};

const TAU_F: f32 = 6.2831853;

// 1 where `d` metres is under 0, 0 where it is over, with an edge one pixel wide.
fn within(d: f32, foot: f32) -> f32 {
    return clamp(0.5 - d / max(foot, 1.0e-4), 0.0, 1.0);
}

// How much of a layer whose parts are `size` metres large is still drawn.
fn still_seen(size: f32, foot: f32) -> f32 {
    return 1.0 - smoothstep(0.12, 0.45, foot / size);
}

fn rainbow(p: f32) -> vec3<f32> {
    return 0.5 + 0.5 * cos(TAU_F * (p - vec3<f32>(0.0, 0.33, 0.67)));
}

// A number that changes slowly from place to place, 0 to 1.
fn drift(p: vec2<f32>, own: i32) -> f32 {
    let i = vec2<i32>(floor(p));
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(any_of(i.x, i.y, own).x, any_of(i.x + 1, i.y, own).x, u.x), mix(any_of(i.x, i.y + 1, own).x, any_of(i.x + 1, i.y + 1, own).x, u.x), u.y);
}

// A number's strokes, 2 tall and 1 wide, one place after the other: figure `n` has those from `first[n]` to before `first[n + 1]`.
fn figure(p: vec2<f32>, n: u32) -> f32 {
    var first = array<u32, 11>(0u, 13u, 18u, 27u, 40u, 44u, 55u, 68u, 71u, 97u, 110u);
    var at = array<vec2<f32>, 110>(
        vec2<f32>(0.0, 0.95), vec2<f32>(0.225, 0.823), vec2<f32>(0.39, 0.475), vec2<f32>(0.45, 0.0), vec2<f32>(0.39, -0.475), vec2<f32>(0.225, -0.823), vec2<f32>(0.0, -0.95), vec2<f32>(-0.225, -0.823), vec2<f32>(-0.39, -0.475), vec2<f32>(-0.45, 0.0), vec2<f32>(-0.39, 0.475), vec2<f32>(-0.225, 0.823), vec2<f32>(0.0, 0.95),
        vec2<f32>(-0.28, 0.62), vec2<f32>(0.05, 0.95), vec2<f32>(0.05, -0.95), vec2<f32>(-0.3, -0.95), vec2<f32>(0.4, -0.95),
        vec2<f32>(-0.45, 0.5), vec2<f32>(-0.38, 0.78), vec2<f32>(-0.12, 0.95), vec2<f32>(0.15, 0.95), vec2<f32>(0.4, 0.78), vec2<f32>(0.44, 0.5), vec2<f32>(0.3, 0.2), vec2<f32>(-0.46, -0.95), vec2<f32>(0.48, -0.95),
        vec2<f32>(-0.42, 0.72), vec2<f32>(-0.2, 0.93), vec2<f32>(0.12, 0.95), vec2<f32>(0.38, 0.76), vec2<f32>(0.4, 0.42), vec2<f32>(0.2, 0.12), vec2<f32>(-0.08, 0.05), vec2<f32>(0.25, -0.02), vec2<f32>(0.46, -0.3), vec2<f32>(0.42, -0.7), vec2<f32>(0.15, -0.94), vec2<f32>(-0.18, -0.94), vec2<f32>(-0.45, -0.7),
        vec2<f32>(0.22, -0.95), vec2<f32>(0.22, 0.95), vec2<f32>(-0.5, -0.35), vec2<f32>(0.5, -0.35),
        vec2<f32>(0.4, 0.95), vec2<f32>(-0.35, 0.95), vec2<f32>(-0.42, 0.12), vec2<f32>(-0.1, 0.27), vec2<f32>(0.2, 0.24), vec2<f32>(0.44, -0.02), vec2<f32>(0.46, -0.45), vec2<f32>(0.28, -0.82), vec2<f32>(0.0, -0.95), vec2<f32>(-0.28, -0.9), vec2<f32>(-0.46, -0.68),
        vec2<f32>(0.36, 0.86), vec2<f32>(0.08, 0.96), vec2<f32>(-0.2, 0.82), vec2<f32>(-0.42, 0.35), vec2<f32>(-0.47, -0.3), vec2<f32>(-0.34, -0.76), vec2<f32>(0.0, -0.95), vec2<f32>(0.33, -0.78), vec2<f32>(0.46, -0.38), vec2<f32>(0.34, 0.0), vec2<f32>(0.02, 0.16), vec2<f32>(-0.3, 0.02), vec2<f32>(-0.46, -0.3),
        vec2<f32>(-0.44, 0.95), vec2<f32>(0.44, 0.95), vec2<f32>(-0.08, -0.95),
        vec2<f32>(0.0, 0.94), vec2<f32>(0.19, 0.877), vec2<f32>(0.329, 0.705), vec2<f32>(0.38, 0.47), vec2<f32>(0.329, 0.235), vec2<f32>(0.19, 0.063), vec2<f32>(0.0, 0.0), vec2<f32>(-0.19, 0.063), vec2<f32>(-0.329, 0.235), vec2<f32>(-0.38, 0.47), vec2<f32>(-0.329, 0.705), vec2<f32>(-0.19, 0.877), vec2<f32>(0.0, 0.94),
        vec2<f32>(0.0, 0.04), vec2<f32>(0.23, -0.027), vec2<f32>(0.398, -0.21), vec2<f32>(0.46, -0.46), vec2<f32>(0.398, -0.71), vec2<f32>(0.23, -0.893), vec2<f32>(0.0, -0.96), vec2<f32>(-0.23, -0.893), vec2<f32>(-0.398, -0.71), vec2<f32>(-0.46, -0.46), vec2<f32>(-0.398, -0.21), vec2<f32>(-0.23, -0.027), vec2<f32>(0.0, 0.04),
        vec2<f32>(-0.36, -0.86), vec2<f32>(-0.08, -0.96), vec2<f32>(0.2, -0.82), vec2<f32>(0.42, -0.35), vec2<f32>(0.47, 0.3), vec2<f32>(0.34, 0.76), vec2<f32>(0.0, 0.95), vec2<f32>(-0.33, 0.78), vec2<f32>(-0.46, 0.38), vec2<f32>(-0.34, 0.0), vec2<f32>(-0.02, -0.16), vec2<f32>(0.3, -0.02), vec2<f32>(0.46, 0.3));
    var d = 9.0;
    for (var i = first[n] + 1u; i < first[n + 1u]; i++) {
        // The foot of the 1 and the second ring of the 8 begin anew.
        if (i != 16u && i != 84u) {
            d = min(d, stroke(p, at[i - 1u], at[i]));
        }
    }
    return d;
}

// How far `p` (from its middle, upright, 1 = half its height) is from the edge of the leaf's number, under 0 inside its strokes.
fn number_edge(p: vec2<f32>, n: u32) -> f32 {
    if (n < 10u) {
        return figure(p, n) - 0.135;
    }
    let q = p * 1.16;
    return min(figure(q + vec2<f32>(0.62, 0.0), n / 10u), figure(q - vec2<f32>(0.62, 0.0), n % 10u)) / 1.16 - 0.125;
}

struct Stone {
    color: vec3<f32>,
    leans: vec2<f32>,
};

// A cut stone, 1 from its middle to its edge: a flat table, eight large facets round it and sixteen small ones, each sending back the
// light it catches from below. `seen`: how much of the facets a pixel can show.
fn stone(p: vec2<f32>, deep: vec3<f32>, fire: vec3<f32>, own: i32, seen: f32) -> Stone {
    let r = length(p);
    let an = atan2(p.y, p.x) / TAU_F + 1.0;
    let f8 = fract(an * 8.0) - 0.5;
    let oc = r * cos(f8 * PI * 0.25);
    let girdle = 0.74 + 0.10 * (1.0 - 4.0 * f8 * f8);
    var id = 300 + i32(floor(an * 16.0 + 0.5)) % 16;
    var edge = abs(r - girdle);
    if (oc < 0.46) {
        id = 100 + (i32(floor(an * 8.0 + 0.5)) % 8) * 3 + select(0, 1, r > 0.24);
        edge = min(abs(oc - 0.46), min(abs(r - 0.24) * 0.6, (0.5 - abs(fract(an * 8.0 + 0.5) - 0.5)) * r * 0.7 + 0.02));
    } else if (r < girdle) {
        id = 200 + i32(floor(an * 8.0)) % 8;
        edge = min(oc - 0.46, girdle - r);
    }
    let luck = any_of(id, own, 3);
    let b = pow(luck.x, 1.6);
    var color = mix(deep, fire, b) * (0.22 + 1.45 * b) + 0.55 * pow(luck.y, 6.0);
    color += select(vec3<f32>(0.0), 0.40 * rainbow(luck.y * 7.0), luck.z > 0.82);
    color += vec3<f32>(0.8, 0.9, 1.0) * smoothstep(0.035, 0.0, edge) * 0.13;
    let turned = f32(id) * 2.399;
    var s: Stone;
    s.color = mix(mix(deep, fire, 0.38) * 0.85, color, seen);
    s.leans = vec2<f32>(cos(turned), sin(turned)) * select(0.45, 0.08, oc < 0.46) * seen;
    return s;
}

// The two colors of a stone by its kind: sapphire, emerald, ruby, diamond, amethyst.
fn stone_kind(kind: i32) -> array<vec3<f32>, 2> {
    switch kind {
        case 1: { return array<vec3<f32>, 2>(vec3<f32>(0.0, 0.10, 0.04), vec3<f32>(0.10, 0.95, 0.40)); }
        case 2: { return array<vec3<f32>, 2>(vec3<f32>(0.20, 0.0, 0.02), vec3<f32>(1.0, 0.10, 0.18)); }
        case 3: { return array<vec3<f32>, 2>(vec3<f32>(0.30, 0.36, 0.45), vec3<f32>(1.0, 1.0, 1.0)); }
        case 4: { return array<vec3<f32>, 2>(vec3<f32>(0.10, 0.0, 0.25), vec3<f32>(0.62, 0.25, 1.0)); }
        default: { return array<vec3<f32>, 2>(vec3<f32>(0.004, 0.012, 0.22), vec3<f32>(0.10, 0.35, 1.0)); }
    }
}

// Polished gold over what is there: `share` of the pixel, standing `high` metres.
fn gild(f: ptr<function, Feather>, share: f32, gold: vec3<f32>, high: f32, line: f32) {
    (*f).color = mix((*f).color, gold, share);
    (*f).metal = mix((*f).metal, 1.0, share);
    (*f).gloss = mix((*f).gloss, 0.94, share);
    (*f).high = mix((*f).high, high, share);
    (*f).own *= 1.0 - share;
    (*f).leans *= 1.0 - share;
    (*f).shut = max((*f).shut, share);
    (*f).line = max((*f).line, line * share);
}

// `angle`: how far the light and the eye are from looking straight at it, 0 to 1. `right` and `up` turn metres across and along the
// leaf so that its number stands.
fn feather_of(s: Seen, film: Film, angle: f32, right: vec2<f32>, up: vec2<f32>) -> Feather {
    let c = leaves.crowns[s.which.x];
    let leaf = i32(s.which.y);
    let level = leaves.gold.w;
    let gold = leaves.gold.rgb;
    let foot = film.foot;
    let half = max(s.on.z, 0.01);
    let blade = c.out.z;
    let long = c.glows.w - blade;
    let own = s.on.x - blade;
    let y = own / long;
    let x = s.on.y / long;
    let ax = abs(x);
    let u = clamp(s.on.y / half, -1.0, 1.0);
    let au = abs(u);
    let side = select(0, 1, u > 0.0);
    // Metres along the barbs' own direction: they rise from the shaft to both sides like a feather's.
    let q = y - 0.62 * ax - 1.2 * x * x;
    let all_gold = c.feather[0].w;
    let gems = c.feather[1].w;
    var f: Feather;

    // THE BARBS: green at the shaft, blue, violet at the edge, and over it the color their skin has at this angle.
    let lay = drift(vec2<f32>(x * 12.0, y * 9.0), leaf) * 0.67 + drift(vec2<f32>(x * 24.4 + 17.1, y * 18.3 + 9.7), leaf) * 0.33;
    var color = mix(c.feather[0].rgb, c.feather[1].rgb, smoothstep(0.05, 0.75, au + 0.5 * lay - 0.2));
    color = mix(color, c.feather[2].rgb, smoothstep(0.62, 1.0, au));
    let wide = 0.0042;
    let barb = i32(floor(q / wide));
    let in_barb = fract(q / wide) - 0.5;
    let luck = any_of(barb, side, leaf + 17);
    let barbs = select(0.0, still_seen(wide * long, foot), level > 1.5);
    let skin = rainbow(0.10 * luck.x * barbs + 0.55 * lay + 0.30 * u + 0.12 * in_barb * barbs + leaves.parts.w * angle);
    color = mix(color, color * vec3<f32>(2.0, 1.6, 1.8) * skin, 0.5);
    let fine = barbs * still_seen(0.0021 * long, foot);
    let barbule = select(0.0, 1.0, fract(ax / 0.0021 + in_barb * 0.8 + luck.x) < 0.5);
    let shape = mix(1.04, 0.50 + 0.75 * (1.0 - abs(in_barb) * 1.6) + 0.18 * mix(0.5, barbule, fine), barbs);
    f.color = color * shape;
    f.metal = 0.35;
    f.gloss = 0.84;
    f.high = long * (0.0011 * (1.0 - 4.0 * in_barb * in_barb) + 0.00022 * barbule * fine) * barbs;
    if (all_gold > 0.0) {
        // Barbs of gold, a few of them redder or paler, and only their ends in color.
        let kind = mix(gold, select(select(gold, vec3<f32>(1.0, 0.80, 0.48), luck.y > 0.8), vec3<f32>(1.0, 0.50, 0.24), luck.y < 0.25), barbs);
        let ends = smoothstep(0.86, 1.0, au) * 0.75;
        let share = all_gold * (1.0 - ends);
        f.color = mix(f.color, kind * mix(0.80, 0.62 + 0.38 * (1.0 - abs(in_barb) * 1.5) + 0.10 * barbule * fine, barbs), share);
        f.metal = mix(f.metal, 1.0, share);
        f.shut = share;
    } else {
        // Every fifth barb has a hair of gold.
        gild(&f, select(0.0, 0.9, luck.x > 0.80) * within((abs(in_barb) - 0.16) * wide * long, foot) * barbs, gold, 0.0011 * long, 0.25);
    }

    // THE WIRES: every ninth pair of barbs a golden tape that ends in a drop, or a stone.
    if (level > 0.5 && y > 0.165) {
        let apart = 0.0378;
        let k = floor(q / apart + 0.5);
        let off = (q - k * apart) * 0.85 * long;
        let thick = 0.0017 * long * (1.0 - 0.45 * au);
        let seen = still_seen(apart * long, foot);
        let wire = mix(2.0 * thick / (apart * long), within(abs(off) - thick, foot), seen) * within((au - 0.915) * half, foot);
        gild(&f, wire, gold, long * 0.0016 * sqrt(max(0.0, 1.0 - off * off / (thick * thick))), 0.8);
        let drop = length(vec2<f32>((au - 0.915) * half, off)) / (0.0036 * long);
        if (drop < 1.3 && y < 0.93) {
            let share = within((drop - 1.0) * 0.0036 * long, foot) * seen;
            if (gems > 0.5) {
                let two = stone_kind(i32(c.feather[2].w));
                let g = stone(vec2<f32>((au - 0.915) * half, off) / (0.0036 * long), two[0], two[1], i32(k) + 50 + 7 * side, select(0.0, still_seen(0.0016 * long, foot), level > 1.5));
                f.color = mix(f.color, g.color, share);
                f.metal = mix(f.metal, 0.2, share);
                f.own += 0.35 * g.color * share;
                f.leans = mix(f.leans, g.leans, share);
            } else {
                gild(&f, share, gold, 0.0034 * long * sqrt(max(0.0, 1.0 - drop * drop)), 0.6);
            }
        }
    }

    // THE SCALES at the foot, with golden rims.
    let breast = within((y - 0.35 * ax - 0.175) * long, foot);
    if (breast > 0.0) {
        let size = vec2<f32>(0.0165, 0.0125);
        let seen = select(0.0, still_seen(size.y * long, foot), level > 0.5);
        var scale = mix(c.feather[1].rgb, vec3<f32>(0.0, 0.55, 0.55), 0.5);
        var rim = 0.22;
        var high = 0.0;
        if (seen > 0.0) {
            let row = i32(floor(y / size.y));
            for (var k = 2; k >= 0; k--) {
                let r = row - k;
                let shift = select(0.0, 0.5, (r & 1) == 1);
                let col = floor(x / size.x + shift);
                let l = vec2<f32>((x / size.x + shift - col - 0.5) * 2.0, (y - f32(r) * size.y) / (size.y * 1.75));
                if (l.y > 1.0 || l.y < 0.0) {
                    continue;
                }
                let broad = 1.02 * select(1.0, sqrt(max(0.0, 1.0 - pow((l.y - 0.55) / 0.45, 2.0))), l.y > 0.55);
                if (abs(l.x) <= broad) {
                    let edge = min((broad - abs(l.x)) * size.x * 0.5, (1.0 - l.y) * size.y * 1.75 * select(1.0, 9.0, l.y < 0.55));
                    let own_luck = any_of(i32(col), r, 11 + leaf);
                    rim = max(within((edge - 0.0013) * long, foot), select(0.0, 0.8, l.y < 0.75) * within((abs(l.x) * 0.008 - 0.0006) * long, foot));
                    scale = mix(c.feather[1].rgb, vec3<f32>(0.0, 0.55, 0.55), clamp(l.y * 0.9 + 0.3 * (own_luck.x - 0.5), 0.0, 1.0));
                    scale = mix(scale, gold * (0.55 + 0.35 * own_luck.x), all_gold);
                    high = 0.0016 * (1.0 - l.y) + 0.0007 * sqrt(max(0.0, 1.0 - l.x * l.x)) + 0.0007 * rim;
                    break;
                }
            }
        }
        f.color = mix(f.color, mix(scale, gold, rim), breast);
        f.metal = mix(f.metal, max(mix(0.45, 1.0, rim), all_gold), breast);
        f.high = mix(f.high, high * long * seen, breast);
        f.line = mix(f.line, 0.7 * rim, breast);
        f.shut = mix(f.shut, max(rim, all_gold), breast);
        f.own *= 1.0 - breast;
    }
    if (level > 0.5) {
        let border = abs(y - 0.35 * ax - 0.175) * long;
        gild(&f, within(border - 0.0020 * long, foot), gold, 0.0016 * long, 1.0);
    }

    // THE EYES. Of those round here the nearest.
    var eye = -1;
    var r = 9.0;
    var e = vec2<f32>(0.0);
    for (var k = 0; k < 6; k++) {
        let at = c.eyes[k];
        let v = vec2<f32>(s.on.y - at.x * sign(u), (s.on.x - at.y) * 0.84) / at.z;
        let d = length(v);
        if (at.z > 0.0 && d < r) {
            r = d;
            e = v;
            eye = k;
        }
    }
    let big = eye == 0;
    let round_m = c.eyes[max(eye, 0)].z;
    if (eye >= 0 && r < 1.12) {
        let an = atan2(e.y, e.x);
        let foot_r = foot / round_m;
        let rays_seen = select(0.0, 1.0 - smoothstep(0.02, 0.06, foot_r), level > 0.5);
        let wavy = r + select(0.0, 0.012 * sin(an * select(18.0, 48.0, big)), r > 0.55 && r < 0.93) * rays_seen;
        var rings = array<vec4<f32>, 8>(vec4<f32>(0.010, 0.008, 0.05, 0.0), vec4<f32>(0.012, 0.012, 0.12, 0.30), vec4<f32>(0.01, 0.10, 0.95, 0.44), vec4<f32>(0.0, 0.72, 0.80, 0.56),
            vec4<f32>(0.55, 0.20, 0.03, 0.66), vec4<f32>(1.0, 0.50, 0.06, 0.84), vec4<f32>(0.08, 0.62, 0.10, 0.90), vec4<f32>(0.55, 0.80, 0.05, 0.97));
        if (big) {
            rings[1].w = 0.60;
            rings[2].w = 0.64;
            rings[3].w = 0.70;
            rings[4].w = 0.76;
        }
        var ec = rings[7].rgb;
        for (var k = 0; k < 7; k++) {
            if (wavy >= rings[k].w && wavy < rings[k + 1].w) {
                ec = mix(rings[k].rgb, rings[k + 1].rgb, smoothstep(0.25, 1.0, (wavy - rings[k].w) / (rings[k + 1].w - rings[k].w)));
            }
        }
        // The colors of its rings go by the angle too, a little.
        ec *= mix(vec3<f32>(1.0), 0.55 + 0.9 * rainbow(0.45 + leaves.parts.w * angle + 0.2 * r), 0.35);
        let rays = 1.0 - 0.20 * rays_seen + 0.20 * rays_seen * sin(an * select(56.0, 160.0, big)) * smoothstep(0.45, 0.6, r);
        let inside = within((r - 0.99) * round_m, foot);
        f.color = mix(f.color, ec * rays, inside);
        f.metal = mix(f.metal, 0.30, inside);
        f.gloss = mix(f.gloss, 0.90, inside);
        f.high = mix(f.high, 0.0004 * long * rays, inside);
        f.shut *= 1.0 - inside;
        f.line *= 1.0 - inside;
        f.own = mix(f.own, vec3<f32>(0.0), inside);
        // The dark side: its rings shine.
        f.halo = inside * select(0.0, 1.0, r > select(0.44, 0.60, big));
        // Its golden rims.
        var rims = array<vec3<f32>, 3>(vec3<f32>(1.03, select(0.075, 0.026, big), select(0.0026, 0.0034, big)), vec3<f32>(select(0.50, 0.60, big), select(0.060, 0.016, big), 0.0024), vec3<f32>(0.885, select(0.0, 0.010, big), 0.0018));
        for (var k = 0; k < 3; k++) {
            let t = (r - rims[k].x) / max(rims[k].y, 1.0e-4);
            if (rims[k].y > 0.0) {
                gild(&f, within((abs(r - rims[k].x) - rims[k].y) * round_m, foot), gold, long * rims[k].z * sqrt(max(0.0, 1.0 - t * t)), 0.9);
            }
        }
        // Beads or stones round the large one.
        let beads = select(0.0, 1.0 - smoothstep(0.010, 0.030, foot_r), level > 1.5);
        if (big && beads > 0.0) {
            for (var k = 0; k < 2; k++) {
                let ring = select(vec3<f32>(0.955, 72.0, 0.036), select(vec3<f32>(0.945, 60.0, 0.046), vec3<f32>(0.745, 24.0, 0.088), k == 1), gems > 0.5);
                if (gems < 0.5 && k == 1) {
                    break;
                }
                let t = (an / TAU_F + 1.0) * ring.y;
                let id = i32(floor(t));
                let v = vec2<f32>((fract(t) - 0.5) / ring.y * TAU_F * ring.x, r - ring.x) / ring.z;
                let d = length(v);
                if (d < 1.2) {
                    gild(&f, within((d - select(1.0, 1.14, gems > 0.5)) * ring.z * round_m, foot) * beads, gold, 0.0032 * long * sqrt(max(0.0, 1.0 - d * d)), 0.6);
                    if (gems > 0.5) {
                        let kind = select(select(select(0, 2, id % 4 != 0), 1, id % 2 == 1), select(0, 3, id % 2 == 0), k == 0);
                        let two = stone_kind(kind);
                        let g = stone(v, two[0], two[1], id + 90 * k, beads);
                        let share = within((d - 1.0) * ring.z * round_m, foot) * beads;
                        f.color = mix(f.color, g.color, share);
                        f.metal = mix(f.metal, 0.15, share);
                        f.gloss = mix(f.gloss, 1.0, share);
                        f.own = mix(f.own, 0.30 * g.color, share);
                        f.leans = mix(f.leans, g.leans, share);
                        f.line *= 1.0 - share;
                    }
                }
            }
        }
        if (!big && gems > 0.5 && r < 0.5) {
            let two = stone_kind(i32(c.eyes[eye].w));
            let g = stone(e / 0.46, two[0], two[1], eye * 7 + side, select(0.35, 1.0 - smoothstep(0.03, 0.12, foot_r), level > 1.5));
            let share = within((r - 0.46) * round_m, foot);
            f.color = mix(f.color, g.color, share);
            f.metal = mix(f.metal, 0.15, share);
            f.gloss = mix(f.gloss, 1.0, share);
            f.own = mix(f.own, 0.30 * g.color, share);
            f.leans = mix(f.leans, g.leans, share);
            f.shut = mix(f.shut, 0.4, share);
        }
    }

    // THE SHAFT: a round golden rod with a twist of grooves. It goes under the large eye and the one at the tip.
    let rod = 0.0048 * (1.15 - y) * long;
    let t = abs(s.on.y) / rod;
    if (t < 1.5 && !(big && r < 1.06) && !(eye == 5 && r < 1.0)) {
        let twist = mix(0.5, 0.5 + 0.5 * sin((y + x * 1.6) * 900.0), still_seen(0.007 * long, foot));
        gild(&f, within(abs(s.on.y) - rod, foot), gold * (0.8 + 0.2 * twist), long * (0.0042 * sqrt(max(0.0, 1.0 - t * t)) + 0.0003 * twist), 0.9);
    }

    // THE NUMBER in the large eye: easily seen by day, glowing at night, in a black that thins out barb by barb.
    let tall = c.out.y * 0.5;
    let p = vec2<f32>(s.on.y - c.eyes[0].x, s.on.x - c.eyes[0].y) / tall;
    if (max(abs(p.x), abs(p.y)) < 2.6) {
        let off = number_edge(vec2<f32>(dot(p, right), dot(p, up)), u32(leaf) + 1u);
        let scale = foot / tall;
        let cloud = clamp(1.30 - max(off, 0.0) / leaves.parts.z, 0.0, 1.0);
        let grain = mix(0.5, any_of(i32(floor(q * 380.0)), i32(floor(x * 380.0)) + 900 * side, leaf + 5).x, still_seen(0.0026 * long, foot));
        let black = select(smoothstep(grain - 0.10, grain + 0.10, cloud * 1.04 - 0.02), 1.0, off < 0.22) * select(0.0, 1.0, off < 1.35 * leaves.parts.z);
        f.color = mix(f.color, vec3<f32>(0.006, 0.006, 0.010), black);
        f.metal = mix(f.metal, 0.0, black);
        f.gloss = mix(f.gloss, 0.45, black);
        f.own *= 1.0 - black;
        f.leans *= 1.0 - black;
        f.line *= 1.0 - black;
        f.halo *= 1.0 - black;
        f.high *= 1.0 - black;
        f.shut = max(f.shut, black);
        gild(&f, within(abs(off - 0.14) - 0.014, scale), gold, f.high, 0.9);
        f.number = within(off, scale);
        f.shine = 0.16 * exp(-max(off, 0.0) * 3.2) * (1.0 - f.number);
    }

    // ITS EDGE: gold, and a dark line inside it.
    let edge = half - abs(s.on.y);
    let dark = within(edge - 0.0056 * long, foot);
    f.color = mix(f.color, vec3<f32>(0.015, 0.015, 0.02), dark);
    f.metal *= 1.0 - dark;
    f.own *= 1.0 - dark;
    f.line *= 1.0 - dark;
    f.shut = max(f.shut, dark);
    gild(&f, within(edge - 0.0034 * long, foot), gold, 0.0012 * long, 1.0);
    return f;
}
