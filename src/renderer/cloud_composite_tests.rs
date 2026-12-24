//! The clouds as they are laid over the picture: a small Earth whose depth is drawn as the game draws it, a
//! fraction of a pixel to one side every frame, and what is left of the clouds in front of it.

use super::*;
use crate::renderer::atmo_luts::f32_to_f16_bits;
use crate::renderer::scene_target::SCENE_FORMAT;
use crate::renderer::taa::{jitter_ndc, jitter_px, JITTER_PHASES};
use crate::renderer::test_gpu::{open, Ask, Gpu};

/// Earth from the ship: its radius, how far off its middle is, and how high the clouds go, metres.
const EARTH_M: f32 = 6_371_000.0;
const AWAY_M: f32 = 42_164_000.0;
const CLOUDS: (f32, f32) = (1.0 + 2_000.0 / EARTH_M, 1.0 + 12_000.0 / EARTH_M);
/// The middle of a 2560x1387 picture at 75 degrees, where Earth is 138 pixels in radius.
const SIZE: u32 = 320;
const HALF_VIEW: f32 = 0.7673 * (SIZE as f32) / 1387.0;

/// Which pixels have cloud, row by row, with the ground a sphere of `ground` times Earth's radius drawn `drawn` to
/// one side while the clouds are told `told`. Overcast everywhere.
fn clouds(gpu: &Gpu, ground: f32, drawn: [f32; 2], told: [f32; 2]) -> Vec<bool> {
    use wgpu::TextureUsages as U;
    let (device, queue) = (&gpu.device, &gpu.queue);
    let size = wgpu::Extent3d { width: SIZE, height: SIZE, depth_or_array_layers: 1 };
    let one = wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 };
    let d = |size, format, usage| wgpu::TextureDescriptor { label: None, size, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format, usage, view_formats: &[] };
    let texel = |format, bytes: &[u8]| device.create_texture_with_data(queue, &d(one, format, U::TEXTURE_BINDING | U::COPY_DST), Default::default(), bytes).create_view(&Default::default());
    let grey: Vec<u8> = [0.5, 0.5, 0.5, 1.0].iter().flat_map(|v| f32_to_f16_bits(*v).to_le_bytes()).collect();
    let (screen, dist) = (texel(SCENE_FORMAT, &grey), texel(wgpu::TextureFormat::R32Float, &1.0f32.to_le_bytes()));
    let depth = device.create_texture(&d(size, wgpu::TextureFormat::Depth32Float, U::RENDER_ATTACHMENT | U::TEXTURE_BINDING)).create_view(&Default::default());
    let out = device.create_texture(&d(size, SCENE_FORMAT, U::RENDER_ATTACHMENT | U::COPY_SRC));
    let view = out.create_view(&Default::default());
    let m = humanity_terrain::celestial_projection::celestial_projection(2.0 * HALF_VIEW.atan().to_degrees(), 1.0).to_cols_array_2d();

    // The ground, worked out for each pixel where the shift puts it. (View depth is m32 / (depth + m22).)
    let ground = format!(
        "@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {{
            return vec4<f32>(f32(i32(i & 1u) * 4 - 1), f32(i32(i & 2u) * 2 - 1), 0.0, 1.0);
        }}
        @fragment fn fs(@builtin(position) at: vec4<f32>) -> @builtin(frag_depth) f32 {{
            let ndc = vec2<f32>(at.x, {SIZE}.0 - at.y) * (2.0 / {SIZE}.0) - vec2<f32>(1.0) - vec2<f32>({:?}, {:?});
            let rd = normalize(vec3<f32>(ndc * {HALF_VIEW:?}, -1.0));
            let away = {:?};
            let along = -away * rd.z;
            let off = vec3<f32>(0.0, 0.0, away) + rd * along;
            let r2 = {:?} - dot(off, off);
            if (r2 <= 0.0) {{ return 0.0; }}
            return {:?} / ((along - sqrt(r2)) * -rd.z * {EARTH_M:?}) - ({:?});
        }}",
        drawn[0], drawn[1], AWAY_M / EARTH_M, ground * ground, m[3][2], m[2][2]
    );
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("test ground"), source: wgpu::ShaderSource::Wgsl(ground.into()) });
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("test ground"),
        layout: None,
        vertex: wgpu::VertexState { module: &module, entry_point: Some("vs"), buffers: &[], compilation_options: Default::default() },
        fragment: Some(wgpu::FragmentState { module: &module, entry_point: Some("fs"), targets: &[], compilation_options: Default::default() }),
        primitive: Default::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth32Float,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Always),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: None,
            color_attachments: &[],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: &depth, depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Store }), stencil_ops: None }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&pipeline);
        pass.draw(0..3, 0..1);
    }
    drop(encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: None,
        color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store } })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    }));
    let frame = CloudCompositeFrame {
        center: [0.0, 0.0, -AWAY_M],
        planet_r: EARTH_M,
        basis: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        rb: CLOUDS.0,
        rt: CLOUDS.1,
        cmax: -1.0,
        atmo_over: false,
        sentinel_ok: false,
    };
    let scene_format = SCENE_FORMAT;
    let pass = CloudCompositePass::new(device, scene_format);
    pass.render(device, queue, &mut encoder, &depth, &view, &frame, &screen, &dist, 1.0, 0.0, [0.0; 3], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], HALF_VIEW, 1.0, m[2][2], m[3][2], told, None);
    let row = (SIZE * 8).next_multiple_of(256);
    let back = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: u64::from(row * SIZE), usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
    encoder.copy_texture_to_buffer(out.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &back, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } }, size);
    queue.submit([encoder.finish()]);
    back.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    let bytes = back.slice(..).get_mapped_range().expect("read back").to_vec();
    (0..SIZE * SIZE).map(|i| (i / SIZE * row + i % SIZE * 8) as usize).map(|i| bytes[i] != 0 || bytes[i + 1] != 0).collect()
}

/// How far from Earth's middle the ray through each pixel passes, in Earth radii, `shift` taken off.
fn passes(shift: [f32; 2]) -> impl Iterator<Item = f32> {
    let of = |px: u32, s: f32, up: f32| (up * ((px as f32 + 0.5) / SIZE as f32 * 2.0 - 1.0) - s) * HALF_VIEW;
    (0..SIZE * SIZE).map(move |i| {
        let off = of(i % SIZE, shift[0], 1.0).hypot(of(i / SIZE, shift[1], -1.0));
        AWAY_M / EARTH_M * off / off.hypot(1.0)
    })
}

/// NO SHIFT OF THE PICTURE TAKES CLOUDS AWAY (BUG-703): under an overcast, every pixel of Earth has cloud in each of
/// the eight places a frame is drawn at, right out to the rim.
/// Seen red 2026-12-23 with the shift kept from the clouds, as it was: 52, 505, 6342, 3157, 590, 589, 3158 and 10291 of
/// Earth's 60,000 pixels had none.
#[test]
fn every_shift_of_the_picture_leaves_the_clouds_whole() {
    let Some(gpu) = open(Ask::new("cloud composite")) else { return };
    let missing: Vec<usize> = (0..JITTER_PHASES)
        .map(|i| {
            let shift = jitter_ndc(jitter_px(i), SIZE, SIZE).into();
            let there = clouds(&gpu, 1.0, shift, shift);
            // (A thousandth of a pixel inside the clouds' own rim.)
            passes(shift).zip(there).filter(|(off, cloud)| *off < CLOUDS.1 - 1e-5 && !cloud).count()
        })
        .collect();
    assert!(missing.iter().all(|n| *n == 0), "pixels without cloud, by shift: {missing:?}");
}

/// WHAT STANDS HIGHER THAN THE CLOUDS STILL HIDES THEM: ground a hundredth of Earth's radius up leaves cloud only
/// past its own rim.
#[test]
fn ground_above_the_clouds_hides_them() {
    let Some(gpu) = open(Ask::new("cloud composite")) else { return };
    let there = clouds(&gpu, 1.01, [0.0; 2], [0.0; 2]);
    let seen = passes([0.0; 2]).zip(there).filter(|(_, cloud)| *cloud).count();
    assert_eq!(seen, 0, "pixels with cloud in front of ground above it");
}
