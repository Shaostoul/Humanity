//! The sea worked out on the graphics card, read back. Each test was seen red once: the fault is named at its assertion.

use super::*;
use crate::renderer::test_gpu::{self, Ask};
use glam::DVec3;
use humanity_terrain::sea_waves::Look;

struct Sheets {
    /// One level's texels of all twelve layers.
    texels: Vec<[f32; 4]>,
}

impl Sheets {
    fn at(&self, layer: usize, x: usize, y: usize) -> [f32; 4] {
        self.texels[(layer * N + y % N) * N + x % N]
    }

    /// As the sampler reads it: between four points.
    fn between(&self, layer: usize, u: f32, v: f32) -> [f32; 4] {
        let (x, y) = (u.rem_euclid(1.0) * N as f32 - 0.5 + N as f32, v.rem_euclid(1.0) * N as f32 - 0.5 + N as f32);
        let (i, j, fx, fy) = (x as usize, y as usize, x.fract(), y.fract());
        let (a, b, c, d) = (self.at(layer, i, j), self.at(layer, i + 1, j), self.at(layer, i, j + 1), self.at(layer, i + 1, j + 1));
        std::array::from_fn(|k| (a[k] * (1.0 - fx) + b[k] * fx) * (1.0 - fy) + (c[k] * (1.0 - fx) + d[k] * fx) * fy)
    }
}

fn half(b: u16) -> f32 {
    let (e, m) = (i32::from(b >> 10 & 31), f32::from(b & 1023));
    let v = if e == 0 { m * 2.0f32.powi(-24) } else { (1.0 + m / 1024.0) * 2.0f32.powi(e - 15) };
    if b >> 15 == 1 { -v } else { v }
}

/// Run the sea for `frames` frames of `step_s`, and read what is in the texture then.
fn run(gpu: &test_gpu::Gpu, sea: &mut SeaWaves, start: f64, frames: u32, step_s: f32) -> Sheets {
    let (device, queue) = (&gpu.device, &gpu.queue);
    let (steps, picture) = (Steps::new(device), SeaPicture::new(device));
    let water = Water::new(device, queue, &steps, &picture, sea);
    for f in 0..frames {
        sea.set_clock(start + f64::from(f) * f64::from(step_s));
        queue.write_buffer(&water.now, 0, bytemuck::bytes_of(&sea_now(sea, step_s, 0, f > 0)));
        let mut encoder = device.create_command_encoder(&Default::default());
        encode(&mut encoder.begin_compute_pass(&Default::default()), &steps, &water, f == 0);
        queue.submit([encoder.finish()]);
    }
    let row = N as u32 * 8;
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("sea read back"),
        size: u64::from(row) * N as u64 * u64::from(LAYERS),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        picture.texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo { buffer: &buffer, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(N as u32) } },
        picture.texture.size(),
    );
    queue.submit([encoder.finish()]);
    buffer.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("the sea reads back"));
    device.poll(wgpu::PollType::wait_indefinitely()).expect("the card finishes");
    let texels = bytemuck::cast_slice::<u8, [u16; 4]>(&buffer.slice(..).get_mapped_range().expect("mapped")).iter().map(|t| t.map(half)).collect();
    Sheets { texels }
}

fn sea(wind: (f32, f32)) -> (SeaWaves, DVec3) {
    let p = DVec3::new(0.3, 0.7, -0.5).normalize() * 6_371_000.0;
    let mut s = SeaWaves::new(Look::read(), 7, p, 9.81);
    s.blow(p, wind, None, false);
    (s, p)
}

/// What a swimmer rides is the water that is drawn. (Red: `now` turned the other way in `cs_waves`; the half point left
/// out of `rows`.)
#[test]
fn the_water_drawn_is_the_water_that_holds_a_swimmer() {
    let Some(gpu) = test_gpu::open(Ask::new("sea waves test")) else {
        println!("no graphics card here: skipped");
        return;
    };
    let (mut s, p) = sea((9.0, -6.0));
    let drawn = run(&gpu, &mut s, 321.7, 1, 0.016);
    let rows = s.rows(p, 0);
    let (mut off, mut high) = (0.0f32, 0.0f32);
    for i in 0..300 {
        // A piece of water at rest here is drawn there, this high.
        let (a, b) = (f64::from(i % 20) * 37.3, f64::from(i / 20) * 53.9);
        let moved = (0..3).fold([0.0f32; 3], |sum, c| {
            let t = drawn.between(c, rows[c][0] + a as f32 * rows[c][2], rows[c][1] + b as f32 * rows[c][2]);
            std::array::from_fn(|k| sum[k] + t[k])
        });
        let there = p + s.sheet.east * (a + f64::from(moved[0])) + s.sheet.north * (b + f64::from(moved[1]));
        off += (s.height_at(there, 500.0) - moved[2]).powi(2);
        high += moved[2] * moved[2];
    }
    let (off, high) = ((off / 300.0).sqrt(), (high / 300.0).sqrt());
    println!("drawn {high:.3} m root mean square, a swimmer {off:.3} m off it");
    assert!(high > 0.4 && off < 0.05 * high, "{off} m off at {high} m");
}

/// The slopes light sees are those of the water's height, and its squeeze that of its sideways steps. (Red:
/// `slope_b` made of `k.x`.)
#[test]
fn the_slopes_are_those_of_the_water() {
    let Some(gpu) = test_gpu::open(Ask::new("sea slopes test")) else {
        println!("no graphics card here: skipped");
        return;
    };
    let (mut s, _) = sea((9.0, -6.0));
    let drawn = run(&gpu, &mut s, 12.0, 1, 0.016);
    for c in 0..3 {
        let step = s.look.sizes[c].every_m / N as f32;
        let (mut off, mut all) = ([0.0f32; 4], [0.0f32; 4]);
        for i in 0..2000 {
            let (x, y) = (1 + i * 7 % 254, 1 + i * 13 % 251);
            let by = |k: usize, dx: usize, dy: usize| (drawn.at(c, x + dx, y + dy)[k] - drawn.at(c, x - dx, y - dy)[k]) / (2.0 * step);
            let got = drawn.at(8 + c, x, y);
            for (k, want) in [by(2, 1, 0), by(2, 0, 1), by(0, 1, 0), by(1, 0, 1)].into_iter().enumerate() {
                off[k] += (got[k] - want).powi(2);
                all[k] += got[k] * got[k];
            }
        }
        for k in 0..4 {
            assert!(off[k] < 0.03 * all[k], "size {c}, number {k}: {} of {}", off[k], all[k]);
        }
    }
}

/// As much of the sea is white as was measured at sea. (Red: `FOAM_NOW` at 1; `breaks` compared with the room.)
#[test]
fn as_much_of_the_sea_is_white_as_the_wind_makes() {
    let Some(gpu) = test_gpu::open(Ask::new("sea foam test")) else {
        println!("no graphics card here: skipped");
        return;
    };
    for wind in [10.0f32, 18.0] {
        let (mut s, _) = sea((wind, 0.0));
        let drawn = run(&gpu, &mut s, 50.0, 400, 0.05);
        let white: f32 = (0..SIZES).map(|c| (0..N * N).map(|i| drawn.at(c, i % N, i / N)[3].min(1.0)).sum::<f32>() / (N * N) as f32).sum();
        let wanted = humanity_terrain::sea_waves::white_share(wind);
        println!("{wind} m/s: {:.2}% white, measured at sea {:.2}%", white * 100.0, wanted * 100.0);
        assert!(white > 0.5 * wanted && white < 2.0 * wanted, "{wind} m/s: {white} against {wanted}");
    }
}
