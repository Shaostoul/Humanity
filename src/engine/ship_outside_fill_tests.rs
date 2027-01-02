//! The ship's outside (renderer/ship_outside.rs, engine/ship_outside_fill.rs): the shader reads and agrees with them, and pictures of it.

use super::*;
use crate::renderer::shader_loader::wgsl_eval::{Evaluator, Value};
use crate::renderer::ship_outside::{source, BODY, PETAL_ACROSS, ROUND, SIDES, TOLD};
use crate::renderer::{scene_target::SCENE_FORMAT, taa};
use humanity_ship::leaves_and_armor::{Kind, LampKind};
use std::path::Path;

fn parts() -> LeavesAndArmor {
    let (it, wrong) = LeavesAndArmor::load(Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data")));
    assert!(wrong.is_empty(), "{wrong:?}");
    it
}

/// The ship as the plan has it: two drums, 80 m between them, and the disc.
fn ship() -> ShipEdges {
    ShipEdges { blocks: 64, floor_r: 2322.389, hull_r: 2342.389, drums: vec![(0.0, 2670.0), (2750.0, 5420.0)], disc: Some((5500.0, 5560.0, 2377.4)) }
}

const NAME: &str = "UHS Kintsugi";

#[test]
fn ship_outside_the_shader_reads_and_counts_as_this_file_does() {
    let module = wgpu::naga::front::wgsl::parse_str(&source()).unwrap_or_else(|e| panic!("{}", e.emit_to_string(&source())));
    let mut v = wgpu::naga::valid::Validator::new(wgpu::naga::valid::ValidationFlags::all(), wgpu::naga::valid::Capabilities::all());
    v.validate(&module).unwrap_or_else(|e| panic!("{}", e.emit_to_string(&source())));
    for line in [
        format!("const PARTS: u32 = {PARTS}u;"),
        format!("const DRUMS: u32 = {DRUMS}u;"),
        format!("const ROUND: u32 = {ROUND}u;"),
        format!("const SIDES: u32 = {SIDES}u;"),
        format!("const PETAL_LINES: u32 = {PETAL_LINES}u;"),
        format!("const PETAL_ACROSS: u32 = {PETAL_ACROSS}u;"),
        format!("const RIBS: u32 = {}u;", crate::renderer::ship_outside::RIBS),
        format!("const BEAMS: u32 = {}u;", crate::renderer::ship_outside::BEAMS),
        format!("const SIGN: u32 = {}u;", crate::renderer::ship_outside::SIGN),
        format!("now: array<mat4x4<f32>, {PARTS}>"),
        format!("drums: array<vec4<f32>, {DRUMS}>"),
        format!("letters: array<vec4<f32>, {LETTERS}>"),
        format!("strokes: array<vec4<f32>, {STROKES}>"),
        format!("petals: array<PetalLine, {}>", PETAL_ROWS * PETAL_LINES),
        "pow(max(abs(across), 1.0e-6), 1.7)".into(),
    ] {
        assert!(BODY.contains(&line), "the shader has no {line:?}");
    }
    for (kind, name) in [
        (Kind::Hull, "HULL"),
        (Kind::DrumEnd, "DRUM_END"),
        (Kind::RingOut, "RING_OUT"),
        (Kind::RingRim, "RING_RIM"),
        (Kind::RingSide, "RING_SIDE"),
        (Kind::RingSlot, "RING_SLOT"),
        (Kind::RingIn, "RING_IN"),
        (Kind::Leg, "LEG"),
        (Kind::Axle, "AXLE"),
        (Kind::Bracket, "BRACKET"),
        (Kind::Housing, "HOUSING"),
        (Kind::Rod, "ROD"),
    ] {
        let line = format!("const KIND_{name}: u32 = {}u;", kind as u32);
        assert!(BODY.contains(&line), "the shader has no {line:?}");
    }
    // What the shader takes for `Outside` is what is written into it.
    let told = module.types.iter().find(|(_, t)| t.name.as_deref() == Some("Outside")).expect("its uniform").1;
    let wgpu::naga::TypeInner::Struct { span, .. } = told.inner else { panic!("not a struct") };
    assert_eq!(span as usize, TOLD);
}

fn camera_at(eye: Vec3, at: Vec3, lens: f32, aspect: f32) -> Camera {
    let mut camera = Camera::new();
    let look = (at - eye).normalize();
    (camera.position, camera.yaw, camera.pitch) = (eye, look.x.atan2(-look.z), look.y.asin());
    (camera.fov_degrees, camera.aspect, camera.near, camera.far) = (lens, aspect, 0.5, 200_000.0);
    camera
}

#[test]
fn ship_outside_is_made_once_for_a_ship_that_stands_still() {
    let (parts, ship) = (parts(), ship());
    let camera = camera_at(Vec3::new(2700.0, 0.0, 20_000.0), Vec3::new(2700.0, 0.0, 0.0), 50.0, 1.8);
    let crowns = parts.flower.opened(1.0, 2.0);
    let poses = [Pose::NONE; 3];
    let mut stand = Stand { parts: &parts, ship: &ship, to_render: &poses, leaves: &crowns, shut: 0.0, lit: 1.0, star: Vec3::X, clock_s: 1.8e9, steady: false, layers: 2, paint: None, name: NAME };
    let (mut o, mut made) = (ShipOutside::default(), None);
    fill(&mut o, &mut made, &camera, 0.5 / 1400.0, &stand);
    assert!(std::mem::take(&mut o.changed) && made.is_some());
    let ([hoops, bars, petals, lamps], _) = o.drawn();
    // At the foot of each of the 39 petals of armor stand four brackets, each on its sleeve, and two rams of four pieces; the 13 whose rams
    // are hinged before the ring have an arm of steel under each.
    // Three still rings of 8 faces and a slot of 4 toward each drum beside them, and two drums of 11; under each of 39 leaves an axle, four
    // legs and one bar across, and under each of the 13 petals that stand off the ring an axle, six legs and two bars, the other 26 an
    // axle alone.
    assert_eq!((hoops, petals), (3 * 8 + 4 * 4 + 2 * 11, 39), "{bars} bars, {lamps} lamps");
    assert_eq!(bars, 39 * 6 + 13 * 9 + 26 + 39 * (4 * 2 + 2 * 4) + 13 * 2);
    assert!((3500..5500).contains(&lamps), "{lamps} lamps");
    let told = o.told.expect("something to draw");
    assert!(bytemuck::cast_slice::<_, f32>(&[told]).iter().chain(bytemuck::cast_slice(&o.lines)).chain(bytemuck::cast_slice(&o.pieces)).all(|v| v.is_finite()));
    // The name fits, and no letter of it is missing.
    let (strokes, letters) = parts.letters.line(NAME);
    assert!(strokes.len() <= STROKES && letters.len() <= LETTERS, "{} strokes", strokes.len());
    assert!(NAME.chars().zip(&letters).all(|(c, l)| c == ' ' || l.1 > 0));
    // By day the dark side of the hull stands in the leaves' light: something, and never more than the star's own.
    for k in 0..3 {
        let green = told.leaf_light[k * 3 + 1][3];
        assert!((0.0..0.8).contains(&green), "at {k}: {green}");
    }
    assert!(told.leaf_light[7][3] > 0.02, "{:?}", told.leaf_light);

    fill(&mut o, &mut made, &camera, 0.5 / 1400.0, &stand);
    assert!(!o.changed, "nothing moved, nothing is made again");
    stand.shut = 0.5;
    fill(&mut o, &mut made, &camera, 0.5 / 1400.0, &stand);
    assert!(o.changed, "a petal moved, and its lamp with it");
    // Ships the shader has no room for are not drawn, and one without drums neither.
    let long = ShipEdges { drums: vec![(0.0, 1.0); DRUMS + 1], ..ship.clone() };
    fill(&mut o, &mut made, &camera, 0.5 / 1400.0, &Stand { ship: &long, ..stand });
    assert!(o.told.is_none());
}

/// THE SOFT FLOODLIGHTS: a pool is as bright and as wide as the file says at both ends of its drum, its lamps stand on the leaves' posts, and the
/// steel in it stays darker than the ship's own glow, wherever the eye is. They burn while no star shines on open leaves, and by day with the
/// leaves put away as many times brighter as the glow.
#[test]
fn ship_outside_floodlights_lie_on_the_hull_as_the_file_says() {
    let (parts, ship) = (parts(), ship());
    let flood = &parts.lamps.floods[0];
    let ring = flood.ring(&ship, &parts).expect("a ship with leaves");
    assert_eq!((ring.drum, ring.x, ring.r), (1, 5460.0, parts.flower.hinge.out_m));
    assert!((ring.step * f64::from(parts.flower.leaves) - std::f64::consts::TAU).abs() < 1.0e-9);

    let module = wgpu::naga::front::wgsl::parse_str(&source()).unwrap();
    let ev = Evaluator::new(&module);
    let numbers = |v: Value| match v {
        Value::Vector(all) => all.into_iter().map(|v| if let Value::F32(v) = v { v } else { panic!("{v:?}") }).collect::<Vec<f32>>(),
        v => panic!("{v:?}"),
    };
    let on_hull = |x: f64, round: f64| DVec3::new(x, ship.hull_r * round.cos(), ship.hull_r * round.sin());
    // The way to the nearest lamp and its light, at a place on the hull.
    let (front, back) = ship.drums[ring.drum];
    let from_lamp = |x: f64, round: f64| {
        let wgsl = |v: &[f64]| Value::vec(&v.iter().map(|v| *v as f32).collect::<Vec<_>>());
        let one = |v: f64| Value::F32(v as f32);
        let args = vec![wgsl(&on_hull(x, round).to_array()), wgsl(&[front, back]), wgsl(&[ring.x, ring.r, ring.first, ring.step]), one(flood.far_end), one(flood.half_deg.to_radians()), one(0.0)];
        let v = numbers(ev.call("flood_from", args).expect("flood_from runs"));
        (Vec3::new(v[0], v[1], v[2]), v[3])
    };
    let half = flood.half_deg.to_radians();
    for lamp in [0.0, 3.0, 12.0].map(|n| ring.first + n * ring.step) {
        let (way, light) = from_lamp(back - 0.05 * (back - front), lamp);
        assert!((0.96..=1.0).contains(&light), "{light}");
        let to = (DVec3::new(ring.x, ring.r * lamp.cos(), ring.r * lamp.sin()) - on_hull(back - 0.05 * (back - front), lamp)).normalize().as_vec3();
        assert!(way.distance(to) < 1.0e-3, "{way} {to}");
        for (round, much) in [(0.0, 1.0), (half, 0.5), (-half, 0.5)] {
            let (_, light) = from_lamp(front, lamp + round);
            assert!((light - (flood.far_end * much) as f32).abs() < 2.0e-3, "{light}");
        }
    }

    // At night, candela a square metre of steel in the brightest pool, for an eye anywhere over it.
    let m = &parts.look.natural.metal;
    let steel = Value::Composite(vec![
        Value::vec(&[m.steel.0, m.steel.1, m.steel.2]),
        Value::vec(&[0.0, 0.0]),
        Value::vec(&[m.rough.0, m.rough.1]),
        Value::F32(0.0),
        Value::vec(&[0.0; 3]),
        Value::F32(1.0),
    ]);
    let mut brightest = 0.0f32;
    for k in 0..=8 {
        let (way, light) = from_lamp(front + (back - front) * f64::from(k) / 8.0, ring.first);
        let out = Vec3::new(0.0, ring.first.cos() as f32, ring.first.sin() as f32);
        let (aft, across) = (Vec3::X, Vec3::X.cross(out));
        for up in [1.0f32, 3.0, 8.0, 20.0, 45.0, 80.0].map(f32::to_radians) {
            for round in (0..36).map(|i| (i as f32 * 10.0).to_radians()) {
                let eye = out * up.sin() + (aft * round.cos() + across * round.sin()) * up.cos();
                let of = |v: Vec3| Value::vec(&v.to_array());
                let sent = numbers(ev.call("off_steel", vec![steel.clone(), of(out), of(across), of(aft), of(eye), of(way), Value::F32(way.dot(out).max(0.0))]).expect("off_steel runs"));
                let lum = 0.2126 * sent[0] + 0.7152 * sent[1] + 0.0722 * sent[2];
                brightest = brightest.max(flood.lx as f32 * light / way.dot(out).max(0.03) / std::f32::consts::PI * lum);
            }
        }
    }
    assert!(brightest > 0.3 && brightest < parts.look.glow_cd_m2(0.0), "{brightest} cd/m2");

    // When they burn.
    let camera = camera_at(Vec3::new(-7000.0, 2600.0, 8500.0), Vec3::new(1500.0, 0.0, 0.0), 55.0, 16.0 / 9.0);
    let burns = |lit: f32, open: f64| {
        let crowns = parts.flower.opened(open, 2.0);
        let mut o = ShipOutside::default();
        let stand = Stand { parts: &parts, ship: &ship, to_render: &[Pose::NONE; 3], leaves: &crowns, shut: 0.0, lit, star: Vec3::X, clock_s: 0.0, steady: false, layers: 2, paint: None, name: NAME };
        fill(&mut o, &mut None, &camera, 0.5 / 1400.0, &stand);
        let floods = o.told.expect("something to draw").floods;
        assert!(floods[0] == [[0.0; 4]; 3] && floods[2..].iter().all(|f| *f == [[0.0; 4]; 3]), "the other drums have none yet");
        let [r, g, b, _] = floods[1][1];
        assert!(r > g && g > b || r == 0.0, "warm: {r} {g} {b}");
        (0.2126 * r + 0.7152 * g + 0.0722 * b) * LUX_PER_UNIT
    };
    assert!((burns(0.0, 1.0) - flood.lx as f32).abs() < 1.0e-3);
    assert!(burns(1.0, 1.0) < 1.0e-3, "the open leaves light her then");
    let by_day = parts.look.glow_cd_m2(1.0) / parts.look.glow_cd_m2(0.0);
    assert!((burns(1.0, 0.0) / (flood.lx as f32 * by_day) - 1.0).abs() < 1.0e-3);
}

/// Each side sees its own color and no other, a watcher behind sees white alone, and a flash is as long and as bright as the file says. With
/// "reduce motion" (the clock under 0) it burns steadily.
#[test]
fn ship_outside_lights_tell_which_way_she_points() {
    let module = wgpu::naga::front::wgsl::parse_str(&source()).unwrap();
    let ev = Evaluator::new(&module);
    let number = |v: Value| if let Value::F32(v) = v { v } else { panic!("{v:?}") };
    let lamps = parts().lamps;
    let sees = |kind: LampKind, from_ahead_deg: f32| {
        let (a, b) = lamps.look(kind).arc_deg.unwrap_or((-180.0, 180.0));
        let (sin, cos) = from_ahead_deg.to_radians().sin_cos();
        let arc = [(a + b) / 2.0, (b - a) / 2.0].map(|d| Value::F32(d.to_radians() as f32));
        number(ev.call("in_arc", [Value::F32(cos), Value::F32(sin)].into_iter().chain(arc).collect()).expect("in_arc runs"))
    };
    for (deg, red, green, white) in
        [(-5.0, 1.0, 0.0, 0.0), (-90.0, 1.0, 0.0, 0.0), (-108.0, 1.0, 0.0, 0.0), (5.0, 0.0, 1.0, 0.0), (90.0, 0.0, 1.0, 0.0), (118.0, 0.0, 0.0, 1.0), (180.0, 0.0, 0.0, 1.0), (-118.0, 0.0, 0.0, 1.0)]
    {
        assert_eq!([LampKind::Port, LampKind::Starboard, LampKind::Stern].map(|k| sees(k, deg)), [red, green, white], "{deg} degrees from ahead");
        assert_eq!([LampKind::Flash, LampKind::Amber].map(|k| sees(k, deg)), [1.0, 1.0]);
    }
    // From where they hang, 31 km apart: whoever is 42 km ahead sees both, each half, and a little to one side only that side's.
    let all = parts();
    let up = all.look.numbers.up_deg.to_radians();
    let starboard = glam::DVec3::new(0.0, up.sin(), -up.cos());
    for (off_km, red, green) in [(0.0, 0.5, 0.5), (-4.0, 1.0, 0.0), (4.0, 0.0, 1.0)] {
        let eye = glam::DVec3::X * -42_000.0 + starboard * off_km * 1000.0;
        for l in all.lamps.lamps(&ship(), &all, &all.flower.opened(1.0, 2.0), 0.0) {
            let wanted = match l.kind {
                LampKind::Port => red,
                LampKind::Starboard => green,
                _ => continue,
            };
            let xyz = |v: glam::DVec3| Value::vec(&v.as_vec3().to_array());
            let way = ev.call("lamp_way", vec![xyz(l.at), xyz(eye - l.at), Value::F32(up as f32)]).expect("lamp_way runs").floats().unwrap();
            let (a, b) = all.lamps.look(l.kind).arc_deg.unwrap();
            let arc = [(a + b) / 2.0, (b - a) / 2.0].map(|d| Value::F32(d.to_radians() as f32));
            let seen = number(ev.call("in_arc", way.into_iter().map(Value::F32).chain(arc).collect()).expect("in_arc runs"));
            assert!((seen - wanted).abs() < 0.02, "{:?} at {}: {seen}, not {wanted}, from {off_km} km to starboard", l.kind, l.at);
        }
    }
    // Straight ahead both sides are seen, each half.
    assert!([LampKind::Port, LampKind::Starboard].iter().all(|k| (sees(*k, 0.0) - 0.5).abs() < 0.01));

    let beat = lamps.look(LampKind::Flash).beat.unwrap();
    let row = Hangs::Leaf(1, 0);
    let told = Value::vec(&[beat.every_s, beat.lasts_s, beat.starts_s(row), beat.brighter()].map(|v| v as f32));
    let at = |clock: f64| number(ev.call("in_beat", vec![Value::F32(clock as f32), told.clone()]).expect("in_beat runs"));
    assert_eq!([0.9, 1.1, 1.3, 2.5, 3598.1].map(at), [0.0, 2.0, 0.0, 0.0, 2.0]);
    assert_eq!(at(-1.0), 1.0);
}

#[test]
fn ship_outside_petals_stand_where_the_armors_file_says() {
    let (parts, ship) = (parts(), ship());
    let camera = camera_at(Vec3::Z * 20_000.0, Vec3::ZERO, 50.0, 1.8);
    let crowns = parts.flower.opened(1.0, 2.0);
    for shut in [0.0, 0.4, 1.0] {
        let mut o = ShipOutside::default();
        let stand = Stand { parts: &parts, ship: &ship, to_render: &[Pose::NONE; 3], leaves: &crowns, shut, lit: 1.0, star: Vec3::X, clock_s: 0.0, steady: false, layers: 2, paint: None, name: NAME };
        fill(&mut o, &mut None, &camera, 0.5 / 1400.0, &stand);
        for (row, petal, i, across) in [(0usize, 0usize, 4usize, 0.0f32), (1, 5, 16, 1.0), (2, 12, 30, -0.7)] {
            // As the shader's `petal_place` works it out.
            let (l, place) = (o.lines[row * PETAL_LINES + i], o.petals[row * 13 + petal]);
            let (side, a) = (l.shape[0] * across, across.abs().max(1.0e-6));
            let lift = l.shape[1] * a.powf(1.7);
            let (x, r) = (l.now[0] - l.now[3] * lift, l.now[1] - l.now[2] * lift);
            let open = Vec3::new(x, r * place[1] - side * place[0], r * place[0] + side * place[1]);
            let over = l.shape[2] * across;
            let (x, r) = (l.now[0] - l.now[3] * over, l.now[1] - l.now[2] * over);
            let (s, c) = (place[0].atan2(place[1]) + side / r.max(30.0)).sin_cos();
            let at = open.lerp(Vec3::new(x, r * c, r * s), l.shape[3]);
            let along = 0.995 * powf(i as f64 / 32.0, 0.92);
            let right = parts.armor.point(row, petal, along, f64::from(across), shut, 0.0) - DVec3::X * 40.0;
            assert!(at.distance(right.as_vec3()) < 0.05, "row {row}, shut {shut}: {at} for {right}");
        }
    }
}

/// PICTURES OF THE SHIP'S OUTSIDE WITHOUT THE GAME: the still rings, the hulls, the armor, the lamps and the leaves in the light of space, as
/// the game's own passes draw them; no gardens inside, no disc, no stars. In reading order: from ahead and beside, the star behind the
/// ship; the same in a planet's shadow; the flower's flight at its seconds 3 and 8; the hull from the side, the star beside it; its dark
/// side by day; the middle ring from near; the leaves' ring with its sleeves and posts; the open armor from ahead; half shut; shut; the ship's name; a panel's corner from 60 metres;
/// from ahead and far away, as an arriving ship sees it.
///
///     gh workflow run pictures.yml --ref <branch> -f names="ship_outside"      tests/snapshots/ship_outside.png
#[test]
#[ignore]
fn snapshot_ship_outside() {
    use crate::engine::big_leaves_fill::{self, tests::z_up};
    use crate::renderer::big_leaves::BigLeaves;
    use crate::renderer::ship_shade::{pictures::Shades, ShipShadeAsk};
    use crate::renderer::particle_pool::tests::on_the_card::{half, read};
    use crate::renderer::test_gpu::{open, Ask};
    const WIDE: u32 = 960;
    const TALL: u32 = 540;
    let Some(gpu) = open(Ask::new("ship outside")) else { return };
    let (device, queue) = (&gpu.device, &gpu.queue);
    let (parts, ship) = (parts(), ship());
    let shades = Shades::new(device);
    let aspect = WIDE as f32 / TALL as f32;
    let middle = Vec3::new(2700.0, 0.0, 0.0);
    // The star behind the ship and a little beside it, as it always is; and one abeam, for the paint.
    let (behind, abeam) = (Vec3::new(1.0, 0.25, 0.35).normalize(), Vec3::new(0.45, 0.5, 0.75).normalize());
    // Near the hull at the ship's side toward +z.
    let hull = |x: f32, out: f32, up: f32| Vec3::new(x, up, 2345.0 + out);
    // As data/cinema/flower.ron has the camera: so far round, so far off.
    let flying = |round_deg: f32, far: f32| {
        let (s, c) = round_deg.to_radians().sin_cos();
        middle + Vec3::new(-c, -0.407 * s, 0.914 * s) * far
    };
    let five = Vec3::new(0.966, 0.15, 0.21).normalize();
    // The eye, what it looks at, the lens, the way to the star, how much of it there is, how far the leaves are open and the armor is
    // shut, what light is multiplied by.
    // A place at the open petal of a row of armor that points to the ship's side: so far along it, from edge to edge, metres off its inner face.
    // The first row lies widest open, the last stands nearest to whoever comes from the bow.
    let (bow, ahead) = (ship.still_rings(parts.ring.gap_m)[0], Vec3::new(-0.7, 0.5, 0.5).normalize());
    let armor = |row: usize, along: f64, across: f64, inward: f64| (z_up().turn * (parts.armor.point(row, 6, along, across, 0.0, inward) + DVec3::X * bow)).as_vec3();
    let views = [
        (Vec3::new(-7000.0, 2600.0, 8500.0), Vec3::new(1500.0, 0.0, 0.0), 55.0, behind, 1.0, (1.0, 0.0), 1.0),
        (Vec3::new(-7000.0, 2600.0, 8500.0), Vec3::new(1500.0, 0.0, 0.0), 55.0, behind, 0.0, (1.0, 0.0), 2500.0),
        (flying(46.0, 43_000.0), middle, 25.6, five, 1.0, (0.09, 0.0), 1.0),
        (flying(123.0, 28_600.0), middle, 51.5, five, 1.0, (0.26, 0.0), 1.0),
        (Vec3::new(2700.0, 900.0, 9500.0), middle, 50.0, abeam, 1.0, (0.4, 0.0), 1.0),
        (Vec3::new(2700.0, -900.0, -9500.0), middle, 50.0, abeam, 1.0, (0.4, 0.0), 1.0),
        (hull(2560.0, 260.0, 160.0), hull(2730.0, 0.0, 0.0), 60.0, abeam, 1.0, (1.0, 0.0), 1.0),
        (Vec3::new(4300.0, 1500.0, 4300.0), Vec3::new(5650.0, 600.0, 2400.0), 55.0, abeam, 1.0, (0.4, 0.0), 1.0),
        (Vec3::new(-9000.0, 1800.0, 3500.0), Vec3::new(-700.0, 0.0, 0.0), 60.0, Vec3::new(-0.7, 0.5, 0.5).normalize(), 1.0, (1.0, 0.0), 1.0),
        (Vec3::new(-8000.0, 1800.0, 4500.0), Vec3::new(-700.0, 0.0, 0.0), 60.0, behind, 0.0, (1.0, 0.55), 2500.0),
        (Vec3::new(-7000.0, 1800.0, 5500.0), Vec3::new(-300.0, 0.0, 0.0), 55.0, Vec3::new(-0.7, 0.5, 0.5).normalize(), 1.0, (1.0, 1.0), 1.0),
        (Vec3::new(1335.0, 2600.0, 4300.0), Vec3::new(1335.0, 1658.0, 1658.0), 60.0, abeam, 1.0, (1.0, 0.0), 1.0),
        (hull(940.0, 60.0, 40.0), hull(990.0, 0.0, 0.0), 60.0, abeam, 1.0, (1.0, 0.0), 1.0),
        (Vec3::new(-52_000.0, 9000.0, 16_000.0), middle, 40.0, behind, 1.0, (1.0, 0.0), 1.0),
        // The star on the flower; the steel from a few metres; and its lamps at night.
        (Vec3::new(-7000.0, 2600.0, 8500.0), Vec3::new(1500.0, 0.0, 0.0), 55.0, Vec3::new(-0.7, 0.5, 0.5).normalize(), 1.0, (1.0, 0.0), 1.0),
        (hull(985.0, 5.0, 12.0), hull(988.0, 0.0, 14.0), 60.0, abeam, 1.0, (1.0, 0.0), 1.0),
        (hull(940.0, 60.0, 40.0), hull(990.0, 0.0, 0.0), 60.0, abeam, 0.0, (1.0, 0.0), 2500.0),
        (hull(2560.0, 260.0, 160.0), hull(2730.0, 0.0, 0.0), 60.0, abeam, 0.0, (1.0, 0.0), 2500.0),
        // THE ARMOR from the bow, by day and by night: its hinges and rams, the girders and the sign, its edge from a few steps; and its outer side.
        (armor(2, 0.10, 0.7, 330.0), armor(2, 0.02, 0.0, 0.0), 60.0, ahead, 1.0, (1.0, 0.0), 1.0),
        (armor(2, 0.10, 0.7, 330.0), armor(2, 0.02, 0.0, 0.0), 60.0, ahead, 0.0, (1.0, 0.0), 2500.0),
        (armor(2, 0.62, 0.9, 900.0), armor(2, 0.46, 0.0, 0.0), 60.0, ahead, 1.0, (1.0, 0.0), 1.0),
        (armor(2, 0.62, 0.9, 900.0), armor(2, 0.46, 0.0, 0.0), 60.0, ahead, 0.0, (1.0, 0.0), 2500.0),
        (armor(2, 0.378, 1.036, 16.0), armor(2, 0.37, 1.0, 5.0), 60.0, ahead, 1.0, (1.0, 0.0), 1.0),
        (armor(0, 0.60, 0.8, -900.0), armor(0, 0.46, 0.0, 0.0), 60.0, abeam, 1.0, (1.0, 0.0), 1.0),
        // A drum from two and a half kilometres, by day (no square brighter than the next) and by night (small lights on dark steel).
        (Vec3::new(600.0, 1900.0, 4400.0), Vec3::new(1900.0, 300.0, 1900.0), 65.0, abeam, 1.0, (1.0, 0.0), 1.0),
        (Vec3::new(600.0, 1900.0, 4400.0), Vec3::new(1900.0, 300.0, 1900.0), 65.0, abeam, 0.0, (1.0, 0.0), 2500.0),
    ];
    let size = wgpu::Extent3d { width: WIDE, height: TALL, depth_or_array_layers: 1 };
    let target = |format| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: Some("ship outside"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        })
    };
    let targets = [SCENE_FORMAT, taa::MOTION_FORMAT, crate::renderer::near_shade::SHARE_FORMAT, crate::renderer::reflect::SURF_FORMAT, wgpu::TextureFormat::Depth32Float].map(target);
    let seen = targets.each_ref().map(|t| t.create_view(&Default::default()));
    let mut out = image::RgbImage::new(WIDE * 2, TALL * views.len().div_ceil(2) as u32);
    for (n, (eye, at, lens, star, lit, (open_so_far, shut), exposure)) in views.into_iter().enumerate() {
        let mut camera = camera_at(eye, at, lens, aspect);
        camera.exposure = exposure;
        let mut told = camera.uniforms();
        told.sun_direction = [star.x, star.y, star.z, 133_000.0 / LUX_PER_UNIT];
        told.true_sun = [star.x, star.y, star.z, 0.0];
        told.sun_color = [1.0, 0.97, 0.93, 0.0];
        let held = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("camera"),
            size: std::mem::size_of_val(&told) as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&held, 0, bytemuck::bytes_of(&told));
        let group = shades.group(device, &held);
        let (mut b, mut o) = (BigLeaves::default(), ShipOutside::default());
        let half_pixel = f64::from((lens.to_radians() / 2.0).tan()) / f64::from(TALL);
        let crowns = parts.flower.opened(open_so_far, 2.0);
        let ring_x = ship.still_rings(parts.ring.gap_m)[2];
        big_leaves_fill::fill(&mut b, &camera, half_pixel, &big_leaves_fill::Stand { parts: &parts, ring_x, to_render: z_up(), crowns: &crowns, lit, clock_s: 5.0, layers: 2, paint: None });
        fill(&mut o, &mut None, &camera, half_pixel, &Stand { parts: &parts, ship: &ship, to_render: &[z_up(); 3], leaves: &crowns, shut, lit, star, clock_s: 5.0, steady: false, layers: 2, paint: None, name: NAME });
        b.send(device, queue, &shades.layout);
        o.send(device, queue, &shades.layout);
        if lit > 0.0 {
            let (middle, half_m) = crate::engine::big_leaves::all_of_it(&ship, &parts, ring_x, &crowns);
            let ask = ShipShadeAsk { middle: z_up().point(DVec3::X * middle).as_vec3(), toward_star: star, half_m: half_m as f32 };
            shades.draw(device, queue, &ask, &b, &o);
        }
        let mut enc = device.create_command_encoder(&Default::default());
        {
            let clear = |view| Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store } });
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[clear(&seen[0]), clear(&seen[1]), clear(&seen[2]), clear(&seen[3])],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &seen[4],
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            // As in the frame: what is solid first, for one sees it through bare film.
            o.paint(&mut pass, &group);
            b.paint(&mut pass, &group);
        }
        let rows = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(WIDE * 8), rows_per_image: Some(TALL) };
        let back = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("picture"),
            size: u64::from(WIDE * TALL * 8),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        enc.copy_texture_to_buffer(targets[0].as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &back, layout: rows }, size);
        queue.submit([enc.finish()]);
        let (x0, y0) = (n as u32 % 2 * WIDE, n as u32 / 2 * TALL);
        for (k, d) in read(&gpu, &back).chunks_exact(8).enumerate() {
            let dot = std::array::from_fn(|c| {
                let v = crate::renderer::tone_curve::tone_curve(half(u16::from_le_bytes([d[c * 2], d[c * 2 + 1]])));
                let v = if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
                (v * 255.0).round() as u8
            });
            out.put_pixel(x0 + k as u32 % WIDE, y0 + k as u32 / WIDE, image::Rgb(dot));
        }
        println!("ship outside, picture {}: {:?}, drawn by {}", n + 1, o.drawn(), gpu.describe());
    }
    std::fs::create_dir_all("tests/snapshots").unwrap();
    out.save("tests/snapshots/ship_outside.png").unwrap();
}
