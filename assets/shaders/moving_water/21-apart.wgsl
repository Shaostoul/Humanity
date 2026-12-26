// HOW FALLING WATER COMES APART (2026-12-26, docs/design/water-effects.md, section 2). What goes over the top of a jet as a
// lump does not come down as a thousand threads. The air it falls through blows the lump out into a thin skin, a bag with
// its mouth down or a curtain; holes open in the skin and grow until only the strands between them are left; the strands
// gather into drops (Villermaux and Bossa, "Single-drop fragmentation determines size distribution of raindrops", 2009,
// follow one drop through these stages).
//
// Here each stage moves the lump's bits a little further, by their own numbers alone: nothing is simulated and nothing
// remembered, so a frame can be drawn on its own. A skin is a round patch, 1 from its middle to its rim. Its bits stand
// anywhere on it; a hole pushes those round its middle out to its edge; a drop draws in those round it.
//
// 20-fly.wgsl uses it. Nothing here reads anything but what it is given: src/renderer/moving_water/apart_tests.rs runs it.

// How many holes, and how many drops, lie side by side in half a skin's width.
const HOLES: f32 = 1.8;
const BEADS: f32 = 5.2;
// When the holes begin and are as wide as they get, and when the strands begin and are all drops: seconds after the lump
// began to spread, for the town square's jet.
const HOLES_FROM: f32 = 0.22;
const HOLES_TILL: f32 = 0.24;
const BEADS_FROM: f32 = 0.72;
const BEADS_TILL: f32 = 1.15;
// How wide half a lump is before it spreads, metres.
const LUMP_M: f32 = 0.03;

// 0 to 1, by chance, the same for the same number (Jarzynski and Olano, "Hash Functions for GPU Rendering", 2020: pcg).
fn chance(n: u32) -> f32 {
    let s = n * 747796405u + 2891336453u;
    let w = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u;
    return f32(((w >> 22u) ^ w) >> 8u) / 16777216.0;
}

// A lump's own number for its trait `which`.
fn of_lump(seed: u32, which: u32) -> f32 {
    return chance(seed * 31u + which * 977u);
}

fn of_cell(x: i32, y: i32, seed: u32) -> f32 {
    return chance((u32(x + 512) * 73856093u) ^ (u32(y + 512) * 19349663u) ^ (seed * 83492791u));
}

struct Cell {
    // The nearest of the points that lie about, `fine` of them side by side, and the next nearest
    mid: vec2<f32>,
    next: vec2<f32>,
    // The nearest one's own number
    own: f32,
}

fn cell_at(p: vec2<f32>, fine: f32, loose: f32, seed: u32) -> Cell {
    let gx = i32(floor(p.x * fine));
    let gy = i32(floor(p.y * fine));
    var out: Cell;
    var first = 1.0e9;
    var second = 1.0e9;
    for (var j = -1; j <= 1; j = j + 1) {
        for (var i = -1; i <= 1; i = i + 1) {
            let x = gx + i;
            let y = gy + j;
            let q = vec2<f32>(
                f32(x) + 0.5 + loose * (of_cell(x, y, seed) - 0.5),
                f32(y) + 0.5 + loose * (of_cell(x, y, seed + 7u) - 0.5),
            ) / fine;
            let d = distance(p, q);
            if (d < first) {
                second = first;
                out.next = out.mid;
                first = d;
                out.mid = q;
                out.own = of_cell(x, y, seed + 13u);
            } else if (d < second) {
                second = d;
                out.next = q;
            }
        }
    }
    return out;
}

// Where a spot of a skin is once its holes are `open` (0 to 1). Not all begin at once.
fn torn(p: vec2<f32>, seed: u32, open: f32) -> vec2<f32> {
    if (open <= 0.0) { return p; }
    let c = cell_at(p, HOLES, 0.9, seed);
    let mine = smoothstep(0.0, 1.0, (open - 0.35 * c.own) / 0.65);
    let out_of = p - c.mid;
    let d = length(out_of) + 1.0e-5;
    // Half way to the next hole, along the line between the two, is where the strand stays.
    let to = c.next - c.mid;
    let far = length(to) + 1.0e-5;
    let edge = min(0.5 * far / max(dot(out_of, to) / (d * far), 0.35), 0.42);
    let hole = edge * 0.93 * mine;
    return c.mid + out_of / d * select(d, hole + (edge - hole) * (d / edge), d < edge);
}

struct Skin {
    // From the lump's middle, metres
    at: vec3<f32>,
    // How far it is a drop already, 0 to 1
    bead: f32,
    // Half its width now, metres
    wide: f32,
}

// Where the bit at `spot` of lump `seed`'s skin is `t` seconds after the lump began to spread. `grows`: how fast half its
// width grows, metres a second.
fn skin_at(spot: vec2<f32>, t: f32, grows: f32, seed: u32) -> Skin {
    // One is quicker than another.
    let time = t * (0.75 + 0.5 * of_lump(seed, 4u));
    let open = smoothstep(HOLES_FROM, HOLES_TILL, time);
    let gathers = smoothstep(BEADS_FROM, BEADS_TILL, time);
    var s = torn(spot, seed, open);
    var out: Skin;
    var apart = vec3<f32>(0.0);
    if (gathers > 0.0) {
        // The drop it goes to is the one nearest to where the open hole leaves it: it never changes over to another.
        let c = cell_at(torn(spot, seed, 1.0), BEADS, 0.8, seed + 3u);
        out.bead = clamp(gathers * 1.4 - 0.4 * c.own, 0.0, 1.0);
        s = mix(s, torn(c.mid, seed, open) + (s - c.mid) * 0.07, out.bead);
        // Each drop goes its own way from there.
        let on = max(time - BEADS_FROM, 0.0) * gathers;
        let two = u32(c.own * 65536.0);
        apart = vec3<f32>(c.own - 0.5, 2.3 * (chance(two + 1u) - 0.5), chance(two + 2u) - 0.5) * (0.35 * on);
    }
    out.wide = LUMP_M + grows * (0.7 + 0.6 * of_lump(seed, 5u)) * time * max(1.0 - 0.25 * time, 0.4);
    // Longer one way than the other, blown out in the middle, and never smooth.
    let long = vec2<f32>(0.65 + 0.4 * of_lump(seed, 6u), 0.9 + 0.9 * of_lump(seed, 7u));
    let folds =
        0.16 * sin(s.x * 4.0 + 6.0 * of_lump(seed, 8u) + time * 5.0) + 0.12 * sin(s.y * 5.0 + 6.0 * of_lump(seed, 9u) - time * 4.0)
        + 0.1 * sin((s.x + s.y) * 7.0 + 6.0 * of_lump(seed, 12u));
    let blown = ((0.35 + 0.8 * of_lump(seed, 10u)) * (1.0 - dot(s, s)) + folds) * smoothstep(0.0, 0.35, time);
    let on_it = vec3<f32>(s * long, blown) * out.wide;
    // From a bag that lies level to a curtain that hangs, turned any way, and still turning.
    let tilt = 1.5 * of_lump(seed, 11u);
    let turn = 6.28319 * of_lump(seed, 13u) + time * 4.0 * (of_lump(seed, 14u) - 0.5);
    let ct = cos(tilt);
    let st = sin(tilt);
    let cu = cos(turn);
    let su = sin(turn);
    out.at = vec3<f32>(cu, 0.0, su) * on_it.x + vec3<f32>(-su * ct, st, cu * ct) * on_it.y + vec3<f32>(su * st, ct, -cu * st) * on_it.z + apart;
    // And the lump goes its own way a little.
    out.at = out.at + vec3<f32>(of_lump(seed, 2u) - 0.5, 0.0, of_lump(seed, 3u) - 0.5) * (0.36 * t);
    return out;
}
