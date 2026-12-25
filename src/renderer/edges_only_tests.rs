//! EDGES ONLY on the graphics card: the real passes over pictures drawn here in whole pixels, against how much of
//! each pixel the thing drawn really covers.

use super::*;

const SIZE: (u32, u32) = (128, 96);
/// White paper in the noon Sun, on black.
const WHITE: f32 = 0.8;

/// `light` through the passes; what comes back is each pixel's.
fn smoothed(light: impl Fn(u32, u32) -> f32) -> Option<Vec<f32>> {
    use crate::renderer::atmo_luts::f32_to_f16_bits as half;
    use crate::renderer::test_gpu;
    let gpu = test_gpu::open(test_gpu::Ask::new("edges only test"))?;
    let (device, queue) = (&gpu.device, &gpu.queue);
    let (w, h) = SIZE;
    let size = wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 };
    let scene = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: LIGHT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let texels: Vec<u16> = (0..w * h).flat_map(|i| { let l = light(i % w, i / w); [l, l, l, 0.25].map(half) }).collect();
    queue.write_texture(scene.as_image_copy(), bytemuck::cast_slice(&texels), wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 8), rows_per_image: None }, size);
    let mut edges = EdgesOnly::default();
    edges.prepare(device, Some(SIZE));
    let mut encoder = device.create_command_encoder(&Default::default());
    assert!(edges.encode(device, &mut encoder, &scene, &scene.create_view(&Default::default()), Timers::default()));
    let read = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: u64::from(w * h * 8), usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
    encoder.copy_texture_to_buffer(
        scene.as_image_copy(),
        wgpu::TexelCopyBufferInfo { buffer: &read, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 8), rows_per_image: None } },
        size,
    );
    queue.submit([encoder.finish()]);
    read.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("the picture maps"));
    device.poll(wgpu::PollType::wait_indefinitely()).expect("the card finishes");
    let got = read.slice(..).get_mapped_range().expect("mapped");
    let float = |b: &[u8]| {
        let u = u16::from_le_bytes([b[0], b[1]]);
        let (e, m) = (i32::from((u >> 10) & 31), f32::from(u & 1023) / 1024.0);
        if e == 0 { m * 2f32.powi(-14) } else { (1.0 + m) * 2f32.powi(e - 15) }
    };
    let light = got.chunks_exact(8).map(|p| {
        assert_eq!(float(&p[6..]), 0.25, "the scene's alpha stays what the world's passes wrote");
        float(p)
    });
    Some(light.collect())
}

/// How much of a pixel is white: it was mixed as the screen shows it (`squeezed` in the shader).
fn share(light: f32) -> f32 {
    light / (1.0 + light) / (WHITE / (1.0 + WHITE))
}

/// Drawn in whole pixels, then smoothed: how far from what each pixel should hold the two are, over the pixels the
/// outline crosses, and the farthest any other pixel moved.
fn against_the_truth(inside: impl Fn(f32, f32) -> bool) -> Option<(f32, f32, f32)> {
    let drawn = |x: u32, y: u32| if inside(x as f32 + 0.5, y as f32 + 0.5) { WHITE } else { 0.0 };
    let got = smoothed(drawn)?;
    let (mut before, mut after, mut n, mut beside) = (0.0, 0.0, 0.0f32, 0.0f32);
    // Off the picture's own edge, where the outline ends in the middle of nowhere.
    for y in 8..SIZE.1 - 8 {
        for x in 8..SIZE.0 - 8 {
            let hits = (0..256).filter(|i| inside(x as f32 + ((i % 16) as f32 + 0.5) / 16.0, y as f32 + ((i / 16) as f32 + 0.5) / 16.0)).count();
            let truth = hits as f32 / 256.0;
            let (was, is) = (share(drawn(x, y)), share(got[(y * SIZE.0 + x) as usize]));
            if hits == 0 || hits == 256 {
                beside = beside.max((is - was).abs());
            } else {
                before += (was - truth).abs();
                after += (is - truth).abs();
                n += 1.0;
            }
        }
    }
    assert!(n > 20.0, "the outline crosses {n} pixels");
    Some((before / n, after / n, beside))
}

#[test]
fn a_slanted_edge_is_smoothed_to_what_each_pixel_should_hold() {
    // Down by one pixel in 20, in 7, in 3, and in one; and the same standing up. Whole pixels do not say where along
    // its step a line went over: up to half a pixel along, which matters more the steeper it is.
    for (slant, left) in [(20.0, 0.12), (7.0, 0.3), (3.0, 0.55), (1.0, 0.9)] {
        for upright in [false, true] {
            let line = move |a: f32, b: f32| b > 40.3 + a / slant;
            let Some((before, after, beside)) = against_the_truth(move |x, y| if upright { line(y, x) } else { line(x, y) }) else { return };
            println!("1 in {slant}, upright {upright}: off by {before:.3} before, {after:.3} after, {beside:.3} beside");
            assert!(after < before * left, "1 in {slant}: {before} before, {after} after");
            assert!(beside < 0.2, "and what the edge does not touch keeps its light: {beside}");
        }
    }
}

#[test]
fn a_ball_is_round() {
    let Some((before, after, beside)) = against_the_truth(|x, y| (x - 64.3).hypot(y - 47.8) < 27.0) else { return };
    println!("a ball: off by {before:.3} before, {after:.3} after, {beside:.3} beside");
    assert!(after < before * 0.6 && beside < 0.35, "{before} before, {after} after, {beside} beside");
}

#[test]
fn what_is_level_or_even_is_left_exactly_as_it_was() {
    // A box with square corners, a soft slope of light, and a floor.
    let picture = |x: u32, y: u32| match (x, y) {
        (20..60, 20..70) => WHITE,
        (70.., _) => 0.3 + (x - 70) as f32 * 0.002,
        _ => 0.05,
    };
    let Some(got) = smoothed(picture) else { return };
    let half_step = 4.0e-4;
    for y in 0..SIZE.1 {
        for x in 0..SIZE.0 {
            let (is, was) = (got[(y * SIZE.0 + x) as usize], picture(x, y));
            assert!((is - was).abs() <= half_step, "({x}, {y}): {is} of {was}");
        }
    }
}

#[test]
fn a_spark_does_not_take_the_whole_edge() {
    // The Sun's disc at a slanted roof: 36,000 of light on one side, a wall on the other.
    let Some(got) = smoothed(|x, y| if y as f32 > 40.0 + x as f32 / 7.0 { 0.2 } else { 36_000.0 }) else { return };
    // The wall's pixels beside it hold a part of it, as it is seen, and stay the wall's.
    let beside: Vec<f32> = (14..100).map(|x| got[((41 + x / 7) * SIZE.0 + x) as usize]).collect();
    assert!(beside.iter().all(|l| *l < 3.0), "{beside:?}");
}
