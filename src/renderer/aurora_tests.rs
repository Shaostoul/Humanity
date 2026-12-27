//! The aurora (assets/shaders/pbr/31-aurora.wgsl), run from the shader's own text, and its numbers.

use super::*;
use crate::renderer::env_regions::RegionKinds;
use crate::renderer::shader_loader::wgsl_eval::{Evaluator, Value};

const PART: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/31-aurora.wgsl"));
/// The numbers of 10-lighting-patterns.wgsl that it hashes with.
const LATTICE: &str = "const LATTICE_HASH_KX: u32 = 0x27D4EB2Du;\nconst LATTICE_HASH_KY: u32 = 0x165667B1u;\nconst LATTICE_HASH_M1: u32 = 0x7FEB352Du;\nconst LATTICE_HASH_M2: u32 = 0x846CA68Bu;\n";
/// Earth's radius, km, and where the middle of the ring is, radians from the pole.
const EARTH: f64 = 6371.0;
const RING: f64 = 0.3965;

fn shipped() -> Aurora {
    RegionKinds::from_ron(humanity_core::embedded_data::REGION_KINDS_RON).expect("the file reads").aurora
}

/// The part down to what needs the frame's own buffers, and a way in: the light from `t.x` to `t.y` km along a line, with a pixel of `t.z`.
fn shader() -> String {
    let part = &PART[..PART.find("// The aurora of the body in view along").expect("the way in from the pass")];
    format!(
        "{LATTICE}{part}
        fn asked(how: vec4<f32>) -> AuroraLook {{
            return AuroraLook(AURORA_BODY_KM * sin(0.3965), 52.3, AURORA_BODY_KM + AURORA_LOW_KM, 1.0, how.x, how.y, how.z, how.w, vec3<f32>(0.0, 0.0, -1.0));
        }}
        fn seen_along(o: vec3<f32>, d: vec3<f32>, t: vec3<f32>, how: vec4<f32>) -> vec3<f32> {{ return aurora_along(o, d, t.x, t.y, t.z, asked(how)); }}
        fn sheet_at(p: vec3<f32>, how: vec4<f32>) -> f32 {{ return aurora_at(p, asked(how)).sheet; }}
        fn below_at(p: vec3<f32>, how: vec4<f32>, sun: f32) -> vec3<f32> {{
            var l = asked(how);
            l.sun = vec3<f32>(0.0, 0.0, sun);
            return aurora_below(p, l);
        }}
        fn glow_at(high: f32, turn: f32, how: vec4<f32>) -> vec3<f32> {{ return aurora_glow(high, turn, 1, 0.0, asked(how)); }}"
    )
}

type P = glam::DVec3;

/// A place `high` km over the ground, `away` radians from the pole and `turn` round it.
fn place(away: f64, turn: f64, high: f64) -> P {
    P::new(away.sin() * turn.cos(), away.sin() * turn.sin(), away.cos()) * (EARTH + high)
}

/// A number between 0 and 1 that is always the same for `k` and `i`.
fn dice(k: usize, i: usize) -> f64 {
    ((k as f64 * 12.9898 + i as f64 * 78.233).sin() * 43_758.545_3).rem_euclid(1.0)
}

/// The two stretches of a line of sight that lie in the layer, km from the eye; the ground ends it.
fn stretches(eye: P, way: P) -> Vec<(f64, f64)> {
    let meets = |high: f64| {
        let (b, c) = (eye.dot(way), eye.length_squared() - (EARTH + high).powi(2));
        (b * b > c).then(|| (-b - (b * b - c).sqrt(), -b + (b * b - c).sqrt()))
    };
    let Some(out) = meets(325.0) else { return vec![] };
    let ground = meets(0.0).filter(|g| g.0 > 0.0);
    let legs = match meets(95.0) {
        None => vec![out],
        Some(low) if ground.is_some() => vec![(out.0, low.0)],
        Some(low) => vec![(out.0, low.0), (low.1, out.1)],
    };
    legs.into_iter().map(|(a, b)| (a.max(0.0), b)).filter(|(a, b)| b > a).collect()
}

struct Sky<'m>(Evaluator<'m>);

impl Sky<'_> {
    /// The light of the whole line, and `how`: strong, folds, rays and the seconds.
    fn light(&self, eye: P, way: P, pixel: f32, how: [f32; 4]) -> [f32; 3] {
        let mut sum = [0.0; 3];
        for (a, b) in stretches(eye, way) {
            let v = |p: P| Value::vec(&[p.x as f32, p.y as f32, p.z as f32]);
            let told = vec![v(eye), v(way), Value::vec(&[a as f32, b as f32, pixel]), Value::vec(&how)];
            let l = self.0.call("seen_along", told).expect("it runs").floats().unwrap();
            for c in 0..3 {
                sum[c] += l[c];
            }
        }
        sum
    }
}

/// THE QUICK SEARCH FINDS EVERY CURTAIN: from the ground, over the horizon and up to straight overhead, the few dozen looks of a pixel add up to
/// what ten times as many tell. Without the looks at a curtain's crossing it would show stairs, and a fold it only touches would be missed.
/// Seen red (run 51985496028) with its looks too far apart near a curtain: "line 15: 0.5603735 quickly and 0.4575282 slowly".
#[test]
fn the_quick_search_sees_what_a_slow_one_does() {
    let quick = shader();
    let mut slow = quick.clone();
    for (was, is) in [
        ("const AURORA_LOOKS: i32 = 128;", "const AURORA_LOOKS: i32 = 1300;"),
        ("clamp(off * l.apart * 0.5, max(2.0, px), 45.0)", "clamp(off * l.apart * 0.25, 0.4, 20.0)"),
    ] {
        assert_eq!(slow.matches(was).count(), 1, "the shader has {was}");
        slow = slow.replace(was, is);
    }
    let (quick, slow) = (Evaluator::parse(&quick).expect("it parses"), Evaluator::parse(&slow).expect("it parses"));
    let (quick, slow) = (Sky(Evaluator::new(&quick)), Sky(Evaluator::new(&slow)));
    let (mut all, mut apart, mut lit) = (0.0, 0.0, 0);
    for k in 0..24 {
        // South of the ring and under it, looking north and up.
        let (away, turn) = (RING + 0.09 * dice(k, 2), dice(k, 3) * std::f64::consts::TAU);
        let up = place(away, turn, 0.0).normalize();
        let north = P::new(-away.cos() * turn.cos(), -away.cos() * turn.sin(), away.sin());
        let east = P::new(-turn.sin(), turn.cos(), 0.0);
        let (high, aside) = (0.12 + 1.2 * dice(k, 4), (dice(k, 5) - 0.5) * 1.6);
        let way = up * high.sin() + (north * aside.cos() + east * aside.sin()) * high.cos();
        let how = [0.8, 1.05, 0.8, (20_000.0 + dice(k, 1) * 40_000.0) as f32];
        let (a, b) = (quick.light(up * (EARTH + 0.02), way, 1.0 / 900.0, how)[1], slow.light(up * (EARTH + 0.02), way, 1.0 / 900.0, how)[1]);
        assert!((a - b).abs() < 0.02 + 0.1 * b, "line {k}: {a} quickly and {b} slowly");
        all += b;
        apart += (a - b).abs();
        lit += usize::from(b > 0.05);
    }
    assert!(lit >= 6, "only {lit} lines met a curtain");
    assert!(apart < 0.03 * all, "{:.1} % of the light is not the same", 100.0 * apart / all);
}

/// AS BRIGHT FROM AFAR: once its curtains are finer than the pixels, the ring sends on average what they sent one by one.
/// Seen red (run 51985496028) with twice the far light: "strong 0.45, color 0: 2.61 of its light from afar".
#[test]
fn the_ring_is_as_bright_from_afar() {
    let module = Evaluator::parse(&shader()).expect("it parses");
    let sky = Sky(Evaluator::new(&module));
    for strong in [0.45, 1.0] {
        let (mut near, mut far) = ([0.0f32; 3], [0.0f32; 3]);
        for k in 0..160 {
            let (turn, away) = (dice(k, 2) * std::f64::consts::TAU, RING + (dice(k, 3) - 0.5) * 0.14);
            let ground = place(away, turn, 0.0);
            let eye = ground * ((EARTH + 4000.0) / EARTH);
            let way = (ground + P::new(dice(k, 4) - 0.5, dice(k, 5) - 0.5, dice(k, 6) - 0.5) * 4000.0 - eye).normalize();
            let how = [strong, 1.05, 0.8, (20_000.0 + dice(k, 1) * 40_000.0) as f32];
            let (n, f) = (sky.light(eye, way, 1.0e-9, how), sky.light(eye, way, 0.008, how));
            for c in 0..3 {
                near[c] += n[c];
                far[c] += f[c];
            }
        }
        for c in 0..3 {
            let share = far[c] / near[c];
            assert!((0.6..1.6).contains(&share), "strong {strong}, color {c}: {share:.2} of its light from afar ({near:?}, {far:?})");
        }
    }
}

/// NO SEAM: the curtains and their rays go round the pole without a cut where the turn begins again.
/// Seen red (run 51985496028) with one cell too many round the ring: "the rays are cut at 103.25257525561028 km: 0.6136636 and 0.7454683".
#[test]
fn a_ring_has_no_seam() {
    let module = Evaluator::parse(&shader()).expect("it parses");
    let ev = Evaluator::new(&module);
    for k in 0..12 {
        let how = Value::vec(&[0.8, 1.05, 0.8, (dice(k, 1) * 80_000.0) as f32]);
        let high = 100.0 + 120.0 * dice(k, 2);
        let sheet = |turn: f64| {
            let p = place(RING + 0.02, turn, high);
            ev.call("sheet_at", vec![Value::vec(&[p.x as f32, p.y as f32, p.z as f32]), how.clone()]).expect("it runs").floats().unwrap()[0]
        };
        let glow = |turn: f32| ev.call("glow_at", vec![Value::F32(high as f32), Value::F32(turn), how.clone()]).expect("it runs").floats().unwrap()[1];
        let half = std::f64::consts::PI;
        assert!((sheet(half - 1.0e-6) - sheet(-half + 1.0e-6)).abs() < 0.01, "the curtains are cut at {high} km");
        // A few metres either side of the place: hardly a change, where a cut would show another ray.
        let (a, b) = (glow(0.5 - 1.0e-7), glow(-0.5 + 1.0e-7));
        assert!((a - b).abs() < 0.05 * a.max(0.05), "the rays are cut at {high} km: {a} and {b}");
    }
}

/// THE LIGHT HAS ITS PLACES: green begins sharply near 100 km, red stands above 150 km, and violet lies under the green only in a storm.
/// Seen red (run 51985496028) with the lower edge 10 km lower: "strong 0.2: light under the lower edge, [0.08878832, 0.32526958, 0.17479792]
/// beside [0.10933523, 0.68334526, 0.2733381]".
#[test]
fn each_color_has_its_height() {
    let module = Evaluator::parse(&shader()).expect("it parses");
    let ev = Evaluator::new(&module);
    // The mean of many places round the ring.
    let glow = |high: f32, strong: f32| {
        let mut sum = [0.0f32; 3];
        for k in 0..64 {
            let l = ev.call("glow_at", vec![Value::F32(high), Value::F32(k as f32 / 64.0 - 0.49), Value::vec(&[strong, 1.0, 0.8, 1000.0])]).expect("it runs").floats().unwrap();
            for c in 0..3 {
                sum[c] += l[c] / 64.0;
            }
        }
        sum
    };
    for strong in [0.2, 1.0] {
        let (under, green, red) = (glow(92.0, strong), glow(108.0, strong), glow(230.0, strong));
        assert!(under[1] < 0.08 * green[1], "strong {strong}: light under the lower edge, {under:?} beside {green:?}");
        assert!(green[1] > 2.0 * green[0], "strong {strong}: {green:?} is not green");
        assert!(red[0] > 1.5 * red[1], "strong {strong}: {red:?} is not red");
        assert!(glow(324.9, strong).iter().all(|c| *c < 1.0e-3), "strong {strong}: it is cut off at the top");
    }
    let hem = |strong| glow(98.0, strong);
    assert!(hem(1.0)[2] > hem(1.0)[1], "a storm has no violet hem: {:?}", hem(1.0));
    assert!(hem(0.2)[2] < 0.3 * glow(108.0, 0.2)[1], "a calm one has: {:?}", hem(0.2));
}

/// WHAT LIES UNDER IT IS LIT GREEN, the more the nearer: strongly under the ring, hardly a thousand km away, more in a storm, never by day, and one
/// pole's ring does not light the other pole.
/// Seen red (run 51985496028) without the pole's side: "it lights the other pole", left 0.055889934.
#[test]
fn it_lights_what_lies_below() {
    let module = Evaluator::parse(&shader()).expect("it parses");
    let ev = Evaluator::new(&module);
    // The Sun over one pole, 1, or the other, -1.
    let by = |p: P, strong: f32, sun: f32| {
        let told = vec![Value::vec(&[p.x as f32, p.y as f32, p.z as f32]), Value::vec(&[strong, 1.0, 0.8, 0.0]), Value::F32(sun)];
        ev.call("below_at", told).expect("it runs").floats().unwrap()
    };
    let lit = |p: P, strong: f32| by(p, strong, -1.0);
    let (under, near, far) = (lit(place(RING, 1.0, 0.0), 0.5), lit(place(RING + 0.05, 1.0, 0.0), 0.5), lit(place(RING + 0.16, 1.0, 0.0), 0.5));
    assert!(under[1] > 0.01 && under[1] < 0.1, "under the ring {under:?}");
    assert!(under[1] > 1.5 * under[0] && under[1] > 1.5 * under[2], "it is not green: {under:?}");
    assert!(near[1] < 0.6 * under[1] && far[1] < 0.03 * under[1], "{under:?}, then {near:?}, then {far:?}");
    assert!(lit(place(RING, 1.0, 0.0), 1.0)[1] > 1.5 * under[1], "a storm lights no more");
    assert_eq!(by(place(RING, 1.0, 0.0), 0.5, 1.0)[1], 0.0, "it is lit by day");
    assert_eq!(by(place(std::f64::consts::PI - RING, 1.0, 0.0), 0.5, 1.0)[1], 0.0, "it lights the other pole");
}

/// IT NEVER FLASHES (docs/reference/findings/2026-12-23-flash-and-pattern-limits.md): over a whole storm its strength moves by less than a
/// hundredth in a second, and what a line of sight shows turns from brighter to darker, by a tenth or more, not even once in a second.
/// Seen red (run 51985496028) with storms that rise ten times as fast: "at 2 s it goes from 0.46184063 to 0.4754931 in a second".
#[test]
fn an_aurora_never_flashes() {
    let all = shipped();
    for look in [all.show, all.real] {
        let storm = f64::from(look.minutes) * 60.0;
        let (mut least, mut most) = (1.0f32, 0.0f32);
        for s in 0..(storm * 3.0) as usize {
            let (a, b) = (look.strength(s as f64), look.strength(s as f64 + 1.0));
            assert!((a - b).abs() < 0.01, "at {s} s it goes from {a} to {b} in a second");
            (least, most) = (least.min(a), most.max(a));
        }
        assert!((least - look.calm).abs() < 0.01 && most > look.calm + 0.5 * (look.storm - look.calm), "from {least} to {most}: no storm in {look:?}");
    }
    let module = Evaluator::parse(&shader()).expect("it parses");
    let sky = Sky(Evaluator::new(&module));
    for k in 0..5 {
        let turn = dice(k, 7) * 6.0;
        let eye = place(RING + 0.03, turn, 0.02);
        let north = P::new(-(RING + 0.03).cos() * turn.cos(), -(RING + 0.03).cos() * turn.sin(), (RING + 0.03).sin());
        let way = (eye.normalize() + north * (0.4 + dice(k, 8))).normalize();
        // Twelve looks a second for six seconds, all as shown on the screen.
        let seen: Vec<f32> = (0..72)
            .map(|i| 1.0 - (-1.55 * sky.light(eye, way, 1.0 / 900.0, [1.0, all.show.folds, all.show.rays, 30_000.0 + i as f32 / 12.0])[1]).exp())
            .collect();
        let (mut turns, mut low, mut high) = (0, seen[0], seen[0]);
        for v in &seen {
            (low, high) = (low.min(*v), high.max(*v));
            if high - v > 0.1 || v - low > 0.1 {
                turns += 1;
                (low, high) = (*v, *v);
            }
        }
        assert!(turns <= 4, "line {k} turned {turns} times in six seconds: {seen:?}");
    }
}

/// THE FILE'S NUMBERS: both sets are ones it can draw, the real one is calmer in everything, and the clock's own midnight is dark on both sides, so
/// that nobody sees the pattern begin again.
/// Seen red (run 51985496028) with the real folds at 1.2: "assertion failed: r.calm < s.calm", at the line that compares the two sets.
#[test]
fn both_sets_of_an_aurora_can_be_drawn() {
    let mut all = shipped();
    assert_eq!(all.uses, Uses::Show, "everybody sees the livelier one first");
    for l in [all.show, all.real] {
        assert!((0.0..=1.0).contains(&l.calm) && l.calm < l.storm && l.storm <= 1.0 && l.minutes >= 5.0, "{l:?}");
        assert!((0.0..=1.3).contains(&l.folds) && (0.0..=1.0).contains(&l.rays) && (0.05..=3.0).contains(&l.light), "{l:?}");
    }
    let (s, r) = (all.show, all.real);
    assert!(r.calm < s.calm && r.storm < s.storm && r.minutes > s.minutes && r.folds < s.folds && r.light < s.light);
    for uses in [Uses::Show, Uses::Real] {
        all.uses = uses;
        assert!(all.at(0.0).how[3] == 0.0 && all.at(86_399.0).how[3] == 0.0 && all.at(86_400.5).how[3] == 0.0, "it is seen at midnight");
        assert_eq!(all.at(43_200.0).how[3], all.look().light);
    }
}

/// The aurora as an eye sees it that is used to so little light, drawn by the pass's own function: from the ground, straight up, from the ship and
/// from afar; then a calm one, a storm, and the four places its look is checked from (tests/visual/vantages.json).
/// `just snapshot aurora`, or GitHub's pictures.yml.
#[cfg(feature = "native")]
#[test]
#[ignore = "draws pictures: just snapshot aurora"]
fn snapshot_aurora() {
    let Some(gpu) = crate::renderer::test_gpu::open(crate::renderer::test_gpu::Ask::new("aurora")) else {
        return eprintln!("no graphics card: no picture");
    };
    const SIZE: (u32, u32) = (1600, 900);
    let table = RegionKinds::from_ron(humanity_core::embedded_data::REGION_KINDS_RON).expect("the file reads");
    let mut regions = Vec::new();
    crate::renderer::env_regions::push_auroral_ovals(&mut regions, Some(&table), 6371.0);
    let rows = crate::renderer::env_regions::pack_all(&regions, regions.len());
    let look = crate::renderer::exposure::curve::Look::parse(humanity_core::embedded_data::LIGHTING_EXPOSURE_RON).expect("the eye's file reads");
    let src = [LATTICE, crate::renderer::tone_curve::WGSL, "
struct EnvRegion { dir_radius: vec4<f32>, kind_shape: vec4<f32>, params: vec4<f32> };
@group(0) @binding(14) var<storage, read> env_regions: array<EnvRegion>;
// Midnight on the side of the pole we look from.
fn true_sun() -> vec3<f32> { return vec3<f32>(0.0, 0.0, -1.0); }
", PART, "
// Where the eye is (radians from the pole, km up), where it looks (up, aside); how wide, the seconds; the aurora.
struct Seen { eye: vec4<f32>, more: vec4<f32>, how: vec4<f32> };
@group(1) @binding(0) var<uniform> told: array<Seen, 4>;
@group(1) @binding(1) var<storage, read_write> seen: array<vec4<f32>>;
@compute @workgroup_size(8, 8)
fn look(@builtin(global_invocation_id) at: vec3<u32>) {
    if (at.x >= 1600u || at.y >= 900u) { return; }
    let s = told[at.x / 800u + (at.y / 450u) * 2u];
    let p = (vec2<f32>(f32(at.x % 800u), f32(at.y % 450u)) + 0.5 - vec2<f32>(400.0, 225.0)) / 450.0;
    let up = vec3<f32>(0.0, cos(s.eye.x), sin(s.eye.x));
    let north = vec3<f32>(0.0, sin(s.eye.x), -cos(s.eye.x));
    let east = vec3<f32>(1.0, 0.0, 0.0);
    let level = north * cos(s.eye.w) + east * sin(s.eye.w);
    let ahead = level * cos(s.eye.z) + up * sin(s.eye.z);
    let right = east * cos(s.eye.w) - north * sin(s.eye.w);
    let over = up * cos(s.eye.z) - level * sin(s.eye.z);
    let rd = normalize(ahead * s.more.x + right * p.x - over * p.y);
    let rp = 1.0 / 1.03;
    let ro = up * (rp * (6371.0 + s.eye.y) / 6371.0);
    let tca = -dot(ro, rd);
    let d2 = dot(ro, ro) - tca * tca;
    var t1 = 10.0;
    var sky = vec3<f32>(0.0);
    if (d2 < rp * rp && tca > 0.0) {
        t1 = tca - sqrt(rp * rp - d2);
        // The dark ground under it.
        sky = vec3<f32>(0.5, 0.7, 1.0) * 4.0e-9;
    }
    let raw = aurora_emission(ro, rd, 0.0, t1, rp, 1.0 / (s.more.x * 450.0), s.how, s.more.y);
    let light = tone_curve_inverse(vec3<f32>(1.0) - exp(-raw)) * s.more.z + sky;
    seen[at.y * 1600u + at.x] = vec4<f32>(light, 1.0);
}
"].concat();
    let all = table.aurora;
    // `eye`: radians from the pole, km up, looking so far up and aside; `strong` 0 to 1.
    let draw = |name: &str, views: [([f32; 4], f32, f32, Uses); 4]| {
        let told: Vec<[f32; 4]> = views.iter().flat_map(|(eye, wide, strong, uses)| {
            let l = if *uses == Uses::Real { all.real } else { all.show };
            [*eye, [*wide, 30_100.0, look.aurora / crate::renderer::light::LUX_PER_UNIT, 0.0], [*strong, l.folds, l.rays, l.light]]
        }).collect();
        let seen = crate::renderer::test_pictures::computed(&gpu, src.clone(), bytemuck::cast_slice(&rows), &told, SIZE);
        crate::renderer::test_pictures::save(name, &seen, &look, SIZE);
    };
    let (show, real) = (Uses::Show, Uses::Real);
    let (some, storm) = (0.55, 1.0);
    let ground = [0.4415, 0.02, 0.33, 0.18];
    draw("aurora_1_from_the_ground", [(ground, 0.62, all.show.calm, show), (ground, 0.62, storm, show), ([0.4205, 0.02, 1.2, 0.18], 0.62, some, show), ([0.3965, 0.02, 1.5, 0.0], 0.62, storm, show)]);
    let from = |lat: f32, km: f32, off: f32| [(90.0 - lat).to_radians(), km, (off - 90.0).to_radians(), 0.0];
    draw("aurora_2_from_the_ship", [([0.478, 415.0, -0.33, 0.92], 0.8, some, show), ([0.478, 415.0, -0.33, 0.92], 0.8, storm, show), ([0.9, 4000.0, -0.62, 0.0], 1.2, some, show), ([0.9, 30_000.0, -1.3, 0.0], 2.4, storm, show)]);
    draw("aurora_3_vantages", [(from(62.0, 300.0, 75.0), 0.7, 0.8, show), (from(45.0, 600.0, 68.0), 0.7, 0.8, show), (from(42.0, 1200.0, 57.0), 0.7, 0.8, show), (from(62.0, 300.0, 75.0), 0.7, all.show.calm, show)]);
    draw("aurora_4_real", [(ground, 0.62, all.real.calm, real), (ground, 0.62, all.real.storm, real), ([0.478, 415.0, -0.33, 0.92], 0.8, all.real.calm, real), ([0.478, 415.0, -0.33, 0.92], 0.8, all.real.storm, real)]);
}
