// ── THE AURORA ── (2026-12-26, src/renderer/aurora.rs, docs/design/atmosphere-and-sky.md 2.7)
// Thin curtains that hang along the lines of the planet's magnetic field, in a ring round each pole: a sharp green lower edge near
// 100 km, violet under it in a storm, rays that reach up, red above 150 km. A line of sight goes along in steps, and what it
// passes through of each curtain between two looks is added up, along a curve through the looks before and after: more, the flatter it
// meets it. So a curtain is as thin as it is, seen face on faint and along its folds bright, at some seventy looks a pixel; and where the looks
// are too far apart to follow its folds, it counts as just so much thicker that none can be missed.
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

/// How often a line of sight looks at most: some fifty times from the ground, two hundred where it runs along the curtains for two thousand km.
const AURORA_LOOKS: i32 = 384;
/// How far apart two looks are at the eye, km over the curtains' ground, how much farther with every km away from it, and at most.
const AURORA_STEP_KM: f32 = 2.2;
const AURORA_STEP_GROWS: f32 = 0.005;
const AURORA_STEP_MOST_KM: f32 = 14.0;
/// Into how many parts the way between two looks is cut, to follow a curtain's bend.
const AURORA_PARTS: i32 = 6;
/// How far from the middle of the ring its light may reach: so many curtains, and all three bends and the lean of its lines, km.
const AURORA_REACH_SHEETS: f32 = 3.0;
const AURORA_REACH_KM: f32 = 250.0;
/// The heights the light is worked out for, km: a body's own layer is stretched to them.
const AURORA_LOW_KM: f32 = 95.0;
const AURORA_TOP_KM: f32 = 325.0;
const AURORA_BODY_KM: f32 = 6371.0;
/// What the whole ring sends when the curtains are finer than the pixels, for each km and one km between them, beside what they send one by one
/// (a test compares).
const AURORA_FAR: f32 = 0.19;
/// How thick a curtain is, km, and at least so much of a pixel: it has no hard edge where it folds away from the eye.
const AURORA_THICK_KM: f32 = 0.35;
const AURORA_THICK_PX: f32 = 0.6;
/// The most that a curtain seen along itself is brighter than one seen face on.
const AURORA_MOST: f32 = 4.5;
/// And over how many km that is counted.
const AURORA_FORGETS_KM: f32 = 25.0;
/// How far the brightest light goes to white, 0 not at all to 1 as far as a film does that is full.
const AURORA_WHITENS: f32 = 0.2;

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

// The curtains' own ground, before it is bent: where a place's field line, which leans a fifth of its height away from the pole there, comes down
// to 100 km. Then how far from the pole that is, and how high the place is.
fn aurora_ground(p: vec3<f32>, l: AuroraLook) -> vec4<f32> {
    let r = length(p);
    let high = AURORA_LOW_KM + (r - l.low) * l.tall;
    let flat_km = p.xy * (AURORA_BODY_KM / r);
    let out = max(length(flat_km), 1.0e-3);
    let straight = out - 0.2 * (high - 100.0);
    return vec4<f32>(flat_km * (straight / out), straight, high);
}

fn aurora_at(p: vec3<f32>, l: AuroraLook) -> AuroraAt {
    let ground = aurora_ground(p, l);
    var q = ground.xy;
    q = q + l.folds * vec2<f32>(150.0, 120.0) * aurora_two(q / 310.0 + vec2<f32>(l.time * 0.004, 3.0));
    q = q + l.folds * vec2<f32>(112.0, 96.0) * aurora_two(q / 90.0 + vec2<f32>(-l.time * 0.01, 11.0));
    q = q + l.folds * l.folds * vec2<f32>(34.0, 31.0) * aurora_two(q / 24.5 + vec2<f32>(l.time * 0.022, 1.0));
    return AuroraAt((length(q) - l.ring) / l.apart, q, ground.z, ground.w);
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
    // (The green begins above a broader hem, so that the hem stays pink and violet: the two together are white.)
    let foot = edge + 8.0 * (l.grown - 1.0);
    let green = smoothstep(foot - 3.0, foot + 4.0, high) * exp(-max(high - foot, 0.0) / reach) * (1.0 - smoothstep(160.0, 290.0, high));
    let red = smoothstep(145.0, 220.0, high) * exp(-max(high - 205.0, 0.0) / 38.0) * (1.0 - smoothstep(270.0, AURORA_TOP_KM, high)) * (0.04 + 0.26 * l.strong);
    // (A broader hem grows upward: what lies under the edge stays dark.)
    let over = high - edge + 1.0 - 7.2 * (l.grown - 1.0);
    let hem = over / select(1.8 + 1.8 * l.grown, 3.6, over < 0.0);
    let violet = exp(-hem * hem) * l.strong * l.strong * 1.25 * l.pink;
    return (vec3<f32>(0.16, 1.0, 0.4) * green * (0.35 + ray) + vec3<f32>(1.0, 0.13, 0.22) * red * l.red * (0.5 + 0.6 * ray)
        + vec3<f32>(0.78, 0.25, 1.0) * violet * (0.4 + ray)) * (0.25 + 1.1 * big);
}
// The same of the whole ring, when its curtains are finer than the pixels.
fn aurora_glow_far(high: f32, l: AuroraLook) -> vec3<f32> {
    // The lower edge as in `aurora_glow`, blurred by all the places it has round the ring.
    let foot = 8.0 * (l.grown - 1.0) - 5.0 * l.strong;
    let green = smoothstep(99.0 + foot, 109.0 + foot, high) * exp(-max(high - 103.0 - foot, 0.0) / ((14.0 + 30.0 * l.strong) * l.grown))
        * (1.0 - smoothstep(160.0, 290.0, high)) * 1.3;
    let red = smoothstep(145.0, 220.0, high) * exp(-max(high - 205.0, 0.0) / 38.0) * (1.0 - smoothstep(270.0, AURORA_TOP_KM, high)) * (0.04 + 0.26 * l.strong) * 0.8;
    let over = high - 102.0 + 5.0 * l.strong - 7.2 * (l.grown - 1.0);
    let hem = over / select(2.4 + 1.8 * l.grown, 4.2, over < 0.0);
    let violet = exp(-hem * hem) * l.strong * l.strong * 1.15 * l.pink;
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

// What curtain number `sheet` sends from a place on it, seen so much along itself.
fn aurora_lit(p: vec3<f32>, here: AuroraAt, sheet: f32, much: f32, px: f32, l: AuroraLook) -> vec3<f32> {
    let turn = atan2(here.bent.y, here.bent.x) / 6.2831853;
    // The outer curtains come with a storm, and none goes all the way round.
    let shown = (1.0 - smoothstep(0.5, 1.3 + 1.6 * l.strong, abs(sheet)))
        * (0.35 + 0.9 * smoothstep(0.25, 0.8, aurora_round(turn, round(l.about / 420.0), l.time * 0.002, i32(sheet) * 7 + 4)));
    return aurora_glow(here.high, turn, i32(sheet), px, l) * (shown * much * 0.34 * aurora_night(p, l));
}
// THE LOOKS. All lines of sight that pass over the same strip of the curtains' ground look at the same places of it, numbered by how far they are
// from the eye's: close together near it, `AURORA_STEP_MOST_KM` apart far away. A curtain is the same all along a field line, so the pixels of a
// ray of light, from its foot to its top, see the same places of it, and what lies between two looks is the same for all of them. (Until
// 2026-12-27 each line went by how near the next curtain was, and the light was woven with fine teeth wherever one looks along a curtain; for a
// few hours after that all went by the same distances from the eye, and tall folds had rungs like a ladder.)
const AURORA_EVEN_KM: f32 = (AURORA_STEP_MOST_KM - AURORA_STEP_KM) / AURORA_STEP_GROWS;
fn aurora_number(km: f32) -> f32 {
    let near = log(1.0 + AURORA_STEP_GROWS * min(km, AURORA_EVEN_KM) / AURORA_STEP_KM) / AURORA_STEP_GROWS;
    return near + max(km - AURORA_EVEN_KM, 0.0) / AURORA_STEP_MOST_KM;
}
fn aurora_distance(number: f32) -> f32 {
    let even = log(AURORA_STEP_MOST_KM / AURORA_STEP_KM) / AURORA_STEP_GROWS;
    return AURORA_STEP_KM / AURORA_STEP_GROWS * (exp(AURORA_STEP_GROWS * min(number, even)) - 1.0) + max(number - even, 0.0) * AURORA_STEP_MOST_KM;
}

// A line of sight and how it goes over the curtains' ground.
struct AuroraWay {
    eye: vec3<f32>,
    d: vec3<f32>,
    // Over which place the eye is.
    begins: vec2<f32>,
    // How many looks for one: a line that goes up along the field lines passes over little ground. 0: it goes over next to none, or back, and
    // its looks are numbered by how far they are from the eye.
    finer: f32,
    // Where it leaves the light, and where something stands in its way, km from the eye.
    leaves: f32,
    stops: f32,
}
// One look: how far from the eye, km, how far over the ground, how many km of that to one of the way, and what is there.
struct AuroraSeen {
    t: f32,
    over: f32,
    rate: f32,
    at: AuroraAt,
}
fn aurora_over(w: AuroraWay, t: f32, l: AuroraLook) -> f32 {
    return length(aurora_ground(w.eye + w.d * t, l).xy - w.begins);
}
// The look with this number, coming from another one; not before `least`.
fn aurora_look(w: AuroraWay, was: AuroraSeen, number: f32, least: f32, l: AuroraLook) -> AuroraSeen {
    let finer = max(w.finer, 1.0);
    let wants = aurora_distance(number / finer);
    var t = wants;
    var rate = was.rate;
    var most = min(AURORA_STEP_KM + AURORA_STEP_GROWS * wants, AURORA_STEP_MOST_KM) / finer;
    if (w.finer > 0.0) {
        // Nearly straight on, once put right.
        let near = was.t + (wants - was.over) / rate;
        let there = aurora_over(w, near, l);
        if (abs(near - was.t) > 0.5) {
            let now = (there - was.over) / (near - was.t);
            rate = select(rate, now, now > 0.2 * rate);
        }
        t = near + (wants - there) / rate;
        most = most / rate;
    }
    // The last one may lie a step behind the light, so that it is the same for its neighbours too; but never behind what stands in the way.
    most = max(min(w.leaves + 1.2 * most, w.stops), least);
    var over = wants;
    if (!(t >= least && t <= most)) {
        t = select(most, least, t < least);
        over = t;
        if (w.finer > 0.0) {
            over = max(aurora_over(w, t, l), was.over + 0.01);
        }
    }
    return AuroraSeen(t, over, rate, aurora_at(w.eye + w.d * t, l));
}
// The number of the look after `number`, which saw this: the next one, or where nothing hangs one farther on.
fn aurora_after(number: f32, seen: AuroraSeen, finer: f32, most: f32, l: AuroraLook) -> f32 {
    let off = abs(seen.at.sheet - clamp(round(seen.at.sheet), -most, most));
    let empty = max(off - 0.5, 0.0) * l.apart * 0.35 + max(off - 3.0, 0.0) * 30.0;
    return max(number + 1.0, floor(aurora_number(seen.over + empty) * max(finer, 1.0)));
}
// Whether two steps are about as long. Across a jump nothing hangs, and how it bends beside one tells nothing of it.
fn aurora_like(a: f32, b: f32) -> bool {
    return a < 2.5 * b && b < 2.5 * a;
}

// The aurora along a line of sight from `a` to `b`, km from the eye, all in the ring's own directions; `stops` where something stands in its way,
// `pix` a pixel's angle.
fn aurora_along(eye: vec3<f32>, d: vec3<f32>, a: f32, b: f32, stops: f32, pix: f32, l: AuroraLook) -> vec3<f32> {
    let most = floor(1.3 + 1.6 * l.strong);
    var sum = vec3<f32>(0.0);
    // Four looks in a row: the two that a part of the line lies between, the one before and the one after.
    var way = AuroraWay(eye, d, aurora_ground(eye, l).xy, 0.0, b, stops);
    let over_a = aurora_over(way, a, l);
    let rate_a = (aurora_over(way, a + 8.0, l) - over_a) / 8.0;
    var seen0 = AuroraSeen(a, a, 1.0, AuroraAt(0.0, vec2<f32>(0.0), 0.0, 0.0));
    if (rate_a > 99.0) {
        way.finer = exp2(max(round(-log2(rate_a) - 1.0), 0.0));
        seen0.over = over_a;
        seen0.rate = rate_a;
    }
    var number = floor(aurora_number(seen0.over) * max(way.finer, 1.0) + 1.0e-3);
    // The one before the first is there where the light begins far from the eye.
    let has_before = number > 0.0;
    var least = 0.0;
    if (has_before) {
        seen0 = aurora_look(way, seen0, number - 1.0, 0.0, l);
        least = seen0.t + 0.05;
    }
    var seen1 = aurora_look(way, seen0, number, least, l);
    number = aurora_after(number, seen1, way.finer, most, l);
    var seen2 = aurora_look(way, seen1, number, seen1.t + 0.05, l);
    // How much curtain the line has just passed through.
    var passed = 0.0;
    for (var i = 0; i < AURORA_LOOKS; i = i + 1) {
        let last = seen2.t >= min(b, stops) - 1.0e-3;
        var seen3 = seen2;
        if (!last) {
            number = aurora_after(number, seen2, way.finer, most, l);
            seen3 = aurora_look(way, seen2, number, seen2.t + 0.05, l);
        }
        let step = seen2.t - seen1.t;
        let s1 = seen1.at.sheet;
        let s2 = seen2.at.sheet;
        let ds = s2 - s1;
        let px = seen1.t * pix;
        // Curtains finer than the pixels melt into the light of the whole ring.
        let far = smoothstep(6.0, 20.0, px);
        if (far < 1.0) {
            // How it bends between the two: a cubic through both, as steep at each as the parabola through its three looks is there (Catmull-Rom).
            let over = seen2.over - seen1.over;
            let over0 = seen1.over - seen0.over;
            let over3 = seen3.over - seen2.over;
            var m1 = ds;
            if ((i > 0 || has_before) && aurora_like(over0, over)) {
                m1 = ((s1 - seen0.at.sheet) / over0 * over + ds / over * over0) / (over0 + over) * over;
            }
            var m2 = ds;
            if (!last && aurora_like(over3, over)) {
                m2 = (ds / over * over3 + (seen3.at.sheet - s2) / over3 * over) / (over3 + over) * over;
            }
            // Where that is in doubt a curtain counts as somewhat thicker, so that none can be missed.
            let bow = max(abs(m1 - ds), abs(m2 - ds));
            let wide = 2.2 * max(max(AURORA_THICK_KM, AURORA_THICK_PX * px) / l.apart, 0.06 * bow);
            var s = array<f32, 7>();
            var lo = min(s1, s2);
            var hi = max(s1, s2);
            for (var j = 0; j <= AURORA_PARTS; j = j + 1) {
                let v = f32(j) / f32(AURORA_PARTS);
                let w = v * v * (3.0 - 2.0 * v);
                s[j] = s1 + ds * w + v * (1.0 - v) * ((1.0 - v) * m1 - v * m2);
                lo = min(lo, s[j]);
                hi = max(hi, s[j]);
            }
            // How far the line goes along the curtains between the two, km.
            let went = seen2.at.bent - seen1.at.bent;
            let along = sqrt(max(dot(went, went) - ds * ds * l.apart * l.apart, 0.0));
            let end = min(floor(hi + wide), most);
            for (var sheet = max(ceil(lo - wide), -most); sheet <= end; sheet = sheet + 1.0) {
                // The parts of the step that lie in it, a curtain being dense in the middle and thin at its faces; and round where, and how far.
                var part = 0.0;
                var middle = 0.0;
                var spread = 0.0;
                for (var j = 0; j < AURORA_PARTS; j = j + 1) {
                    let begins = s[j] - sheet;
                    let ends = s[j + 1] - sheet;
                    let u = clamp((begins + ends) / (4.0 * wide) + 0.5, 0.0, 1.0);
                    let turns = ends - begins;
                    let has = select(3.0 * u * (1.0 - u) / wide,
                        (smoothstep(-wide, wide, ends) - smoothstep(-wide, wide, begins)) / select(turns, 1.0, turns == 0.0), abs(turns) > 0.02 * wide);
                    let v = (f32(j) + 0.5) / f32(AURORA_PARTS);
                    part = part + has;
                    middle = middle + has * v;
                    spread = spread + has * v * v;
                }
                let much = part / f32(AURORA_PARTS) * step / l.apart;
                if (much < 1.0e-4) {
                    continue;
                }
                middle = middle / part;
                spread = sqrt(max(spread / part - middle * middle, 0.0) + 1.0 / f32(12 * AURORA_PARTS * AURORA_PARTS));
                // A curtain seen along itself for long is no more than `AURORA_MOST` times as bright as one seen face on.
                let shows = AURORA_MOST * (exp(-passed / AURORA_MOST) - exp(-(passed + much) / AURORA_MOST));
                passed = passed + much;
                let p = eye + d * (seen1.t + middle * step);
                // Rays finer than the way along it that this stands for are their average, too.
                let blur = max(px, 0.87 * along * min(spread, 0.289));
                sum = sum + aurora_lit(p, aurora_at(p, l), sheet, shows, blur, l) * (1.0 - far);
            }
            passed = passed * exp(-step / AURORA_FORGETS_KM);
        }
        // The faint glow round them, and what they are from afar.
        let mid_s = 0.5 * (s1 + s2);
        let mid_high = 0.5 * (seen1.at.high + seen2.at.high);
        let mid_p = eye + d * (seen1.t + 0.5 * step);
        let night = aurora_night(mid_p, l);
        sum = sum + vec3<f32>(0.1, 0.8, 0.36) * (exp(-0.16 * mid_s * mid_s) * smoothstep(96.0, 112.0, mid_high)
            * exp(-max(mid_high - 112.0, 0.0) / 38.0) * (1.0 - smoothstep(270.0, AURORA_TOP_KM, mid_high)) * step * 0.00022 * (0.5 + l.strong) * night);
        if (far > 0.0) {
            let u = (0.5 * (seen1.at.straight + seen2.at.straight) - l.ring) / (l.apart * (1.15 + 0.9 * l.strong));
            sum = sum + aurora_glow_far(mid_high, l) * (exp(-u * u) * step * far * (AURORA_FAR / l.apart) * aurora_across(mid_p, d) * night);
        }
        if (last) {
            break;
        }
        seen0 = seen1;
        seen1 = seen2;
        seen2 = seen3;
    }
    return sum * (0.45 + 0.85 * l.strong);
}

// What of its light is shown on the screen, 0 to 1 in each color. A bright fold rolls off softly, all of its color at once, so that green stays
// green and pink pink. (Until 2026-12-27 each of the three colors did by itself, and inside a storm everything near the eye was white.)
fn aurora_shown(light: vec3<f32>) -> vec3<f32> {
    let most = max(max(light.r, light.g), max(light.b, 1.0e-6));
    return mix(light * ((1.0 - exp(-most)) / most), vec3<f32>(1.0) - exp(-light), AURORA_WHITENS);
}

// Its light on the clouds, the snow and the sea under it, where a line of sight ends: as from a glowing band 110 km up, thrown back by something
// neither dark nor white, as this pass cannot know what lies there.
fn aurora_below(p: vec3<f32>, l: AuroraLook) -> vec3<f32> {
    let aside = asin(clamp(length(p.xy) / length(p), 0.0, 1.0)) * AURORA_BODY_KM - asin(clamp(l.ring / AURORA_BODY_KM, 0.0, 1.0)) * AURORA_BODY_KM;
    let wide = l.apart * (1.0 + 0.8 * l.strong);
    let ends = vec2<f32>(aside + wide, aside - wide);
    let part = ends / sqrt(ends * ends + 12100.0);
    // (`aurora_glow_far` summed over all heights.)
    let sends = vec3<f32>(0.16, 1.0, 0.4) * (1.3 * (14.0 + 30.0 * l.strong) * l.grown) + vec3<f32>(1.0, 0.13, 0.22) * (49.0 * (0.04 + 0.26 * l.strong) * l.red)
        + vec3<f32>(0.78, 0.25, 1.0) * (1.15 * (5.85 + 1.6 * l.grown) * l.strong * l.strong * l.pink);
    return sends * (0.35 * AURORA_FAR / l.apart * 0.5 * (part.x - part.y) * (0.45 + 0.85 * l.strong) * aurora_night(p, l) * step(0.0, p.z));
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
            total = total + aurora_along(eye, way, a_t * km, b_t * km, t1 * km, pix_ang, look) * (reg.kind_shape.y * clear);
        }
    }
    return total * (1.55 * how.w);
}
