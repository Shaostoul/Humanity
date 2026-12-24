//! Tests of the glow around bright lights (bloom.rs).

use super::*;

/// The shipped data file reads, and a file with a slip in it is refused with a reason.
#[test]
fn the_look_file_reads_and_a_slip_is_refused() {
    let l = BloomLook::shipped();
    assert!(l.share > 0.0 && l.share < 0.2, "a share of {} is no lens", l.share);
    assert!(BloomLook::parse("(share: 0.04, spraed: 0.6, ceiling: 60.0)").is_err());
    // Out of range is held to what the shader takes.
    let wild = BloomLook::parse("(share: 9.0, spread: 2.0, ceiling: 0.0)").unwrap();
    assert_eq!(wild, BloomLook { share: 0.5, spread: 0.95, ceiling: 1.0 });
}

/// The levels: the smallest still has a shape, and each is half the one before.
#[test]
fn the_levels_follow_the_size() {
    assert_eq!(base_size(2560, 1387), (1280, 693));
    assert_eq!(levels_for(2560, 1387), 8);
    assert_eq!(levels_for(1280, 720), 7);
    assert_eq!(levels_for(1, 1), 1);
    // About 19 MB for the operator's window: two pictures of a half-size chain, 8 bytes a pixel.
    let mb = chain_bytes(2560, 1387) as f64 / (1024.0 * 1024.0);
    assert!((17.0..20.0).contains(&mb), "{mb:.1} MB");
}

/// Every level's weight together is 1, so an evenly lit wall keeps its light.
#[test]
fn the_weights_sum_to_one() {
    for s in [0.0, 0.3, 0.65, 0.95] {
        let sum: f32 = level_weights(8, s).iter().sum();
        assert!((sum - 1.0).abs() < 1e-5, "spread {s}: {sum}");
    }
}

/// The chain on a real device. An even picture comes back as it went in (no light made or lost, no
/// dark rim at the edges). One bright square's glow falls off with distance and lands evenly round
/// it. A pixel past the ceiling gives no more than the ceiling, and a NaN gives nothing.
#[cfg(feature = "native")]
#[test]
fn an_even_picture_stays_and_a_bright_square_spreads() {
    use crate::renderer::test_gpu;
    let Some(gpu) = test_gpu::open(test_gpu::Ask::new("bloom test")) else {
        println!("no GPU adapter; skipping the bloom test");
        return;
    };
    let (device, queue) = (&gpu.device, &gpu.queue);
    let (w, h) = (512u32, 288u32);
    let pass = BloomPass::new(device);
    let run = |look: &BloomLook, light: &dyn Fn(u32, u32) -> f32| -> Vec<f32> {
        pass.set_look(queue, look);
        let scene = scene_of(device, queue, w, h, light);
        let chain = pass.chain(device, &scene, (w, h));
        let mut enc = device.create_command_encoder(&Default::default());
        pass.encode(&mut enc, &chain, None);
        queue.submit(std::iter::once(enc.finish()));
        read_red(device, queue, &chain, base_size(w, h))
    };
    let look = BloomLook { share: 0.04, spread: 0.65, ceiling: 60.0 };
    let (bw, bh) = base_size(w, h);
    let at = |v: &[f32], x: u32, y: u32| v[(y * bw + x) as usize];

    let even = run(&look, &|_, _| 0.8);
    let worst = even.iter().map(|v| (v - 0.8).abs()).fold(0.0, f32::max);
    assert!(worst < 0.004, "an even picture moved by {worst}: light is made or lost");

    // An 8 x 8 square of 50 in the middle of black.
    let (cx, cy) = (w / 2, h / 2);
    let square = |x: u32, y: u32| (x + 4).wrapping_sub(cx) < 8 && (y + 4).wrapping_sub(cy) < 8;
    let glow = run(&look, &|x, y| if square(x, y) { 50.0 } else { 0.0 });
    let (gx, gy) = (bw / 2, bh / 2);
    let d = |n: u32| at(&glow, gx + n, gy);
    assert!(d(2) > d(8) && d(8) > d(24) && d(24) > d(60) && d(60) > 0.0, "it does not fall off: {} {} {} {}", d(2), d(8), d(24), d(60));
    // Even round it: the four sides at one distance, a tenth apart at most.
    let four = [at(&glow, gx + 20, gy), at(&glow, gx - 21, gy), at(&glow, gx, gy + 20), at(&glow, gx, gy - 21)];
    let (lo, hi) = (four.iter().copied().fold(f32::MAX, f32::min), four.iter().copied().fold(0.0, f32::max));
    assert!(hi / lo < 1.1, "lopsided: {four:?}");

    // Light past the ceiling counts as the ceiling. A tap reads four pixels as one, so a tap over the
    // square's edge is held too: at most the glow of a square at the ceiling one pixel wider all round.
    let wider = |x: u32, y: u32| (x + 5).wrapping_sub(cx) < 10 && (y + 5).wrapping_sub(cy) < 10;
    let sun = run(&look, &|x, y| if square(x, y) { 36_000.0 } else { 0.0 });
    let held = run(&look, &|x, y| if square(x, y) { 60.0 } else { 0.0 });
    let most = run(&look, &|x, y| if wider(x, y) { 60.0 } else { 0.0 });
    for ((sun, held), most) in sun.iter().zip(&held).zip(&most) {
        assert!(*sun >= held - 0.02 && *sun <= most + 0.02, "light past the ceiling gave {sun}: not between {held} and {most}");
    }

    // One NaN pixel in an even picture.
    let nan = run(&look, &|x, y| if (x, y) == (cx, cy) { f32::NAN } else { 0.8 });
    assert!(nan.iter().all(|v| v.is_finite() && *v <= 0.81), "a NaN spread");
}

#[cfg(feature = "native")]
fn scene_of(device: &wgpu::Device, queue: &wgpu::Queue, w: u32, h: u32, light: &dyn Fn(u32, u32) -> f32) -> wgpu::TextureView {
    use wgpu::util::DeviceExt;
    let one = crate::renderer::atmo_luts::f32_to_f16_bits(1.0);
    let mut bytes = Vec::with_capacity((w * h * 8) as usize);
    for y in 0..h {
        for x in 0..w {
            let v = crate::renderer::atmo_luts::f32_to_f16_bits(light(x, y));
            for c in [v, v, v, one] {
                bytes.extend_from_slice(&c.to_le_bytes());
            }
        }
    }
    device
        .create_texture_with_data(
            queue,
            &wgpu::TextureDescriptor {
                label: Some("bloom test scene"),
                size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: super::super::scene_target::SCENE_FORMAT,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            },
            Default::default(),
            &bytes,
        )
        .create_view(&Default::default())
}

/// The finished glow's red channel, row by row.
#[cfg(feature = "native")]
fn read_red(device: &wgpu::Device, queue: &wgpu::Queue, chain: &BloomChain, (w, h): (u32, u32)) -> Vec<f32> {
    let row = (w * 8).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("bloom test readback"),
        size: (row * h) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut enc = device.create_command_encoder(&Default::default());
    enc.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo { texture: chain.view().texture(), mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(h) },
        },
        wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
    );
    queue.submit(std::iter::once(enc.finish()));
    let slice = buffer.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    let bytes = slice.get_mapped_range().expect("the readback buffer is mapped").to_vec();
    buffer.unmap();
    (0..h)
        .flat_map(|y| (0..w).map(move |x| (y * row + x * 8) as usize))
        .map(|i| from_half(u16::from_le_bytes([bytes[i], bytes[i + 1]])))
        .collect()
}

#[cfg(feature = "native")]
fn from_half(h: u16) -> f32 {
    let sign = if h & 0x8000 != 0 { -1.0 } else { 1.0 };
    let man = (h & 0x3ff) as f32;
    match ((h >> 10) & 0x1f) as i32 {
        0 => sign * man * 2f32.powi(-24),
        31 if man > 0.0 => f32::NAN,
        31 => sign * f32::INFINITY,
        e => sign * (1.0 + man / 1024.0) * 2f32.powi(e - 15),
    }
}
