//! Tests of path_stones.rs and of its shader, 87-path-stones.wgsl, run as it is by the shader interpreter: the
//! file's mistakes are named, the sidewalks lie on the ship's streets, neighboring towns differ, the glow lasts the
//! night, a sidewalk is as bright from far off as from near, one overhead passes the pixels smoothly, everybody sees
//! the same stones, and the patterns stay inside the limit on strong stripes. `snapshot_glow_stones` draws a ring's
//! streets on a graphics card (`just snapshot glow_stones`, or GitHub's pictures.yml).

use super::*;
use crate::renderer::exposure::curve::Look;
use crate::renderer::shader_loader::wgsl_eval::{Evaluator, Value};
use crate::renderer::tone_curve::tone_curve;
use humanity_ship::ring_plots::{world_plan, world_ship};
use humanity_ship::ship_gen::ShipPlan;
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

/// The shipped file's sidewalk of this kind of street.
fn walk(p: &Paths, street: Street) -> Sidewalk {
    *p.sidewalks.iter().find(|s| s.street == street).expect("one lies there")
}

/// How the grass beside the shipped file's streets glows.
fn the_glow(p: &Paths) -> PlantGlow {
    let plants = std::fs::read_to_string(data_dir().join("plants_visual.ron")).expect("the plants' file is there");
    let grass = p.grass.as_ref().expect("grass stands beside the streets");
    PlantVisualRegistry::from_ron(&plants).expect("it reads").glow(&grass.glow).expect("its row can be drawn").expect("the grass glows")
}

/// From the text's `from` up to its next `to`.
fn cut(text: &'static str, from: &str, to: &str) -> &'static str {
    let a = text.find(from).unwrap_or_else(|| panic!("the shader has {from}"));
    &text[a..a + text[a..].find(to).unwrap_or_else(|| panic!("the shader has {to} after {from}"))]
}

/// The shader's part with what it calls. With `rows` it reads those instead of the buffer, which the
/// interpreter has none of.
pub(in crate::renderer) fn shader(rows: Option<&[[f32; 4]]>) -> String {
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
        ("middle_m: 7.0, wide_m: 2.0", "middle_m: 7.0, wide_m: 0.0", "wide_m"),
        ("    towns: 8,", "    towns: 0,", "towns"),
        ("stones: \"violet\", pattern: Drifts", "stones: \"gravel\", pattern: Drifts", "gravel"),
        ("stones: \"ember\", pattern: Drifts, thick: (0.10, 0.92)", "stones: \"ember\", pattern: Drifts, thick: (0.95, 0.92)", "thick"),
        ("street: Crossing, across: (0.0, 8.0)", "street: Crossing, across: (8.0, 1.0)", "across"),
        ("gives_back: 60.0", "gives_back: 900.0", "gives_back"),
        ("along: (-3.0, -0.6), bars: (0.96, 0.5)", "along: (-3.0, -0.6), bars: (0.96, 1.5)", "bars"),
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

/// THE SIDEWALKS LIE ON THE STREETS THAT STAND: each of the ship's streets, whose places the ring's plan gives, has
/// all of the file's sidewalks of its kind on its paving.
#[test]
fn the_sidewalks_lie_on_the_streets_paving() {
    let (plan, _, floor) = world_plan(&data_dir()).expect("the world ship generates");
    let ship = world_ship(&data_dir()).expect("the world ship reads");
    let g = &plan.rings[0].grid;
    let p = shipped();
    let (mut main, mut round) = (0, 0);
    for z in ship.zones.iter().filter(|z| z.purpose == "street") {
        // Along the ring from its fore end, and round it from the floor's lowest point.
        let x0 = f64::from(z.origin.0) - floor.ends_x[0];
        let (x1, z0) = (x0 + f64::from(z.body.width), f64::from(z.origin.2));
        let round_of = |z: f64| floor.round_at(z);
        let runs_along = z.body.width > z.body.depth;
        let kind = if runs_along { Street::Main } else { Street::Round };
        for w in p.sidewalks.iter().filter(|w| w.street == kind) {
            let (along, at, _) = kind.first(g);
            let off = f64::from(w.middle_m) - kind.wide(g) / 2.0;
            let (along, at) = if runs_along { (along, at + off) } else { (along + off, at) };
            let half = f64::from(w.wide_m) / 2.0;
            let (middle, apart, from, to) = if runs_along {
                main += 1;
                (at, g.block_pitch_m, round_of(z0), round_of(z0 + f64::from(z.body.depth)))
            } else {
                round += 1;
                // A verge on each side of it, which the street of a shared place is wider by.
                (along, g.pair_pitch_m, x1 - (g.round_path_m - 2.0), x1)
            };
            let middle = middle + (((from + to) / 2.0 - middle) / apart).round() * apart;
            // The ring's streets take what its whole blocks leave: a centimetre or two less than 8 m.
            assert!(middle - half > from - 0.03 && middle + half < to + 0.03, "{}: {w:?} lies from {:.2} to {:.2}, the paving from {from:.2} to {to:.2}", z.id, middle - half, middle + half);
        }
    }
    assert!(main > 0 && round > 4, "{main} along the ring, {round} round it");
}

/// Neighboring towns never look the same, the last and the first of a ring too, and the game starts in the first deal.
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
    Here { eye: Vec3::ZERO, along: Vec3::X, down: Vec3::NEG_Y, out_m: g.radius_m - up, rings: vec![RingHere { from_m: -along, round_m: round, grid: g, doors: no_doors() }], day, hour: 0.0, now_s: None }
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
    let base = Value::Composite(vec![v([0.4; 3]), v(up), Value::F32(0.0), Value::F32(0.8), Value::F32(1.0), v([0.04; 3])]);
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

/// EVERYBODY SEES THE SAME STONES: a spot of Main Street has the same light and the same color for an eye that stands
/// on it, one some way off and one on the far side of the ring, and the road beside it has none for any.
#[test]
fn everybody_sees_the_same_stones() {
    let (plan, day, p) = (the_plan(), the_day(), shipped());
    let g = &plan.rings[0].grid;
    let w = walk(&p, Street::Main);
    let along = Street::Main.first(g).0 + 5.0 * g.pair_pitch_m;
    let round = 3.0 * g.block_pitch_m + f64::from(w.middle_m) - g.path_around_m / 2.0;
    let eyes = [(1.7, along, round), (1.7, along - 431.0, round + 333.0), (40.0, along + 12.0, round - 0.5 * std::f64::consts::TAU * g.radius_m + 100.0)];
    const SPOTS: u32 = 200;
    let mut lit = 0;
    let told: Vec<Vec<([f32; 3], [f32; 3])>> = eyes.iter().map(|&(up, a, r)| {
        let here = seen_from(&plan, &day, up, a, r);
        let module = Evaluator::parse(&shader(Some(&p.rows(&here, None, &[], &[])))).expect("the part parses");
        let ev = Evaluator::new(&module);
        let turn = std::f64::consts::TAU * g.radius_m;
        let to = |s: f64| (s - r) - ((s - r) / turn).round() * turn;
        assert_eq!(floor_at(&ev, &here, along - a, to(round - f64::from(w.wide_m)), 0.002).0, [0.0; 3], "the road has none");
        (0..SPOTS).map(|i| floor_at(&ev, &here, along - a + 0.013 * f64::from(i), to(round + 0.007 * f64::from(i)), 0.002)).collect()
    }).collect();
    for i in 0..SPOTS as usize {
        let near = told[0][i];
        lit += u32::from(near.0[1] > 0.3 * p.stones[0].rows(1.0)[0][3] * 0.35);
        // 431 m off, a number of 32 bits still tells a spot to a twentieth of a millimetre.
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
    // The middle of Main Street's strip, straight under an eye this far up.
    let g = &plan.rings[0].grid;
    let s = grass.strips.iter().find(|s| s.street == Street::Main).expect("Main Street has one");
    let along = Street::Main.first(g).0 + 5.0 * g.pair_pitch_m;
    let round = 3.0 * g.block_pitch_m + f64::from(s.across.0 + s.across.1) / 2.0 - g.path_around_m / 2.0;
    let sends = |up: f64, hour: f32| {
        let here = Here { hour, ..seen_from(&plan, &day, up, along, round) };
        let now = GrassNow { far_m: GRASS_FAR_M, ..GrassNow::at(Some(&glow), &day, hour, 1.0, (1.0, 0.6)) };
        let module = Evaluator::parse(&shader(Some(&p.rows(&here, Some(&now), &[], &[])))).expect("the part parses");
        floor_at(&Evaluator::new(&module), &here, 0.0, 0.0, 0.01).0
    };
    assert_eq!(sends(1.7, 0.0), [0.0; 3], "underfoot the tufts are there");
    assert_eq!(sends(40.0, 12.0), [0.0; 3], "nothing glows at noon");
    let far = sends(40.0, 0.0);
    let nits = light::luminance(far) * light::LUX_PER_UNIT;
    let want = glow.nits * (1.0 - (-grass.leaf()).exp());
    assert!((nits / want - 1.0).abs() < 0.02, "{nits} nits from far above, not {want}");
    assert!(nits > 0.03 * glow.nits, "enough to be seen: {nits}");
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
    // The far side of the ring, in the middle of a block, and which town that is.
    let blocks = g.blocks as f64;
    let far = ((blocks / 2.0).floor() + 0.4) * g.block_pitch_m;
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
                let sent = (0..30).map(|i| line(0.0, far - 60.0 + 4.7 * f64::from(i)).iter().sum::<f32>()).sum::<f32>() / 30.0;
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

/// WHAT IS PAINTED LIES WHERE IT IS MEANT TO: on its street's paving, off the sidewalks but where one crosses a street.
/// And no crossing is more than five bars, so that however close it is, it is not a strong pattern (BT.1702-3 counts more
/// than five pairs of light and dark).
#[test]
fn the_paint_lies_on_the_roads() {
    let (plan, p) = (the_plan(), shipped());
    let g = &plan.rings[0].grid;
    let bars = |apart: f32, long: f32| if apart > 0.0 { (long / apart - 0.01).ceil() } else { 1.0 };
    for r in &p.roads {
        let long = 2.0 * r.street.first(g).2 as f32;
        // As the shader counts back from the end.
        let from = r.along.0 + if r.along.0 < 0.0 { long } else { 0.0 };
        let to = r.along.1 + if r.along.1 <= 0.0 { long } else { 0.0 };
        assert!(from >= 0.0 && from < to && to <= long, "{r:?} runs from {from} to {to} of {long}");
        let paving = match r.street {
            Street::Round => (1.0, 5.0),
            Street::Main => (1.0, 8.0),
            // Where they cross nothing grows.
            Street::Crossing => (0.0, 8.0),
        };
        assert!(r.across.0 >= paving.0 && r.across.1 <= paving.1, "{r:?} leaves the paving");
        for w in p.sidewalks.iter().filter(|w| w.street == r.street) {
            let (a, b) = (w.middle_m - w.wide_m * 0.5, w.middle_m + w.wide_m * 0.5);
            assert!(r.across.1 <= a + 0.001 || r.across.0 >= b - 0.001, "{r:?} lies on the sidewalk {w:?}");
        }
        let wide = r.across.1 - r.across.0;
        assert!(wide < 0.3 || bars(r.bars.0, wide).max(bars(r.dashes.0, to - from)) <= 5.0, "{r:?} is more than five stripes");
    }
    assert!(p.roads.iter().any(|r| r.gives_back > 0.0));
}

/// A STREET READS AS ONE: across Main Street the road is dark, its side lines white, the dashes in its middle yellow with
/// road between them, a reflector stands between two dashes and gives light back, and the bars of a crossing lie at its end.
#[test]
fn main_street_has_its_lines() {
    let (plan, day, p) = (the_plan(), the_day(), shipped());
    let g = &plan.rings[0].grid;
    let start = Street::Main.first(g).0 - Street::Main.first(g).2 + 3.0 * g.pair_pitch_m;
    let here = seen_from(&plan, &day, 1.7, start, 0.0);
    let module = Evaluator::parse(&shader(Some(&p.rows(&here, None, &[], &[])))).expect("the part parses");
    let ev = Evaluator::new(&module);
    // What lies `across` the street and `on` metres along it: its color, and what it gives back.
    let at = |across: f64, on: f64| {
        let laid = laid_at(&ev, &here, on, across - g.path_around_m / 2.0, 0.004);
        let Value::Composite(of) = &laid[0] else { panic!("a struct") };
        (<[f32; 3]>::try_from(of[0].floats().unwrap()).unwrap(), laid[3].floats().unwrap()[0])
    };
    let mean = |across: f64, from: f64, to: f64| {
        let all: Vec<[f32; 3]> = (0..24).map(|i| at(across, from + (to - from) * f64::from(i) / 23.0).0).collect();
        [0, 1, 2].map(|k| all.iter().map(|c| c[k]).sum::<f32>() / 24.0)
    };
    let road = mean(2.4, 8.0, 12.0);
    assert!(road[1] < 0.2, "the road is dark on paving of 0.4: {road:?}");
    for across in [1.2, 5.8] {
        let line = mean(across, 8.0, 12.0);
        assert!(line[1] > 2.5 * road[1] && line[2] > 0.8 * line[0], "the side line at {across} is white: {line:?}");
    }
    let dash = mean(3.5, 5.4, 7.1);
    assert!(dash[0] > 2.5 * road[0] && dash[2] < 0.4 * dash[0], "a dash is yellow: {dash:?}");
    let between = mean(3.5, 7.4, 8.35);
    assert!((between[0] - road[0]).abs() < 0.03, "with road after it: {between:?}, {road:?}");
    // The first row that gives light back says where one stands.
    let r = p.roads.iter().find(|r| r.gives_back > 0.0).unwrap();
    let on = f64::from(r.along.0 + 2.5 * r.dashes.0);
    assert_eq!(at(3.5, on).1, r.gives_back, "a reflector at {on} m");
    assert_eq!((at(3.5, on + 0.4).1, at(2.0, on).1), (0.0, 0.0), "and nothing beside it");
    // Of a crossing's bars one in two is a bar.
    let bars: Vec<bool> = (0..48).map(|i| at(1.12 + 0.1 * f64::from(i), 1.8).0[1] > 0.3).collect();
    let edges = bars.windows(2).filter(|w| w[0] != w[1]).count();
    assert!((8..=10).contains(&edges), "five bars: {bars:?}");
}

/// A LINE IS AS MUCH OF THE ROAD FROM FAR AS FROM NEAR: all the pixels that see a line hold together what it covers, from a
/// pixel of 3 cm to one of over a metre.
#[test]
fn a_line_is_as_wide_from_far_as_from_near() {
    let p = shipped();
    let long = 68.0;
    for r in p.roads.iter().filter(|r| r.street == Street::Main) {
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

/// NO STRONG STRIPES. Swirls and waves are bands. On a sidewalk of the shipped width they stay under 40% of the view from
/// every height; on one as wide as the whole street they would not, which shows that this can fail.
/// Seen red (2026-12-24), when a whorl stood right beside the next: "Swirls from [1.75, 90.0, 90.0]: strong stripes over 57%
/// of the view".
#[test]
fn no_pattern_fills_the_view_with_strong_stripes() {
    let p = shipped();
    let views = [[1.0, 20.0, 0.0], [1.4, 60.0, 90.0], [1.75, 45.0, 45.0], [1.75, 90.0, 90.0], [2.2, 90.0, 90.0], [3.0, 90.0, 90.0], [3.0, 65.0, 90.0], [4.5, 65.0, 90.0]];
    let wide = p.sidewalks.iter().map(|w| w.wide_m).fold(0.0, f32::max);
    let bands: Vec<&Deal> = p.deals[..2].iter().collect();
    assert!(bands[0].pattern == Pattern::Swirls && bands[1].pattern == Pattern::Waves);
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
    let doors = crate::engine::street_ways::places(0, g, &data.rules, &humanity_ship::ring_plots::SharedPlaces::load(&data_dir()).expect("the places read"));
    let home = [g.round_path_x(g.mid_pair()) + g.round_path_m / 2.0, g.block_pitch_m * 0.86];
    let ways = p.ways.as_ref().expect("lines are shipped");
    let (nets, names) = ([Net::lay(ways, g, p.towns, &doors, Some(home))], crate::engine::street_names::drawn(ways, &data_dir()));
    // From the crossing by the town centre: this far on along the street, across it from its start, and up.
    let crossing = g.round_path_x(g.pairs / 2);
    let draw = |name: &str, hour: f32, lux: f32, lamp_cd: f32, [on, across, up]: [f64; 3], turn: f32, down: f32| {
        let mut here = seen_from(&plan, &day, up, crossing + on, across - g.path_around_m / 2.0);
        here.hour = hour;
        let mut buffer = vec![[0.0, 0.0, f32::from_bits(1), f32::from_bits(1)]];
        // The grass shines from the ground alone here: its tufts are the game's (engine/street_grass.rs).
        buffer.extend(p.rows(&here, Some(&GrassNow { cover: 0.0, ..GrassNow::at(Some(&glow), &day, hour, 1.0, (1.0, 0.6)) }), &nets, &names));
        let how = [
            [turn.to_radians(), down.to_radians(), up as f32, g.radius_m as f32],
            [SIZE.0 as f32, SIZE.1 as f32, light::units(lux, [1.0; 3]) / std::f32::consts::PI, light::units(lamp_cd, [1.0; 3])],
            [(crossing + on - g.round_path_x(0)) as f32, across as f32, g.pair_pitch_m as f32, g.block_pitch_m as f32],
            [g.round_path_m as f32, g.path_around_m as f32, (g.margin_m - crossing - on) as f32, (g.length_m - g.margin_m - crossing - on) as f32],
        ];
        let seen = run(&gpu, &buffer, &how, SIZE);
        let nits = seen.iter().map(|c| light::luminance([c[0], c[1], c[2]])).sum::<f32>() / seen.len() as f32 * light::LUX_PER_UNIT;
        let gain = look.exposure_for(nits);
        let bytes = seen.iter().flat_map(|c| {
            let to = |v: f32| humanity_terrain::planet_albedo::linear_to_srgb_byte(tone_curve(v * gain));
            [to(c[0]), to(c[1]), to(c[2]), 255]
        });
        let path = format!("tests/snapshots/{name}.png");
        image::RgbaImage::from_raw(SIZE.0, SIZE.1, bytes.collect()).expect("a picture").save(&path).expect("it is written");
        println!("{path}: {nits:.3} nits");
    };
    let walking = [12.0, 5.6, 1.7];
    draw("glow_stones_dusk", day.dusk_h, 60.0, 0.0, walking, 0.0, 18.0);
    draw("glow_stones_midnight", 0.0, 8.0, 0.0, walking, 0.0, 18.0);
    draw("glow_stones_noon", 12.0, day.day.lux, 0.0, walking, 0.0, 18.0);
    draw("glow_stones_close", 21.0, 8.0, 0.0, [22.0, 7.0, 0.7], 0.0, 55.0);
    draw("glow_stones_lines", 21.0, 8.0, 0.0, [-11.0, 7.0, 1.7], 0.0, 32.0);
    draw("glow_stones_lines_by_day", 12.0, day.day.lux, 0.0, [-11.0, 7.0, 1.7], 0.0, 32.0);
    draw("glow_stones_road_and_lamp", 0.0, 0.5, 1500.0, [-1.0, 3.0, 1.7], 0.0, 12.0);
    draw("glow_stones_overhead", 0.0, 2.0, 0.0, walking, 70.0, -22.0);
    draw("glow_stones_from_high_up", 0.0, 2.0, 0.0, [0.0, 4.0, 900.0], 60.0, 20.0);
}

/// What the eye sees of a ring's floor with `buffer`'s stones (light in the render's units): `how` is how it looks round
/// and down, its height and the ring's radius; the picture's size, what falls on the ground over pi and the strength of a lamp beside the eye; where the eye is among
/// the streets and how far apart they lie; how wide they are, and the ring's ends. Eight looks a pixel, as the game's
/// frames add up.
fn run(gpu: &crate::renderer::test_gpu::Gpu, buffer: &[[f32; 4]], how: &[[f32; 4]; 4], (w, h): (u32, u32)) -> Vec<[f32; 4]> {
    use wgpu::util::DeviceExt;
    let src = shader(None)
        + "
@group(1) @binding(0) var<uniform> how: array<vec4<f32>, 4>;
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
    let at = vec2<f32>(p.x, round) + how[2].xy;
    let l = at - floor(at / how[2].zw) * how[2].zw;
    let paved = (l.x < how[3].x && l.x > 1.0 && l.x < how[3].x - 1.0) || (l.y < how[3].y && (l.y > 1.0 || l.x < how[3].x));
    let n = value_noise(at * 0.13 + 50.0);
    let slab = lattice_hash(vec2<i32>(floor(at)));
    return select(vec3<f32>(0.10, 0.12, 0.07) + n * vec3<f32>(0.06, 0.05, 0.05), vec3<f32>(0.36, 0.355, 0.34) * (0.92 + 0.16 * slab), paved);
}
@compute @workgroup_size(8, 8) fn look(@builtin(global_invocation_id) id: vec3<u32>) {
    let w = u32(how[1].x);
    if (id.x >= w || id.y >= u32(how[1].y)) { return; }
    var sum = vec3<f32>(0.0);
    for (var k = 0u; k < 8u; k = k + 1u) {
        let xy = vec2<f32>(id.xy) + vec2<f32>((f32(k) + 0.5) / 8.0, fract(f32(k) * 0.618 + 0.3));
        let p = ground(xy);
        if (p.x < how[3].z || p.x > how[3].w) { continue; }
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
    let (device, queue) = (&gpu.device, &gpu.queue);
    let init = |rows: &[[f32; 4]], usage| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("glow stones"), contents: bytemuck::cast_slice(rows), usage });
    let (paths, how) = (init(buffer, wgpu::BufferUsages::STORAGE), init(how, wgpu::BufferUsages::UNIFORM));
    let size = u64::from(w * h) * 16;
    let empty = |usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some("glow stones"), size, usage, mapped_at_creation: false });
    let told = empty(wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC);
    let read = empty(wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST);
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("glow stones"), source: wgpu::ShaderSource::Wgsl(src.into()) });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("glow stones"),
        layout: None,
        module: &module,
        entry_point: Some("look"),
        compilation_options: Default::default(),
        cache: None,
    });
    let marks = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("glow stones"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[wgpu::BindGroupEntry { binding: 14, resource: paths.as_entire_binding() }],
    });
    let view = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("glow stones"),
        layout: &pipeline.get_bind_group_layout(1),
        entries: &[wgpu::BindGroupEntry { binding: 0, resource: how.as_entire_binding() }, wgpu::BindGroupEntry { binding: 1, resource: told.as_entire_binding() }],
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &marks, &[]);
        pass.set_bind_group(1, &view, &[]);
        pass.dispatch_workgroups(w.div_ceil(8), h.div_ceil(8), 1);
    }
    encoder.copy_buffer_to_buffer(&told, 0, &read, 0, size);
    queue.submit([encoder.finish()]);
    read.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("the picture can be read"));
    device.poll(wgpu::PollType::wait_indefinitely()).expect("the card finishes");
    let bytes = read.slice(..).get_mapped_range().expect("mapped").to_vec();
    bytemuck::cast_slice(&bytes).to_vec()
}
