// ── THE AURORA ── (2026-12-26, src/renderer/aurora.rs, docs/design/atmosphere-and-sky.md 2.7)
// Thin curtains that hang along the lines of the planet's magnetic field, in a ring round each pole: a sharp green lower edge near
// 100 km, violet under it in a storm, rays that reach up, red above 150 km. Where a line of sight crosses a curtain is found exactly,
// and its light is added once, the more the flatter the line meets it; so a curtain is as thin as it is, seen face on faint and along
// its folds bright, at a few dozen looks a pixel.
//
// Which curtain a place is on (`AuroraAt::sheet`, a whole number on one) comes from where its field line meets the lower edge: the ring's
// distance from the pole after the ground there was bent three times over, by hundreds, by ninety and by twenty-five km. As it is the
// same all along a field line, a curtain hangs straight however it is folded.
//
// A region of band 2 (data/environment/region_kinds.ron) says round which magnetic pole, and params.z and .w the bottom and the top of the
// light, shares of the air's height. How far the ring is from the pole, how strong, how folded, how rich: `aurora` in that file.
// Nothing here is sent over the network: it is the same for everybody by the clock.
//
// The method is our own. O. S. Lawlor's published one steps through a baked map of the curtains by a baked map of the distance to them; here
// both are worked out, so that they move and fold and take no memory.

/// How often a line of sight looks at most. It takes about half of them, and a few closer ones at each curtain.
const AURORA_LOOKS: i32 = 128;
/// How far from the middle of the ring its light may reach: so many curtains, and all three bends and the lean of its lines, km.
const AURORA_REACH_SHEETS: f32 = 3.0;
const AURORA_REACH_KM: f32 = 250.0;
/// The heights the light is worked out for, km: a body's own layer is stretched to them.
const AURORA_LOW_KM: f32 = 95.0;
const AURORA_TOP_KM: f32 = 325.0;
const AURORA_BODY_KM: f32 = 6371.0;
/// What one km of the whole ring sends when the curtains are finer than the pixels, beside what they send one by one (a test compares).
const AURORA_FAR: f32 = 0.0054;
/// How thick a curtain is, km, and at least so much of a pixel: it has no hard edge where it folds away from the eye.
const AURORA_THICK_KM: f32 = 0.35;
const AURORA_THICK_PX: f32 = 0.6;
/// The most that a curtain seen along itself is brighter than one seen face on.
const AURORA_MOST: f32 = 4.5;

struct AuroraLook {
    // How far the ring is from the pole's axis and how far apart its curtains are, km.
    ring: f32,
    apart: f32,
    // How long the ring is on a calm night, km: its rays and gaps are counted by that, so that they stay as the ring grows in a storm.
    about: f32,
    // The radius its layer begins at, km, and how many km of height each km of it counts as.
    low: f32,
    tall: f32,
    // 0 calm to 1 a great storm; how folded, 0 straight; how rayed, 0 smooth to 1.
    strong: f32,
    folds: f32,
    rays: f32,
    // How many times as high as real its curtains reach, how much pink and violet lies along their lower edge, and how much red on top.
    grown: f32,
    pink: f32,
    red: f32,
    // The seconds it moves by.
    time: f32,
    // Where the Sun is, in the ring's own directions (z along the pole).
    sun: vec3<f32>,
};
struct AuroraAt {
    sheet: f32,
    // Where its field line meets the lower edge, km from the pole's axis, before and after the bends.
    bent: vec2<f32>,
    straight: f32,
    high: f32,
};

// Two numbers, 0 to 1, of a place on a grid.
fn aurora_hash(c: vec2<i32>) -> vec2<f32> {
    var h = bitcast<u32>(c.x) * LATTICE_HASH_KX + bitcast<u32>(c.y) * LATTICE_HASH_KY;
    h = (h ^ (h >> 16u)) * LATTICE_HASH_M1;
    h = (h ^ (h >> 15u)) * LATTICE_HASH_M2;
    h = h ^ (h >> 16u);
    return vec2<f32>(f32(h & 65535u), f32(h >> 16u)) / 65535.0;
}
// Two slow numbers, -0.5 to 0.5, with no corners: a curtain bent by them has none.
fn aurora_two(p: vec2<f32>) -> vec2<f32> {
    let i = floor(p);
    let f = p - i;
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let c = vec2<i32>(i);
    let a = mix(aurora_hash(c), aurora_hash(c + vec2<i32>(1, 0)), u.x);
    let b = mix(aurora_hash(c + vec2<i32>(0, 1)), aurora_hash(c + vec2<i32>(1, 1)), u.x);
    return mix(a, b, u.y) - 0.5;
}
// One slow number, 0 to 1, `many` of them round the ring without a seam.
fn aurora_round(turn: f32, many: f32, shift: f32, seed: i32) -> f32 {
    let x = (turn + 0.5) * many + shift;
    let i = floor(x);
    let f = x - i;
    let n = i32(many);
    let a = ((i32(i) % n) + n) % n;
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    return mix(aurora_hash(vec2<i32>(a, seed)).x, aurora_hash(vec2<i32>((a + 1) % n, seed)).x, u);
}

fn aurora_at(p: vec3<f32>, l: AuroraLook) -> AuroraAt {
    let r = length(p);
    let high = AURORA_LOW_KM + (r - l.low) * l.tall;
    // Down its field line, which leans a fifth of its height away from the pole there.
    let flat_km = p.xy * (AURORA_BODY_KM / r);
    let out = max(length(flat_km), 1.0e-3);
    let straight = out - 0.2 * (high - 100.0);
    var q = flat_km * (straight / out);
    q = q + l.folds * vec2<f32>(150.0, 120.0) * aurora_two(q / 310.0 + vec2<f32>(l.time * 0.004, 3.0));
    q = q + l.folds * vec2<f32>(112.0, 96.0) * aurora_two(q / 90.0 + vec2<f32>(-l.time * 0.01, 11.0));
    q = q + l.folds * l.folds * vec2<f32>(34.0, 31.0) * aurora_two(q / 24.5 + vec2<f32>(l.time * 0.022, 1.0));
    return AuroraAt((length(q) - l.ring) / l.apart, q, straight, high);
}

// The light at a height on a curtain, so far round the ring; `px` how many km a pixel is there. Rays finer than that are their average.
fn aurora_glow(high: f32, turn: f32, sheet: i32, px: f32, l: AuroraLook) -> vec3<f32> {
    let fine = mix(0.5, aurora_round(turn, round(l.about / 2.6), l.time * 0.12, sheet * 7 + 1), clamp(2.2 - px / 1.1, 0.0, 1.0));
    let wide = mix(0.5, aurora_round(turn, round(l.about / 9.0), -l.time * 0.05, sheet * 7 + 2), clamp(2.2 - px / 3.5, 0.0, 1.0));
    let long = aurora_round(turn, round(l.about / 46.0), l.time * 0.01, sheet * 7 + 3);
    let ray = mix(1.0, 1.7 * pow(clamp(fine * 0.55 + wide * 0.75, 0.0, 1.4), 1.7), l.rays);
    let big = smoothstep(0.12, 0.8, long);
    // The stronger, the deeper it comes down and the higher its rays reach.
    let edge = 103.0 - 5.0 * l.strong + 6.0 * (long - 0.5);
    let reach = (9.0 + (15.0 + 26.0 * l.strong) * ray * (0.5 + big)) * l.grown;
    let green = smoothstep(edge - 3.0, edge + 4.0, high) * exp(-max(high - edge, 0.0) / reach) * (1.0 - smoothstep(160.0, 290.0, high));
    let red = smoothstep(145.0, 220.0, high) * exp(-max(high - 205.0, 0.0) / 38.0) * (1.0 - smoothstep(270.0, AURORA_TOP_KM, high)) * (0.04 + 0.26 * l.strong);
    // (A broader hem grows upward: what lies under the edge stays dark.)
    let hem = (high - edge + 1.0 - 7.2 * (l.grown - 1.0)) / (3.6 * l.grown);
    let violet = exp(-hem * hem) * l.strong * l.strong * 1.25 * l.pink;
    return (vec3<f32>(0.16, 1.0, 0.4) * green * (0.35 + ray) + vec3<f32>(1.0, 0.13, 0.22) * red * l.red * (0.5 + 0.6 * ray)
        + vec3<f32>(0.78, 0.25, 1.0) * violet * (0.4 + ray)) * (0.25 + 1.1 * big);
}
// The same of the whole ring, when its curtains are finer than the pixels.
fn aurora_glow_far(high: f32, l: AuroraLook) -> vec3<f32> {
    let green = smoothstep(98.0, 106.0, high) * exp(-max(high - 103.0, 0.0) / ((12.0 + 17.0 * l.strong) * l.grown)) * (1.0 - smoothstep(160.0, 290.0, high)) * 1.3;
    let red = smoothstep(145.0, 220.0, high) * exp(-max(high - 205.0, 0.0) / 38.0) * (1.0 - smoothstep(270.0, AURORA_TOP_KM, high)) * (0.04 + 0.26 * l.strong) * 0.6;
    let hem = (high - 101.0 - 8.0 * (l.grown - 1.0)) / (4.0 * l.grown);
    let violet = exp(-hem * hem) * l.strong * l.strong * l.pink;
    return vec3<f32>(0.16, 1.0, 0.4) * green + vec3<f32>(1.0, 0.13, 0.22) * red * l.red + vec3<f32>(0.78, 0.25, 1.0) * violet;
}

// Only where the ground under it is dark, with a soft edge along the terminator.
fn aurora_night(p: vec3<f32>, l: AuroraLook) -> f32 {
    return 1.0 - smoothstep(-0.10, 0.12, dot(normalize(p), l.sun));
}
// How much of the ring's light a line shows from afar: less along the curtains, straight down, as each adds no more than its cap there.
fn aurora_across(p: vec3<f32>, d: vec3<f32>) -> f32 {
    let x = 2.87 * length(cross(normalize(p), d));
    return x / sqrt(1.0 + x * x);
}

// How much of a curtain a line passes through round the place where it bends back from it: `m` how far beyond it the line gets there (under
// nought: it only comes near), `bow` how sharply it bends, both in sheets. Far beyond, it is what two plain crossings show.
fn aurora_fold(m: f32, bow: f32, px: f32, l: AuroraLook) -> f32 {
    let thick = max(AURORA_THICK_KM, AURORA_THICK_PX * px) / l.apart;
    let x = m / thick;
    if (x > 3.0) {
        return min(1.0 / max(l.apart * sqrt(bow * m), 1.0e-6), AURORA_MOST);
    }
    // A bell's worth of 1 / sqrt(x), within a tenth.
    let e = x - 0.8;
    let share = select(1.02 / sqrt(1.0 + 0.85 * max(e, 0.0)), 1.02 * exp(-0.32 * e * e), e < 0.0);
    return min(share / (l.apart * sqrt(bow * thick)), AURORA_MOST);
}
// How the curtains lie along a line round one place: how fast it leaves them, and how that changes, sheets a km.
fn aurora_lies(o: vec3<f32>, d: vec3<f32>, t: f32, px: f32, here: f32, l: AuroraLook) -> vec2<f32> {
    let h = max(1.0, 0.5 * px);
    let ahead = aurora_at(o + d * (t + h), l).sheet;
    let back = aurora_at(o + d * (t - h), l).sheet;
    return vec2<f32>(ahead - back, (ahead + back - 2.0 * here) / h) / (2.0 * h);
}
// What curtain number `sheet` sends from a place on it, seen so much along itself.
fn aurora_lit(p: vec3<f32>, here: AuroraAt, sheet: f32, much: f32, px: f32, l: AuroraLook) -> vec3<f32> {
    let turn = atan2(here.bent.y, here.bent.x) / 6.2831853;
    // The outer curtains come with a storm, and none goes all the way round.
    let shown = (1.0 - smoothstep(0.5, 1.3 + 1.6 * l.strong, abs(sheet)))
        * (0.35 + 0.9 * smoothstep(0.25, 0.8, aurora_round(turn, round(l.about / 420.0), l.time * 0.002, i32(sheet) * 7 + 4)));
    return aurora_glow(here.high, turn, i32(sheet), px, l) * (shown * much * 0.34 * aurora_night(p, l));
}
// Where the line crosses it between `ta0` and `tb0`, km along it, `sa0` and `sb0` how far each is from it.
fn aurora_crossed(o: vec3<f32>, d: vec3<f32>, sheet: f32, ta0: f32, tb0: f32, sa0: f32, sb0: f32, px: f32, l: AuroraLook) -> vec3<f32> {
    var ta = ta0;
    var tb = tb0;
    var sa = sa0;
    var sb = sb0;
    var t = ta + (tb - ta) * clamp(sa / (sa - sb), 0.02, 0.98);
    for (var k = 0; k < 3; k = k + 1) {
        let s = aurora_at(o + d * t, l).sheet - sheet;
        if (s * sa > 0.0) {
            ta = t;
            sa = s;
        } else {
            tb = t;
            sb = s;
        }
        t = ta + (tb - ta) * clamp(sa / (sa - sb), 0.02, 0.98);
    }
    let here = aurora_at(o + d * t, l);
    let lies = aurora_lies(o, d, t, px, here.sheet, l);
    let bow = max(abs(lies.y), 1.0e-6);
    return aurora_lit(o + d * t, here, sheet, 0.5 * aurora_fold(lies.x * lies.x / (4.0 * bow), bow, px, l), px, l);
}
// Where it only comes near it, or crosses it twice between two looks, and bends back near `t0`, somewhere from `ta` to `tb`. `up`: 1 if it came from
// a lower number, else -1.
fn aurora_touched(o: vec3<f32>, d: vec3<f32>, sheet: f32, t0: f32, ta: f32, tb: f32, up: f32, px: f32, l: AuroraLook) -> vec3<f32> {
    var t = t0;
    for (var k = 0; k < 3; k = k + 1) {
        let here = aurora_at(o + d * t, l);
        let lies = aurora_lies(o, d, t, px, here.sheet, l);
        if (lies.y * up > -1.0e-6) {
            break;
        }
        let off = -lies.x / (2.0 * lies.y);
        if (abs(off) < 1.5 * max(1.0, 0.5 * px)) {
            let m = (here.sheet - sheet + 0.5 * lies.x * off) * up;
            if (m <= -3.0 * max(AURORA_THICK_KM, AURORA_THICK_PX * px) / l.apart) {
                break;
            }
            return aurora_lit(o + d * t, here, sheet, aurora_fold(m, abs(lies.y), px, l), px, l);
        }
        t = clamp(t + off, ta, tb);
    }
    return vec3<f32>(0.0);
}

// The aurora along a line of sight from `a` to `b`, km from `o`, all in the ring's own directions; `pix` a pixel's angle.
fn aurora_along(eye: vec3<f32>, d: vec3<f32>, a: f32, b: f32, pix: f32, l: AuroraLook) -> vec3<f32> {
    let o = eye + d * a;
    let len = b - a;
    let most = floor(1.3 + 1.6 * l.strong);
    var sum = vec3<f32>(0.0);
    var t = 0.0;
    var at = aurora_at(o, l);
    // The look before that.
    var t_was = 0.0;
    var s_was = at.sheet;
    for (var i = 0; i < AURORA_LOOKS; i = i + 1) {
        if (t >= len) {
            break;
        }
        let px = (a + t) * pix;
        // As far as the nearest curtain lets it, and never so little that the looks run out before the end.
        let off = abs(at.sheet - clamp(round(at.sheet), -most, most));
        var step = clamp(off * l.apart * 0.5, max(2.0, px), 45.0) + max(off - 3.0, 0.0) * 30.0;
        step = max(step, (len - t) / f32(AURORA_LOOKS - i) * mix(0.1, 1.0, f32(i) / f32(AURORA_LOOKS)));
        step = min(step, len - t);
        let t1 = t + step;
        let next = aurora_at(o + d * t1, l);
        let s0 = at.sheet;
        let s1 = next.sheet;
        // Curtains finer than the pixels melt into the light of the whole ring.
        let far = smoothstep(6.0, 20.0, px);
        if (far < 1.0) {
            var seen = vec3<f32>(0.0);
            let last = min(floor(max(s0, s1)), most);
            for (var sheet = max(floor(min(s0, s1)) + 1.0, -most); sheet <= last; sheet = sheet + 1.0) {
                seen = seen + aurora_crossed(o, d, sheet, t, t1, s0 - sheet, s1 - sheet, px, l);
            }
            // Between the last three looks it may have come close to a curtain, crossed it twice and turned back: looked at where it turned.
            if (i > 0 && (s0 - s_was) * (s1 - s0) < 0.0) {
                let up = select(-1.0, 1.0, s0 > s_was);
                let sheet = select(floor(s0), floor(s0) + 1.0, up > 0.0);
                if (abs(sheet) <= most && abs(sheet - s0) < 0.5) {
                    let xa = t_was - t;
                    let ya = s_was - s0;
                    let yb = s1 - s0;
                    let den = xa * step * (xa - step);
                    let bow = (step * ya - xa * yb) / den;
                    let lean = (xa * xa * yb - step * step * ya) / den;
                    let v = clamp(-lean / (2.0 * bow), xa * 0.95, step * 0.95);
                    if ((s0 + bow * v * v + lean * v - sheet) * up > -0.2 - 3.0 * AURORA_THICK_PX * px / l.apart) {
                        seen = seen + aurora_touched(o, d, sheet, t + v, t_was, t1, up, px, l);
                    }
                }
            }
            sum = sum + seen * (1.0 - far);
        }
        // The faint glow round them, and what they are from afar.
        let mid_s = 0.5 * (s0 + s1);
        let mid_high = 0.5 * (at.high + next.high);
        let night = aurora_night(o + d * (t + 0.5 * step), l);
        sum = sum + vec3<f32>(0.1, 0.8, 0.36) * (exp(-0.16 * mid_s * mid_s) * smoothstep(96.0, 112.0, mid_high)
            * exp(-max(mid_high - 112.0, 0.0) / 38.0) * (1.0 - smoothstep(270.0, AURORA_TOP_KM, mid_high)) * step * 0.00022 * (0.5 + l.strong) * night);
        if (far > 0.0) {
            let u = (0.5 * (at.straight + next.straight) - l.ring) / (l.apart * (1.15 + 0.9 * l.strong));
            sum = sum + aurora_glow_far(mid_high, l) * (exp(-u * u) * step * far * AURORA_FAR * aurora_across(o + d * (t + 0.5 * step), d) * night);
        }
        t_was = t;
        s_was = s0;
        t = t1;
        at = next;
    }
    return sum * (0.45 + 0.85 * l.strong);
}

// Its light on the clouds, the snow and the sea under it, where a line of sight ends: as from a glowing band 110 km up, thrown back by something
// neither dark nor white, as this pass cannot know what lies there.
fn aurora_below(p: vec3<f32>, l: AuroraLook) -> vec3<f32> {
    let aside = asin(clamp(length(p.xy) / length(p), 0.0, 1.0)) * AURORA_BODY_KM - asin(clamp(l.ring / AURORA_BODY_KM, 0.0, 1.0)) * AURORA_BODY_KM;
    let wide = l.apart * (1.0 + 0.8 * l.strong);
    let ends = vec2<f32>(aside + wide, aside - wide);
    let part = ends / sqrt(ends * ends + 12100.0);
    let sends = vec3<f32>(0.16, 1.0, 0.4) * (1.3 * (12.0 + 17.0 * l.strong) * l.grown) + vec3<f32>(1.0, 0.13, 0.22) * (37.0 * (0.04 + 0.26 * l.strong) * l.red)
        + vec3<f32>(0.78, 0.25, 1.0) * (7.1 * l.strong * l.strong * l.grown * l.pink);
    return sends * (0.35 * AURORA_FAR * 0.5 * (part.x - part.y) * (0.45 + 0.85 * l.strong) * aurora_night(p, l) * step(0.0, p.z));
}

// The aurora of the body in view along a pixel's ray (95-emission-pass.wgsl), in lengths of its air's shell: `t0` to `t1` along it, `rp` the
// ground's radius. `how`: how strong it is just now, how folded, how rayed, and its light; `ring`: how far from the magnetic pole its middle is
// now, radians, how long the ring is on a calm night and how far apart its curtains hang, km, and how high they are grown; `rich`: how much
// pink and how much red; `seconds` what it moves by.
fn aurora_emission(ro: vec3<f32>, rd: vec3<f32>, t0: f32, t1: f32, rp: f32, pix_ang: f32, how: vec4<f32>, ring: vec4<f32>, rich: vec4<f32>, seconds: f32) -> vec3<f32> {
    var total = vec3<f32>(0.0);
    let sun = true_sun();
    // Every body is worked out as large as Earth.
    let km = AURORA_BODY_KM / rp;
    let tca = -dot(ro, rd);
    let perp = ro + rd * tca;
    let d2 = dot(perp, perp);
    let n = arrayLength(&env_regions);
    for (var i = 0u; i < n; i = i + 1u) {
        let reg = env_regions[i];
        // Band 2 only: a storm is no aurora, and an empty row has band 0.
        if (abs(reg.kind_shape.w - 2.0) >= 0.5 || reg.kind_shape.y <= 0.0) {
            continue;
        }
        let pole = reg.dir_radius.xyz;
        let mid = ring.x;
        let wide = (AURORA_REACH_SHEETS * ring.z + AURORA_REACH_KM) / (AURORA_BODY_KM * max(cos(mid), 0.1));
        let r_lo = rp + reg.params.z * (1.0 - rp);
        let r_hi = rp + reg.params.w * (1.0 - rp);
        if (mid <= 0.0 || r_hi <= r_lo || d2 >= r_hi * r_hi) {
            continue;
        }
        // Directions of its own, so that the folds stay with the planet when the camera moves; and when it turns, as its magnetic pole goes
        // round its axis (+Y) with it. A pole on the axis tells nothing of the turning: there they stay with the stars.
        let aside = select(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(0.0, 1.0, 0.0), abs(pole.y) < 0.9999);
        let ex = normalize(cross(pole, aside));
        let ey = cross(pole, ex);
        let eye = vec3<f32>(dot(ro, ex), dot(ro, ey), dot(ro, pole)) * km;
        let way = vec3<f32>(dot(rd, ex), dot(rd, ey), dot(rd, pole));
        let look = AuroraLook(AURORA_BODY_KM * sin(mid), ring.z, ring.y, r_lo * km,
            (AURORA_TOP_KM - AURORA_LOW_KM) / ((r_hi - r_lo) * km), clamp(how.x, 0.0, 1.0), how.y, how.z, ring.w, rich.x, rich.y, seconds,
            vec3<f32>(dot(sun, ex), dot(sun, ey), dot(sun, pole)));
        let end = eye + way * (t1 * km);
        if (length(end) < AURORA_BODY_KM + 20.0) {
            total = total + aurora_below(end, look) * reg.kind_shape.y;
        }
        // The layer is a thin shell: a ray that dips below it crosses it twice, coming down and going up again.
        let half_hi = sqrt(r_hi * r_hi - d2);
        let half_lo = sqrt(max(r_lo * r_lo - d2, 0.0));
        for (var leg = 0; leg < 2; leg = leg + 1) {
            var a_t = tca - half_hi;
            var b_t = tca - half_lo;
            if (d2 >= r_lo * r_lo) {
                b_t = tca + half_hi;
            }
            if (leg == 1) {
                if (d2 >= r_lo * r_lo) {
                    break;
                }
                a_t = tca + half_lo;
                b_t = tca + half_hi;
            }
            a_t = max(a_t, t0);
            b_t = min(b_t, t1);
            if (b_t <= a_t) {
                continue;
            }
            // Most rays that reach the layer never come near the ring, or only by day. Every point of the ray lies, seen from the planet's
            // middle, on the arc between its ends, `gamma` long, so its angle from any direction is within (a + b -/+ gamma) / 2.
            let dir_a = normalize(ro + rd * a_t);
            let dir_b = normalize(ro + rd * b_t);
            let gamma = atan2(length(cross(dir_a, dir_b)), dot(dir_a, dir_b));
            let ends = acos(clamp(dot(dir_a, pole), -1.0, 1.0)) + acos(clamp(dot(dir_b, pole), -1.0, 1.0));
            if ((ends - gamma) * 0.5 >= mid + wide || (ends + gamma) * 0.5 <= mid - wide) {
                continue;
            }
            // `aurora_night` is nought within 1.4505 radians of the Sun's direction.
            let suns = acos(clamp(dot(dir_a, sun), -1.0, 1.0)) + acos(clamp(dot(dir_b, sun), -1.0, 1.0));
            if ((suns + gamma) * 0.5 + 2.0e-3 <= 1.4505) {
                continue;
            }
            // Seen from above, its far side lies behind the air and the clouds at the planet's edge.
            var clear = 1.0;
            if (leg == 1 && tca > 0.0 && dot(ro, ro) > r_lo * r_lo) {
                clear = exp(-10.0 * exp(-(sqrt(d2) - rp) * km / 8.0));
            }
            total = total + aurora_along(eye, way, a_t * km, b_t * km, pix_ang, look) * (reg.kind_shape.y * clear);
        }
    }
    return total * (1.55 * how.w);
}
