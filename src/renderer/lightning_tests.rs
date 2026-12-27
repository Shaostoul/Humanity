//! A flash as it is drawn: the cloud round its channel, its bolt, and the land in front of both.

use super::*;
use crate::renderer::atmo_luts::f32_to_f16_bits;
use crate::renderer::scene_target::SCENE_FORMAT;
use crate::renderer::test_gpu::{open, Ask};

const SIZE: (u32, u32) = (160, 90);

/// Looking along -z from the origin.
fn seen(fov_degrees: f32, exposure: f32) -> Seen {
    let aspect = SIZE.0 as f32 / SIZE.1 as f32;
    Seen {
        eye: Vec3::ZERO,
        axes: [Vec3::X, Vec3::Y, Vec3::NEG_Z],
        fov: fov_degrees.to_radians(),
        aspect,
        projection: humanity_terrain::celestial_projection::celestial_projection(fov_degrees, aspect),
        height_px: SIZE.1 as f32,
        exposure,
        clouds: 1.0,
    }
}

/// A channel 3 km ahead, a kilometre up, two kilometres long; no bolt.
fn in_the_cloud() -> Flash {
    let ends = [Vec3::new(-1000.0, 1000.0, -3000.0), Vec3::new(1000.0, 1000.0, -3000.0)];
    Flash { at: (ends[0] + ends[1]) * 0.5, power: 600.0, ends, free_m: 200.0, reaches_m: 900.0, strips: Vec::new() }
}

/// The red it draws, row by row: land everywhere `land_m` off (None: sky), cloud everywhere `cloud_m` off.
fn drawn(gpu: &crate::renderer::test_gpu::Gpu, flash: &Flash, seen: &Seen, land_m: Option<f32>, cloud_m: f32) -> Vec<Vec<f32>> {
    drawn_with(gpu, flash, seen, land_m, (1, 1), &[cloud_m])
}

/// The same, with a picture of how far off the cloud begins, its rows from the top.
fn drawn_with(gpu: &crate::renderer::test_gpu::Gpu, flash: &Flash, seen: &Seen, land_m: Option<f32>, wide_tall: (u32, u32), cloud_m: &[f32]) -> Vec<Vec<f32>> {
    use wgpu::util::DeviceExt;
    let (device, queue) = (&gpu.device, &gpu.queue);
    let size = wgpu::Extent3d { width: SIZE.0, height: SIZE.1, depth_or_array_layers: 1 };
    let texture = |size, format, usage| {
        device.create_texture(&wgpu::TextureDescriptor { label: None, size, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format, usage, view_formats: &[] })
    };
    let texel = |format, (width, height): (u32, u32), bytes: &[u8]| {
        let d = wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        };
        device.create_texture_with_data(queue, &d, Default::default(), bytes).create_view(&Default::default())
    };
    use wgpu::TextureUsages as U;
    let depth = texture(size, wgpu::TextureFormat::Depth32Float, U::RENDER_ATTACHMENT | U::TEXTURE_BINDING).create_view(&Default::default());
    let out = texture(size, SCENE_FORMAT, U::RENDER_ATTACHMENT | U::COPY_SRC);
    let view = out.create_view(&Default::default());
    let half: Vec<u8> = [0.0, 0.0, 0.0, 1.0].iter().flat_map(|v| f32_to_f16_bits(*v).to_le_bytes()).collect();
    let away: Vec<u8> = cloud_m.iter().flat_map(|m| (m / 1000.0).to_le_bytes()).collect();
    let clouds = [texel(SCENE_FORMAT, (1, 1), &half), texel(wgpu::TextureFormat::R32Float, wide_tall, &away)];
    let p = seen.projection.to_cols_array_2d();
    // (View depth is m32 / (depth + m22).)
    let clear = land_m.map_or(0.0, |m| p[3][2] / m - p[2][2]);
    let mut encoder = device.create_command_encoder(&Default::default());
    drop(encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: None,
        color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store } })],
        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: &depth, depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(clear), store: wgpu::StoreOp::Store }), stencil_ops: None }),
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    }));
    FlashPass::new(device, SCENE_FORMAT).draw(device, &mut encoder, flash, seen, &depth, [&clouds[0], &clouds[1]], &view, None);
    let row = (SIZE.0 * 8).next_multiple_of(256);
    let back = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: u64::from(row * SIZE.1), usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
    encoder.copy_texture_to_buffer(out.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &back, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } }, size);
    queue.submit([encoder.finish()]);
    back.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    let bytes = back.slice(..).get_mapped_range().expect("read back").to_vec();
    let half = |i: usize| {
        let h = u16::from_le_bytes([bytes[i], bytes[i + 1]]);
        let (e, m) = (i32::from((h >> 10) & 31), f32::from(h & 1023));
        if e == 0 { m * 2f32.powi(-24) } else { (1.0 + m / 1024.0) * 2f32.powi(e - 15) }
    };
    (0..SIZE.1).map(|y| (0..SIZE.0).map(|x| half((y * row + x * 8) as usize)).collect()).collect()
}

/// THE CLOUD GLOWS ROUND ITS CHANNEL, fades to the sides, and a hill in front of it hides it.
#[test]
fn a_cloud_glows_round_its_channel() {
    let Some(gpu) = open(Ask::new("a flash in a cloud")) else { return println!("no graphics card that may be used: not run") };
    let (s, flash) = (seen(75.0, 1.0), in_the_cloud());
    let sky = drawn(&gpu, &flash, &s, None, 2500.0);
    // The channel's middle is 18.4 degrees up.
    let y = ((0.5 - 0.5 * (1.0_f32 / 3.0) / (37.5_f32.to_radians()).tan()) * SIZE.1 as f32) as usize;
    let (middle, side, low) = (sky[y][SIZE.0 as usize / 2], sky[y][2], sky[SIZE.1 as usize - 2][SIZE.0 as usize / 2]);
    assert!(middle > 3.0 * side && middle > 3.0 * low && side > 0.0, "{middle} over the channel, {side} at the side, {low} below");
    // Half a kilometre in front of it: the fluence of diffusion, by hand.
    let by_hand: f32 = (0..8)
        .map(|i| {
            let way = Vec3::new(0.0, 1.0, -3.0).normalize() * 2500.0;
            let r = way.distance(flash.ends[0].lerp(flash.ends[1], (i as f32 + 0.5) / 8.0));
            0.75 * flash.power / flash.free_m * (-r / flash.reaches_m).exp() / r / 8.0
        })
        .sum();
    assert!((middle / (by_hand * COLOR[0]) - 1.0).abs() < 0.05, "{middle} drawn, {} by hand", by_hand * COLOR[0]);
    let hill = drawn(&gpu, &flash, &s, Some(1000.0), 2500.0);
    assert!(hill.iter().flatten().all(|v| *v == 0.0), "seen through a hill");
    let far_land = drawn(&gpu, &flash, &s, Some(9000.0), 2500.0);
    assert!(far_land[y][SIZE.0 as usize / 2] > 0.0, "land behind the cloud hid it");
}

/// A WISP IN FRONT OF THE LIT CLOUD IS NO SHADOW ON IT (the tour of 2026-12-25 found a dark hand round a near bolt): where a shred hangs a
/// kilometre and a half before it, the cloud's light still comes through.
/// Seen red (2026-12-26) with the one place looked at alone: "the shreds stand dark before the cloud: 0.08 of its light is left"
#[test]
fn a_wisp_before_the_cloud_is_no_shadow() {
    let Some(gpu) = open(Ask::new("a wisp before a flash")) else { return println!("no graphics card that may be used: not run") };
    let (s, flash) = (seen(75.0, 1.0), in_the_cloud());
    let bare = drawn(&gpu, &flash, &s, None, 2500.0);
    // Two shreds, three pixels wide, over the whole height.
    let shred = |x: u32| (79..82).contains(&x) || (100..103).contains(&x);
    let away: Vec<f32> = (0..SIZE.0 * SIZE.1).map(|i| if shred(i % SIZE.0) { 1000.0 } else { 2500.0 }).collect();
    let with = drawn_with(&gpu, &flash, &s, None, SIZE, &away);
    let y = ((0.5 - 0.5 * (1.0_f32 / 3.0) / (37.5_f32.to_radians()).tan()) * SIZE.1 as f32) as usize;
    let least = (70..110).map(|x| with[y][x] / bare[y][x]).fold(f32::MAX, f32::min);
    println!("behind the shreds {least:.2} of the light is left");
    assert!(least > 0.85, "the shreds stand dark before the cloud: {least:.2} of its light is left");
}

/// A BOLT IS SEEN HOWEVER FAR, every row of it, gives the light its width and brightness say, and is behind the hills.
#[test]
fn a_far_bolt_does_not_break_up() {
    let Some(gpu) = open(Ask::new("a bolt")) else { return println!("no graphics card that may be used: not run") };
    let mut s = seen(75.0, 2.0);
    s.clouds = 0.0;
    for away in [500.0_f32, 6000.0] {
        let top = away * 0.5;
        let mut flash = in_the_cloud();
        flash.strips = vec![Strip { points: vec![Vec3::new(0.0, top, -away), Vec3::new(0.0, -top, -away)], width_m: 0.1, light: 50.0 }];
        let picture = drawn(&gpu, &flash, &s, None, 2500.0);
        let pixel_m = 2.0 * (37.5_f32.to_radians()).tan() * away / SIZE.1 as f32;
        let want = 50.0 * 2.0 * COLOR[0] * 0.1 / pixel_m;
        for y in 20..SIZE.1 as usize - 20 {
            let sum: f32 = picture[y].iter().sum();
            assert!((sum / want - 1.0).abs() < 0.12, "{away} m off, row {y}: {sum} of light across it, {want} by hand");
        }
        let hill = drawn(&gpu, &flash, &s, Some(away * 0.9), 2500.0);
        assert!(hill.iter().flatten().all(|v| *v == 0.0), "{away} m off: seen through a hill");
    }
}

/// THE SHADERS KNOW THE SAME LIGHT: its colour and its nearest in 08-sky-light.wgsl are these.
#[test]
fn the_sky_light_adds_the_same_flash() {
    let sky = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/08-sky-light.wgsl"));
    let [r, g, b] = COLOR;
    assert!(sky.contains(&format!("const FLASH_COLOR: vec3<f32> = vec3<f32>({r:?}, {g:?}, {b:?});")));
    assert!(sky.contains(&format!("const FLASH_NEAREST_M: f32 = {NEAREST_M:?};")));
    // Once in each of the two places every surface asks.
    assert_eq!(sky.matches("flash_on(").count(), 4, "one definition, sky_on's two ways out, and under_clouds'");
}
