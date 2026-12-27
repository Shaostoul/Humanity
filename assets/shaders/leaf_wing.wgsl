// THE WING: a big leaf as a butterfly's wing of clear color and gold (the operator's pick, 2026-12-26; big_leaves.wgsl puts this file
// before itself; docs/design/mothership-master-plan.md 1.34). Panes fan out from the foot between golden wires, a dark margin runs along
// the edge with a row of lights in it, and the number stands in a round window. The sums are the Orchestrator's (petals-peacock/k2.js,
// style 11), carried over to metres on the leaf, so that every leaf is laid of pieces of the same size.
//
// WHAT IT IS MADE OF, as a jeweler lays enamel over engraved gold: at the bottom a thin ground with fine grooves that catch the star;
// over it clear color, deeper where the film curves thicker, so that light goes in, comes back and is colored by the way it went; and a
// smooth top with small sharp glints. Each pane's ground leans a little its own way, so some flash while others lie deep and dark. All
// of it is so thin that a star behind it shines through, as through the gilded visor of a space helmet.
//
// NEAR BY it is a butterfly's wing again: every pane is covered with overlapping scales a few metres long. Each leans its own way, so
// their color turns as one moves past, and each has ridges finer still. The gold is engraved and riveted.
//
// `leaves.wing[0].w` is the setting: 0 Simplified (panes, wires, window, number), 1 Detailed (and the grooves, the panes' curve, the
// scales and the rivets), 2 Full (and the finer grooves, the scales' ridges and the engraving of the gold). A layer becomes its average before a pixel is as large as its parts, so nothing shimmers from afar.

struct Wing {
    // Clear color, and how much of it lies over the ground: the color comes back as itself to the power of that.
    color: vec3<f32>,
    depth: f32,
    // Polished gold over it, 0 to 1; how high the place stands, metres; how much of the golden glow of the dark side runs here.
    gold: f32,
    high: f32,
    line: f32,
    // How the ground leans, across and along the leaf, its grooves with it; how much of the grooves is too fine to see.
    leans: vec2<f32>,
    rough: f32,
    // A light in the margin or round the window; the black behind the number; the number itself; its glow on what is round it.
    light: f32,
    black: f32,
    number: f32,
    shine: f32,
    // The number's window, whose glass gives no mirror light.
    still: f32,
    // The near layer: how the scales, the rivets and the engraving lean, across and along the leaf; how much of the scales is seen; how
    // much light their edges leave, 1 for all of it.
    fine: vec2<f32>,
    scale: f32,
    dim: f32,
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

// How far `p` is from an arc round `c`: its middle at the angle `mid`, and `half` to each side of it.
fn arc(p: vec2<f32>, c: vec2<f32>, r: f32, mid: f32, half: f32) -> f32 {
    let q = p - c;
    let turn = fract((atan2(q.y, q.x) - mid) / TAU_F + 0.5) - 0.5;
    let at = mid + clamp(turn * TAU_F, -half, half);
    return length(q - r * vec2<f32>(cos(at), sin(at)));
}

// How far `p` is from the middle of a figure's strokes: it is 1.9 tall and 0.95 wide, round its middle. Lines and true arcs, so it
// is round however near one stands.
fn figure(p: vec2<f32>, n: u32) -> f32 {
    switch (n) {
        case 0u: {
            return abs(stroke(p, vec2<f32>(0.0, 0.5), vec2<f32>(0.0, -0.5)) - 0.45);
        }
        case 1u: {
            return min(min(stroke(p, vec2<f32>(-0.28, 0.62), vec2<f32>(0.05, 0.95)), stroke(p, vec2<f32>(0.05, 0.95), vec2<f32>(0.05, -0.95))), stroke(p, vec2<f32>(-0.3, -0.95), vec2<f32>(0.4, -0.95)));
        }
        case 2u: {
            return min(arc(p, vec2<f32>(0.0, 0.5), 0.45, 1.178, 1.789), min(stroke(p, vec2<f32>(0.369, 0.242), vec2<f32>(-0.46, -0.95)), stroke(p, vec2<f32>(-0.46, -0.95), vec2<f32>(0.48, -0.95))));
        }
        case 3u: {
            return min(arc(p, vec2<f32>(-0.02, 0.5), 0.45, 0.611, 2.007), arc(p, vec2<f32>(-0.02, -0.45), 0.5, -0.524, 2.094));
        }
        case 4u: {
            return min(min(stroke(p, vec2<f32>(0.22, -0.95), vec2<f32>(0.22, 0.95)), stroke(p, vec2<f32>(0.22, 0.95), vec2<f32>(-0.5, -0.35))), stroke(p, vec2<f32>(-0.5, -0.35), vec2<f32>(0.5, -0.35)));
        }
        case 5u: {
            return min(arc(p, vec2<f32>(-0.04, -0.38), 0.57, -0.181, 2.437), min(stroke(p, vec2<f32>(0.4, 0.95), vec2<f32>(-0.35, 0.95)), stroke(p, vec2<f32>(-0.35, 0.95), vec2<f32>(-0.4, 0.06))));
        }
        case 7u: {
            return min(stroke(p, vec2<f32>(-0.44, 0.95), vec2<f32>(0.44, 0.95)), stroke(p, vec2<f32>(0.44, 0.95), vec2<f32>(-0.08, -0.95)));
        }
        case 8u: {
            return min(abs(length(p - vec2<f32>(0.0, 0.5)) - 0.44), abs(length(p - vec2<f32>(0.0, -0.445)) - 0.505));
        }
        default: {
            // The 9 is the 6 on its head.
            let q = select(p, -p, n == 9u);
            return min(abs(length(q - vec2<f32>(0.0, -0.46)) - 0.49), arc(q, vec2<f32>(0.91, -0.46), 1.4, 2.526, 0.615));
        }
    }
}

// How far `p` (from its middle, upright, 1 = half its height) is from the edge of the leaf's number, under 0 inside its strokes.
fn number_edge(p: vec2<f32>, n: u32) -> f32 {
    if (n < 10u) {
        return figure(p, n) - 0.135;
    }
    let q = p * 1.16;
    return min(figure(q + vec2<f32>(0.62, 0.0), n / 10u), figure(q - vec2<f32>(0.62, 0.0), n % 10u)) / 1.16 - 0.125;
}

// Polished gold over what is there: `share` of the pixel, standing `high` metres.
fn gild(w: ptr<function, Wing>, share: f32, high: f32, line: f32) {
    (*w).gold = mix((*w).gold, 1.0, share);
    (*w).high = mix((*w).high, high, share);
    (*w).line = max((*w).line * (1.0 - share), line * share);
    (*w).light *= 1.0 - share;
}

// `right` and `up` turn metres across and along the leaf so that its number stands.
fn wing_of(s: Seen, film: Film, right: vec2<f32>, up: vec2<f32>) -> Wing {
    let c = leaves.crowns[s.which.x];
    let leaf = i32(s.which.y);
    let level = leaves.wing[0].w;
    let panes = leaves.wing[1];
    let margin = leaves.wing[2];
    let ground = leaves.wing[3];
    let foot = film.foot;
    let half = max(s.on.z, 0.01);
    let long = c.glows.w - c.out.z;
    let own = s.on.x - c.out.z;
    let y = own / long;
    let ax = abs(s.on.y);
    let au = clamp(ax / half, 0.0, 1.0);
    let side = select(-1.0, 1.0, s.on.y > 0.0);
    // How much its half widens for each metre along it.
    let onward = vec2<f32>(dpdx(s.on.x), dpdy(s.on.x));
    let widens = dot(vec2<f32>(dpdx(s.on.z), dpdy(s.on.z)), onward) / max(dot(onward, onward), 1.0e-9);
    var w: Wing;

    // THE PANES fan out from a point behind the foot, and each ends in an arch.
    let from_there = vec2<f32>(ax, max(own, -0.05 * long) + panes.z * long);
    let way = length(from_there);
    let turn = atan2(from_there.x, from_there.y);
    let fan = panes.x / long;
    let ray = i32(floor(turn / fan));
    let in_ray = (fract(turn / fan) - 0.5) * 2.0;
    let arch = (way + 0.13 * panes.y * (1.0 - in_ray * in_ray)) / panes.y + f32(ray & 1) * 0.45;
    let row = i32(floor(arch));
    let in_row = (fract(arch) - 0.5) * 2.0;
    // The two sides are each other's mirror, as on a butterfly.
    let luck = any_of(ray, row, leaf + 3);
    let curve = (1.0 - in_ray * in_ray) * (1.0 - pow(abs(in_row), 4.0));
    let edge = min((1.0 - abs(in_ray)) * fan * way, (1.0 - abs(in_row)) * panes.y) * 0.5;
    let shade = clamp(au * 0.9 + c.colors[2].w * (y - 0.4) + 0.25 * (luck.x - 0.5) + 0.3 * (in_row * 0.5 + 0.5), 0.0, 1.0);
    w.color = mix(mix(c.colors[0].rgb, c.colors[1].rgb, clamp(shade * 2.0, 0.0, 1.0)), c.colors[2].rgb, clamp(shade * 2.0 - 1.0, 0.0, 1.0));
    let dark = smoothstep(margin.x, margin.x + 0.10, au + 0.10 * (1.0 - in_ray * in_ray) + 0.5 * smoothstep(0.80, 1.0, y));
    w.color = mix(w.color, vec3<f32>(0.012, 0.010, 0.05), dark * 0.97);
    let seen = still_seen(fan * way, foot);
    w.depth = ground.z + ground.w * mix(0.6, curve, seen);
    w.high = 0.36 * panes.w * curve * seen * min(level, 1.0);

    // THE GROOVES in the ground: along the pane, and waves across it. Slopes, not heights: what they do to the light is what one sees.
    let across = vec2<f32>(from_there.y * side, -from_there.x) / way;
    let along = vec2<f32>(from_there.x * side, from_there.y) / way;
    let grooves = select(0.0, still_seen(margin.w, foot), level > 0.5);
    let off = in_ray * fan * way * 0.5;
    w.leans = (luck.yz - 0.5) * ground.y;
    w.leans += grooves * ground.x * (across * sin(TAU_F * off / margin.w) + along * 0.23 * sin(TAU_F * way / (2.2 * margin.w)));
    w.rough = 1.0 - grooves;
    let finer = select(0.0, still_seen(margin.w / 9.0, foot), level > 1.5);
    if (finer > 0.0) {
        w.leans += finer * 0.35 * ground.x * across * sin(TAU_F * off * 9.0 / margin.w);
    }

    // THE SCALES, in rows that overlap toward the tip, each row half a scale beside the last. A place lies on the scale of its own row up
    // to that one's round end, and past it on the next, in the shade of the end.
    let near = leaves.wing[4];
    let scales = select(0.0, still_seen(near.x, foot), level > 0.5);
    w.dim = 0.98;
    if (scales > 0.0) {
        let q = vec2<f32>(off, 1.1 * way) / near.x;
        let first = floor(q.y);
        let aside = 0.5 * (first - 2.0 * floor(0.5 * first));
        let here = fract(q.x + aside) - 0.5;
        let past = q.y - first - 0.35 - 0.65 * sqrt(max(1.0 - 4.0 * here * here, 0.0));
        let next = past > 0.0;
        let shift = select(aside, 0.5 - aside, next);
        let x = fract(q.x + shift) - 0.5;
        let from_root = q.y - first - select(0.0, 1.0, next);
        let own_luck = any_of(i32(floor(q.x + shift)) + 64 * ray, i32(first) + select(0, 1, next), leaf + 211);
        let ridges = select(0.0, 0.30 * still_seen(near.y, foot), level > 1.5) * sin(TAU_F * x * near.x / near.y);
        w.fine = scales * (across * (0.5 * (own_luck.y - 0.5) + 0.7 * x + ridges) + along * (0.4 * (own_luck.z - 0.5) + 0.25 * (from_root - 0.3)));
        let lip = select(within((-past - 0.06) * near.x, foot), 0.0, next);
        let shaded = select(0.0, exp(-past / 0.12), next);
        w.dim = mix(0.98, (1.0 - 0.55 * shaded) * (1.0 + 0.5 * lip), scales);
        w.scale = scales;
    }

    // THE LIGHTS in the margin: small round windows of the leaf's brightest color, each with rays of its own.
    // As large on every leaf, so on a narrow one they stand farther in, clear of the dark line along the edge; and none half behind the
    // number's window.
    // All of a light goes by how wide the leaf is at its middle, or a part of it would be left out.
    let bead_at = (floor(own / margin.y) + 0.5) * margin.y;
    let bead_half = half + widens * (bead_at - own);
    let bead_in = max(0.115 * bead_half, margin.z + 3.6 * panes.w);
    let bead = vec2<f32>(ax - bead_half + bead_in, own - bead_at);
    let bead_r = length(bead) / margin.z;
    let clear_of_it = length(vec2<f32>(bead_half - bead_in, (bead_at + c.out.z - c.colors[0].w) * 0.86)) > 1.085 * c.colors[1].w + margin.z + panes.w;
    if (bead_r < 1.3 && bead_at > 0.07 * long && bead_at < 0.90 * long && bead_half > 2.4 * bead_in && clear_of_it) {
        let share = within((bead_r - 1.0) * margin.z, foot);
        let b = max(1.0 - bead_r * bead_r, 0.0);
        w.color = mix(w.color, c.colors[3].rgb, share);
        w.depth = mix(w.depth, 0.35 + 0.9 * b, share);
        w.high = mix(w.high, 0.4 * margin.z * b * min(level, 1.0), share);
        w.light = share;
        w.scale *= 1.0 - share;
        w.fine *= 1.0 - share;
        w.dim = mix(w.dim, 1.0, share);
        let rays = select(0.0, still_seen(margin.z * 0.3, foot), level > 0.5);
        let round = vec2<f32>(-bead.y, bead.x) / max(length(bead), 1.0);
        w.leans = mix(w.leans, round * vec2<f32>(side, 1.0) * ground.x * sin(18.0 * atan2(bead.x, bead.y)) * rays, share);
        w.rough = mix(w.rough, 1.0 - rays, share);
        gild(&w, within((abs(bead_r - 1.0) * margin.z - 0.45 * panes.w), foot), 0.5 * panes.w, 0.6);
    }

    // THE WIRES between the panes, and the shaft.
    let wire = within(edge - 0.5 * panes.w, foot);
    // From where the panes are only a few pixels, the wires' share of them.
    let far_share = clamp(2.0 * panes.w / (fan * way) + panes.w / panes.y, 0.0, 1.0);
    if (w.light < 0.5) {
        gild(&w, mix(0.5 * far_share, wire, seen), 0.35 * panes.w * max(0.0, 1.0 - pow(2.0 * edge / panes.w, 2.0)) * seen, 0.75);
    }
    let rod = 0.0044 * (1.15 - y) * long;
    gild(&w, within(ax - rod, foot), 0.6 * rod * max(0.0, 1.0 - ax * ax / (rod * rod)), 0.9);

    // THE NUMBER'S WINDOW: dark clear color over a sunburst, a ring of the brightest color, a golden rim.
    let round_m = c.colors[1].w;
    let v = vec2<f32>(s.on.y, (s.on.x - c.colors[0].w) * 0.86);
    let r = length(v) / round_m;
    if (r < 1.15) {
        let ring = smoothstep(0.895, 0.905, r);
        let inside = within((r - 1.0) * round_m, foot);
        let burst = select(0.0, 1.0 - smoothstep(0.004, 0.02, foot / round_m), level > 0.5);
        let round = vec2<f32>(-v.y, v.x) / max(length(v), 1.0);
        let lean = ground.x * (1.0 - smoothstep(0.0, 0.12, 0.12 - r)) * sin(mix(90.0, 70.0, ring) * atan2(v.y, v.x)) * burst;
        w.color = mix(w.color, mix(c.colors[2].rgb * 0.42, c.colors[3].rgb, ring), inside);
        w.depth = mix(w.depth, mix(1.35, 0.7, ring), inside);
        w.gold *= 1.0 - inside;
        w.line *= 1.0 - inside;
        w.light = mix(w.light, ring * 0.7, inside);
        w.high = mix(w.high, 0.0, inside);
        w.leans = mix(w.leans, round * lean, inside);
        w.rough = mix(w.rough, 1.0 - burst, inside);
        w.still = inside * (1.0 - ring);
        w.scale *= 1.0 - inside;
        w.fine *= 1.0 - inside;
        w.dim = mix(w.dim, 1.0, inside);
        gild(&w, within(abs(r - 0.90) * round_m - 0.4 * panes.w, foot), 0.6 * panes.w, 0.8);
        let t = (r - 1.035) / 0.05;
        gild(&w, within((abs(r - 1.035) - 0.05) * round_m, foot), 0.03 * round_m * max(0.0, 1.0 - t * t), 0.9);

        // THE NUMBER: high visibility by day, glowing at night, on black that is solid at its strokes and thins out into the window.
        let tall = c.out.y * 0.5;
        let p = vec2<f32>(s.on.y, s.on.x - c.colors[0].w) / tall;
        if (r < 0.9) {
            let away = number_edge(vec2<f32>(dot(p, right), dot(p, up)), u32(leaf) + 1u);
            w.black = max(within(away - 0.21, foot / tall), 0.85 * smoothstep(0.75, 0.21, away));
            gild(&w, within(abs(away - 0.17) - 0.016, foot / tall), 0.0, 0.9);
            w.number = within(away, foot / tall);
            w.shine = exp(-max(away, 0.0) * 3.2) * (1.0 - w.number);
        }
    }

    // ITS EDGE: gold, and a dark line inside it.
    let rim = half - ax;
    w.black = max(w.black, within(rim - 2.6 * panes.w, foot));
    let border = within(rim - 1.6 * panes.w, foot);
    w.black *= 1.0 - border;
    gild(&w, border, 0.6 * panes.w, 1.0);

    // THE GOLD NEAR BY: engraved in slanted lines that meet at the shaft, and riveted along the wires, the shaft and the rim.
    w.dim = mix(w.dim, 1.0, w.gold);
    let engraved = leaves.wing[5].x;
    let cut = select(0.0, 0.22 * still_seen(engraved, foot), level > 1.5);
    w.fine = mix(w.fine, vec2<f32>(-0.9 * side, 1.0) * cut * cos(TAU_F * (s.on.x - 0.9 * ax) / engraved), w.gold);
    let studs = select(0.0, still_seen(2.0 * near.w, foot), level > 0.5) * w.gold;
    if (studs > 0.0) {
        let beside = select(-1.0, 1.0, in_ray < 0.0);
        let on_wire = vec2<f32>((1.0 - abs(in_ray)) * fan * way * 0.5 - 0.3 * panes.w, (fract(way / near.z) - 0.5) * near.z);
        let on_line = (fract(own / near.z) - 0.5) * near.z;
        let on_rod = vec2<f32>(ax - 0.75 * rod, on_line);
        let on_rim = vec2<f32>(rim - 0.8 * panes.w, on_line);
        var stud = on_wire.x * beside * across + on_wire.y * along;
        if (length(on_rod) < length(stud)) {
            stud = vec2<f32>(on_rod.x * side, on_rod.y);
        }
        if (length(on_rim) < length(stud)) {
            stud = vec2<f32>(-on_rim.x * side, on_rim.y);
        }
        let r_stud = length(stud) / near.w;
        let on_it = within((r_stud - 1.0) * near.w, foot) * studs;
        w.fine = mix(w.fine, -0.9 * stud / near.w, on_it);
        w.dim *= 1.0 - 0.55 * studs * (1.0 - smoothstep(1.05, 1.45, r_stud)) * step(1.0, r_stud);
    }
    return w;
}
