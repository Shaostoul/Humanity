//! The graphics card draws the sky the tested CPU twin works out (`atmo_luts`).

use super::*;
use crate::renderer::atmo_luts as twin;

const LUT: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/sky_view_lut.wgsl"));
const READERS: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/08-sky-light.wgsl"));
const ROOMS: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/room_probes_update.wgsl"));

/// The numbers after `const NAME: type = ` in a shader.
fn numbers(src: &str, name: &str) -> Vec<f32> {
    let at = src.find(&format!("const {name}: ")).unwrap_or_else(|| panic!("the shader has no {name}"));
    let line = src[at..].split(';').next().unwrap();
    let value = line.split('=').nth(1).unwrap().trim();
    let inner = value.split_once('(').map_or(value, |(_, rest)| rest.trim_end_matches(')'));
    inner.split(',').map(|n| n.trim().parse().unwrap_or_else(|_| panic!("{name}: {n}"))).collect()
}

#[test]
fn the_shaders_hold_the_twin_s_numbers() {
    use crate::renderer::atmosphere as air;
    for (name, want) in [
        ("TAU_RAYLEIGH", air::TAU_RAYLEIGH),
        ("MIE_G", air::MIE_G),
        ("MIE_H_RATIO", twin::MIE_H_RATIO),
        ("OZONE_ALT_H", twin::OZONE_ALT_H),
        ("OZONE_HALF_H", twin::OZONE_HALF_H),
        ("TOP_H", twin::TOP_H),
        ("GROUND_ALBEDO", twin::GROUND_ALBEDO),
        ("SKY_VIEW_STEPS", twin::SKY_VIEW_STEPS as f32),
        ("MS_STEPS", twin::MS_STEPS as f32),
        ("MS_DIRS", twin::MS_DIRS as f32),
        ("MS_MU_MIN", twin::MS_MU_MIN),
        ("LIGHT_RINGS", twin::LIGHT_RINGS as f32),
        ("LIGHT_ROUND", twin::LIGHT_ROUND as f32),
        ("SKY_COLS", SKY_VIEW_W as f32),
        ("SKY_ROWS", SKY_VIEW_H as f32),
    ] {
        assert_eq!(numbers(LUT, name), [want], "sky_view_lut.wgsl's {name}");
    }
    assert_eq!(numbers(LUT, "OZONE_TAU"), twin::OZONE_TAU);
    for (text, prefix) in [(READERS, ""), (ROOMS, "GI_")] {
        assert_eq!(numbers(text, &format!("{prefix}SKY_COLS")), [SKY_VIEW_W as f32]);
        assert_eq!(numbers(text, &format!("{prefix}SKY_ROWS")), [SKY_VIEW_H as f32]);
    }
    for (text, name) in [(READERS, "SKY_PICTURE"), (ROOMS, "GI_SKY_PICTURE"), (LUT, "SKY_PICTURE")] {
        assert_eq!(numbers(text, name), [PICTURE_W as f32, PICTURE_H as f32], "{name}");
    }
    for (text, name) in [(READERS, "MOON_ROW"), (ROOMS, "GI_MOON_ROW")] {
        assert_eq!(numbers(text, name), [MOON_ROW as f32], "{name}");
    }
    assert_eq!(numbers(READERS, "SUN_UNITS"), [twin::SUN_UNITS]);
    assert_eq!(numbers(READERS, "NIGHT_SKY"), [twin::NIGHT_SKY]);
}

/// A slip in the shader is a failed test here and not a world with no sky.
#[test]
fn the_shader_validates() {
    let module = wgpu::naga::front::wgsl::parse_str(LUT).unwrap_or_else(|e| panic!("sky_view_lut.wgsl parses: {}", e.emit_to_string(LUT)));
    wgpu::naga::valid::Validator::new(wgpu::naga::valid::ValidationFlags::all(), wgpu::naga::valid::Capabilities::all())
        .validate(&module)
        .unwrap_or_else(|e| panic!("sky_view_lut.wgsl validates: {e:?}"));
}

fn from_half(h: u16) -> f32 {
    let sign = if h & 0x8000 != 0 { -1.0 } else { 1.0 };
    let man = (h & 0x3ff) as f32;
    match ((h >> 10) & 0x1f) as i32 {
        0 => sign * man * 2f32.powi(-24),
        e => sign * (1.0 + man / 1024.0) * 2f32.powi(e - 15),
    }
}

/// The sky's picture as it is after one frame's passes: rows of texels, rgb.
fn drawn(device: &wgpu::Device, queue: &wgpu::Queue, pass: &SkyViewPass, uniform: &SkyViewUniform, moon: Option<f32>) -> Vec<Vec<[f32; 3]>> {
    let (w, h) = (PICTURE_W, 2 * MOON_ROW);
    let row = (w * 8).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("sky test readback"),
        size: (row * h) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    pass.encode(queue, &mut encoder, uniform, moon, None);
    encoder.copy_texture_to_buffer(
        pass.target.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(h) },
        },
        wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
    );
    queue.submit(std::iter::once(encoder.finish()));
    let slice = buffer.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    let bytes = slice.get_mapped_range().expect("the readback buffer is mapped").to_vec();
    (0..h)
        .map(|y| {
            (0..w)
                .map(|x| {
                    let at = (y * row + x * 8) as usize;
                    std::array::from_fn(|c| from_half(u16::from_le_bytes([bytes[at + c * 2], bytes[at + c * 2 + 1]])))
                })
                .collect()
        })
        .collect()
}

/// THE SHADER IS THE TWIN'S TRANSCRIPTION: the graphics card's own sky and its light added up, by day, at
/// sunset and in a dusk, against the CPU's, at the same directions; and the same again for the Moon, whose
/// sky is the Sun's for a light where the Moon is, in the rows under it.
#[test]
fn the_graphics_card_draws_the_twin_s_sky() {
    let Some(gpu) = crate::renderer::test_gpu::open(crate::renderer::test_gpu::Ask::new("sky view test")) else { return };
    let def = ron::from_str(humanity_core::embedded_data::PLANET_EARTH_RON).expect("earth.ron parses");
    let (air, _) = AirParams::of(&def).expect("Earth has air");
    let ms = air.multiple_scattering();
    let pass = SkyViewPass::new(&gpu.device);
    let r = air.rp + 2.0e-3 * air.h;
    for (deg, moon) in [(40.0f32, None), (0.5, None), (-7.0, None), (-7.0, Some(40.0f32))] {
        let mut picture = drawn(&gpu.device, &gpu.queue, &pass, &SkyViewUniform::new(&air, r, deg.to_radians().sin()), moon.map(|m| m.to_radians().sin()));
        let by_the_moon = picture.split_off(MOON_ROW as usize);
        if moon.is_none() {
            assert!(by_the_moon.iter().flatten().all(|t| *t == [0.0; 3]), "a sky by the Moon with none leading");
        }
        // The Moon's rows hold the sky of a light where the Moon is.
        let (deg, picture) = moon.map_or((deg, picture), |m| (m, by_the_moon));
        let mu_s = deg.to_radians().sin();
        for y in [52usize, 60, 75, 99] {
            for x in [0usize, 40, 100, 199] {
                let s = 2.0 * (y as f32 + 0.5) / SKY_VIEW_H as f32 - 1.0;
                let mu_v = (s.signum() * s * s * std::f32::consts::FRAC_PI_2).sin();
                let cos_az = ((x as f32 + 0.5) / SKY_VIEW_W as f32 * std::f32::consts::PI).cos();
                let want = twin::to_table(air.sky(r, mu_v, cos_az, mu_s, &ms));
                for c in 0..3 {
                    let got = picture[y][x][c];
                    assert!((got - want[c]).abs() < 0.01 * want[c] + 1.0e-4, "the Sun {deg}, texel {x},{y}, colour {c}: {got}, the twin {}", want[c]);
                }
            }
        }
        // The light added up, for a Sun of strength 1.
        let sums = air.sky_light(r, mu_s, &ms);
        let last = &picture[SKY_VIEW_H as usize];
        let most = sums.level.iter().fold(0.0f32, |a, b| a.max(*b));
        for (i, want) in std::iter::once(&sums.level).chain(&sums.terms).enumerate() {
            for c in 0..3 {
                let root = last[i][c];
                let got = root * root * root * root * root.signum() * twin::SUN_UNITS;
                assert!((got - want[c]).abs() < 0.02 * most, "the Sun {deg}, sum {i}, colour {c}: {got}, the twin {}", want[c]);
            }
        }
    }
}
