//! Tests of path_stones.rs and of its shader, 87-path-stones.wgsl, run as it is by the shader interpreter: the
//! file's mistakes are named, the sidewalks lie on the ship's streets, neighboring towns differ, the glow lasts the
//! night, a sidewalk is as bright from far off as from near, one overhead passes the pixels smoothly, everybody sees
//! the same stones, and the patterns stay inside the limit on strong stripes. `snapshot_glow_stones` draws a ring's
//! streets on a graphics card (`just snapshot glow_stones`, or GitHub's pictures.yml).

use super::*;
use crate::renderer::exposure::curve::Look;
use crate::renderer::shader_loader::wgsl_eval::{Evaluator, Value};
use crate::renderer::test_pictures::{computed, cut, save};
use crate::renderer::tone_curve::tone_curve;
use humanity_ship::ring_plots::world_plan;
use humanity_ship::ship_gen::ShipPlan;
use humanity_ship::streets::{Streets, Way};
use humanity_terrain::plant_mesh::{PlantGlow, PlantVisualRegistry};

const SHIPPED: &str = humanity_core::embedded_data::MARKS_PATHS_RON;
const PART: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/87-path-stones.wgsl"));
const ROAD: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/87-road-paint.wgsl"));
const LINES: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/87-way-lines.wgsl"));

fn data_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn the_day() -> Sunline {
    Sunline::load(&data_dir()).expect("the sunline reads")
}

fn the_plan() -> ShipPlan {
    world_plan(&data_dir()).expect("the world ship generates").0
}

fn shipped() -> Paths {
    Paths::parse(SHIPPED).expect("the shipped paths read")
}

fn the_streets() -> Streets {
    Streets::load(&data_dir()).expect("the streets read")
}

/// Whether it is a square where two streets cross.
fn crosses(kind: Street) -> bool {
    matches!(kind, Street::MainCrossing | Street::Crossing)
}

/// Where along the avenues the planted strips are paved.
pub(in crate::engine) fn the_openings() -> &'static [(f32, f32)] {
    static OPEN: std::sync::OnceLock<Vec<(f32, f32)>> = std::sync::OnceLock::new();
    OPEN.get_or_init(|| the_streets().openings_m.iter().map(|o| (o.0 as f32, o.1 as f32)).collect())
}

/// Where a spot of a ring lies on the nearest stretch of a kind of street, along it and across it from its start; None when it
/// lies on none.
pub(in crate::engine) fn on_street(kind: Street, g: &RingGrid, along: f64, round: f64) -> Option<(f64, f64)> {
    let row = ((along - g.round_path_x(0)) / g.pair_pitch_m).floor() as i64;
    let path = (g.ways_round().evened(round) / g.block_pitch_m).round() as i64;
    (row - 1..=row + 1).flat_map(|r| (path - 1..=path + 1).map(move |k| (r, k))).find_map(|(r, k)| {
        let (a, b) = kind.starts(g, r, k)?;
        let (long, across) = if kind.runs_along() { (along - a, round - b) } else { (round - b, along - a) };
        ((-0.01..kind.long(g) + 0.01).contains(&long) && (-0.01..kind.wide(g) + 0.01).contains(&across)).then_some((long, across))
    })
}

/// The shipped file's first sidewalk of this kind of street.
fn walk(p: &Paths, street: Street) -> Sidewalk {
    *p.sidewalks.iter().find(|s| s.street == street).expect("one lies there")
}

/// How the grass beside the shipped file's streets glows.
fn the_glow(p: &Paths) -> PlantGlow {
    let plants = std::fs::read_to_string(data_dir().join("plants_visual.ron")).expect("the plants' file is there");
    let grass = p.grass.as_ref().expect("grass stands beside the streets");
    PlantVisualRegistry::from_ron(&plants).expect("it reads").glow(&grass.glow).expect("its row can be drawn").expect("the grass glows")
}

/// The shader's part with what it calls. With `rows` it reads those instead of the buffer, which the
/// interpreter has none of.
pub(in crate::engine) fn shader(rows: Option<&[[f32; 4]]>) -> String {
    let patterns = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/10-lighting-patterns.wgsl"));
    let cover = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/84-ground-cover.wgsl"));
    let mut part = PART.to_string();
    if let Some(rows) = rows {
        let all: Vec<String> = rows.iter().map(|r| format!("vec4<f32>({:?}, {:?}, {:?}, {:?})", r[0], r[1], r[2], r[3])).collect();
        for (read, instead) in [
            ("return bitcast<vec4<f32>>(surface_marks[i]);", format!("var rows = array<vec4<f32>, {}>({}); return rows[i];", rows.len(), all.join(", "))),
            ("let have = surface_marks[0];", "let have = vec4<u32>(0u, 0u, 1u, 0u);".to_string()),
        ] {
            assert_eq!(part.matches(read).count(), 1, "the part reads the buffer there: {read}");
            part = part.replace(read, &instead);
        }
    }
    [
        "@group(0) @binding(14) var<storage, read> surface_marks: array<vec4<u32>>;\n",
        cut(patterns, "const LATTICE_HASH_KX", "// FBM"),
        cut(cover, "struct Covered {", "// `v` turned"),
        &part,
        ROAD,
        LINES,
    ]
    .concat()
}

fn v2(a: f32, b: f32) -> Value {
    Value::vec(&[a, b])
}

fn dice(i: u32, k: u32) -> f32 {
    let mut h = i.wrapping_mul(0x9E37_79B9) ^ k.wrapping_mul(0x85EB_CA6B);
    h = (h ^ (h >> 16)).wrapping_mul(0x7FEB_352D);
    h = (h ^ (h >> 15)).wrapping_mul(0x846C_A68B);
    ((h ^ (h >> 16)) >> 8) as f32 / 16_777_216.0
}

/// Seen red (2026-12-25), while a stone might be wider than its square: "called `Result::unwrap_err()` on an `Ok` value".
#[test]
fn the_shipped_file_reads_and_a_broken_one_says_why() {
    let p = shipped();
    assert!(!p.sidewalks.is_empty() && p.stones.iter().all(|s| s.sums[0] > 0.0));
    for (from, to, says) in [
        ("id: \"aqua\", cell_m: 0.038", "id: \"aqua\", cell_m: 0.0", "aqua: cell_m"),
        ("id: \"aqua\", cell_m: 0.038, stone_m: (0.012, 0.034)", "id: \"aqua\", cell_m: 0.038, stone_m: (0.012, 0.05)", "stone_m"),
        ("0.90), 0.04)", "0.90), 0.4)", "shares"),
        ("id: \"meadow\"", "id: \"aqua\"", "twice"),
        ("(0.80, 0.26, 0.17), (0.80, 0.52, 0.13) ]", "(0.80, 0.26, 0.17) ]", "by_day"),
        ("middle_m: 10.5, wide_m: 1.9", "middle_m: 10.5, wide_m: 0.0", "wide_m"),
        ("    towns: 8,", "    towns: 0,", "towns"),
        ("stones: \"violet\", pattern: Drifts", "stones: \"gravel\", pattern: Drifts", "gravel"),
        ("stones: \"ember\", pattern: Drifts, thick: (0.10, 0.92)", "stones: \"ember\", pattern: Drifts, thick: (0.95, 0.92)", "thick"),
        ("street: Crossing, across: (6.0, 7.5)", "street: Crossing, across: (7.5, 6.0)", "across"),
        ("across: (5.70, 5.80), along: (6.25, -3.4), dashes: (4.5, 0.1), color: (0.70, 0.72, 0.70), hides: 1.0, rough: 0.25, gives_back: 60.0", "across: (5.70, 5.80), along: (6.25, -3.4), dashes: (4.5, 0.1), color: (0.70, 0.72, 0.70), hides: 1.0, rough: 0.25, gives_back: 900.0", "gives_back"),
        ("across: (3.0, 8.5), along: (-3.0, -0.6), bars: (1.1, 0.56)", "across: (3.0, 8.5), along: (-3.0, -0.6), bars: (1.1, 1.5)", "bars"),
        ("across: (5.08, 5.92)", "across: (5.92, 5.08)", "grass: up to"),
        ("per_m2: 110.0", "per_m2: 0.0", "grass: per_m2"),
    ] {
        assert_eq!(SHIPPED.matches(from).count(), 1, "{from}");
        let why = Paths::parse(&SHIPPED.replace(from, to)).unwrap_err();
        assert!(why.contains(says), "{to}: {why}");
    }
}

/// THEY STAY LIT ALL NIGHT (the operator, 2026-12-24: "they need to stay visible"): brightest at dusk, slowly down to
/// about a third, there until morning, and no step at any minute.
/// Seen red (2026-12-25), when a tenth of the file's share was held till morning: "and at dusk: 0.6310526".
#[test]
fn the_glow_lasts_the_night() {
    let day = the_day();
    for s in &shipped().stones {
        let at = |h: f32| s.glow_left(&day, h.rem_euclid(24.0));
        assert_eq!(at(12.0), 1.0, "full by day");
        assert!(at(day.dusk_h) > 0.9, "and at dusk: {}", at(day.dusk_h));
        let (from, to) = (day.dusk_h + day.ramp_h, 24.0 + day.dawn_h - day.ramp_h);
        let night: Vec<f32> = (0..=100).map(|i| at(from + (to - from) * i as f32 / 100.0)).collect();
        assert!(night.windows(2).all(|w| w[1] <= w[0]), "it only fades");
        assert!((0.3..0.4).contains(&night[100]), "about a third is left in the morning: {}", night[100]);
        for m in 0..1440 {
            let (a, b) = (at(m as f32 / 60.0), at((m + 1) as f32 / 60.0));
            assert!((a - b).abs() < 0.06, "minute {m}: {a} then {b}");
        }
    }
}

/// THE LATTICE IS THE SHIP'S: each stretch of street starts where the ship's own floor has it, a town's own street and the ones
/// round the far side of the ring too, and the shader finds the same ones round a spot.
/// Seen red (2026-12-25), with a street round the ring begun inside its avenue: "Round by path 0 starts at 296, 4.6".
#[test]
fn the_streets_lie_where_the_ship_has_them() {
    let (plan, _, floor) = world_plan(&data_dir()).expect("the world ship generates");
    let g = &plan.rings[0].grid;
    let ways = g.ways_round();
    let (street_x, pitch) = floor.streets_x();
    assert!((street_x - floor.ends_x[0] - g.round_path_x(0)).abs() < 0.01 && (pitch - g.pair_pitch_m).abs() < 1.0e-6);
    let day = the_day();
    for path in [0i64, 1, 7, 8, 29, 32, 45, 63] {
        let plate = floor.plate(path * (ways.per + 1));
        let kind = if ways.is_town(path) { Street::Main } else { Street::Avenue };
        assert!(kind == Street::Main || path % 8 != 0, "every eighth is a town's own");
        let (along, round) = kind.starts(g, 4, path).expect("it is there");
        let wide = plate.z[1] - plate.z[0];
        // The ring's blocks share out what the last one would lack, a millimetre a path.
        assert!((wide - kind.wide(g)).abs() < 0.005, "path {path} is {wide} m wide, not {}", kind.wide(g));
        let wide = kind.wide(g);
        assert!((plate.turn * g.radius_m - wide / 2.0 - round).abs() < 0.01, "path {path} starts at {round}, the floor's at {}", plate.turn * g.radius_m - wide / 2.0);
        // The street round the ring starts at its far edge, and the crossing where it does.
        let square = if kind == Street::Main { Street::MainCrossing } else { Street::Crossing };
        for (other, from) in [(Street::Round, round + wide), (square, round)] {
            let (a, r) = other.starts(g, 4, path).expect("it is there");
            assert!((a - along + g.round_path_m).abs() < 1.0e-6 && (r - from).abs() < 1.0e-6, "{other:?} by path {path} starts at {a}, {r}");
        }
        // As the shader has it, for an eye some way off.
        for (eye_along, eye_round) in [(along + 3.0, round + 1.0), (along - 700.0, round + 450.0)] {
            let here = seen_from(&plan, &day, 1.7, eye_along, eye_round);
            let [about, on] = here.rings[0].lattice();
            let module = Evaluator::parse(&shader(None)).expect("the part parses");
            let ev = Evaluator::new(&module);
            for (off_along, off_round) in [(20.0, 1.3), (61.0, wide - 0.2), (65.0, wide + 30.0), (67.9, wide + 0.4), (2.0, -0.4)] {
                let at = [along + off_along - eye_along, round + off_round - eye_round].map(|v| v as f32);
                let Value::Composite(got) = ev.call("path_streets", vec![Value::vec(&about), Value::vec(&on), v2(at[0], at[1])]).expect("path_streets runs") else { panic!("a struct") };
                let n = |i: usize| f64::from(got[i].floats().unwrap()[0]);
                let nth = got[6].floats().unwrap();
                let near = |a: f64, b: f64, what: &str| assert!((a - b).abs() < 2.0e-3, "path {path}, {off_along} m along and {off_round} m round: {what} is {a}, not {b}");
                assert_eq!(matches!(got[0], Value::Bool(true)), kind == Street::Main);
                near(n(1), off_round - wide / 2.0, "across the avenue");
                near(n(2), off_along - kind.long(g) / 2.0, "along it");
                // The crossing at the end of the stretch is nearer from past its middle on.
                let end = if off_along > kind.long(g) / 2.0 { 1.0 } else { 0.0 };
                near(n(3), off_along + g.round_path_m / 2.0 - end * g.pair_pitch_m, "across the street round the ring");
                let block = Street::Round.long(g) / 2.0;
                near(n(4), if off_round > wide / 2.0 { off_round - wide - block } else { off_round + block }, "along that");
                let of = |v: f32| (f64::from(v)).rem_euclid(g.blocks as f64);
                near(of(nth[1]), path as f64, "which avenue");
                near(f64::from(nth[2]), 4.0, "which stretch");
                near(f64::from(nth[0]), 4.0 + end, "which street round the ring");
                near(of(nth[3]), (path as f64 - if off_round > wide / 2.0 { 0.0 } else { 1.0 }).rem_euclid(g.blocks as f64), "which block");
            }
        }
    }
}

/// The bands a kind of street is laid in: from, to, and the look (data/ship/streets.ron); none is the ring's own grass.
fn bands(kind: Street, g: &RingGrid) -> Vec<(f32, f32, String)> {
    let s = the_streets();
    let way = match kind {
        Street::Main | Street::MainCrossing => Way::TownAvenue,
        Street::Avenue | Street::Crossing => Way::Avenue,
        Street::Round => Way::Street,
    };
    let looks = s.looks();
    s.laid(way, kind.wide(g)).iter().map(|b| (b.from as f32, b.to as f32, b.look.map_or(String::new(), |l| looks[l].to_string()))).collect()
}

/// EVERYTHING LIES ON WHAT IT IS MEANT FOR, as data/ship/streets.ron lays the streets: the stones and the lines on the
/// sidewalks, along the edges of the lane that walkers and carts share, the grass in the planted strips, and the drawings on the
/// roads, between the painted lines.
/// Seen red (2026-12-25), with a strip moved 15 cm in the file: "a strip of drawings from 1.9 to 3.65 m across a Avenue
/// street lies on none of its ["street_road"]".
#[test]
fn everything_lies_on_the_streets_own_bands() {
    let (plan, p) = (the_plan(), shipped());
    let g = &plan.rings[0].grid;
    let within = |kind: Street, (from, to): (f32, f32), looks: &[&str], what: &str| {
        let of = bands(kind, g);
        assert!(of.iter().any(|b| looks.contains(&b.2.as_str()) && b.0 - 0.001 <= from && to <= b.1 + 0.001), "{what} from {from} to {to} m across a {kind:?} street lies on none of its {looks:?}: {of:?}");
    };
    let walked = |kind: Street| if kind == Street::Round { ["street_road"] } else { ["street_sidewalk"] };
    for w in &p.sidewalks {
        within(w.street, (w.middle_m - w.wide_m / 2.0, w.middle_m + w.wide_m / 2.0), &walked(w.street), "a bed of stones");
    }
    let ways = p.ways.as_ref().expect("lines are shipped");
    for (kind, lanes) in [(Street::Main, &ways.main_m), (Street::Avenue, &ways.avenue_m), (Street::Round, &ways.round_m)] {
        lanes.iter().for_each(|m| within(kind, (m - 0.085, m + 0.085), &walked(kind), "a line"));
    }
    for s in &p.grass.as_ref().expect("grass is shipped").strips {
        within(s.street, s.across, if s.street == Street::Round { &[""] } else { &["street_strip"] }, "a strip of grass");
    }
    for s in &p.art.as_ref().expect("drawings are shipped").strips {
        within(s.street, s.across, &["street_road"], "a strip of drawings");
        for r in p.roads.iter().filter(|r| r.street == s.street && r.bars.0 == 0.0) {
            assert!(r.across.1 <= s.across.0 || r.across.0 >= s.across.1, "{r:?} runs through the drawings");
        }
    }
}

/// Every pattern melts into its own average: as many stones on a stretch of sidewalk seen from far as from near. Were one off,
/// its town would grow brighter or dimmer as you come up to it.
/// Seen red (2026-12-25), with the flowers closer together than their average is for: "Mandalas: 0.32192984 of the squares
/// hold a stone, and 0.27561677 from far off".
#[test]
fn a_pattern_holds_as_many_stones_from_far_as_from_near() {
    let p = shipped();
    let module = Evaluator::parse(&shader(None)).expect("the part parses");
    let ev = Evaluator::new(&module);
    let half = [walk(&p, Street::Main).wide_m * 0.5, 100.0];
    for pattern in [Pattern::Drifts, Pattern::Swirls, Pattern::Waves, Pattern::Sunflowers, Pattern::Mandalas] {
        let thick = p.deals.iter().find(|d| d.pattern == pattern).expect("a town is dealt it").thick;
        let holds = |pixel: f32| {
            // A net of places over 180 m, a little askew so that no pattern keeps step with it.
            let at = |i: u32| v2(((i % 24) as f32 + 0.5) / 12.0 * half[0] - half[0], (i as f32 + 0.5) / 9600.0 * 180.0 - 90.0);
            let share = |i| {
                let args = vec![Value::vec(&[0.0, 0.0, thick.0, thick.1]), Value::U32(pattern as u32), at(i), v2(half[0], half[1]), v2(pixel, pixel), Value::F32(0.3)];
                ev.call("path_share", args).expect("path_share runs").floats().unwrap()[0]
            };
            (0..9600).map(share).sum::<f32>() / 9600.0
        };
        let (near, far) = (holds(0.001), holds(3.0));
        assert!((far / near - 1.0).abs() < 0.05, "{pattern:?}: {near} of the squares hold a stone, and {far} from far off");
    }
}

/// Neighboring towns never look the same, the last and the first of a ring too, and the game starts in the first deal.
/// Seen red (2026-12-25), when only the first town was looked at: "ring 0, town 1: [0, 3, 3, 6, 4, 2, 2, 2]".
#[test]
fn neighboring_towns_differ() {
    let p = shipped();
    assert_eq!(p.dealt(0)[0], 0);
    let mut seen = std::collections::BTreeSet::new();
    for ring in 0..50 {
        let d = p.dealt(ring);
        assert_eq!(d.len(), p.towns as usize);
        for t in 0..d.len() {
            assert_ne!(d[t], d[(t + 1) % d.len()], "ring {ring}, town {t}: {d:?}");
        }
        seen.extend(d);
    }
    assert_eq!(seen.len(), p.deals.len(), "every deal is dealt somewhere");
}

/// THE SAME LIGHT FROM NEAR AND FAR: with a pixel far smaller than a stone, as wide as one, and many squares wide,
/// a sidewalk sends what its stones add up to. Were they to differ, a dim band would walk along it ahead of you.
/// Seen red (2026-12-25), with a quarter less of the average: "pattern 0, a pixel [0.9, 0.9] squares wide: 0.7509877 of the
/// light there is".
#[test]
fn a_sidewalk_is_as_bright_from_far_off_as_from_near() {
    let p = shipped();
    let kind = p.stones[0].rows(1.0);
    let half = [walk(&p, Street::Main).wide_m * 0.5, 34.0];
    let level = |pattern: u32, pixel: [f32; 2], n: u32| {
        let module = Evaluator::parse(&shader(Some(&kind))).expect("the part parses");
        let ev = Evaluator::new(&module);
        let (mut sent, mut wanted) = (0.0, 0.0);
        for i in 0..n {
            let at = v2((dice(i, 1) - 0.5) * 1.8, (dice(i, 2) - 0.5) * 60.0);
            let town = Value::vec(&[0.0, 0.0, 0.12, 0.92]);
            let share = ev.call("path_share", vec![town, Value::U32(pattern), at.clone(), v2(half[0], half[1]), v2(pixel[0], pixel[1]), Value::F32(0.3)]).expect("path_share runs").floats().unwrap()[0];
            let args = vec![Value::U32(0), Value::F32(share), at, v2(pixel[0], 0.0), v2(0.0, pixel[1]), Value::F32(1.0), Value::Vector(vec![Value::I32(0), Value::I32(0)])];
            let Value::Composite(light) = ev.call("path_light", args).expect("path_light runs") else { panic!("a struct") };
            sent += light[0].floats().unwrap()[..3].iter().sum::<f32>();
            wanted += share * kind[3][2] * kind[4][..3].iter().sum::<f32>();
        }
        sent / wanted
    };
    let cell = kind[0][0];
    std::thread::scope(|s| {
        let runs = [([0.05, 0.05], 8000), ([0.35, 0.35], 6000), ([0.2, 0.7], 6000), ([0.9, 0.9], 4000), ([2.0, 2.0], 4000), ([0.5, 6.0], 4000), ([30.0, 30.0], 500)];
        let all: Vec<_> = runs.iter().flat_map(|r| [(0, *r), (1, *r)]).map(|(pattern, (cells, n))| (pattern, cells, s.spawn(move || level(pattern, cells.map(|c| c * cell), n)))).collect();
        for (pattern, cells, run) in all {
            let got = run.join().expect("it runs");
            assert!((got - 1.0).abs() < 0.17, "pattern {pattern}, a pixel {cells:?} squares wide: {got} of the light there is");
        }
    });
}

fn no_doors() -> &'static Places {
    static NONE: std::sync::OnceLock<Places> = std::sync::OnceLock::new();
    NONE.get_or_init(Places::new)
}

/// The eye `up` metres over the floor of the first ring, `along` it from its fore end and `round` it, with everything
/// it is told: the axis along +X, straight down at the eye -Y.
fn seen_from<'a>(plan: &'a ShipPlan, day: &'a Sunline, up: f64, along: f64, round: f64) -> Here<'a> {
    let g = &plan.rings[0].grid;
    Here { eye: Vec3::ZERO, along: Vec3::X, down: Vec3::NEG_Y, out_m: g.radius_m - up, rings: vec![RingHere { from_m: -along, round_m: round, grid: g, doors: no_doors() }], day, hour: 0.0, open: the_openings(), now_s: None }
}

/// What lies on the floor at `along` and `round` from the eye, to a pixel `wide` metres wide, as the shader
/// answers: the ground with it on, what that sends, how it leans, what it gives back.
fn laid_at(ev: &Evaluator, here: &Here, along: f64, round: f64, wide: f32) -> Vec<Value> {
    let radius = here.rings[0].grid.radius_m;
    let (sin, cos) = (round / radius).sin_cos();
    // With +X along and -Y down, round the ring is down x along: +Z.
    let p = [along as f32, (here.out_m - radius * cos) as f32, (radius * sin) as f32];
    let up = [0.0, cos as f32, -sin as f32];
    let side = [0.0, sin as f32 * wide, cos as f32 * wide];
    let v = |a: [f32; 3]| Value::vec(&a);
    // As light as the ship's own roads.
    let base = Value::Composite(vec![v([0.16; 3]), v(up), Value::F32(0.0), Value::F32(0.8), Value::F32(1.0), v([0.04; 3])]);
    let Value::Composite(laid) = ev.call("path_stones", vec![v(p), v(up), v(up), v([wide, 0.0, 0.0]), v(side), base]).expect("path_stones runs") else { panic!("a struct") };
    laid
}

/// What the floor sends there, and the color it has.
fn floor_at(ev: &Evaluator, here: &Here, along: f64, round: f64, wide: f32) -> ([f32; 3], [f32; 3]) {
    let laid = laid_at(ev, here, along, round, wide);
    let Value::Composite(on) = &laid[0] else { panic!("a struct") };
    let three = |v: &Value| <[f32; 3]>::try_from(v.floats().unwrap()).unwrap();
    (three(&laid[1]), three(&on[0]))
}

/// EVERYBODY SEES THE SAME STONES: a spot of Main Street, or of another avenue, has the same light and the same color for an
/// eye that stands on it, one some way off and one on the far side of the ring, and the road beside it has none for any.
/// Seen red (2026-12-25), when the stones were numbered from the eye and not from the ring's first street: "spot 8:
/// ([1.8265561e-7, 4.9247074e-6, 1.5717904e-5]".
#[test]
fn everybody_sees_the_same_stones() {
    let (plan, day, p) = (the_plan(), the_day(), shipped());
    std::thread::scope(|s| {
        for (kind, path) in [(Street::Main, 0), (Street::Avenue, 3)] {
            let (plan, day, p) = (&plan, &day, &p);
            s.spawn(move || the_same_stones(plan, day, p, kind, path));
        }
    });
}

fn the_same_stones(plan: &ShipPlan, day: &Sunline, p: &Paths, kind: Street, path: i64) {
    let g = &plan.rings[0].grid;
    let w = walk(p, kind);
    let (start, edge) = kind.starts(g, 5, path).expect("it is there");
    let along = start + kind.long(g) / 2.0;
    let round = edge + f64::from(w.middle_m);
    let eyes = [(1.7, along, round), (1.7, along - 431.0, round + 333.0), (40.0, along + 12.0, round - 0.5 * std::f64::consts::TAU * g.radius_m + 100.0)];
    const SPOTS: u32 = 200;
    let mut lit = 0;
    let told: Vec<Vec<([f32; 3], [f32; 3])>> = eyes.iter().map(|&(up, a, r)| {
        let here = seen_from(plan, day, up, a, r);
        let module = Evaluator::parse(&shader(Some(&p.rows(&here, None, &[], &[])))).expect("the part parses");
        let ev = Evaluator::new(&module);
        let turn = std::f64::consts::TAU * g.radius_m;
        let to = |s: f64| (s - r) - ((s - r) / turn).round() * turn;
        assert_eq!(floor_at(&ev, &here, along - a, to(round + f64::from(w.wide_m)), 0.004).0, [0.0; 3], "the road has none");
        (0..SPOTS).map(|i| floor_at(&ev, &here, along - a + 0.013 * f64::from(i), to(round + 0.007 * f64::from(i)), 0.004)).collect()
    }).collect();
    for i in 0..SPOTS as usize {
        let near = told[0][i];
        lit += u32::from(near.0[1] > 0.3 * p.stones[0].rows(1.0)[0][3] * 0.35);
        // 431 m off, a number of 32 bits still tells a spot to a tenth of a millimetre.
        for k in 0..3 {
            assert!((near.0[k] - told[1][i].0[k]).abs() < 0.12 * near.0[k].max(1.0e-4), "spot {i}: {near:?} and {:?}", told[1][i]);
            assert!((near.1[k] - told[1][i].1[k]).abs() < 0.03, "spot {i}: {near:?} and {:?}", told[1][i]);
        }
    }
    assert!(lit > 3, "the spots have stones among them: {lit}");
    // Half a ring away it is to a millimetre or so: the same path, if not the same edge of a stone.
    let sum = |t: &[([f32; 3], [f32; 3])]| t.iter().map(|s| s.0[1]).sum::<f32>();
    assert!((sum(&told[2]) / sum(&told[0]) - 1.0).abs() < 0.35, "{} and {}", sum(&told[2]), sum(&told[0]));
}

/// THE GRASS GLOWS THE SAME NEAR AND FAR. Past the last tufts the ground sends what they would: the glowing leaf the
/// file's numbers come to is the leaf of the tufts that are drawn, added up from their mesh with the shader's own
/// `grass_tip`; under the eye the ground sends nothing, far off all of it, and by day nothing at all.
/// Seen red (2026-12-25), with half of the tufts left at 12 m in the shader alone: "7 m off 0.9166666 of the tufts are
/// drawn, not 0.8851852".
#[test]
fn the_ground_shines_as_the_tufts_do() {
    use humanity_terrain::grass::{grass_detail_for, grass_ramp_at, grass_tiller_mesh_at, GRASS_FAR_M, GRASS_MID_FRACTION, GRASS_MID_M};
    let (plan, day, p) = (the_plan(), the_day(), shipped());
    let (grass, glow) = (p.grass.as_ref().unwrap(), the_glow(&p));
    let module = Evaluator::parse(&shader(None)).expect("the part parses");
    let ev = Evaluator::new(&module);
    let float = |f: &str, a: &[f32]| ev.call(f, a.iter().map(|v| Value::F32(*v)).collect()).expect("it runs").floats().unwrap()[0];
    for (quality, within) in [(0.6, 0.05), (1.0, 0.1), (0.1, 0.25)] {
        let (mesh, _) = grass_tiller_mesh_at(grass_detail_for(quality));
        let lit: f32 = mesh.indices.chunks(3).map(|t| {
            let c = [0, 1, 2].map(|k| Vec3::from(mesh.vertices[t[k] as usize].position));
            let area = (c[1] - c[0]).cross(c[2] - c[0]).length() * 0.5;
            // Over the triangle, a hundred spots of it.
            let at = |i: usize| ((i % 10) as f32 / 10.0 + 0.05, (i / 10) as f32 / 10.0 + 0.05);
            let tip = |i: usize| {
                let (u, v) = at(i);
                let (u, v) = if u + v > 1.0 { (1.0 - u, 1.0 - v) } else { (u, v) };
                float("grass_tip", &[(c[0] + (c[1] - c[0]) * u + (c[2] - c[0]) * v).y])
            };
            area * (0..100).map(tip).sum::<f32>() / 100.0
        }).sum::<f32>() * 0.5;
        assert!((lit / TIP_AREA - 1.0).abs() < within, "at quality {quality} a tuft has {lit} square metres that glow, not {TIP_AREA}");
    }
    for i in 0..30 {
        let d = i as f32;
        let want = if d <= GRASS_MID_M { grass_ramp_at(d) } else { (GRASS_MID_FRACTION * (1.0 - (d - GRASS_MID_M) / (GRASS_FAR_M - GRASS_MID_M))).max(0.0) };
        let got = float("road_tufts", &[d, GRASS_FAR_M]);
        assert!((got - want).abs() < 1.0e-3, "{d} m off {got} of the tufts are drawn, not {want}");
    }
    // The middle of Main Street's strip, straight under an eye this far up, so far along: between two places where it is paved,
    // and in one.
    let g = &plan.rings[0].grid;
    let s = grass.strips.iter().find(|s| s.street == Street::Main).expect("Main Street has one");
    let (start, edge) = Street::Main.starts(g, 5, 8).expect("it is there");
    let (planted, paved) = (start + 9.0, start + 34.0);
    let open = |along: f64| the_openings().iter().any(|o| (o.0..o.1).contains(&((along - start + g.round_path_m) as f32)));
    assert!(!open(planted) && open(paved));
    let round = edge + f64::from(s.across.0 + s.across.1) / 2.0;
    let sends_at = |along: f64, up: f64, hour: f32| {
        let here = Here { hour, ..seen_from(&plan, &day, up, along, round) };
        let now = GrassNow { far_m: GRASS_FAR_M, ..GrassNow::at(Some(&glow), &day, hour, 1.0, (1.0, 0.6)) };
        let module = Evaluator::parse(&shader(Some(&p.rows(&here, Some(&now), &[], &[])))).expect("the part parses");
        floor_at(&Evaluator::new(&module), &here, 0.0, 0.0, 0.01).0
    };
    let sends = |up: f64, hour: f32| sends_at(planted, up, hour);
    assert_eq!(sends_at(paved, 40.0, 0.0), [0.0; 3], "where the strip is paved nothing grows");
    assert_eq!(sends(1.7, 0.0), [0.0; 3], "underfoot the tufts are there");
    assert_eq!(sends(40.0, 12.0), [0.0; 3], "nothing glows at noon");
    let far = sends(40.0, 0.0);
    let nits = light::luminance(far) * light::LUX_PER_UNIT;
    let want = glow.nits * (1.0 - (-grass.leaf()).exp());
    assert!((nits / want - 1.0).abs() < 0.02, "{nits} nits from far above, not {want}");
    assert!(nits > 0.03 * glow.nits, "enough to be seen: {nits}");
}

/// A TUFT GLOWS AND A LAWN DOES NOT. What says how bright a tuft's tips are says of a lawn how far its patch has come or gone, so
/// a lawn that asked for the glow would light up patch by patch as you walk.
#[test]
fn a_lawn_never_glows() {
    let module = Evaluator::parse(&shader(None)).expect("the part parses");
    let ev = Evaluator::new(&module);
    let glow = |lawn: bool, bright: f32, high: f32| ev.call("grass_glow", vec![Value::Bool(lawn), v2(bright, high)]).expect("grass_glow runs").floats().unwrap()[0];
    assert!((glow(false, 0.8, 0.95) - 0.8).abs() < 1.0e-6 && glow(false, 0.8, 0.1) == 0.0, "a tuft's tips glow, and its foot does not");
    for coming in [-1.0, -0.4, 0.0, 0.3, 1.0] {
        assert_eq!(glow(true, coming, 1.0), 0.0, "a lawn whose patch has come this far glows: {coming}");
    }
}

/// THE LAND OVERHEAD IS A FINE NET THAT DOES NOT FLICKER. Seen from afar a sidewalk is thinner than a pixel. Along a
/// line across the ring's round streets, the pixels together send what the sidewalks in them send, wherever the pixels
/// happen to lie, and as the eye drifts a twentieth of a pixel a frame no pixel jumps.
/// Seen red (2026-12-24), when the sums ran from the ring's first street on and 32 bits lost them on its far side: "a pixel
/// 0.9 m wide, frame 0: the line sends 0 of what lies in it".
#[test]
fn a_sidewalk_overhead_passes_the_pixels_smoothly() {
    let (plan, day, p) = (the_plan(), the_day(), shipped());
    let g = &plan.rings[0].grid;
    let here = seen_from(&plan, &day, 1.7, g.length_m / 2.0, 60.0);
    let module = Evaluator::parse(&shader(Some(&p.rows(&here, None, &[], &[])))).expect("the part parses");
    let kinds: Vec<_> = p.stones.iter().map(|s| s.rows(s.glow_left(&day, 0.0))).collect();
    // The far side of the ring, past an avenue and well before the next, and which town that is.
    let blocks = g.blocks as f64;
    let far = g.ways_round().from_evened(((blocks / 2.0).floor() + 0.2) * g.block_pitch_m);
    let town = &p.deals[p.dealt(0)[((((blocks / 2.0).floor() + 0.5) / blocks * f64::from(p.towns) + 0.5).floor()) as usize % p.towns as usize]];
    let kind = kinds[p.kind(town).unwrap()];
    // Drifts, melted into their average as the shader does.
    let thick = 0.5 * (0.2 + 1.4 * { let t = (0.5f32 - 0.3) / 0.42; t * t * (3.0 - 2.0 * t) });
    let share = town.thick.0 + (town.thick.1 - town.thick.0) * thick;
    let of_street: f32 = p.sidewalks.iter().filter(|w| w.street == Street::Round).map(|w| w.wide_m).sum();
    std::thread::scope(|s| {
        for wide in [0.9f32, 4.1] {
            let (module, here) = (&module, &here);
            s.spawn(move || {
                let ev = Evaluator::new(module);
                let n = (g.pair_pitch_m * 2.0 / f64::from(wide)).round() as usize;
                let step = g.pair_pitch_m * 2.0 / n as f64;
                let line = |off: f64, round: f64| -> Vec<f32> { (0..n).map(|i| floor_at(&ev, here, -300.0 + (i as f64 + off) * step, round, wide).0[1]).collect() };
                let wanted = 2.0 * of_street * share * kind[3][2] * kind[4][1] * kind[0][3] / step as f32;
                // Their patches differ from place to place: the average of many lines, half a block of them.
                let sent = (0..30).map(|i| line(0.0, far - 60.0 + 4.5 * f64::from(i)).iter().sum::<f32>()).sum::<f32>() / 30.0;
                assert!((sent / wanted - 1.0).abs() < 0.2, "a pixel {wide} m wide: a line sends {} of what lies in it", sent / wanted);
                let (mut before, mut most, mut peak) = (None::<Vec<f32>>, 0.0f32, 0.0f32);
                let first: f32 = line(0.0, far - 60.0).iter().sum();
                for f in 0..21 {
                    let now = line(f64::from(f) * 0.05, far - 60.0);
                    let all: f32 = now.iter().sum();
                    assert!((all / first - 1.0).abs() < 0.04, "a pixel {wide} m wide, frame {f}: the line's light goes to {} of what it was", all / first);
                    peak = now.iter().fold(peak, |a, b| a.max(*b));
                    if let Some(b) = &before {
                        most = now.iter().zip(b).fold(most, |m, (x, y)| m.max((x - y).abs()));
                    }
                    before = Some(now);
                }
                // A pixel's soft edge gives a line a twentieth more or less at most; of a street's two, 3.2 m apart, both
                // at once, on a brightest of 1.2 lines when a pixel is as wide as here: 8.2 in a hundred.
                assert!(peak > 0.0 && most < 0.09 * peak, "a pixel {wide} m wide jumps by {} of the brightest", most / peak);
            });
        }
    });
}

/// WHAT IS PAINTED LIES WHERE IT IS MEANT TO: on its street's road, or on the walkers' way across one, off the stones. And no
/// crossing is more than five bars, so that however close it is, it is not a strong pattern (BT.1702-3 counts more than five
/// pairs of light and dark).
/// Seen red (2026-12-25), with a crossing moved half a metre in the file: "leaves [(0.0, 2.0), (9.5, 11.5)]".
#[test]
fn the_paint_lies_on_the_roads() {
    let (plan, p) = (the_plan(), shipped());
    let g = &plan.rings[0].grid;
    let bars = |apart: f32, long: f32| if apart > 0.0 { (long / apart - 0.01).ceil() } else { 1.0 };
    for r in &p.roads {
        let long = r.street.long(g) as f32;
        // As the shader counts back from the end.
        let from = r.along.0 + if r.along.0 < 0.0 { long } else { 0.0 };
        let to = r.along.1 + if r.along.1 <= 0.0 { long } else { 0.0 };
        assert!(from >= 0.0 && from < to && to <= long, "{r:?} runs from {from} to {to} of {long}");
        // From curb to curb; where two streets cross, the sidewalks' own width.
        let of = bands(r.street, g);
        let place = if !crosses(r.street) {
            let road: Vec<_> = of.iter().filter(|b| b.2 == "street_road").collect();
            vec![(road[0].0, road[road.len() - 1].1)]
        } else {
            of.iter().filter(|b| b.2 == "street_sidewalk").map(|b| (b.0, b.1)).collect()
        };
        assert!(place.iter().any(|b| b.0 - 0.001 <= r.across.0 && r.across.1 <= b.1 + 0.001), "{r:?} leaves {place:?}");
        let wide = r.across.1 - r.across.0;
        assert!(wide < 0.3 || bars(r.bars.0, wide).max(bars(r.dashes.0, to - from)) <= 5.0, "{r:?} is more than five stripes");
    }
    assert!(p.roads.iter().any(|r| r.gives_back > 0.0));
}

/// A STREET READS AS ONE: across a town's own street the road is dark, its side lines white, the dashes in its middle yellow with
/// road between them, a reflector stands between two dashes and gives light back, and the bars of a crossing lie at its end.
/// Seen red (2026-12-25), when a line's roughness was multiplied by where the grass's rows lie: "what lies 3.17 m across and
/// 8 m along is 59.94115 rough".
#[test]
fn main_street_has_its_lines() {
    let (plan, day, p) = (the_plan(), the_day(), shipped());
    let g = &plan.rings[0].grid;
    let (start, edge) = Street::Main.starts(g, 3, 0).expect("it is there");
    let here = seen_from(&plan, &day, 1.7, start, 0.0);
    let module = Evaluator::parse(&shader(Some(&p.rows(&here, None, &[], &[])))).expect("the part parses");
    let ev = Evaluator::new(&module);
    // What lies `across` the street and `on` metres along it: its color, and what it gives back. How rough it is stays a share.
    let at = |across: f64, on: f64| {
        let laid = laid_at(&ev, &here, on, edge + across, 0.004);
        let Value::Composite(of) = &laid[0] else { panic!("a struct") };
        let rough = of[3].floats().unwrap()[0];
        assert!((0.2..=1.0).contains(&rough), "what lies {across} m across and {on} m along is {rough} rough");
        (<[f32; 3]>::try_from(of[0].floats().unwrap()).unwrap(), laid[3].floats().unwrap()[0])
    };
    let mean = |across: f64, from: f64, to: f64| {
        let all: Vec<[f32; 3]> = (0..24).map(|i| at(across, from + (to - from) * f64::from(i) / 23.0).0).collect();
        [0, 1, 2].map(|k| all.iter().map(|c| c[k]).sum::<f32>() / 24.0)
    };
    let road = mean(4.5, 8.0, 12.0);
    for across in [3.17, 8.33] {
        let line = mean(across, 8.0, 12.0);
        assert!(line[1] > 2.5 * road[1] && line[2] > 0.8 * line[0], "the side line at {across} is white: {line:?}");
    }
    let dash = mean(5.75, 5.4, 7.1);
    assert!(dash[0] > 2.5 * road[0] && dash[2] < 0.4 * dash[0], "a dash is yellow: {dash:?}");
    let between = mean(5.75, 7.4, 8.35);
    assert!((between[0] - road[0]).abs() < 0.03, "with road after it: {between:?}, {road:?}");
    // The first row that gives light back says where one stands.
    let r = p.roads.iter().find(|r| r.gives_back > 0.0).unwrap();
    let on = f64::from(r.along.0 + 2.5 * r.dashes.0);
    assert_eq!(at(5.75, on).1, r.gives_back, "a reflector at {on} m");
    assert_eq!((at(5.75, on + 0.4).1, at(4.5, on).1), (0.0, 0.0), "and nothing beside it");
    // Of a crossing's bars one in two is a bar.
    let bars: Vec<bool> = (0..55).map(|i| at(3.02 + 0.1 * f64::from(i), 1.8).0[1] > 0.3).collect();
    let edges = bars.windows(2).filter(|w| w[0] != w[1]).count();
    assert!((8..=10).contains(&edges), "five bars: {bars:?}");
}

/// A LINE IS AS MUCH OF THE ROAD FROM FAR AS FROM NEAR: all the pixels that see a line hold together what it covers, from a
/// pixel of 3 cm to one of over a metre.
/// Seen red (2026-12-25), with the far share a fifth too large: "a pixel 1.3 m wide: 8.063999 square metres of 6.720004".
#[test]
fn a_line_is_as_wide_from_far_as_from_near() {
    let p = shipped();
    let long = 68.0;
    for r in p.roads.iter().filter(|r| r.street.runs_along() && !crosses(r.street)) {
        let module = Evaluator::parse(&shader(Some(&r.rows()))).expect("the part parses");
        let ev = Evaluator::new(&module);
        let (from, to) = (r.along.0 + if r.along.0 < 0.0 { long } else { 0.0 }, r.along.1 + if r.along.1 <= 0.0 { long } else { 0.0 });
        // How much of the way from `a` to `b` its pieces take, each in the middle of its share.
        let taken = |a: f32, b: f32, (apart, each): (f32, f32)| {
            if apart <= 0.0 {
                return b - a;
            }
            (0..((b - a) / apart).ceil() as u32).map(|i| a + (i as f32 + 0.5) * apart).map(|m| ((m + each * 0.5).min(b) - (m - each * 0.5).max(a)).max(0.0)).sum()
        };
        for wide in [0.03f32, 0.31, 1.3] {
            let along = wide.max(0.3);
            // Every pixel that sees any of it.
            let (m, n) = (((r.across.1 - r.across.0) / wide).ceil() as u32 + 4, ((to - from) / along).ceil() as u32 + 4);
            let mut held = 0.0;
            for i in 0..m {
                for k in 0..n {
                    let at = v2(r.across.0 + (i as f32 - 1.63) * wide, from + (k as f32 - 1.5) * along);
                    held += ev.call("road_part", vec![Value::U32(0), at, Value::F32(long), v2(wide, along)]).expect("road_part runs").floats().unwrap()[0];
                }
            }
            let got = held * wide * along;
            let wanted = taken(r.across.0, r.across.1, r.bars) * taken(from, to, r.dashes);
            assert!((got / wanted - 1.0).abs() < 0.03, "{r:?}, a pixel {wide} m wide: {got} square metres of {wanted}");
        }
    }
}

/// A REFLECTOR LIGHTS UP FOR THE ONE WHO HOLDS THE LAMP, and sends back no more light than falls on it.
/// Seen red (2026-12-25), with the light sent back twice as wide: "0.4666347 0.0136074815 0.00007094808".
#[test]
fn a_reflector_answers_your_own_lamp() {
    let module = Evaluator::parse(&shader(None)).expect("the part parses");
    let ev = Evaluator::new(&module);
    let back = |degrees: f32| {
        let (s, c) = degrees.to_radians().sin_cos();
        ev.call("road_returns", vec![Value::vec(&[s, 0.0, c]), Value::vec(&[0.0, 0.0, 1.0])]).expect("road_returns runs").floats().unwrap()[0]
    };
    assert!((back(0.0) - 1.0).abs() < 1.0e-3);
    assert!((0.2..0.45).contains(&back(1.0)) && back(5.0) < 0.01 && back(30.0) < 1.0e-3, "{} {} {}", back(1.0), back(5.0), back(30.0));
    // All it sends, for one lux: over the half of the sky it faces, the most the file may ask for.
    let step = 0.05f32;
    let sent: f32 = (0..1800).map(|i| (i as f32 + 0.5) * step).map(|d| back(d) * d.to_radians().sin() * d.to_radians().cos() * std::f32::consts::TAU * step.to_radians()).sum();
    assert!(sent * 500.0 < 1.0, "{sent}");
}

/// How much of a view of a sidewalk `wide_m` wide is covered by more than five pairs of light and dark, each a tenth
/// of white apart (BT.1702-3, docs/reference/findings/2026-12-23-flash-and-pattern-limits.md, B5): on the darkest street,
/// the sidewalk alone in view and the eye used to it, from `up` metres, `down` degrees down, `round` degrees off its way.
fn striped(deal: &Deal, kind: &[[f32; 4]; KIND_ROWS], wide_m: f32, [up, down, round]: [f32; 3]) -> f32 {
    // A wide screen (21:9), which takes in the most bands beside each other.
    const W: usize = 168;
    const H: usize = 72;
    const LONG: f32 = H as f32 * 0.785;
    let half = [wide_m * 0.5, 37.0];
    let module = Evaluator::parse(&shader(Some(kind))).expect("the part parses");
    let ev = Evaluator::new(&module);
    let ((sd, cd), (sr, cr)) = (down.to_radians().sin_cos(), round.to_radians().sin_cos());
    let nits = |x: usize, y: usize| {
        // A view 65 degrees high.
        let (a, b) = ((x as f32 + 0.5 - W as f32 * 0.5) / LONG, (H as f32 * 0.5 - y as f32 - 0.5) / LONG);
        let (rise, ahead) = (b * cd - sd, cd + b * sd);
        if rise > -1.0e-3 {
            return 0.0;
        }
        let t = up / -rise;
        let (dx, dz) = ((ahead * sr + a * cr) * t, (ahead * cr - a * sr) * t);
        if dx.abs() > half[0] || dz.abs() > half[1] {
            return 0.003;
        }
        let steep = -rise / (a * a + b * b + 1.0).sqrt();
        let (px, far) = (t / LONG, dx.hypot(dz).max(1.0e-3));
        let wide = v2((px * dz / far).hypot(px / steep * dx / far), (px * dx / far).hypot(px / steep * dz / far));
        let args = vec![Value::vec(&[0.0, 0.0, deal.thick.0, deal.thick.1]), Value::U32(deal.pattern as u32), v2(dx, dz), v2(half[0], half[1]), wide, Value::F32(0.3)];
        let share = ev.call("path_share", args).expect("path_share runs").floats().unwrap()[0];
        let c = &kind[4];
        share * kind[3][2] * kind[0][3] * light::luminance([c[0], c[1], c[2]]) * light::LUX_PER_UNIT + 0.002
    };
    let seen: Vec<f32> = (0..W * H).map(|i| nits(i % W, i / W)).collect();
    let look = Look::parse(humanity_core::embedded_data::LIGHTING_EXPOSURE_RON).expect("the eye's file reads");
    let gain = look.exposure_for(seen.iter().sum::<f32>() / seen.len() as f32);
    let shown: Vec<f32> = seen.iter().map(|n| tone_curve(n * gain / light::LUX_PER_UNIT)).collect();
    let mut marked = vec![false; W * H];
    let mut line = |n: usize, at: &dyn Fn(usize) -> usize| {
        // The peaks and valleys a tenth of white or more apart.
        let (mut turns, mut rising) = (vec![0usize], None);
        for i in 1..n {
            let step = shown[at(i)] - shown[at(*turns.last().unwrap())];
            if rising.is_some_and(|r| (step > 0.0) == r && step != 0.0) {
                *turns.last_mut().unwrap() = i;
            } else if step.abs() >= 0.1 {
                rising = Some(step > 0.0);
                turns.push(i);
            }
        }
        if turns.len() - 1 > 10 {
            (turns[0]..=*turns.last().unwrap()).for_each(|i| marked[at(i)] = true);
        }
    };
    (0..H).for_each(|y| line(W, &|i| y * W + i));
    (0..W).for_each(|x| line(H, &|i| i * W + x));
    marked.iter().filter(|m| **m).count() as f32 / marked.len() as f32
}

/// NO STRONG STRIPES. Swirls and waves are bands, and a row of flowers has bands in it too. On a sidewalk of the shipped
/// width they stay under 40% of the view from every height; on one as wide as the whole street they would not, which
/// shows that this can fail.
/// Seen red (2026-12-24), when a whorl stood right beside the next: "Swirls from [1.75, 90.0, 90.0]: strong stripes over 57%
/// of the view". And (2026-12-25) while a sunflower was seeds from its middle to its rim, close to the next: "Sunflowers from
/// [1.75, 90.0, 90.0]: strong stripes over 58% of the view".
#[test]
fn no_pattern_fills_the_view_with_strong_stripes() {
    let p = shipped();
    // From where each of them shows the most bands, of 312 views counted in a script (35% is the most).
    let views = [[1.0, 20.0, 0.0], [1.6, 75.0, 90.0], [1.75, 45.0, 45.0], [1.75, 90.0, 90.0], [2.2, 90.0, 90.0], [3.0, 75.0, 90.0], [3.6, 65.0, 90.0], [3.6, 75.0, 90.0]];
    let wide = p.sidewalks.iter().map(|w| w.wide_m).fold(0.0, f32::max);
    let bands = [Pattern::Swirls, Pattern::Waves, Pattern::Sunflowers, Pattern::Mandalas].map(|k| p.deals.iter().find(|d| d.pattern == k).expect("a town is dealt it"));
    std::thread::scope(|s| {
        let kind = |d: &Deal| p.stones[p.kind(d).unwrap()].rows(1.0);
        let full = s.spawn({ let k = kind(bands[1]); let d = bands[1]; move || striped(d, &k, 7.0, [3.5, 90.0, 0.0]) });
        let mut all = Vec::new();
        for d in bands {
            for view in views {
                let k = kind(d);
                all.push((d, view, s.spawn(move || striped(d, &k, wide, view))));
            }
        }
        for (d, view, run) in all {
            let got = run.join().expect("it runs");
            assert!(got <= 0.4, "{:?} from {view:?}: strong stripes over {:.0}% of the view", d.pattern, got * 100.0);
        }
        let full = full.join().expect("it runs");
        assert!(full > 0.4, "over the whole street the limit is passed: {full}");
    });
}

/// THE PICTURES: a ring's streets as the shader itself draws their stones, on a graphics card: along Main Street in the
/// first town at dusk, midnight and noon, close by, and the ring overhead from the street and from high up. The land is
/// plain, with paving where the streets lie, and the light on it even.
#[test]
#[ignore = "draws a picture on a graphics card: just snapshot glow_stones"]
fn snapshot_glow_stones() {
    let Some(gpu) = crate::renderer::test_gpu::open(crate::renderer::test_gpu::Ask::new("glow stones")) else {
        return eprintln!("no graphics card: no picture");
    };
    const SIZE: (u32, u32) = (1920, 1080);
    let (plan, day, p) = (the_plan(), the_day(), shipped());
    let g = &plan.rings[0].grid;
    let look = Look::parse(humanity_core::embedded_data::LIGHTING_EXPOSURE_RON).expect("the eye's file reads");
    let glow = the_glow(&p);
    // The lines that show the way, for somebody whose home is number 1, by the town hall.
    let (_, data, _) = world_plan(&data_dir()).expect("the world ship generates");
    let doors = crate::engine::street_ways::places(g, &data.rules, &humanity_ship::ring_plots::SharedPlaces::load(&data_dir()).expect("the places read"));
    let home = [g.round_path_x(g.mid_pair()) + g.round_path_m / 2.0, g.ways_round().from_evened(g.block_pitch_m * 0.86)];
    let ways = p.ways.as_ref().expect("lines are shipped");
    let (nets, names) = ([Net::lay(ways, g, p.towns, &doors, Some(home))], crate::engine::street_names::drawn(ways, &data_dir()));
    // From the crossing by the town centre: this far on along the street, across it from its start, and up.
    let crossing = g.round_path_x(g.pairs / 2);
    let draw_of = |p: &Paths, name: &str, hour: f32, lux: f32, lamp_cd: f32, [on, across, up]: [f64; 3], turn: f32, down: f32| {
        let mut here = seen_from(&plan, &day, up, crossing + on, across - g.town_path_m / 2.0);
        here.hour = hour;
        let mut buffer = vec![[0.0, 0.0, f32::from_bits(1), f32::from_bits(1)]];
        // The grass shines from the ground alone here: its tufts are the game's (engine/street_grass.rs).
        buffer.extend(p.rows(&here, Some(&GrassNow { cover: 0.0, ..GrassNow::at(Some(&glow), &day, hour, 1.0, (1.0, 0.6)) }), &nets, &names));
        let how = [
            [turn.to_radians(), down.to_radians(), up as f32, g.radius_m as f32],
            [SIZE.0 as f32, SIZE.1 as f32, light::units(lux, [1.0; 3]) / std::f32::consts::PI, light::units(lamp_cd, [1.0; 3])],
            [(g.margin_m - crossing - on) as f32, (g.length_m - g.margin_m - crossing - on) as f32, 0.0, 0.0],
        ];
        let seen = run(&gpu, &buffer, &how, SIZE);
        save(name, &seen, &look, SIZE);
    };
    let draw = |name: &str, hour, lux, lamp, stands, turn, down| draw_of(&p, name, hour, lux, lamp, stands, turn, down);
    // On the far sidewalk, where the lines lie too: by its inner edge, or in its middle.
    let walking = [12.0, 9.2, 1.7];
    draw("glow_stones_dusk", day.dusk_h, 60.0, 0.0, walking, 0.0, 18.0);
    draw("glow_stones_midnight", 0.0, 8.0, 0.0, walking, 0.0, 18.0);
    draw("glow_stones_noon", 12.0, day.day.lux, 0.0, walking, 0.0, 18.0);
    draw("glow_stones_close", 21.0, 8.0, 0.0, [22.0, 10.5, 0.7], 0.0, 55.0);
    draw("glow_stones_lines", 21.0, 8.0, 0.0, [-11.0, 10.5, 1.7], 0.0, 32.0);
    draw("glow_stones_lines_by_day", 12.0, day.day.lux, 0.0, [-11.0, 10.5, 1.7], 0.0, 32.0);
    draw("glow_stones_road_and_lamp", 0.0, 0.5, 1500.0, [-1.0, 7.1, 1.7], 0.0, 12.0);
    // One of the other avenues, three blocks on, and a street round the ring.
    let third = g.ways_round().path(3).0 - g.ways_round().path(0).0;
    draw("glow_stones_avenue", 21.0, 8.0, 0.0, [12.0, third + 5.4, 1.7], 0.0, 24.0);
    draw("glow_stones_round_street", 21.0, 8.0, 0.0, [3.0, 30.0, 1.7], 90.0, 24.0);
    draw("glow_stones_overhead", 0.0, 2.0, 0.0, walking, 70.0, -22.0);
    draw("glow_stones_from_high_up", 0.0, 2.0, 0.0, [0.0, 5.75, 900.0], 60.0, 20.0);
    // Two other towns' patterns, as if the first town had been dealt them, and without the lines that cross them there.
    for (pattern, name) in [(Pattern::Sunflowers, "glow_stones_sunflowers"), (Pattern::Mandalas, "glow_stones_mandalas")] {
        let mut other = shipped();
        let at = other.deals.iter().position(|d| d.pattern == pattern).expect("a town is dealt it");
        other.deals.swap(0, at);
        other.ways = None;
        draw_of(&other, name, 21.0, 8.0, 0.0, [20.0, 10.5, 1.7], 0.0, 48.0);
    }
}

/// What the eye sees of a ring's floor with `buffer`'s stones (light in the render's units): `how` is how it looks round
/// and down, its height and the ring's radius; the picture's size, what falls on the ground over pi and the strength of a
/// lamp beside the eye; and the ring's ends. Eight looks a pixel, as the game's frames add up. The land is laid in the
/// streets' own bands (data/ship/streets.ron), with the colors of data/ship/looks.ron.
fn run(gpu: &crate::renderer::test_gpu::Gpu, buffer: &[[f32; 4]], how: &[[f32; 4]; 3], size: (u32, u32)) -> Vec<[f32; 4]> {
    let src = shader(None)
        + "
@group(1) @binding(0) var<uniform> how: array<vec4<f32>, 3>;
@group(1) @binding(1) var<storage, read_write> told: array<vec4<f32>>;
// Along the ring +X, up +Y, round it +Z. A view 65 degrees high.
fn way(xy: vec2<f32>) -> vec3<f32> {
    let a = vec2<f32>(xy.x - how[1].x * 0.5, how[1].y * 0.5 - xy.y) / (how[1].y * 0.785);
    let ahead = cos(how[0].y) + a.y * sin(how[0].y);
    let up = a.y * cos(how[0].y) - sin(how[0].y);
    let c = cos(how[0].x);
    let s = sin(how[0].x);
    return normalize(vec3<f32>(ahead * c - a.x * s, up, ahead * s + a.x * c));
}
// What a street is laid in, `a` metres in from the nearer edge of one whose bands end there and there.
fn band(a: f32, walk_to: f32, strip_to: f32, curb_to: f32, middle: f32, paved: bool) -> vec3<f32> {
    let curb = vec3<f32>(0.617, 0.578, 0.491);
    if (a < strip_to) { return select(vec3<f32>(0.069, 0.042, 0.023), vec3<f32>(0.434, 0.323, 0.188), a < walk_to || paved); }
    return select(vec3<f32>(0.162, 0.165, 0.168), curb, a < curb_to || a > middle - 0.05);
}
// Where that meets the floor: the eye is this far under the axis.
fn ground(xy: vec2<f32>) -> vec3<f32> {
    let d = way(xy);
    let out = how[0].w - how[0].z;
    let a = max(d.y * d.y + d.z * d.z, 1.0e-9);
    let b = -out * d.y;
    let c = how[0].z * (2.0 * how[0].w - how[0].z);
    let q = sqrt(b * b + a * c);
    return d * select((q - b) / a, c / (b + q), b > 0.0);
}
fn land(p: vec3<f32>, round: f32) -> vec3<f32> {
    let ring = surface_marks[0].w + PATH_HEAD;
    let near = path_streets(path_row(ring + 2u), path_row(ring + 3u), vec2<f32>(p.x, round));
    let half = select(3.75, 5.75, near.own);
    let slab = 0.92 + 0.16 * lattice_hash(vec2<i32>(floor(vec2<f32>(near.across, near.stretch) * 2.0)));
    if (abs(near.across) < half) {
        // Metres from the fore edge of the last street that crossed.
        let on = near.stretch + 40.0;
        let paved = abs(near.crossing) < 3.0 || on < 8.0 || (on > 20.5 && on < 25.5) || (on > 36.0 && on < 44.5) || (on > 54.5 && on < 61.0) || on > 69.5;
        let a = half - abs(near.across);
        return slab * select(band(a, 1.5, 1.85, 2.0, half, paved), band(a, 2.0, 2.85, 3.0, half, paved), near.own);
    }
    if (abs(near.crossing) < 2.0) { return vec3<f32>(0.162, 0.165, 0.168); }
    return vec3<f32>(0.10, 0.12, 0.07) + value_noise(vec2<f32>(near.stretch, near.block) * 0.13 + 50.0) * vec3<f32>(0.06, 0.05, 0.05);
}
@compute @workgroup_size(8, 8) fn look(@builtin(global_invocation_id) id: vec3<u32>) {
    let w = u32(how[1].x);
    if (id.x >= w || id.y >= u32(how[1].y)) { return; }
    var sum = vec3<f32>(0.0);
    for (var k = 0u; k < 8u; k = k + 1u) {
        let xy = vec2<f32>(id.xy) + vec2<f32>((f32(k) + 0.5) / 8.0, fract(f32(k) * 0.618 + 0.3));
        let p = ground(xy);
        if (p.x < how[2].x || p.x > how[2].y) { continue; }
        let from_axis = vec2<f32>(p.y - (how[0].w - how[0].z), p.z);
        let up = vec3<f32>(0.0, -from_axis / how[0].w);
        let round = how[0].w * atan2(p.z, -from_axis.x);
        let plain = Covered(land(p, round), up, 0.0, 0.8, 1.0, vec3<f32>(0.04));
        let s = path_stones(p, up, -way(xy), ground(xy + vec2<f32>(1.0, 0.0)) - p, ground(xy + vec2<f32>(0.0, 1.0)) - p, plain);
        let n = normalize(s.on.normal + s.lean);
        let light = max(dot(n, normalize(up + vec3<f32>(0.5, 0.0, 0.4))), 0.0) * 1.19;
        let shine = pow(max(dot(n, normalize(normalize(up + vec3<f32>(0.5, 0.0, 0.4)) - way(xy))), 0.0), 60.0) * (1.0 - s.on.roughness);
        let lamp = how[1].w / dot(p, p) * smoothstep(0.93, 0.985, dot(way(xy), way(how[1].xy * 0.5)));
        sum = sum + (s.on.albedo * light + shine) * how[1].z + s.sends;
        sum = sum + lamp * (s.on.albedo * (abs(dot(n, way(xy))) / 3.14159) + s.gives_back * 0.8);
    }
    told[id.y * w + id.x] = vec4<f32>(sum / 8.0, 1.0);
}
";
    computed(gpu, src, bytemuck::cast_slice(buffer), how, size)
}
