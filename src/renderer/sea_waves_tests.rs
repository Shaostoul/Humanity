//! The sea worked out on the graphics card, read back. Each test was seen red once: the fault is named at its assertion.

use super::*;
use crate::renderer::test_gpu::{self, Ask};
use glam::DVec3;
use humanity_terrain::sea_waves::{Look, GATHERED, GATHERS};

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

/// The numbers of `sea_gathered`, held to the shader's own words.
const MORE: f32 = 1.6;

/// How white the sea is at a place, metres from the squares' corner, as `sea_slope` adds it up near by.
fn white_at(drawn: &Sheets, sea: &SeaWaves, (x, y): (f64, f64)) -> f32 {
    let one_over = sea.rows(DVec3::X * 6_371_000.0, 0)[4][3];
    let (mut long, mut white) = (0.0, 0.0);
    for (c, size) in sea.look.sizes.iter().enumerate() {
        let every = f64::from(size.every_m);
        let of = |layer: usize| drawn.between(layer, (x / every).fract() as f32, (y / every).fract() as f32);
        let there = match c {
            0 => 1.0,
            _ => {
                let t = ((-long * one_over / if c == 1 { 1.0 } else { MORE } - GATHERS.0) / (GATHERS.1 - GATHERS.0)).clamp(0.0, 1.0);
                t * t * (3.0 - 2.0 * t)
            }
        };
        white += of(c)[3] * there;
        if c < 2 {
            let s = of(8 + c);
            long += s[2] + s[3];
        }
    }
    white.min(1.0)
}

/// Places all over 12 km of sea, the same ones every time.
fn scattered(many: usize) -> impl Iterator<Item = (f64, f64)> {
    (0..many).map(|n| ((n as f64 * 0.754_877_666).fract() * 12_000.0, (n as f64 * 0.569_840_291).fract() * 12_000.0))
}

/// ITS WHITE STANDS IN NO ROWS (the tour of 2026-12-25 found it from 0.9 km): the sea is not white again where a square repeats, 61 and
/// 311 m on. And the shader has the numbers the squares are made by.
/// Seen red (2026-12-26) with every square's white shown wherever it is, as it was: "10 m/s: 61 m on the sea is white again, 0.57 and 0.57 alike"
#[test]
fn the_white_of_the_sea_stands_in_no_rows() {
    let shader = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/94-sea-waves.wgsl"));
    for own in [format!("SEA_GATHERS: vec2<f32> = vec2<f32>({:?}, {:?});", GATHERS.0, GATHERS.1), format!("SEA_GATHERED: f32 = {GATHERED:?};"), format!("mix({MORE:?}, 1.0, ")] {
        assert!(shader.contains(&own), "the shader has not {own}");
    }
    let Some(gpu) = test_gpu::open(Ask::new("sea rows test")) else {
        println!("no graphics card here: skipped");
        return;
    };
    for wind in [10.0f32, 18.0] {
        let (mut s, _) = sea((wind, 0.0));
        let drawn = run(&gpu, &mut s, 50.0, 200, 0.05);
        for size in 1..3 {
            let every = f64::from(s.look.sizes[size].every_m);
            // How alike the white is there and one repeat on: 1 when it is the same, 0 when the one says nothing of the other.
            let alike = |along: bool| {
                let both: Vec<(f32, f32)> = scattered(60_000).map(|p| (white_at(&drawn, &s, p), white_at(&drawn, &s, if along { (p.0 + every, p.1) } else { (p.0, p.1 + every) }))).collect();
                let mean = both.iter().map(|b| b.0 + b.1).sum::<f32>() / (2 * both.len()) as f32;
                let sum = |f: &dyn Fn(&(f32, f32)) -> f32| both.iter().map(f).sum::<f32>();
                sum(&|b| (b.0 - mean) * (b.1 - mean)) / (0.5 * sum(&|b| (b.0 - mean).powi(2) + (b.1 - mean).powi(2))).max(1.0e-9)
            };
            let (east, north) = (alike(true), alike(false));
            println!("{wind} m/s, {every} m on: {east:.2} and {north:.2} alike");
            assert!(east.max(north) < 0.4, "{wind} m/s: {every} m on the sea is white again, {east:.2} and {north:.2} alike");
        }
    }
}

/// WHITE WATER FALLS APART INTO STRANDS, AND NONE OF IT IS LOST: as large a share of them is white as of the water, near by and from where a
/// pixel is wider than they are; and they go on past the edge of the square they repeat in.
/// Seen red (run 52051958193) with strands half as wide: "0.07 of the water is white, and 0.02444358 of its strands from a pixel of 0.01 m"
#[test]
fn as_much_white_in_strands_as_there_was() {
    use crate::renderer::shader_loader::wgsl_eval::{Evaluator, Value};
    let waves = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/94-sea-waves.wgsl"));
    let hash = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/10-lighting-patterns.wgsl"));
    use crate::renderer::test_pictures::cut;
    let module = Evaluator::parse(&format!("{}{}", cut(hash, "fn hash21(", "// INTEGER lattice hash"), cut(waves, "fn foam_net(", "struct SeaSlope"))).expect("it parses");
    let shader = Evaluator::new(&module);
    let every = Look::read().sizes[2].every_m;
    let white = |uv: (f64, f64), foam: f32, wide: f32| {
        shader.call("sea_strands", vec![Value::vec(&[uv.0 as f32, uv.1 as f32]), Value::F32(every), Value::F32(foam), Value::F32(wide)]).expect("it runs").floats().unwrap()[0]
    };
    for foam in [0.02f32, 0.07, 0.2, 0.5, 0.8] {
        for wide in [0.01f32, 0.1, 0.25, 1.0] {
            let mean = scattered(1500).map(|p| white(p, foam, wide)).sum::<f32>() / 1500.0;
            println!("{foam} white, a pixel of {wide} m: {mean:.3} of the strands");
            assert!((mean - foam).abs() < 0.3 * foam + 0.01, "{foam} of the water is white, and {mean} of its strands from a pixel of {wide} m");
        }
    }
    for n in 0..40 {
        let y = f64::from(n) * 0.0251;
        let (a, b) = (white((0.999_99, y), 0.4, 0.05), white((1.000_01, y), 0.4, 0.05));
        assert!((a - b).abs() < 0.1, "at {y} it breaks off at the square's edge: {a} and {b}");
    }
}

/// THE PICTURE: 1.4 km of sea from straight above, in a breeze and in a gale.
#[test]
#[ignore = "draws pictures: just snapshot sea_white"]
fn snapshot_sea_white_from_above() {
    let Some(gpu) = test_gpu::open(Ask::new("sea from above")) else {
        println!("no graphics card here: skipped");
        return;
    };
    let look = crate::renderer::exposure::curve::Look::parse(humanity_core::embedded_data::LIGHTING_EXPOSURE_RON).expect("the eye's file reads");
    let light = crate::renderer::light::units(30_000.0, [1.0; 3]) / std::f32::consts::PI;
    for wind in [10.0f32, 18.0] {
        let (mut s, _) = sea((wind, 0.0));
        let drawn = run(&gpu, &mut s, 50.0, 200, 0.05);
        let dot = |x: usize, y: usize| {
            let white = (0..4).map(|k| white_at(&drawn, &s, ((x as f64 + 0.5 * f64::from(k % 2)) * 1.4, (y as f64 + 0.5 * f64::from(k / 2)) * 1.4))).sum::<f32>() / 4.0;
            (glam::Vec3::new(0.02, 0.05, 0.09).lerp(glam::Vec3::splat(0.8), white) * light).extend(1.0).to_array()
        };
        let seen: Vec<[f32; 4]> = (0..1000 * 700).map(|i| dot(i % 1000, i / 1000)).collect();
        crate::renderer::test_pictures::save(&format!("sea_white_{wind}"), &seen, &look, (1000, 700));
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
        let white = scattered(40_000).map(|p| white_at(&drawn, &s, p)).sum::<f32>() / 40_000.0;
        let wanted = humanity_terrain::sea_waves::white_share(wind);
        println!("{wind} m/s: {:.2}% white, measured at sea {:.2}%", white * 100.0, wanted * 100.0);
        assert!(white > 0.5 * wanted && white < 2.0 * wanted, "{wind} m/s: {white} against {wanted}");
    }
}
