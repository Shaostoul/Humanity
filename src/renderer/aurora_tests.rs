//! The aurora (assets/shaders/pbr/31-aurora.wgsl), run from the shader's own text, and its numbers.

use super::*;
use crate::renderer::env_regions::RegionKinds;
use crate::renderer::shader_loader::wgsl_eval::{Evaluator, Value};

const PART: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/31-aurora.wgsl"));
/// The numbers of 10-lighting-patterns.wgsl that it hashes with.
const LATTICE: &str = "const LATTICE_HASH_KX: u32 = 0x27D4EB2Du;\nconst LATTICE_HASH_KY: u32 = 0x165667B1u;\nconst LATTICE_HASH_M1: u32 = 0x7FEB352Du;\nconst LATTICE_HASH_M2: u32 = 0x846CA68Bu;\n";
/// Earth's radius, km.
const EARTH: f64 = 6371.0;

fn shipped() -> Aurora {
    RegionKinds::from_ron(humanity_core::embedded_data::REGION_KINDS_RON).expect("the file reads").aurora
}

/// Where the middle of the shipped ring is when it is so strong, radians from the pole.
fn ring(strong: f32) -> f64 {
    f64::from(shipped().show.ring_rad(strong))
}

/// The part down to what needs the frame's own buffers, and a way in: the light from `t.x` to `t.y` km along a line, with a pixel of `t.z`. The
/// ring and its curtains are the shipped ones that everybody sees.
fn shader() -> String {
    let l = shipped().show;
    let told = Aurora { uses: Uses::Show, show: l, real: l }.at(0.0);
    let (calm, storm) = (l.ring_rad(l.calm), l.ring_rad(l.storm));
    let part = &PART[..PART.find("// The aurora of the body in view along").expect("the way in from the pass")];
    format!(
        "{LATTICE}{part}
        fn asked(how: vec4<f32>) -> AuroraLook {{
            let mid = mix({calm:?}, {storm:?}, clamp((how.x - {:?}) / {:?}, 0.0, 1.0));
            return AuroraLook(AURORA_BODY_KM * sin(mid), {:?}, {:?}, AURORA_BODY_KM + AURORA_LOW_KM, 1.0, how.x, how.y, how.z, {:?}, {:?}, {:?}, how.w, vec3<f32>(0.0, 0.0, -1.0));
        }}
        fn seen_along(o: vec3<f32>, d: vec3<f32>, t: vec3<f32>, how: vec4<f32>) -> vec3<f32> {{ return aurora_along(o, d, t.x, t.y, t.y, t.z, asked(how)); }}
        fn sheet_at(p: vec3<f32>, how: vec4<f32>) -> f32 {{ return aurora_at(p, asked(how)).sheet; }}
        fn below_at(p: vec3<f32>, how: vec4<f32>, sun: f32) -> vec3<f32> {{
            var l = asked(how);
            l.sun = vec3<f32>(0.0, 0.0, sun);
            return aurora_below(p, l);
        }}
        fn glow_at(high: f32, turn: f32, how: vec4<f32>) -> vec3<f32> {{ return aurora_glow(high, turn, 1, 0.0, asked(how)); }}",
        l.calm, l.storm - l.calm, told.ring[2], told.ring[1], told.ring[3], told.rich[0], told.rich[1],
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

/// THE FEW LOOKS SEE EVERY CURTAIN: from the ground, over the horizon and up to straight overhead, the few dozen looks of a pixel add up to what ten
/// times as many tell.
/// Seen red (run 51985496028) with its looks too far apart near a curtain: "line 15: 0.5603735 quickly and 0.4575282 slowly".
#[test]
fn a_few_looks_see_what_many_do() {
    let quick = shader();
    let mut slow = quick.clone();
    for (was, is) in [
        ("const AURORA_LOOKS: i32 = 384;", "const AURORA_LOOKS: i32 = 3000;"),
        ("const AURORA_STEP_KM: f32 = 2.2;", "const AURORA_STEP_KM: f32 = 0.5;"),
        ("const AURORA_STEP_GROWS: f32 = 0.005;", "const AURORA_STEP_GROWS: f32 = 0.0008;"),
        ("const AURORA_STEP_MOST_KM: f32 = 14.0;", "const AURORA_STEP_MOST_KM: f32 = 3.0;"),
    ] {
        assert_eq!(slow.matches(was).count(), 1, "the shader no longer has {was}");
        slow = slow.replace(was, is);
    }
    let (quick, slow) = (Evaluator::parse(&quick).expect("it parses"), Evaluator::parse(&slow).expect("it parses"));
    let (quick, slow) = (Sky(Evaluator::new(&quick)), Sky(Evaluator::new(&slow)));
    let (mut all, mut apart, mut lit) = (0.0, 0.0, 0);
    for k in 0..24 {
        // South of the ring and under it, looking north and up.
        let (away, turn) = (ring(0.8) + 0.09 * dice(k, 2), dice(k, 3) * std::f64::consts::TAU);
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

/// The green of a piece of the picture aurora_1_from_silverdale's second quarter, row by row: a storm, 37 degrees from the pole, looking 24 degrees
/// up and a little west of north.
fn storm_over_silverdale(sky: &Sky, from: (u32, u32), size: (u32, u32)) -> Vec<Vec<f32>> {
    let away = 37.0_f64.to_radians();
    let (up, north, east) = (P::new(-away.sin(), 0.0, away.cos()), P::new(away.cos(), 0.0, away.sin()), P::new(0.0, -1.0, 0.0));
    let (high, aside, wide) = (24.0_f64.to_radians(), -0.5_f64, 0.62);
    let level = north * aside.cos() + east * aside.sin();
    let (ahead, right, over) = (level * high.cos() + up * high.sin(), east * aside.cos() - north * aside.sin(), up * high.cos() - level * high.sin());
    let one = |x: u32, y: u32| {
        let (x, y) = ((f64::from(from.0 + x) - 399.5) / 450.0, (f64::from(from.1 + y) - 224.5) / 450.0);
        sky.light(up * (EARTH + 0.02), (ahead * wide + right * x - over * y).normalize(), (1.0 / (wide * 450.0)) as f32, [0.75, 1.05, 0.8, 30_100.0])[1]
    };
    (0..size.1).map(|y| (0..size.0).map(|x| one(x, y)).collect()).collect()
}

/// NO RUNGS ON A TALL FOLD: in a storm over Silverdale a curtain that is seen along itself is as smooth upward as its light is. The place is one that
/// looked like a ladder on 2026-12-27: 8 by 60 pixels, every sixth line across.
/// Seen red (run 52096374629) with the looks numbered by their distance from the eye: "23.1 % of the light stands in rungs".
#[test]
fn a_tall_fold_has_no_rungs() {
    let module = Evaluator::parse(&shader()).expect("it parses");
    let light = storm_over_silverdale(&Sky(Evaluator::new(&module)), (562, 20), (8, 60));
    let (mut rungs, mut all) = (0.0, 0.0);
    for y in 3..57 {
        for x in 0..8 {
            rungs += (light[y][x] - 0.5 * (light[y - 3][x] + light[y + 3][x])).abs();
            all += light[y][x];
        }
    }
    assert!(all / 432.0 > 0.2, "there is no curtain to look at");
    assert!(rungs < 0.03 * all, "{:.1} % of the light stands in rungs", 100.0 * rungs / all);
}

/// A CURTAIN HAS NO HOLES: seen nearly along itself, where a line of sight bends back from it again and again, no pixel is much darker than those
/// round it. The place is one that had black specks (2026-12-26): a storm over Silverdale, 24 by 24 pixels.
/// Seen red (run 52062048149) with the first search: "24 holes: [(8, 1), (13, 2), (9, 3), (5, 4), (13, 6), (13, 7), (8, 8), ...".
#[test]
fn a_curtain_has_no_holes() {
    let module = Evaluator::parse(&shader()).expect("it parses");
    let sky = Sky(Evaluator::new(&module));
    let light = storm_over_silverdale(&sky, (336, 215), (24, 24));
    let mut holes = Vec::new();
    for y in 1..23 {
        for x in 1..23 {
            let mut round = [light[y][x - 1], light[y][x + 1], light[y - 1][x], light[y + 1][x]];
            round.sort_by(f32::total_cmp);
            if light[y][x] < 0.6 * round[1] {
                holes.push((x, y));
            }
        }
    }
    assert!(light.iter().flatten().filter(|v| **v > 0.5).count() > 200, "there is no curtain to look at");
    assert!(holes.len() <= 1, "{} holes: {holes:?}", holes.len());
}

/// NO TEETH WHERE A LINE RUNS ALONG THE CURTAINS: from 300 km up, looking along the ring, its folds are shorter than the steps, and the picture is
/// smooth all the same. (Until the night of 2026-12-26 it had a saw's teeth there.)
/// Seen red (run 52062048149) with the first search: "4.2 % grain".
#[test]
fn a_curtain_has_no_teeth() {
    let module = Evaluator::parse(&shader()).expect("it parses");
    let sky = Sky(Evaluator::new(&module));
    let away = 38.8_f64.to_radians();
    let (up, north, east) = (P::new(-away.sin(), 0.0, away.cos()), P::new(away.cos(), 0.0, away.sin()), P::new(0.0, -1.0, 0.0));
    let (down, wide) = (15.0_f64.to_radians(), 0.7);
    let (ahead, over) = (north * down.cos() - up * down.sin(), up * down.cos() + north * down.sin());
    // A strip 6 pixels wide and 60 high, at the size the game draws it.
    let light: Vec<Vec<f32>> = (0..60)
        .map(|y| {
            (0..6)
                .map(|x| {
                    let (x, y) = ((1545.5 + f64::from(x) - 800.0) / 900.0, (415.5 + f64::from(y) - 450.0) / 900.0);
                    sky.light(up * (EARTH + 300.0), (ahead * wide + east * x - over * y).normalize(), (1.0 / (wide * 900.0)) as f32, [0.8, 1.05, 0.8, 30_100.0])[1]
                })
                .collect()
        })
        .collect();
    let (mut grain, mut all) = (0.0, 0.0);
    for y in 1..59 {
        for x in 1..5 {
            let mut round = [light[y][x - 1], light[y][x + 1], light[y - 1][x], light[y + 1][x]];
            round.sort_by(f32::total_cmp);
            grain += (light[y][x] - 0.5 * (round[1] + round[2])).abs();
            all += light[y][x];
        }
    }
    assert!(all / 232.0 > 0.1, "there is no curtain to look at");
    assert!(grain < 0.025 * all, "{:.1} % grain", 100.0 * grain / all);
}

/// NO WEAVE IN A LONG CURTAIN: from 200 km up, where a line of sight runs along one for a thousand km, two pixels side by side show nearly the same.
/// The place is one that had fine teeth in the game (2026-12-27), 24 by 12 pixels at the size it was drawn there.
/// Seen red (run 52094513651) with every line looking where its own steps fell: "1.9 % grain".
#[test]
fn a_long_curtain_has_no_weave() {
    let module = Evaluator::parse(&shader()).expect("it parses");
    let sky = Sky(Evaluator::new(&module));
    let away = 37.0_f64.to_radians();
    let (up, north, east) = (P::new(-away.sin(), 0.0, away.cos()), P::new(away.cos(), 0.0, away.sin()), P::new(0.0, -1.0, 0.0));
    let (down, wide, lines) = (4.0_f64.to_radians(), 0.65, 1387.0);
    let (ahead, over) = (north * down.cos() - up * down.sin(), up * down.cos() + north * down.sin());
    let light: Vec<Vec<f32>> = (0..12)
        .map(|y| {
            (0..24)
                .map(|x| {
                    let (x, y) = ((215.5 + f64::from(x) - 1232.0) / lines, (800.5 + f64::from(y) - 693.5) / lines);
                    sky.light(up * (EARTH + 200.0), (ahead * wide + east * x - over * y).normalize(), (1.0 / (wide * lines)) as f32, [0.5, 1.05, 0.8, 23_880.0])[1]
                })
                .collect()
        })
        .collect();
    let (mut grain, mut all) = (0.0, 0.0);
    for y in 1..11 {
        for x in 1..23 {
            let mut round = [light[y][x - 1], light[y][x + 1], light[y - 1][x], light[y + 1][x]];
            round.sort_by(f32::total_cmp);
            grain += (light[y][x] - 0.5 * (round[1] + round[2])).abs();
            all += light[y][x];
        }
    }
    assert!(all / 220.0 > 0.1, "there is no curtain to look at");
    assert!(grain < 0.01 * all, "{:.1} % grain", 100.0 * grain / all);
}

/// BRIGHT AND STILL GREEN: the light of a fold right beside the eye is shown in its own color, never past white, and more light never as less.
/// Seen red (run 52094513651) with the brightest light gone all the way to white: "[0.8000001, 2.0, 1.0] is shown as [0.5506711, 0.86466473, 0.63212055]: it is
/// nearly white".
#[test]
fn a_bright_curtain_keeps_its_color() {
    let module = Evaluator::parse(&shader()).expect("it parses");
    let eye = Evaluator::new(&module);
    let mut before = [0.0f32; 3];
    for k in 1..60 {
        let light = [0.4 * 0.2 * k as f32, 0.2 * k as f32, 0.5 * 0.2 * k as f32];
        let shown = eye.call("aurora_shown", vec![Value::vec(&light)]).expect("it runs").floats().unwrap();
        for c in 0..3 {
            assert!(shown[c] <= 1.0 && shown[c] >= before[c] - 1.0e-4, "{light:?} is shown as {shown:?}, after {before:?}");
        }
        assert!(shown[0] < 0.62 * shown[1], "{light:?} is shown as {shown:?}: it is nearly white");
        before = [shown[0], shown[1], shown[2]];
    }
    assert!(before[1] > 0.95);
}

/// SEEN FROM THE SHIP: beside the sunlit half of the planet the show's ring is there, and the real one is not. Low over the ground both are as bright as
/// their own light is.
/// Seen red (run 52094513651) without the brightness from afar: "0.000001".
#[test]
fn from_the_ship_the_ring_is_seen_beside_the_day() {
    let all = RegionKinds::from_ron(humanity_core::embedded_data::REGION_KINDS_RON).expect("the file reads").aurora;
    let (show, real) = (Aurora { uses: Uses::Show, ..all }.at(0.0), Aurora { uses: Uses::Real, ..all }.at(0.0));
    // What its own light comes to at an exposure for the day.
    let by_light = 1.0e-6;
    assert!(show.brightness(by_light, 42_164.0 - 6371.0) > 0.4, "{}", show.brightness(by_light, 35_800.0));
    assert_eq!(real.brightness(by_light, 35_800.0), by_light);
    for km in [0.0, 100.0, 255.0, 1000.0] {
        assert_eq!(show.brightness(by_light, km), by_light, "{km} km up");
    }
    // At night, close by, it is brighter than that by its own light.
    assert_eq!(show.brightness(3.0, 35_800.0), 3.0);
}

/// ITS MARK COMES UP WITH ITS LIGHT: what the lights' half picture says in its fourth number is added to the whole one's (present.wgsl
/// `keeps_color` reads it there), and a smoke's, which means something else, is not.
/// Seen red (run 52094513651) without the mark: "it hides false: green 0.375 and 0.25 in the fourth".
#[test]
#[cfg(feature = "native")]
fn the_lights_bring_their_mark() {
    use crate::renderer::half_up::{drawn_into, HalfUp, FORMAT};
    use crate::renderer::particle_pool::tests::on_the_card::{half, read};
    let Some(gpu) = crate::renderer::test_gpu::open(crate::renderer::test_gpu::Ask::new("the lights' mark")) else {
        return println!("no graphics card that may be used: not run");
    };
    let device = &gpu.device;
    let whole = wgpu::Extent3d { width: 8, height: 8, depth_or_array_layers: 1 };
    let texture = |format, usage| {
        device.create_texture(&wgpu::TextureDescriptor { label: None, size: whole, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format, usage: usage | wgpu::TextureUsages::RENDER_ATTACHMENT, view_formats: &[] })
    };
    let filled = |enc: &mut wgpu::CommandEncoder, view: &wgpu::TextureView, c: [f64; 4]| {
        let mut into = drawn_into(view);
        into[0].as_mut().expect("it is there").ops.load = wgpu::LoadOp::Clear(wgpu::Color { r: c[0], g: c[1], b: c[2], a: c[3] });
        enc.begin_render_pass(&wgpu::RenderPassDescriptor { color_attachments: &into, ..Default::default() });
    };
    for (hides, green, fourth) in [(false, 0.375, -299.75), (true, 0.3125, 0.25)] {
        let up = HalfUp::new(device, FORMAT, hides);
        let (color, depth) = (texture(FORMAT, wgpu::TextureUsages::COPY_SRC), texture(wgpu::TextureFormat::Depth32Float, wgpu::TextureUsages::TEXTURE_BINDING));
        let (view, depth) = (color.create_view(&Default::default()), depth.create_view(&Default::default()));
        let its = up.half(device, (8, 8));
        let mut enc = device.create_command_encoder(&Default::default());
        filled(&mut enc, &its, [0.0, 0.25, 0.0, if hides { 0.5 } else { -300.0 }]);
        filled(&mut enc, &view, [0.125, 0.125, 0.125, 0.25]);
        enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: &depth, depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Store }), stencil_ops: None }),
            ..Default::default()
        });
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store } })],
                ..Default::default()
            });
            up.up(device, &mut pass, &its, &depth);
        }
        let back = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: 256 * 8, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false });
        enc.copy_texture_to_buffer(color.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &back, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(256), rows_per_image: Some(8) } }, whole);
        gpu.queue.submit([enc.finish()]);
        let bytes = read(&gpu, &back);
        // (`half` knows no minus.)
        let at = |k: usize| {
            let bits = u16::from_le_bytes([bytes[4 * 256 + 4 * 8 + k * 2], bytes[4 * 256 + 4 * 8 + k * 2 + 1]]);
            half(bits & 0x7fff) * if bits >> 15 == 1 { -1.0 } else { 1.0 }
        };
        assert!((at(1) - green).abs() < 0.01 && (at(3) - fourth).abs() < 0.3, "it hides {hides}: green {} and {} in the fourth", at(1), at(3));
    }
}

/// AS BRIGHT FROM AFAR: once its curtains are finer than the pixels, the ring sends on average what they sent one by one.
/// Seen red (run 51985496028) with twice the far light: "strong 0.45, color 0: 2.61 of its light from afar".
#[test]
fn the_ring_is_as_bright_from_afar() {
    let module = Evaluator::parse(&shader()).expect("it parses");
    let sky = Sky(Evaluator::new(&module));
    for strong in [0.45, 1.0] {
        let (mut near, mut far) = ([0.0f32; 3], [0.0f32; 3]);
        // (So many, as a few curtains more or less by chance make 0.6 or 1.8 of it over 160 lines.)
        for k in 0..640 {
            let (turn, away) = (dice(k, 2) * std::f64::consts::TAU, ring(strong) + (dice(k, 3) - 0.5) * 0.14);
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
            let p = place(ring(0.8) + 0.02, turn, high);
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
    let (under, near, far) = (lit(place(ring(0.5), 1.0, 0.0), 0.5), lit(place(ring(0.5) + 0.06, 1.0, 0.0), 0.5), lit(place(ring(0.5) + 0.18, 1.0, 0.0), 0.5));
    assert!(under[1] > 0.01 && under[1] < 0.1, "under the ring {under:?}");
    assert!(under[1] > 1.5 * under[0] && under[1] > 1.5 * under[2], "it is not green: {under:?}");
    assert!(near[1] < 0.6 * under[1] && far[1] < 0.03 * under[1], "{under:?}, then {near:?}, then {far:?}");
    assert!(lit(place(ring(1.0), 1.0, 0.0), 1.0)[1] > 1.5 * under[1], "a storm lights no more");
    assert_eq!(by(place(ring(0.5), 1.0, 0.0), 0.5, 1.0)[1], 0.0, "it is lit by day");
    assert_eq!(by(place(std::f64::consts::PI - ring(0.5), 1.0, 0.0), 0.5, 1.0)[1], 0.0, "it lights the other pole");
}

/// How often a course of brightness turns round, from brighter to darker or back, by a tenth of the full white or more. Two turns are a flash.
fn turns(seen: &[f32]) -> usize {
    let (mut count, mut way, mut low, mut high) = (0, 0, seen[0], seen[0]);
    for v in seen {
        (low, high) = (low.min(*v), high.max(*v));
        if way <= 0 && v - low > 0.1 {
            count += usize::from(way < 0);
            (way, high) = (1, *v);
        } else if way >= 0 && high - v > 0.1 {
            count += usize::from(way > 0);
            (way, low) = (-1, *v);
        }
    }
    count
}

/// IT NEVER FLASHES (docs/reference/findings/2026-12-23-flash-and-pattern-limits.md): over a whole storm its strength moves by less than a
/// hundredth in a second, and what a line of sight shows turns from brighter to darker, by a tenth or more, not even once in a second.
/// Seen red (run 51985496028) with storms that rise ten times as fast: "at 2 s it goes from 0.46184063 to 0.4754931 in a second".
/// And (run 52059986685) with a clock forty times as fast: "line 0 turned 6 times in six seconds: [0.09389156, 0.120619655, 0.115147114, ...".
#[test]
fn an_aurora_never_flashes() {
    // The counting itself: one long rise is no turn, a bump is one, and a flicker is one after another.
    assert_eq!([turns(&[0.0, 0.3, 0.6, 1.0]), turns(&[0.0, 0.5, 1.0, 0.5, 0.0]), turns(&[0.0, 0.3, 0.0, 0.3, 0.0, 0.3]), turns(&[0.5, 0.55, 0.5])], [0, 1, 4, 0]);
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
    let storm = f64::from(all.show.minutes) * 60.0;
    for k in 0..10 {
        // At a storm's height, and while it rises and drives the ring away from the pole.
        let from = storm * (20 + k) as f64 + if k % 2 == 0 { 0.25 } else { 0.1 } * storm;
        let (turn, away) = (dice(k, 7) * 6.0, ring(all.show.strength(from)) + 0.03);
        let eye = place(away, turn, 0.02);
        let north = P::new(-away.cos() * turn.cos(), -away.cos() * turn.sin(), away.sin());
        let way = (eye.normalize() + north * (0.4 + dice(k, 8))).normalize();
        // Twelve looks a second for six seconds, all as shown on the screen.
        let seen: Vec<f32> = (0..72)
            .map(|i| {
                let now = all.at(from + f64::from(i) / 12.0);
                1.0 - (-1.55 * sky.light(eye, way, 1.0 / 900.0, [now.how[0], now.how[1], now.how[2], now.seconds])[1]).exp()
            })
            .collect();
        let turned = turns(&seen);
        assert!(turned <= 4, "line {k} turned {turned} times in six seconds: {seen:?}");
    }
}

/// THE FILE'S NUMBERS: both sets are ones it can draw, the real one is calmer in everything and nearer to the pole, and nothing jumps or goes dark
/// when the day changes.
/// Seen red (run 51985496028) with the real folds at 1.2: "assertion failed: r.calm < s.calm", at the line that compares the two sets.
/// And (run 52059986685) with a clock that begins again at midnight: "its clock jumps at midnight: Now { ... seconds: 3455980.0 }, Now { ... seconds: 20.0 }".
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
    assert!(r.ring_deg.0 < s.ring_deg.0 && r.ring_deg.1 < s.ring_deg.1 && r.grown < s.grown && r.pink < s.pink && r.red < s.red);
    for l in [s, r] {
        assert!(20.0 < l.ring_deg.0 && l.ring_deg.0 < l.ring_deg.1 && l.ring_deg.1 < 45.0 && (30.0..120.0).contains(&l.apart_km), "{l:?}");
    }
    for uses in [Uses::Show, Uses::Real] {
        all.uses = uses;
        for midnight in [0.0, 86_400.0, 20_814.0 * 86_400.0] {
            let (before, after) = (all.at(midnight - 0.5), all.at(midnight + 0.5));
            assert!((before.seconds - after.seconds).abs() <= 1.0, "its clock jumps at midnight: {before:?}, {after:?}");
            assert!((before.how[0] - after.how[0]).abs() < 0.01 && before.how[3] == all.look().light && after.how[3] == all.look().light);
            assert!((before.ring[0] - after.ring[0]).abs() < 0.001 && before.ring[1..] == after.ring[1..]);
        }
    }
}

/// SILVERDALE HAS BIG NORTHERN LIGHTS (47.645 N, 122.69 W; the operator, 2026-12-26: "I really want to be able to see them down in Silverdale,
/// WA"): on a calm night the ring's middle stands a few degrees north of it, high over the hills, with light from 15 to 30 degrees up all along the
/// north; the greatest storm brings it overhead. As it would really be on such a night, there is nothing.
/// Seen red (run 52059986685) with a ring from 24 to 31.5 degrees: "13.008456339912057 and 5.508457838752834".
#[test]
fn silverdale_has_big_northern_lights() {
    let earth = std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/data/planets/earth.ron")).expect("the Earth's file is there");
    let earth: humanity_terrain::planet::PlanetDef = ron::from_str(&earth).expect("it reads");
    let home = humanity_terrain::planet_heightmap::latlon_to_dir(47.645, -122.69);
    let away = f64::from(home.dot(earth.magnetic_north())).acos();
    assert!((away.to_degrees() - 37.0).abs() < 0.1, "Silverdale is {} degrees from the magnetic pole", away.to_degrees());
    let show = shipped().show;
    let gap = |strong: f32| (away - ring(strong)).to_degrees();
    assert!((2.5..4.5).contains(&gap(show.calm)) && (-1.0..1.0).contains(&gap(show.storm)), "{} and {}", gap(show.calm), gap(show.storm));
    let part = shader();
    let module = Evaluator::parse(&part).expect("it parses");
    let sky = Sky(Evaluator::new(&module));
    // How many of so many lines to the north show light an eye would call bright, on nights of all kinds.
    let bright = |strong: f32| {
        let mut lit = 0;
        for k in 0..60 {
            let turn = dice(k, 1) * std::f64::consts::TAU;
            let up = place(away, turn, 0.0).normalize();
            let north = P::new(-away.cos() * turn.cos(), -away.cos() * turn.sin(), away.sin());
            let east = P::new(-turn.sin(), turn.cos(), 0.0);
            let (high, aside) = ((15.0 + 15.0 * dice(k, 2)).to_radians(), (dice(k, 3) - 0.5) * 1.2);
            let way = up * high.sin() + (north * aside.cos() + east * aside.sin()) * high.cos();
            let how = [strong, show.folds, show.rays, (dice(k, 4) * 80_000.0) as f32];
            lit += usize::from(sky.light(up * (EARTH + 0.02), way, 1.0 / 900.0, how)[1] > 0.1);
        }
        lit
    };
    let calm = bright(show.calm);
    println!("on a calm night {calm} of 60 lines to the north are bright");
    assert!(calm >= 20, "a calm night in Silverdale: only {calm} of 60 lines to the north are bright");
    let real = shipped().real;
    let feet = |ring: f64| {
        let gap = away - ring;
        ((gap.cos() - EARTH / (EARTH + 300.0)) / gap.sin()).atan().to_degrees()
    };
    assert!(feet(f64::from(real.ring_rad(real.calm))) < 5.0, "the real ring's tops stand higher over Silverdale than they do");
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
    crate::renderer::env_regions::push_auroral_ovals(&mut regions, Some(&table), 6371.0, glam::Vec3::Y);
    let rows = crate::renderer::env_regions::pack_all(&regions, regions.len());
    let look = crate::renderer::exposure::curve::Look::parse(humanity_core::embedded_data::LIGHTING_EXPOSURE_RON).expect("the eye's file reads");
    let src = [LATTICE, crate::renderer::tone_curve::WGSL, "
struct EnvRegion { dir_radius: vec4<f32>, kind_shape: vec4<f32>, params: vec4<f32> };
@group(0) @binding(14) var<storage, read> env_regions: array<EnvRegion>;
// Midnight on the side of the pole we look from.
fn true_sun() -> vec3<f32> { return vec3<f32>(0.0, 0.0, -1.0); }
", PART, "
// Where the eye is (radians from the pole, km up), where it looks (up, aside); how wide, the seconds; the aurora.
struct Seen { eye: vec4<f32>, more: vec4<f32>, how: vec4<f32>, ring: vec4<f32>, rich: vec4<f32> };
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
    let raw = aurora_emission(ro, rd, 0.0, t1, rp, 1.0 / (s.more.x * 450.0), s.how, s.ring, s.rich, s.more.y);
    let light = tone_curve_inverse(aurora_shown(raw)) * s.more.z + sky;
    seen[at.y * 1600u + at.x] = vec4<f32>(light, 1.0);
}
"].concat();
    let all = table.aurora;
    // `eye`: radians from the pole, km up, looking so far up and aside; `strong` 0 to 1.
    let draw = |name: &str, views: [([f32; 4], f32, f32, Uses); 4]| {
        let told: Vec<[f32; 4]> = views.iter().flat_map(|(eye, wide, strong, uses)| {
            let l = if *uses == Uses::Real { all.real } else { all.show };
            let told = Aurora { uses: *uses, ..all }.at(0.0);
            let ring = [l.ring_rad(*strong), told.ring[1], told.ring[2], told.ring[3]];
            [*eye, [*wide, 30_100.0, look.aurora / crate::renderer::light::LUX_PER_UNIT, 0.0], [*strong, l.folds, l.rays, l.light], ring, told.rich]
        }).collect();
        let seen = crate::renderer::test_pictures::computed(&gpu, src.clone(), bytemuck::cast_slice(&rows), &told, SIZE);
        crate::renderer::test_pictures::save(name, &seen, &look, SIZE);
    };
    let (show, real) = (Uses::Show, Uses::Real);
    let (some, storm) = (0.55, 1.0);
    // Silverdale's waterfront, looking north: 37 degrees from the magnetic pole.
    let home = |km: f32, up_deg: f32, aside: f32| [37.0f32.to_radians(), km, up_deg.to_radians(), aside];
    draw("aurora_1_from_silverdale", [(home(0.02, 19.0, 0.0), 0.62, all.show.calm, show), (home(0.02, 24.0, -0.5), 0.62, 0.75, show), (home(0.02, 42.0, 0.3), 0.62, storm, show), (home(0.02, 88.0, 0.0), 0.62, storm, show)]);
    draw("aurora_2_from_the_ship", [(home(200.0, -4.0, 0.0), 0.7, all.show.calm, show), (home(415.0, -16.0, 0.6), 0.8, storm, show), ([0.95, 4000.0, -0.72, 0.0], 1.2, some, show), ([0.9, 42_000.0, -1.45, 0.0], 3.2, storm, show)]);
    // As the four places in tests/visual/vantages.json see it: so many degrees outside the ring, so high, looking so far up from straight down.
    let from = |off_deg: f32, km: f32, down: f32| [(all.show.ring_deg.0 + off_deg).to_radians(), km, (down - 90.0).to_radians(), 0.0];
    draw("aurora_3_vantages", [(from(5.3, 300.0, 75.0), 0.7, 0.8, show), (from(22.3, 600.0, 68.0), 0.7, 0.8, show), (from(25.3, 1200.0, 57.0), 0.7, 0.8, show), (from(5.3, 300.0, 75.0), 0.7, all.show.calm, show)]);
    let under = [(all.real.ring_deg.0 + 2.6).to_radians(), 0.02, 0.33, 0.18];
    let over = [(all.real.ring_deg.0 + 4.7).to_radians(), 415.0, -0.33, 0.92];
    draw("aurora_4_real", [(under, 0.62, all.real.calm, real), (home(0.02, 19.0, 0.0), 0.62, all.real.storm, real), (over, 0.8, all.real.calm, real), (over, 0.8, all.real.storm, real)]);
}
