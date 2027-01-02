// THE BARE PETAL: a big leaf that shows what it is made of (2026-12-27: "Let's stick to the least painted surface of the mothership
// exterior for now. I actually want to see how these natural materials look in-game now."; data/ship/outside_look.ron `natural.film`;
// big_leaves.wgsl puts this file before itself; the other look is leaf_wing.wgsl).
//
// CLEAR AMBER FILM. One sees through it: what stands behind is drawn before it, `fs_film_lets` multiplies that by what the film lets
// through, and `fs_film` adds the light the film sends itself. The farthest petal first, so where two overlap the amber is deeper.
// - The star BEHIND it: the film throws part of the light to all sides on its way through, so it glows, most of all round the star.
// - The star ON it: two smooth faces, a mirror of polished amber, broken by the folds of thin film that is pulled tight.
// On the inner part lie solar cells, brown and clear, in strips with hair lines of aluminum between.
//
// BLACK CARBON HOLDS IT: the keel, a rib every half kilometre, the hem, and tapes every 12 metres. The number is bare aluminum on carbon
// cloth, dark against a glowing petal and bright in the star's light. On the dark side lamps along the ribs light the film beside them.
//
// `leaves.wing[0].w` is the setting: 0 Simplified (film, cells, ribs, hem, number, the widest folds), 1 Detailed (and the finer folds, the
// ribs' round tubes and their clamps), 2 Full (and the creases in each pane, the cells' own lines and the weave of the cloth). What is too
// fine to see becomes a wider mirror, so nothing flickers.

struct Bare {
    // What one layer lets through, what it throws back, and the tint of its mirror.
    lets: vec3<f32>,
    back: vec3<f32>,
    mirror: vec3<f32>,
    // How much of the place is carbon, and how much bare metal: neither lets light through.
    carbon: f32,
    metal: f32,
    // How it leans across and along the leaf, and how much leaning is too fine to see here (the square of a slope).
    leans: vec2<f32>,
    fine: f32,
    // The dark side's lamps: along the ribs, the film they light, the number.
    line: f32,
    beside: f32,
    number: f32,
};

// Smooth hills, 0 to 1 high, one for each whole step, and how they slope each way.
fn hills(p: vec2<f32>, own: i32) -> vec3<f32> {
    let i = vec2<i32>(floor(p));
    let f = fract(p);
    let a = any_of(i.x, i.y, own).x;
    let b = any_of(i.x + 1, i.y, own).x;
    let c = any_of(i.x, i.y + 1, own).x;
    let k = a - b - c + any_of(i.x + 1, i.y + 1, own).x;
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let du = 30.0 * f * f * (f * (f - 2.0) + 1.0);
    return vec3<f32>(a + (b - a) * u.x + (c - a) * u.y + k * u.x * u.y, du * (vec2<f32>(b - a, c - a) + k * u.yx));
}

// THE FRAME a petal's film is held by: a rib every half kilometre, the hem, the keel, and the tapes.
struct Frame {
    // How far off the next rib's middle line is, and how much of that a pixel spans; which bay between two ribs this is, and where in it.
    off_rib: f32,
    foot_rib: f32,
    bay: f32,
    in_bay: f32,
    slant: f32,
    way: f32,
    // How much of the place is the black of ribs, hem and keel; and with the tapes, how much of it is carbon.
    held: f32,
    carbon: f32,
};

fn frame_of(s: Seen, f: Film) -> Frame {
    let half = max(s.on.z, 0.01);
    let d = abs(s.on.y);
    // THE RIBS run slanted from the keel toward the tip. `way`: how much faster `rise` grows than the distance from a rib does.
    let every = leaves.bare[2].w;
    let slant = 0.95 - 0.00032 * d;
    let way = sqrt(1.0 + slant * slant);
    let bay = floor(f.rise / every);
    let off_rib = (fract(f.rise / every + 0.5) - 0.5) * every / way;
    let foot_rib = f.foot_rise / way;
    // From afar a rib and the hem are drawn a little wider than they are, a pixel and a half, so that the petal keeps its drawing.
    let rib = covers(abs(off_rib), max(0.5 * leaves.bare[3].w, min(0.75 * foot_rib, 0.07 * every)), foot_rib);
    let hem = within(half - d - max(leaves.bare[4].w, min(1.5 * f.foot_across, 0.06 * half)), f.foot_across);
    // THE CARBON: over the ribs, along the hem, over the keel, and every 12 metres; and between two panes a narrow one.
    let held = 1.0 - (1.0 - rib) * (1.0 - hem) * (1.0 - f.band);
    return Frame(off_rib, foot_rib, bay, f.rise / every - bay, slant, way, held, 1.0 - (1.0 - held) * (1.0 - 0.9 * f.tape) * (1.0 - 0.8 * f.seam * f.near));
}

fn bare_of(s: Seen, f: Film, right: vec2<f32>, up: vec2<f32>) -> Bare {
    let c = leaves.crowns[s.which.x];
    let leaf = i32(s.which.y);
    let level = leaves.wing[0].w;
    let own = s.on.x;
    let half = max(s.on.z, 0.01);
    let d = abs(s.on.y);
    let side = select(-1.0, 1.0, s.on.y >= 0.0);
    var b: Bare;

    let frame = frame_of(s, f);
    let every = leaves.bare[2].w;
    let tape_m = leaves.bare[3].w;
    let slant = frame.slant;
    let way = frame.way;
    let bay = frame.bay;
    let in_bay = frame.in_bay;
    let off_rib = frame.off_rib;
    let foot_rib = frame.foot_rib;

    // THE CELLS, printed pane by pane as far as they go.
    let pane_m = leaves.film.x;
    let mid = (floor(vec2<f32>(f.rise, s.on.y) / pane_m) + 0.5) * pane_m;
    let mid_own = mid.x + 0.95 * abs(mid.y) - 0.00016 * mid.y * mid.y;
    let cells = within(mix(own, mid_own, f.near) - c.out.w, max(f.foot, 0.01));
    // A hair line every 15 mm across the strips and a clear line between two strips; from farther off only their share.
    let hair_share = 2.0 * leaves.bare[9].y / max(leaves.bare[9].x, 1.0e-4);
    let hair_seen = select(0.0, 1.0 - smoothstep(0.2, 0.7, f.foot / max(leaves.bare[9].x, 1.0e-4)), level > 1.5);
    let hair = cells * mix(hair_share, covers(from_mark(f.rise, leaves.bare[9].x), leaves.bare[9].y, f.foot_rise), hair_seen);
    let strip_m = leaves.film.z;
    let strip_seen = select(0.0, 1.0 - smoothstep(0.2, 0.7, f.foot_across / strip_m), level > 1.5);
    let clear_line = cells * strip_seen * covers(from_mark(s.on.y, strip_m), 0.0012, f.foot_across);

    // Film from different rolls is never quite alike.
    let roll = any_of(i32(bay), i32(floor(d / 240.0)) * 2 + i32(side > 0.0), leaf + 311).x;
    let deep = 0.88 + 0.24 * roll;
    let brown = cells * (1.0 - clear_line);
    b.lets = pow(mix(leaves.bare[0].rgb, leaves.bare[1].rgb, brown), vec3<f32>(deep));
    b.back = mix(leaves.bare[2].rgb, leaves.bare[3].rgb, brown);
    b.mirror = mix(leaves.bare[4].rgb, leaves.bare[5].rgb, brown);

    // THE FOLDS run from rib to rib, long and narrow, and the ribs hold them flat. Between two ribs light pushes the film out a little.
    let across_ribs = vec2<f32>(-slant * side, 1.0) / way;
    let along_ribs = vec2<f32>((1.05 - 0.5 * slant) * side, 0.5) / 1.12;
    let held = sqrt(max(4.0 * in_bay * (1.0 - in_bay), 0.0));
    let local = in_bay * every;
    let r = 1.05 * d + 0.5 * local;
    b.leans = across_ribs * leaves.bare[8].w * (1.0 - 2.0 * in_bay);
    b.fine = 0.0006;
    for (var k = 0u; k < 3u; k++) {
        let size = leaves.bare[7][k];
        let steep = leaves.bare[8][k];
        let seen = select(0.0, still_seen(size, f.foot), k == 0u || level > 0.5);
        b.fine += 0.7 * steep * steep * (1.0 - seen * seen);
        if (seen > 0.0) {
            let hill = hills(vec2<f32>(r / size, local / (size * leaves.bare[7].w)), leaf * 64 + i32(bay) * 3 + i32(k) + 20000 * i32(side > 0.0));
            b.leans += (along_ribs * hill.y + across_ribs * hill.z / leaves.bare[7].w) * steep * held * seen;
        }
    }
    // IN A PANE, between its four clips: it leans in its frame, and creases run from corner to corner.
    b.leans += f.bulge.yx;
    let crease = select(0.0, still_seen(0.9, f.foot), level > 1.5);
    if (crease > 0.0) {
        let q = f.in_pane * pane_m;
        let bend = 0.055 * cos(q.x * q.y * 2.6 + f.luck.x * TAU_F);
        let hill = hills(vec2<f32>((q.y + 0.6 * q.x) / 0.42, (q.x - 0.6 * q.y) / 2.4) + f.luck.yz * 90.0, leaf + 7);
        b.leans += (vec2<f32>(q.x, q.y) * bend + vec2<f32>(1.0, 0.6) * 0.10 * hill.y) * crease;
    }

    b.carbon = frame.carbon;
    b.metal = max(hair, f.clip * f.near);
    // A rib's round tube under its tape, with a clamp of aluminum every 2.4 metres.
    let tube_m = leaves.bare[5].w;
    let tube_seen = select(0.0, 1.0 - smoothstep(0.25, 0.7, foot_rib / tube_m), level > 0.5);
    let on_tube = within(abs(off_rib) - tube_m, foot_rib) * tube_seen;
    let q_tube = clamp(off_rib / tube_m, -0.95, 0.95);
    b.leans = mix(b.leans, vec2<f32>(0.0), b.carbon);
    b.leans += -across_ribs * on_tube * q_tube / sqrt(1.0 - 0.8 * q_tube * q_tube);
    b.metal = max(b.metal, on_tube * covers(from_mark(r, 2.4), 0.05, f.foot));
    // The cloth's weave.
    let weave = select(0.0, still_seen(0.10, f.foot), level > 1.5) * b.carbon * (1.0 - on_tube);
    if (weave > 0.0) {
        let w = floor(vec2<f32>(s.on.y, own) / 0.05);
        let over = select(-1.0, 1.0, (i32(w.x) + i32(w.y)) % 2 == 0);
        b.leans += vec2<f32>(max(over, 0.0), max(-over, 0.0)) * (fract(vec2<f32>(s.on.y, own) / 0.05) - 0.5) * 0.5 * weave;
    }

    // THE LAMPS of the dark side stand along the ribs, the hem and the keel.
    b.line = max(max(covers(abs(off_rib), 0.32 * tape_m, foot_rib), within(half - d - 0.7 * leaves.bare[4].w, f.foot_across)), 0.7 * f.band);
    b.beside = exp(-min(min(abs(off_rib), half - d), d) / 65.0);

    // THE NUMBER: bare aluminum on carbon cloth.
    let tall = c.out.y * 0.5;
    let p = vec2<f32>(s.on.y, own - c.colors[0].w) / tall;
    b.number = 0.0;
    if (dot(p, p) < 5.0) {
        let away = number_edge(vec2<f32>(dot(p, right), dot(p, up)), u32(leaf) + 1u);
        // From afar the cloth is two and a half pixels wide round it, so that it still stands out.
        let cloth = within(away - clamp(2.5 * f.foot / tall, 0.13, 0.30), f.foot / tall);
        b.number = within(away, f.foot / tall);
        b.carbon = max(b.carbon, cloth);
        b.metal = mix(b.metal, 0.0, cloth);
        b.metal = mix(b.metal, 1.0, b.number);
        b.leans *= 1.0 - 0.7 * cloth;
        b.line *= 1.0 - cloth;
        b.beside = max(b.beside * (1.0 - cloth), 0.8 * exp(-max(away - 0.13, 0.0) * 5.0) * (1.0 - cloth));
    }
    // The stem at its foot is bare metal.
    b.metal = max(b.metal, f.stem);
    return b;
}

// How much its two smooth faces send back, seen `straight` (1) or slantwise (0).
fn mirrors(straight: f32) -> f32 {
    let m = leaves.bare[0].w;
    return m + (1.0 - m) * pow(1.0 - clamp(straight, 0.0, 1.0), 5.0);
}

// What is left of light that went through the film itself, `straight` or slantwise, and folded through many layers.
fn through_film(b: Bare, f: Film, straight: f32) -> vec3<f32> {
    let longer = 1.0 + 0.55 * (1.0 / max(straight, 0.22) - 1.0);
    return pow(b.lets, vec3<f32>(longer * (0.4 + 0.6 * min(f.layers, 8.0))));
}

// What one sees of what is behind the leaf.
fn seen_through(b: Bare, f: Film, straight: f32) -> vec3<f32> {
    return through_film(b, f, straight) * (1.0 - mirrors(straight)) * (1.0 - 0.6 * leaves.bare[1].w) * (1.0 - b.carbon) * (1.0 - b.metal);
}

// What stands behind the leaf, times this (big_leaves.rs `Step::lets`).
@fragment
fn fs_film_lets(s: Seen) -> FragOut {
    let f = film_of(s);
    let to_eye = -normalize(s.at);
    let straight = dot(normalize(s.out), to_eye);
    let reads = as_one_reads(s, straight > 0.0);
    var o = drawn(vec3<f32>(0.0), s);
    o.color = vec4<f32>(seen_through(bare_of(s, f, reads[0], reads[1]), f, abs(straight)), 1.0);
    return o;
}

// Which way it moved and how far off it is, once all of them are drawn: the nearest one's.
@fragment
fn fs_film_mark(s: Seen) -> FragOut {
    return drawn(vec3<f32>(0.0), s);
}

// The light the leaf sends itself.
@fragment
fn fs_film(s: Seen) -> FragOut {
    let c = leaves.crowns[s.which.x];
    let own = s.on.x;
    let f = film_of(s);
    let to_eye = -normalize(s.at);
    let out = normalize(s.out);
    let bow_side = dot(out, to_eye) > 0.0;
    let flat_face = select(-out, out, bow_side);
    let star = camera.true_sun.xyz;
    let reads = as_one_reads(s, bow_side);
    let b = bare_of(s, f, reads[0], reads[1]);

    // Its skin where one looks. A fold that stands out on one side is a hollow on the other.
    let turned = sign(dot(dpdx(s.at), cross(dpdy(s.at), s.out)));
    let across = normalize(f.across * turned + flat_face * 1.0e-6);
    let along = normalize(f.along * turned + flat_face * 1.0e-6);
    var top = normalize(flat_face - (across * b.leans.x + along * b.leans.y) * select(-1.0, 1.0, bow_side));
    // Folded, it lies to and fro in lanes of a strong tape's width.
    let folded = 1.0 - 1.0 / f.layers;
    if (folded > 0.001) {
        let lean = select(-1.0, 1.0, fract(s.on.y / (2.0 * leaves.film.y)) < 0.5) * (1.0 - smoothstep(0.3, 1.0, f.foot_across / leaves.film.y));
        top = normalize(top * (1.0 - 0.8 * folded) + across * lean * folded);
    }

    let free = star_light(leaves.lets.z) / PI;
    let light = free * shade_on_leaf(s.at + camera.view_pos.xyz, out);
    let straight = dot(flat_face, star);
    let sunny = smoothstep(-0.02, 0.02, straight);
    let lit = max(dot(top, star), 0.0) * sunny;
    let halfway = normalize(star + to_eye);
    let toward = max(dot(top, halfway), 0.0);
    let looks = abs(dot(top, to_eye));

    // THE STAR ON IT: some goes to all sides in the film's own color, and its faces mirror the star, the wider the more folds are too fine to
    // see. A part of every mirror is creased.
    let narrow = 1.0 / (0.0011 + b.fine);
    let mirrored = mirrors(dot(halfway, to_eye)) * (0.6 * (narrow + 2.0) / 8.0 * pow(toward, narrow) + 1.35 * pow(toward, 24.0)) * sunny;
    var film = light * (b.back * (0.12 * sunny + lit) + b.mirror * mirrored);
    // The planet in it.
    let below = planet_in(reflect(-to_eye, top), 0.15 + min(6.0 * sqrt(b.fine), 0.6));
    film += free * b.mirror * below * mirrors(looks);

    // THE STAR BEHIND IT: what is thrown to the sides on the way through, most of it only a little.
    let ahead = max(dot(-to_eye, star), 0.0);
    let comes = max(-dot(top, star), 0.0) * (1.0 - sunny);
    let face = smoothstep(0.02, 0.4, looks);
    let thrown = comes * (0.55 + 1.6 * pow(ahead, 14.0) + 5.0 * pow(ahead, 190.0)) * (0.35 + 0.65 * face) * leaves.bare[1].w * 3.0;
    film += light * through_film(b, f, looks) * thrown;

    // CARBON is black with a dull shine; ALUMINUM shines wide, and has a little of the ship's own light on the side away from the star.
    let carbon = light * (leaves.bare[6].rgb * (0.4 * sunny + 2.2 * lit) + 0.045 * pow(toward, 34.0) * sunny) + free * 0.05 * below;
    let metal = leaves.bare[10].rgb * (light * (0.30 * lit + (2.4 * pow(toward, 42.0) + 0.30 * pow(toward, 6.0)) * sunny) + free * (0.9 * below + 0.03 * (1.0 - sunny)));
    var seen = mix(mix(film, carbon, b.carbon), metal, b.metal);

    // THE DARK SIDE: lamps along the ribs, the hem and the keel, in slow waves that run outward, and the film beside them in their light.
    let shines_here = select(leaves.parts.y, 1.0, bow_side);
    if (shines_here > 0.0) {
        let v = leaves.waves;
        let beat = pow(0.5 + 0.5 * sin(6.2831853 * (own / v.y - v.w / v.x) + f32(s.which.y) * 2.4), 1.6);
        let lives = v.z + (1.0 - v.z) * beat;
        let bright = shines_here * leaves.lets.w * smoothstep(leaves.film.w, leaves.film.w + 500.0, own) * (1.0 - f.stem);
        let plain = (1.0 - b.carbon) * (1.0 - b.metal);
        seen += bright * (c.glows.rgb * lives * (0.8 * b.line * (1.0 - b.number) + 0.30 * b.beside * plain * b.lets) + leaves.number.rgb * 1.3 * b.number);
    }
    return drawn(seen, s);
}
