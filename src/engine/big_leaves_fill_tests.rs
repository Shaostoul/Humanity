//! The big leaves (renderer/big_leaves.rs, engine/big_leaves_fill.rs): the shader reads and agrees with them, a leaf out of view is not drawn, and a
//! nearer one is drawn finer.

use super::*;
use crate::renderer::big_leaves::{source, ACROSS, BODY, TOLD};
use crate::renderer::{scene_target::SCENE_FORMAT, taa};
use glam::Vec3;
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
        format!("const ROWS_BUNCH: f32 = {};", humanity_ship::leaves_and_armor::ROWS_BUNCH),
        format!("const SLEEVE: u32 = {SLEEVE}u;"),
        format!("lines: array<Line, {ALL_LINES}>"),
        format!("glass: array<vec4<f32>, {GLASS}>"),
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
    fill(&mut b, &camera, 0.5 / 1400.0, &Stand { parts: &parts, ring_x: 0.0, to_render: Pose::NONE, crowns: &parts.flower.opened(open, 2.0), lit: 1.0, clock_s: 1.8e9 });
    b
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
    assert!(told.crowns.iter().all(|c| (c.glass[GLASS - 1][3] - 1.0).abs() < 1.0e-5), "the colors' shares are all of it");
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
    use crate::renderer::particle_pool::tests::on_the_card::{half, read};
    use crate::renderer::ship_shade::pictures::Shades;
    use crate::renderer::test_gpu::{open, Ask};
    const WIDE: u32 = 960;
    const TALL: u32 = 540;
    let Some(gpu) = open(Ask::new("big leaves")) else { return };
    let (device, queue) = (&gpu.device, &gpu.queue);
    let parts = parts();
    let shades = Shades::new(device);
    // A place on a leaf, and the way from it to the bow's side and along it to its end.
    let on = |crown: usize, leaf: usize, share: f64, across: f64, position: f64| {
        let (f, long) = (&parts.flower, parts.flower.crowns[crown].long_m);
        let at = |s: f64, a: f64| z_up().point(f.point(crown, leaf, s * long, a, f.turn_deg(position))).as_vec3();
        let (p, along) = (at(share, across), (at(share + 0.002, across) - at(share - 0.002, across)).normalize());
        let bow = along.cross(at(share, across + 0.01) - at(share, across - 0.01)).normalize();
        (p, if bow.x < 0.0 { bow } else { -bow }, along)
    };
    let number_at = f64::from(parts.look.numbers.on_leaf.at);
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
    ];
    let size = wgpu::Extent3d { width: WIDE, height: TALL, depth_or_array_layers: 1 };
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
    let mut out = image::RgbImage::new(WIDE * 2, TALL * views.len().div_ceil(2) as u32);
    for (n, (eye, at, (open, to), lens, lit, exposure)) in views.into_iter().enumerate() {
        let mut camera = Camera::new();
        let look = (at - eye).normalize();
        (camera.position, camera.yaw, camera.pitch) = (eye, look.x.atan2(-look.z), look.y.asin());
        (camera.fov_degrees, camera.aspect, camera.near, camera.far) = (lens, WIDE as f32 / TALL as f32, 0.5, 100_000.0);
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
        let half_pixel = f64::from((lens.to_radians() / 2.0).tan()) / f64::from(TALL);
        fill(&mut b, &camera, half_pixel, &Stand { parts: &parts, ring_x: 0.0, to_render: z_up(), crowns: &parts.flower.opened(open, to), lit, clock_s: 5.0 });
        b.send(device, queue, &shades.layout);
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
        println!("big leaves, picture {}: {:?} leaves and triangles, drawn by {}", n + 1, b.drawn(), gpu.describe());
    }
    std::fs::create_dir_all("tests/snapshots").unwrap();
    out.save("tests/snapshots/big_leaves.png").unwrap();
}
