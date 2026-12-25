//! Tests of the light of screens (screen_light.rs).

use super::*;
use crate::renderer::light::spot_cone_attenuation;
use crate::renderer::test_gpu;

const SHIPPED: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/lighting/screen_light.ron"));

#[test]
fn the_shipped_file_reads_and_a_bad_one_is_refused() {
    assert!(Tuning::parse(SHIPPED).expect("screen_light.ron reads").screens > 0);
    for (from, to) in [("screens: 8", "screens: 900"), ("reach_m: 8.0", "reach_m: 0.0"), ("within_m: 25.0", "within_m: -1.0")] {
        assert!(SHIPPED.contains(from), "the shipped file says {from}");
        assert!(Tuning::parse(&SHIPPED.replace(from, to)).is_err(), "{to} is refused");
    }
}

/// A sheet that glows evenly sends out pi times what it sends straight ahead, nothing behind it, and its size comes
/// back out of the one number it is carried in, as 86-shiny.wgsl takes it apart.
#[test]
fn a_screen_shines_as_a_flat_sheet_does() {
    let l = RoomLight::sheet(Vec3::ZERO, [1.0; 3], 1.0, 8.0, Vec3::Z, (0.8, 0.45));
    let toward = |c: f32| spot_cone_attenuation(Vec3::new((1.0 - c * c).sqrt(), 0.0, c), l.dir, l.cos_inner, l.cos_outer);
    let all: f32 = (0..2000).map(|i| toward((i as f32 + 0.5) / 2000.0) * 2.0 * std::f32::consts::PI / 2000.0).sum();
    assert!((all / std::f32::consts::PI - 1.0).abs() < 0.01, "{all} in all");
    assert_eq!((toward(1.0), toward(-0.5)), (1.0, 0.0));
    let whole = l.cos_inner - 2.0;
    let wide = (whole / 4000.0).floor();
    let half = (wide / 128.0, (whole - wide * 4000.0) / 128.0);
    assert!((half.0 - 0.8).abs() < 0.005 && (half.1 - 0.45).abs() < 0.005, "{half:?}");
}

/// The room takes the picture's colour, as strong as the screen is large and its white bright; a black screen is no
/// lamp at all.
#[test]
fn the_lamp_has_the_pictures_colour() {
    let at = |mean, white| lamp(Vec3::ZERO, Vec3::Z, (1.0, 0.5), mean, white, 8.0);
    let l = at([0.1, 0.4, 0.2], 0.01).expect("a lamp");
    assert_eq!(l.color, [0.25, 1.0, 0.5]);
    assert!((l.intensity - 0.4 * 0.01 * 2.0).abs() < 1.0e-6, "{}", l.intensity);
    assert!(at([0.0; 3], 0.05).is_none());
    // White follows the light around it, between a real screen's dimmest and brightest.
    assert_eq!((white(1.0e9), white(1.0e-9)), WHITE);
    assert!((white(50.0) - 0.02).abs() < 1.0e-6);
}

/// Two pictures, one half red and half dark blue, one plain: their means are of light, not of the numbers stored, each
/// comes back for its own screen, and a screen no longer asked about is forgotten.
#[test]
fn a_pictures_mean_comes_back() {
    use wgpu::util::DeviceExt;
    let Some(gpu) = test_gpu::open(test_gpu::Ask::new("screen light test")) else {
        println!("no graphics card here: skipped");
        return;
    };
    let (device, queue) = (&gpu.device, &gpu.queue);
    let (w, h) = (64u32, 36u32);
    let picture = |f: &dyn Fn(u32) -> [u8; 4]| {
        let bytes: Vec<u8> = (0..w * h).flat_map(|i| f(i % w)).collect();
        let t = device.create_texture_with_data(
            queue,
            &wgpu::TextureDescriptor {
                label: Some("screen light test picture"),
                size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8UnormSrgb,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            },
            Default::default(),
            &bytes,
        );
        t.create_view(&Default::default())
    };
    // 188 is half of full light.
    let two = picture(&|x| if x < w / 2 { [255, 0, 0, 255] } else { [0, 0, 188, 255] });
    let plain = picture(&|_| [188, 188, 188, 255]);
    let mut s = ScreenLight::default();
    let near = |got: Option<[f32; 3]>, want: [f32; 3]| {
        let got = got.expect("a mean");
        assert!((0..3).all(|k| (got[k] - want[k]).abs() < 0.02), "{got:?}, wanted {want:?}");
    };
    s.ask(device, queue, &[(7, &two), (9, &plain)], None);
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    s.take();
    near(s.mean(7), [0.5, 0.0, 0.25]);
    near(s.mean(9), [0.5, 0.5, 0.5]);
    s.ask(device, queue, &[(9, &two)], None);
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    s.take();
    near(s.mean(9), [0.5, 0.0, 0.25]);
    assert!(s.mean(7).is_none(), "a screen out of reach is forgotten");
}
