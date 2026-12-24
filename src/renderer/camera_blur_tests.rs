//! What a camera blurs: the numbers of a lens against the textbook, and the real passes on a graphics card over
//! small pictures made here (docs/design/camera-blur.md, "Checks").

use glam::{Mat4, Vec3};

use super::*;

const SHIPPED: &str = humanity_core::embedded_data::LIGHTING_CAMERA_BLUR_RON;

fn look() -> Look {
    Look::parse(SHIPPED).expect("the shipped file reads")
}

#[test]
fn the_shipped_file_reads_and_a_broken_one_says_why() {
    look();
    let with = |a: &str, b: &str| {
        assert!(SHIPPED.contains(a), "the shipped file has {a}");
        Look::parse(&SHIPPED.replacen(a, b, 1)).unwrap_err()
    };
    assert!(with("f_number: 2.8", "f_number: 0.1").contains("f_number"));
    assert!(with("sensor_mm: 24.0", "sensor_mm: 0.0").contains("sensor_mm"));
    assert!(with("rings: 4", "rings: 40").contains("rings"));
    assert!(with("widest: 0.03", "widest: 0.5").contains("widest"));
    assert!(with("shutter_s: 0.02", "shutter_s: -1.0").contains("shutter_s"));
}

#[test]
fn both_are_off_until_a_person_turns_them_on() {
    let mut b = CameraBlur::default();
    assert_eq!(b.asks(), Wanted::default(), "a new player's picture is sharp");
    b.photo = Some(PhotoLens { f_number: 1.8, focus_m: 3.0, at: [0.5, 0.5] });
    assert_eq!(b.asks(), Wanted::default(), "and a photograph too, until they ask for it");
    b.focus = "photo".into();
    assert_eq!(b.asks().focus, Some((1.8, 3.0, [0.5, 0.5])));
    b.photo = None;
    assert_eq!(b.asks().focus, None, "in play nothing is out of focus");
    b.focus = "always".into();
    assert_eq!(b.asks().focus, Some((look().f_number, 0.0, [0.5, 0.5])));
    b.motion = "things".into();
    assert_eq!(b.asks().motion, Some((false, 1.0)));
    assert!(b.wants_motion() && b.wanted());
    b.strength = 0.0;
    assert_eq!(b.asks().motion, None);
    b.focus_pin = Some("off".into());
    assert_eq!(b.asks(), Wanted::default());
}

#[test]
fn the_lens_is_a_real_one() {
    let l = look();
    // A 50 mm lens on full frame sees 27 degrees up and down.
    assert!((l.fov(50.0).to_degrees() - 26.99).abs() < 0.02, "{}", l.fov(50.0).to_degrees());
    assert!((l.focal_mm(l.fov(50.0)) - 50.0).abs() < 1e-3);
    // 50 mm at f/2, focus at 2 m, a light 10 m off: 25 mm * 50 / 1950 * 0.8 = 0.5128 mm on the film, of 24.
    let px = l.circle_px(l.fov(50.0), 2.0, 1440.0, 2.0, 10.0);
    assert!((px - 0.512_82 / 24.0 * 1440.0).abs() < 0.01, "{px}");
    // At the focus nothing, and nearer it opens the other way.
    assert_eq!(l.circle_px(l.fov(50.0), 2.0, 1440.0, 2.0, 2.0), 0.0);
    assert!(l.circle_px(l.fov(50.0), 2.0, 1440.0, 2.0, 1.0) < -30.0);
}

#[test]
fn a_still_thing_moves_on_the_screen_as_the_camera_moved() {
    let proj = glam::camera::rh::proj::directx::perspective(1.0, 16.0 / 9.0, 1.0e5, 0.1);
    let view = |eye: Vec3, dir: Vec3| glam::camera::rh::view::look_to_mat4(eye, dir.normalize(), Vec3::Y);
    let (now, then) = (view(Vec3::new(1.0, 2.0, 3.0), Vec3::new(0.3, -0.1, -1.0)), view(Vec3::new(1.2, 1.9, 3.1), Vec3::new(0.35, -0.12, -1.0)));
    let m = still(proj * then, now, proj);
    for p in [Vec3::new(2.0, 1.0, -4.0), Vec3::new(-3.0, 4.0, -20.0)] {
        let (c, was) = (proj * now * p.extend(1.0), proj * then * p.extend(1.0));
        let got = m * Vec4::new(c.x, c.y, c.w, 1.0);
        assert!((got.truncate().truncate() / got.w - was.truncate().truncate() / was.w).length() < 1e-4, "{p}: {got} for {was}");
    }
}

const SIZE: (u32, u32) = (256, 192);

/// A picture made here: each pixel's light, motion (UV; 1 where a surface wrote it) and metres ahead.
type Pixel = ([f32; 3], [f32; 2], f32);

/// The real passes over `scene`, `frames` times, with the block's numbers from `block`. What comes back is the light.
fn run(wanted: Wanted, frames: u32, scene: impl Fn(u32, u32) -> Pixel, block: impl FnOnce(&mut Block)) -> Option<(Vec<[f32; 3]>, f32)> {
    use crate::renderer::atmo_luts::f32_to_f16_bits as half;
    use crate::renderer::test_gpu;
    let gpu = test_gpu::open(test_gpu::Ask::new("camera blur test"))?;
    let (device, queue) = (&gpu.device, &gpu.queue);
    let (w, h) = SIZE;
    let texture = |format: wgpu::TextureFormat, texel: usize, bytes: &[u8], usage: wgpu::TextureUsages| {
        let size = wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 };
        let t = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: usage | wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        queue.write_texture(t.as_image_copy(), bytes, wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * texel as u32), rows_per_image: None }, size);
        let v = t.create_view(&Default::default());
        (t, v)
    };
    let all: Vec<Pixel> = (0..w * h).map(|i| scene(i % w, i / w)).collect();
    let four = |f: &dyn Fn(&Pixel) -> [f32; 4]| -> Vec<u16> { all.iter().flat_map(|p| f(p).map(half)).collect() };
    let light = four(&|p| [p.0[0], p.0[1], p.0[2], 0.25]);
    let motion = four(&|p| [p.1[0], p.1[1], 0.0, 1.0]);
    let far: Vec<f32> = all.iter().map(|p| p.2).collect();
    let (scene_tex, scene_view) = texture(FORMAT, 8, bytemuck::cast_slice(&light), wgpu::TextureUsages::RENDER_ATTACHMENT);
    let (_m, motion_view) = texture(FORMAT, 8, bytemuck::cast_slice(&motion), wgpu::TextureUsages::empty());
    let (_f, far_view) = texture(wgpu::TextureFormat::R32Float, 4, bytemuck::cast_slice(&far), wgpu::TextureUsages::empty());
    let steps = build(device, FORMAT);
    let pictures = make(device, FORMAT, SIZE, &wanted);
    // A still camera: every still place was where it is.
    let mut b = Block {
        size: [w as f32, h as f32, 1.0 / w as f32, 1.0 / h as f32],
        motion: [w as f32 * 0.5, h as f32 * 0.5, 40.0, 2.0],
        lens: [0.0, 0.0, 24.0, 4.0],
        focus: [0.5, 0.5, 0.0, 1.0],
        then_home: Mat4::from_cols(Vec4::X, Vec4::Y, Vec4::new(0.0, 0.0, 0.0, 1.0), Vec4::ZERO).to_cols_array_2d(),
        then_planet: Mat4::from_cols(Vec4::X, Vec4::Y, Vec4::new(0.0, 0.0, 0.0, 1.0), Vec4::ZERO).to_cols_array_2d(),
    };
    block(&mut b);
    queue.write_buffer(&steps.block, 0, bytemuck::bytes_of(&b));
    let mut encoder = device.create_command_encoder(&Default::default());
    let from = From { scene: &scene_tex, scene_view: &scene_view, motion: &motion_view, far: &far_view };
    for _ in 0..frames {
        steps.encode(device, &mut encoder, &pictures, &from, Timers::default());
    }
    let bytes = u64::from(w * h * 8);
    let read = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: bytes + 16, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
    encoder.copy_texture_to_buffer(
        scene_tex.as_image_copy(),
        wgpu::TexelCopyBufferInfo { buffer: &read, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 8), rows_per_image: None } },
        scene_tex.size(),
    );
    encoder.copy_buffer_to_buffer(&steps.lens, 0, &read, bytes, 16);
    queue.submit([encoder.finish()]);
    read.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("the picture maps"));
    device.poll(wgpu::PollType::wait_indefinitely()).expect("the card finishes");
    let got = read.slice(..).get_mapped_range().expect("mapped");
    let float = |b: &[u8]| {
        let u = u16::from_le_bytes([b[0], b[1]]);
        let (e, m) = (i32::from((u >> 10) & 31), f32::from(u & 1023) / 1024.0);
        (if e == 0 { m * 2f32.powi(-14) } else { (1.0 + m) * 2f32.powi(e - 15) }) * if u >> 15 == 1 { -1.0 } else { 1.0 }
    };
    let light = got[..bytes as usize]
        .chunks_exact(8)
        .map(|p| {
            assert_eq!(float(&p[6..]), 0.25, "the scene's alpha stays what the world's passes wrote");
            [float(p), float(&p[2..]), float(&p[4..])]
        })
        .collect();
    let lens = f32::from_le_bytes(got[bytes as usize..bytes as usize + 4].try_into().expect("four bytes"));
    Some((light, lens))
}

fn at(p: &[[f32; 3]], x: u32, y: u32) -> [f32; 3] {
    p[(y * SIZE.0 + x) as usize]
}

const FOCUS: Wanted = Wanted { focus: Some((2.0, 0.0, [0.5, 0.5])), motion: None };
const MOTION: Wanted = Wanted { focus: None, motion: Some((true, 1.0)) };

/// A lens whose circle at endless distance is `px` wide (a radius of half that) with the focus at 2 m.
fn opened(b: &mut Block, px: f32, focus_m: f32) {
    b.lens[0] = px * 2.0;
    b.focus[2] = focus_m;
}

#[test]
fn a_far_light_becomes_a_disc_of_its_circle_and_loses_nothing() {
    // One bright patch of 4 by 4, far behind the focus, on black as far: a disc of 12 pixels' radius.
    let patch = |x: u32, y: u32| (126..130).contains(&x) && (94..98).contains(&y);
    let scene = |x, y| ([if patch(x, y) { 1.0 } else { 0.0 }; 3], [0.0; 2], 1.0e4);
    let Some((p, _)) = run(FOCUS, 1, scene, |b| opened(b, 24.0, 2.0)) else { return println!("no graphics card: not checked") };
    let sum: f32 = p.iter().map(|c| c[0]).sum();
    assert!((sum - 16.0).abs() < 2.4, "the disc holds the light of the patch: {sum} of 16");
    let row: Vec<f32> = (100..157).map(|x| at(&p, x, 96)[0]).collect();
    let lit = row.iter().filter(|v| **v > 0.012).count();
    assert!((20..=30).contains(&lit), "it is about 24 pixels wide: {lit} {row:?}");
    assert_eq!(at(&p, 100, 96)[0], 0.0, "and nothing falls beyond it");
}

#[test]
fn what_is_in_focus_stays_sharp_in_front_of_a_blurred_ground() {
    // The left half stands in the focus at 2 m, stripes of 0 and 1; the right half is far off and bright.
    let scene = |x: u32, _| if x < 128 { ([(x / 4 % 2) as f32; 3], [0.0; 2], 2.0) } else { ([4.0; 3], [0.0; 2], 1.0e4) };
    let Some((p, _)) = run(FOCUS, 1, scene, |b| opened(b, 24.0, 2.0)) else { return println!("no graphics card: not checked") };
    for x in 40..124 {
        assert_eq!(at(&p, x, 90)[0], (x / 4 % 2) as f32, "pixel {x} is as sharp as it was, with none of the ground's light on it");
    }
    assert!((at(&p, 200, 90)[0] - 4.0).abs() < 0.02, "an even ground stays even: {}", at(&p, 200, 90)[0]);
}

#[test]
fn what_is_nearer_than_the_focus_blurs_over_its_own_edge() {
    // A near dark sheet on the left (0.5 m), the focus on a bright wall at 2 m on the right.
    let scene = |x: u32, _| if x < 128 { ([0.0; 3], [0.0; 2], 0.5) } else { ([1.0; 3], [0.0; 2], 2.0) };
    let Some((p, _)) = run(FOCUS, 1, scene, |b| opened(b, 8.0, 2.0)) else { return println!("no graphics card: not checked") };
    // Its circle is 24 pixels wide, so the sheet's shade reaches 12 pixels over the wall, and less and less.
    let shade: Vec<f32> = (128..150).map(|x| at(&p, x, 90)[0]).collect();
    assert!(shade[1] > 0.3 && shade[1] < 0.75, "half of it at the edge: {shade:?}");
    assert!(shade[6] > shade[1] + 0.1 && shade[20] > 0.98, "and none past its circle: {shade:?}");
}

#[test]
fn the_focus_finds_the_middle_thing_and_turns_to_it() {
    // A wire at 0.4 m crosses the middle of a wall at 5 m.
    let scene = |x: u32, _| ([0.5; 3], [0.0; 2], if x == 128 { 0.4 } else { 5.0 });
    let Some((_, lens)) = run(FOCUS, 1, scene, |b| opened(b, 8.0, 0.0)) else { return println!("no graphics card: not checked") };
    assert!((lens - 0.2).abs() < 1e-4, "the wall is in focus, not the wire: {} m", 1.0 / lens);
    // Half of the way each frame, from the first frame's 5 m: asked for 1 m it goes 5 m, 1.67 m, and so on.
    let Some((_, lens)) = run(FOCUS, 3, scene, |b| {
        opened(b, 8.0, 1.0);
        b.focus[3] = 0.5;
    }) else {
        return;
    };
    assert_eq!(lens, 1.0, "the first frame of a lens takes the distance as it is");
}

#[test]
fn a_moving_thing_smears_along_its_way_and_the_still_ground_does_not() {
    // A white bar 8 pixels wide at 2 m that moved 0.125 of the picture (32 pixels, 16 either side) to the right,
    // over a striped wall at 6 m that stood still.
    let bar = |x: u32| (124..132).contains(&x);
    let scene = |x: u32, _| if bar(x) { ([1.0; 3], [0.125, 0.0], 2.0) } else { ([(x / 4 % 2) as f32 * 0.2; 3], [0.0; 2], 6.0) };
    let Some((p, _)) = run(MOTION, 1, scene, |_| {}) else { return println!("no graphics card: not checked") };
    for x in (0..60).chain(196..256) {
        // To the half-float's own step.
        assert!((at(&p, x, 90)[0] - (x / 4 % 2) as f32 * 0.2).abs() < 2e-4, "pixel {x} of the wall is as sharp as it was");
    }
    // Eight pixels spread over 32: the bar lies over each place for a quarter of the time, and over nothing past 20
    // pixels from its middle. Each value is the mean of ten rows, since every pixel's taps start at a grain of its own.
    let mean = |x: u32| (80..90).map(|y| at(&p, x, y)[0]).sum::<f32>() / 10.0;
    let row: Vec<f32> = (100..156).map(mean).collect();
    for x in [117, 121, 135, 139] {
        let wall = (x / 4 % 2) as f32 * 0.2;
        let share = (mean(x) - wall) / (1.0 - wall);
        assert!((share - 0.25).abs() < 0.06, "at {x} a quarter of the time: {share} {row:?}");
    }
    for x in 126..130 {
        assert!((mean(x) - 0.325).abs() < 0.09, "where it was it is no thicker, and the wall shows behind it: {row:?}");
    }
    let light: f32 = (90..166).map(|x| mean(x) - (x / 4 % 2) as f32 * 0.2).sum();
    let whole = 8.0 - (124..132).map(|x| (x / 4 % 2) as f32 * 0.2).sum::<f32>();
    assert!((light - whole).abs() < 1.2, "and it lost no light: {light} of {whole}");
}

#[test]
fn the_cameras_own_turn_is_blurred_only_when_everything_is() {
    // The whole view went a tenth of the picture to the side, as a turning camera makes it, and one thing more.
    let thing = |x: u32| (120..136).contains(&x);
    let scene = |x: u32, _| ([(x / 4 % 2) as f32; 3], [if thing(x) { 0.2 } else { 0.1 }, 0.0], 5.0);
    let turned = Mat4::from_cols(Vec4::X, Vec4::Y, Vec4::new(-0.2, 0.0, 0.0, 1.0), Vec4::ZERO).to_cols_array_2d();
    let ask = |only: f32| {
        run(MOTION, 1, scene, |b| {
            b.motion[3] = only;
            b.then_home = turned;
        })
    };
    let (Some((all, _)), Some((things, _))) = (ask(2.0), ask(1.0)) else { return println!("no graphics card: not checked") };
    let sharp = |p: &[[f32; 3]], xs: std::ops::Range<u32>| xs.map(|x| (at(p, x, 90)[0] - (x / 4 % 2) as f32).abs()).fold(0.0, f32::max);
    assert!(sharp(&all, 20..60) > 0.3, "everything: the stripes run together");
    assert_eq!(sharp(&things, 20..60), 0.0, "only things: what stands still is sharp");
    assert!(sharp(&things, 124..132) > 0.3, "and the thing that moved is not");
}
