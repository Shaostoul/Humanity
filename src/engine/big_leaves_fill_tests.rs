//! The big leaves (renderer/big_leaves.rs, engine/big_leaves_fill.rs): the shader reads and agrees with them, a leaf out of view is not drawn, and a
//! nearer one is drawn finer.

use super::*;
use crate::engine::ship_paint::told;
use crate::renderer::big_leaves::{source, ACROSS, BODY, TOLD};
use crate::renderer::{scene_target::SCENE_FORMAT, taa};
use glam::Vec3;
use humanity_core::patterns::{Pattern, Suits};
use std::path::Path;

fn parts() -> LeavesAndArmor {
    let (it, wrong) = LeavesAndArmor::load(Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data")));
    assert!(wrong.is_empty(), "{wrong:?}");
    it
}

#[test]
fn big_leaves_the_shader_reads_and_counts_as_this_file_does() {
    let module = wgpu::naga::front::wgsl::parse_str(&source()).unwrap_or_else(|e| panic!("{}", e.emit_to_string(&source())));
    let mut v = wgpu::naga::valid::Validator::new(wgpu::naga::valid::ValidationFlags::all(), wgpu::naga::valid::Capabilities::all());
    v.validate(&module).unwrap_or_else(|e| panic!("{e:?}"));
    for line in [
        format!("const PIECES: u32 = {PIECES}u;"),
        format!("const LINES: u32 = {LINES}u;"),
        format!("const ACROSS: u32 = {ACROSS}u;"),
        format!("const CROWNS: u32 = {CROWNS}u;"),
        format!("const SLEEVE: u32 = {SLEEVE}u;"),
        format!("lines: array<Line, {ALL_LINES}>"),
        "colors: array<vec4<f32>, 4>".into(),
        "0.75 * pow(max(a, 1.0e-6), 1.35) + 0.25 * a * a".into(),
    ] {
        assert!(BODY.contains(&line), "the shader has no {line:?}");
    }
    // What the shader takes for `Leaves` is what is written into it.
    let told = module.types.iter().find(|(_, t)| t.name.as_deref() == Some("Leaves")).expect("its uniform").1;
    let wgpu::naga::TypeInner::Struct { span, .. } = told.inner else { panic!("not a struct") };
    assert_eq!(span as usize, TOLD);
}

/// The plan turned as the camera flights have it (data/cinema/, `up_deg: 90`): its z is up in the picture.
pub(crate) fn z_up() -> Pose {
    Pose { turn: glam::DQuat::from_rotation_x(-std::f64::consts::FRAC_PI_2), off: DVec3::ZERO }
}

/// The leaves of the ship lying along x, so far open, looked at from `eye` along -z.
fn seen_from(eye: Vec3, open: f64) -> BigLeaves {
    let mut camera = Camera::new();
    camera.position = eye;
    (camera.yaw, camera.pitch) = (0.0, 0.0);
    let mut b = BigLeaves::default();
    let parts = parts();
    fill(&mut b, &camera, 0.5 / 1400.0, &Stand { parts: &parts, ring_x: 0.0, to_render: Pose::NONE, crowns: &parts.flower.opened(open, 2.0), lit: 1.0, clock_s: 1.8e9, layers: 2, paint: None });
    b
}

/// OF TWO LEAVES THAT OVERLAP THE NEARER IS DRAWN LAST, for one sees through them: from the bow the small ones stand before the medium ones and
/// those before the large ones, from the star's side the other way round. Sorted by their middles alone a medium leaf was painted over the number
/// of a small one that stood 800 m before it (seen in the game 2026-12-27).
#[test]
fn of_leaves_one_sees_through_the_nearer_is_drawn_last() {
    let parts = parts();
    let crowns = parts.flower.opened(1.0, 2.0);
    let apart = |a: &Leaf, b: &Leaf| (a[1] * b[1] + a[0] * b[0]).clamp(-1.0, 1.0).acos().to_degrees();
    // Round and up from straight ahead of the bow, or of the star's side, 36 km off.
    for (round, up, bow) in [(0.0_f32, 0.0_f32, true), (24.0, 14.0, true), (-30.0, -10.0, true), (180.0, 0.0, false), (155.0, 12.0, false)] {
        let (r, u) = (round.to_radians(), up.to_radians());
        let eye = Vec3::new(-r.cos() * u.cos(), u.sin(), r.sin() * u.cos()) * 36_000.0;
        let mut camera = Camera::new();
        let look = -eye.normalize();
        (camera.position, camera.yaw, camera.pitch, camera.fov_degrees) = (eye, look.x.atan2(-look.z), look.y.asin(), 70.0);
        let mut b = BigLeaves::default();
        fill(&mut b, &camera, 0.5 / 1400.0, &Stand { parts: &parts, ring_x: 0.0, to_render: Pose::NONE, crowns: &crowns, lit: 1.0, clock_s: 0.0, layers: 2, paint: None });
        let order: Vec<Leaf> = b.far_first.iter().map(|&(_, n)| b.leaves[n as usize]).collect();
        assert_eq!(order.len(), 39, "every leaf once, from {round} and {up}");
        for (n, first) in order.iter().enumerate() {
            for later in order[n + 1..].iter().filter(|l| apart(first, l) < 19.0 && l[2] != first[2]) {
                assert!((later[2] > first[2]) == bow, "from {round} and {up}: leaf {} is painted over leaf {}", later[3] + 1.0, first[3] + 1.0);
            }
        }
    }
}

#[test]
fn big_leaves_are_drawn_when_seen_and_finer_when_near() {
    let far = seen_from(Vec3::new(0.0, 0.0, 150_000.0), 1.0);
    assert_eq!(far.drawn().0, 39, "all of them");
    assert!(far.levels[2].len() == 39 && far.keels.is_empty(), "as coarse as can be, without keels");
    // Leaf by leaf: the sine of where it stands, the cosine, its crown. The eye looks along -z, so of a crown the largest sine is nearest.
    for crown in 0..3 {
        let sines: Vec<f32> = far.leaves[0..39].iter().filter(|l| l[2] == crown as f32).map(|l| l[0]).collect();
        assert!(sines.len() == 13 && sines.windows(2).all(|w| w[0] >= w[1] - 1.0e-4), "the nearest first: {sines:?}");
    }
    let behind = seen_from(Vec3::new(0.0, 0.0, -150_000.0), 1.0);
    assert_eq!((behind.drawn(), behind.all), ((0, 0), 0..39), "behind the eye, and yet all of them throw their shade");
    let near = seen_from(Vec3::new(0.0, 0.0, 17_000.0), 1.0);
    assert!(!near.levels[0].is_empty() && !near.keels.is_empty() && near.drawn().0 <= 39);
    let told = near.told.expect("something to draw");
    assert!(near.lines.len() == ALL_LINES && near.lines.iter().all(|l| [l.now, l.before, l.size, l.film, l.keel].iter().flatten().all(|v| v.is_finite())), "every number is one");
    assert!((told.waves[3] as f64) < told.waves[0] as f64 * 1000.0, "the waves' clock is wrapped");
    // Each number's window lies on its leaf with its rim, and the number in it.
    let flower = parts().flower;
    for (crown, c) in told.crowns.iter().enumerate() {
        let (at, round) = (c.colors[0][3], c.colors[1][3]);
        let half = flower.wide_m(crown, f64::from(at)) as f32 / 2.0;
        assert!(round > 100.0 && 1.085 * round < half && c.out[1] < round, "crown {crown}: a window {round} m round on a leaf {half} m to each side, its number {} m tall", c.out[1]);
    }
}

/// PICTURES OF THE LEAVES WITHOUT THE GAME: no ship between them, no planet, no stars, only the glass and its keels in the light
/// of space, as the game's own pass draws them, through its tone curve. In reading order: cupped from the side; cupped from ahead
/// with the star behind them; straight out from behind; half slid out of their sleeves; fanning out, seen from behind and from
/// beside; 45 m from the glass; the number; the star's side with its keel; ahead of them in a planet's shadow.
///
///     gh workflow run pictures.yml --ref <branch> -f names="big_leaves"      tests/snapshots/big_leaves.png
#[test]
#[ignore]
fn snapshot_big_leaves() {
    let parts = parts();
    let on = |crown: usize, leaf: usize, share: f64, across: f64, position: f64| on_leaf(&parts, crown, leaf, share, across, position);
    let number_at = on_blade(&parts, 0, f64::from(parts.look.leaves[0].number.at));
    let (glass, number, keel) = (on(0, 3, 0.5, 0.35, 1.0), on(0, 3, number_at, 0.0, 1.0), on(0, 3, 0.45, 0.0, 1.0));
    let ship = Vec3::new(-3000.0, 0.0, 0.0);
    let (out, cup) = (1.0, 2.0);
    // The eye, what it looks at, how far open the leaves are to which position, the lens, how much of the star there is, what light
    // is multiplied by.
    let views = [
        (Vec3::new(-3000.0, 5000.0, 30_000.0), ship, (1.0, cup), 50.0, 1.0, 1.0),
        (Vec3::new(-30_000.0, 6000.0, 11_000.0), ship, (1.0, cup), 50.0, 1.0, 1.0),
        (Vec3::new(26_000.0, 9000.0, 14_000.0), Vec3::ZERO, (1.0, out), 60.0, 1.0, 1.0),
        (Vec3::new(9000.0, 4000.0, 16_000.0), Vec3::new(4000.0, 0.0, 0.0), (0.22, cup), 50.0, 1.0, 1.0),
        (Vec3::new(21_000.0, 3000.0, 3000.0), Vec3::ZERO, (0.66, cup), 70.0, 1.0, 1.0),
        (Vec3::new(3000.0, 5000.0, 27_000.0), Vec3::new(3000.0, 0.0, 0.0), (0.76, cup), 60.0, 1.0, 1.0),
        (glass.0 + glass.1 * 45.0 - glass.2 * 60.0, glass.0, (1.0, out), 55.0, 1.0, 1.0),
        (number.0 + number.1 * 900.0 - number.2 * 300.0, number.0, (1.0, out), 55.0, 1.0, 1.0),
        (keel.0 - keel.1 * 420.0 - keel.2 * 500.0, keel.0, (1.0, out), 55.0, 1.0, 1.0),
        (Vec3::new(-24_000.0, 6000.0, 14_000.0), ship, (1.0, cup), 60.0, 0.0, 2500.0),
        // From near by: the scales in the sun, and the shaft's gold with the star behind it.
        (glass.0 - glass.1 * 14.0 - glass.2 * 18.0, glass.0, (1.0, out), 55.0, 1.0, 1.0),
        (keel.0 + keel.1 * 55.0 - keel.2 * 45.0, keel.0, (1.0, out), 55.0, 1.0, 1.0),
    ];
    draw_leaves(&parts, "big_leaves", (960, 540), None, None, &views);
}

/// A place on a leaf, and the way from it to the bow's side and along it to its end.
/// The share of a whole leaf that lies before `along` of its blade.
fn on_blade(parts: &LeavesAndArmor, crown: usize, along: f64) -> f64 {
    let start = parts.flower.blade_from(crown) / parts.flower.crowns[crown].long_m;
    start + along * (1.0 - start)
}

fn on_leaf(parts: &LeavesAndArmor, crown: usize, leaf: usize, share: f64, across: f64, position: f64) -> (Vec3, Vec3, Vec3) {
    let (f, long) = (&parts.flower, parts.flower.crowns[crown].long_m);
    let at = |s: f64, a: f64| z_up().point(f.point(crown, leaf, s * long, a, f.turn_deg(position))).as_vec3();
    let (p, along) = (at(share, across), (at(share + 0.002, across) - at(share - 0.002, across)).normalize());
    let bow = along.cross(at(share, across + 0.01) - at(share, across - 0.01)).normalize();
    (p, if bow.x < 0.0 { bow } else { -bow }, along)
}

/// The eye, what it looks at, how far open the leaves are to which position, the lens, how much of the star there is, what light is
/// multiplied by.
type View = (Vec3, Vec3, (f64, f64), f32, f32, f32);

/// The leaves, or `only` one of them, bare or in a paint, drawn by the game's own shader from each eye, two pictures in a row, into
/// tests/snapshots/<name>.png; and how each eye sees.
fn draw_leaves(parts: &LeavesAndArmor, name: &str, (wide, tall): (u32, u32), only: Option<(usize, usize)>, paint: Option<&Paint>, views: &[View]) -> Option<(image::RgbImage, Vec<Mat4>)> {
    use crate::renderer::particle_pool::tests::on_the_card::{half, read};
    use crate::renderer::ship_shade::pictures::Shades;
    use crate::renderer::test_gpu::{open, Ask};
    let gpu = open(Ask::new("big leaves"))?;
    let (device, queue) = (&gpu.device, &gpu.queue);
    let shades = Shades::new(device);
    let size = wgpu::Extent3d { width: wide, height: tall, depth_or_array_layers: 1 };
    let target = |format| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: Some("big leaves"),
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
    let mut eyes = Vec::new();
    let mut out = image::RgbImage::new(wide * 2, tall * views.len().div_ceil(2) as u32);
    for (n, &(eye, at, (open, to), lens, lit, exposure)) in views.iter().enumerate() {
        let mut camera = Camera::new();
        let look = (at - eye).normalize();
        (camera.position, camera.yaw, camera.pitch) = (eye, look.x.atan2(-look.z), look.y.asin());
        (camera.fov_degrees, camera.aspect, camera.near, camera.far) = (lens, wide as f32 / tall as f32, 0.5, 100_000.0);
        camera.exposure = exposure;
        let mut told = camera.uniforms();
        // The star behind the ship, a little above and beside it, as bright as it is at the Earth above the air.
        let star = Vec3::new(1.0, 0.25, 0.35).normalize();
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
        let mut b = BigLeaves::default();
        let half_pixel = f64::from((lens.to_radians() / 2.0).tan()) / f64::from(tall);
        fill(&mut b, &camera, half_pixel, &Stand { parts, ring_x: 0.0, to_render: z_up(), crowns: &parts.flower.opened(open, to), lit, clock_s: 5.0, layers: 2, paint });
        if let Some((crown, leaf)) = only {
            let own = (crown * parts.flower.leaves as usize + leaf) as f32;
            let first = b.leaves.iter().position(|l| l[3] == own).expect("the leaf is in view") as u32;
            (b.levels, b.keels, b.far_first) = ([first..first + 1, 0..0, 0..0], first..first + 1, vec![(0, first)]);
        }
        b.send(device, queue, &shades.layout);
        let draw = |enc: &mut wgpu::CommandEncoder| {
            let clear = |view| Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store } });
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[clear(&seen[0]), clear(&seen[1]), clear(&seen[2]), clear(&seen[3])],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &seen[4],
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            b.paint(&mut pass, &group);
        };
        let mut enc = device.create_command_encoder(&Default::default());
        draw(&mut enc);
        let rows = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(wide * 8), rows_per_image: Some(tall) };
        let back = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("picture"),
            size: u64::from(wide * tall * 8),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        enc.copy_texture_to_buffer(targets[0].as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &back, layout: rows }, size);
        queue.submit([enc.finish()]);
        let (x0, y0) = (n as u32 % 2 * wide, n as u32 / 2 * tall);
        for (k, d) in read(&gpu, &back).chunks_exact(8).enumerate() {
            let [r, g, blue, seen] = std::array::from_fn(|c| half(u16::from_le_bytes([d[c * 2], d[c * 2 + 1]])));
            assert!(r + g + blue <= 0.0 || seen > 0.99, "{name}, picture {n}: a leaf that the eye would take for empty sky ({seen})");
            let dot = std::array::from_fn(|c| {
                let v = crate::renderer::tone_curve::tone_curve(half(u16::from_le_bytes([d[c * 2], d[c * 2 + 1]])));
                let v = if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
                (v * 255.0).round() as u8
            });
            out.put_pixel(x0 + k as u32 % wide, y0 + k as u32 / wide, image::Rgb(dot));
        }
        eyes.push(camera.view_projection_matrix());
        // The same once more, now that everything is ready: how long it takes, to lay beside another paint or an older shader on the same machine.
        let mut enc = device.create_command_encoder(&Default::default());
        draw(&mut enc);
        enc.copy_texture_to_buffer(targets[0].as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &back, layout: rows }, size);
        let start = std::time::Instant::now();
        queue.submit([enc.finish()]);
        read(&gpu, &back);
        let took = start.elapsed().as_secs_f64() * 1000.0;
        println!("big leaves, {name}, picture {}: {:?} leaves and triangles, {took:.0} ms, drawn by {}", n + 1, b.drawn(), gpu.describe());
    }
    std::fs::create_dir_all("tests/snapshots").unwrap();
    out.save(format!("tests/snapshots/{name}.png")).unwrap();
    Some((out, eyes))
}

/// THE PETALS as a butterfly's wings (leaf_wing.wgsl), a large one, 12, a medium one, 18, and a small one, 32, by the game's own shader.
/// Of each the whole with the star behind it and from the star's side, its number from both, the whole of it in a planet's shadow and the
/// panes at its foot; of the large one also the wires, grooves and lights by its edge from both. The number must stand out from what is
/// round it.
///
///     gh workflow run pictures.yml --ref <branch> -f names="one_petal"      tests/snapshots/one_petal_large.png, _medium, _small
#[test]
#[ignore]
fn snapshot_one_petal() {
    let mut parts = parts();
    parts.look.wears.petals = PetalsWear::Butterfly;
    let poor: Vec<_> = [((0, 11), "one_petal_large"), ((1, 4), "one_petal_medium"), ((2, 5), "one_petal_small")].into_iter().flat_map(|(petal, name)| petal_pictures(&parts, petal, name)).collect();
    assert!(poor.is_empty(), "the number is hard to read in {poor:?}: 4.5 to 1 at least (WCAG 2.2, 1.4.3)");
}

/// THE SAME PETALS OF BARE FILM (leaf_film.wgsl), the large and the small one, and of the large one a rib, a pane at the edge of the solar
/// cells and the cells themselves from close by. The number stands out from the film or from its own black outline.
///
///     gh workflow run pictures.yml --ref <branch> -f names="bare_petal"      tests/snapshots/bare_petal_large.png, _small, _near
#[test]
#[ignore]
fn snapshot_bare_petal() {
    let mut parts = parts();
    parts.look.wears.petals = PetalsWear::Natural;
    let poor: Vec<_> = [((0, 11), "bare_petal_large"), ((2, 5), "bare_petal_small")].into_iter().flat_map(|(petal, name)| petal_pictures(&parts, petal, name)).collect();
    let long = parts.flower.crowns[0].long_m;
    let at = |along_m: f64, across: f64| on_leaf(&parts, 0, 11, along_m / long, across, 1.0);
    let cells_end = parts.flower.along_at(0, parts.flower.film.cells_to_m);
    let (rib, edge, cells) = (at(9000.0, 0.30), at(cells_end, 0.30), at(cells_end - 40.0, 0.30));
    let open = (1.0, 1.0);
    // The eye so far off on the bow's side (or the star's, minus) and so far toward the foot.
    let near = |on: (Vec3, Vec3, Vec3), out: f32, down: f32| (on.0 + on.1 * out - on.2 * down, on.0, open, 60.0, 1.0, 1.0);
    let views = [near(rib, 60.0, 50.0), near(rib, -60.0, 50.0), near(edge, 16.0, 9.0), near(edge, -16.0, 9.0), near(cells, 1.6, 0.8), near(cells, -1.6, 0.8), near(rib, 700.0, 500.0), near(rib, -700.0, 500.0)];
    draw_leaves(&parts, "bare_petal_near", (1280, 720), Some((0, 11)), None, &views);
    assert!(poor.is_empty(), "the number is hard to read in {poor:?}: 4.5 to 1 at least (WCAG 2.2, 1.4.3)");
}

/// EVERY LOOK that suits the ship, on her petals: the flower from both sides, one petal from both sides, and then, at two places near its
/// foot side by side, from 300 metres, from 30, as a person sees it from 1.7 metres, and a hand's breadth of it. So a look is judged at every
/// distance it is made for, and no game has to run for it.
///
///     gh workflow run pictures.yml --ref <branch> -f names="every_look"      tests/snapshots/look_<name>_flower.png, look_<name>_petal.png
#[test]
#[ignore]
fn snapshot_every_look() {
    let parts = parts();
    let data = Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data"));
    let open = (1.0, 1.0);
    let long = parts.flower.crowns[0].long_m;
    // The star's side is the lit one.
    let near = |along_m: f64, across: f64, off: f32, lens: f32| {
        let (at, bow, along) = on_leaf(&parts, 0, 11, along_m / long, across, 1.0);
        (at - bow * off - along * (0.3 * off), at, open, lens, 1.0, 1.0)
    };
    let (mid, bow, along) = on_leaf(&parts, 0, 11, 0.55, 0.0, 1.0);
    for name in Pattern::all(data) {
        let look = Pattern::named(data, &name).unwrap_or_else(|e| panic!("{e}"));
        if !look.is_for(Suits::Ship) {
            continue;
        }
        let paint = told(&look, 2, 5.0);
        let flower = [Vec3::new(44_000.0, 9_000.0, 12_000.0), Vec3::new(-44_000.0, 9_000.0, 12_000.0)].map(|eye| (eye, Vec3::ZERO, open, 50.0, 1.0, 1.0));
        draw_leaves(&parts, &format!("look_{name}_flower"), (1280, 720), None, Some(&paint), &flower);
        let mut views = vec![(mid - bow * 10_100.0 - along * 2_000.0, mid, open, 50.0, 1.0, 1.0), (mid + bow * 10_100.0 - along * 2_000.0, mid, open, 50.0, 1.0, 1.0)];
        // Nothing nearer than half a metre is drawn, so the hand's breadth is seen from 0.6 metres through a longer lens.
        for (off, lens) in [(1_500.0, 50.0), (300.0, 50.0), (30.0, 50.0), (1.7, 50.0), (0.6, 15.0)] {
            views.extend([near(3_100.0, 0.30, off, lens), near(4_300.0, -0.35, off, lens)]);
        }
        draw_leaves(&parts, &format!("look_{name}_petal"), (1280, 720), Some((0, 11)), Some(&paint), &views);
    }
}

/// A place in the middle of a stroke of a figure 1.9 tall, from its middle.
fn on_a_stroke(figure: usize) -> (f64, f64) {
    match figure {
        1 => (0.05, 0.0),
        2 => (0.0, -0.95),
        3 => (0.48, -0.45),
        8 => (0.0, 0.06),
        _ => panic!("no place is written down for the figure {figure}"),
    }
}

/// Draws one petal and tells in which pictures its number is hard to read, and how hard.
fn petal_pictures(parts: &LeavesAndArmor, petal: (usize, usize), name: &str) -> Vec<(String, f64)> {
    // As far off as fits the leaf: the first picture was made for the medium one.
    let far = (parts.flower.crowns[petal.0].long_m / parts.flower.crowns[1].long_m) as f32;
    let window = |crown: usize| parts.look.leaves[crown].number.window * parts.flower.crowns[crown].wide_m as f32;
    let number_far = window(petal.0) / window(1);
    let on = |share: f64, across: f64| on_leaf(parts, petal.0, petal.1, share, across, 1.0);
    let blade = |along: f64, across: f64| on(on_blade(parts, petal.0, along), across);
    let number = parts.look.leaves[petal.0].number;
    let number_at = on_blade(parts, petal.0, f64::from(number.at));
    // How tall the number is, as a share of the leaf's width.
    let number_tall = f64::from(parts.look.numbers.on_leaf.tall * number.window);
    let ((mid, bow, along), num, edge, foot) = (on(0.55, 0.0), on(number_at, 0.0), blade(0.36, 0.80), blade(0.12, 0.2));
    let open = (1.0, 1.0);
    let mut views = vec![
        (mid + (bow * 10100.0 - along * 2000.0) * far, mid, open, 50.0, 1.0, 1.0),
        (mid - (bow * 10100.0 + along * 2000.0) * far, mid, open, 50.0, 1.0, 1.0),
        (num.0 + (num.1 * 2300.0 - num.2 * 400.0) * number_far, num.0, open, 50.0, 1.0, 1.0),
        (num.0 - (num.1 * 2300.0 + num.2 * 400.0) * number_far, num.0, open, 50.0, 1.0, 1.0),
        (mid + (bow * 10100.0 - along * 2000.0) * far, mid, open, 50.0, 0.0, 2500.0),
        (foot.0 - foot.1 * 1100.0 - foot.2 * 500.0, foot.0, open, 50.0, 1.0, 1.0),
    ];
    if petal.0 == 0 {
        views.push((edge.0 + edge.1 * 700.0 - edge.2 * 500.0, edge.0, open, 50.0, 1.0, 1.0));
        views.push((edge.0 - edge.1 * 700.0 - edge.2 * 500.0, edge.0, open, 50.0, 1.0, 1.0));
    }
    let (wide, tall) = (1280, 720);
    let Some((seen, eyes)) = draw_leaves(parts, name, (wide, tall), Some(petal), None, &views) else { return Vec::new() };
    // Where a place of the number's own picture is, 1 as high as it: right and up of its middle, up being toward the leaf's foot.
    let (long, broad) = (parts.flower.crowns[petal.0].long_m, parts.flower.crowns[petal.0].wide_m);
    let bright = |view: usize, right: f64, high: f64| {
        let side = if view % 2 == 0 { 1.0 } else { -1.0 };
        let (y, own) = (-right * side * number_tall * broad, -high * number_tall * broad);
        let share = number_at + own / long;
        let p = on(share, y / (parts.flower.wide_m(petal.0, share * long) / 2.0)).0;
        let c = eyes[view].project_point3(p);
        let (x, y) = ((c.x * 0.5 + 0.5) * wide as f32, (0.5 - c.y * 0.5) * tall as f32);
        // The mean of a small square: one pixel may be a glint.
        let mut sum = 0.0;
        for (dx, dy) in (-1..=1).flat_map(|a| (-1..=1).map(move |b| (a, b))) {
            let at = |v: f32, d: i32, most: u32| (v as i32 + d).clamp(0, most as i32 - 1) as u32;
            let dot = seen.get_pixel(view as u32 % 2 * wide + at(x, dx, wide), view as u32 / 2 * tall + at(y, dy, tall));
            let line = |v: u8| (f64::from(v) / 255.0 + 0.055).max(0.0).powf(2.4) / 1.055f64.powf(2.4);
            sum += (0.2126 * line(dot[0]) + 0.7152 * line(dot[1]) + 0.0722 * line(dot[2])) / 9.0;
        }
        sum
    };
    let number_is = petal.0 * parts.flower.leaves as usize + petal.1 + 1;
    let mut poor = Vec::new();
    for view in 0..5 {
        // On a stroke of each of its two figures (leaf_wing.wgsl `figure`, and where `number_edge` puts them); and in the window on all
        // four sides of the number.
        let ink = [(-0.62, number_is / 10), (0.62, number_is % 10)].map(|(middle, figure)| {
            let (right, high) = on_a_stroke(figure);
            bright(view, (middle + right) / 2.32, high / 2.32)
        });
        let round = [(-0.78, 0.0), (0.78, 0.0), (0.0, -0.74), (0.0, 0.74)].map(|(right, high)| bright(view, right, high));
        // Bare film has no dark window: there the number has a black outline, the darkest place on the way out of its first stroke.
        let bare = parts.look.wears.petals == PetalsWear::Natural;
        let (right, high) = on_a_stroke(number_is / 10);
        let outline = (0..30).map(|k| bright(view, (right - 0.62) / 2.32 - f64::from(k) * 0.02, high / 2.32)).fold(1.0_f64, f64::min);
        let dim = ink[0].min(ink[1]);
        let than = |dark: f64| (dim + 0.05) / (dark + 0.05);
        let film = than(round.iter().fold(0.0_f64, |a, b| a.max(*b)));
        println!("{name}, picture {}: the number {ink:.3?}, round it {round:.3?}, its outline {outline:.3}, contrast {film:.1} and {:.1} to 1", view + 1, than(outline));
        // 3 to 1 is enough for writing as large as this (WCAG 2.2, 1.4.3, large-scale text).
        let contrast = if bare && film < 4.5 { than(outline) * 1.5 } else { film };
        if contrast < 4.5 {
            poor.push((format!("{name}, picture {}", view + 1), contrast));
        }
    }
    poor
}
