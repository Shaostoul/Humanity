//! WHAT A SHADER PART LOOKS LIKE, WITHOUT THE GAME (2026-12-24). Test builds only. A compute shader named `look` draws a
//! picture with the very parts the game draws with (the streets' stones and lines, chalk), and the eye that got used to
//! that much light sees it: `just snapshot <name>`, or GitHub's pictures.yml.

use crate::renderer::exposure::curve::Look;
use crate::renderer::light;
use crate::renderer::tone_curve::tone_curve;

/// From the text's `from` up to its next `to`.
pub(crate) fn cut(text: &'static str, from: &str, to: &str) -> &'static str {
    let a = text.find(from).unwrap_or_else(|| panic!("the shader has {from}"));
    &text[a..a + text[a..].find(to).unwrap_or_else(|| panic!("the shader has {to} after {from}"))]
}

/// What a shader's `look` tells of a picture so big: `marks` is the marks' buffer, `how` what the look is told.
pub(crate) fn computed(gpu: &crate::renderer::test_gpu::Gpu, src: String, marks: &[u8], how: &[[f32; 4]], (w, h): (u32, u32)) -> Vec<[f32; 4]> {
    use wgpu::util::DeviceExt;
    let (device, queue) = (&gpu.device, &gpu.queue);
    let init = |contents: &[u8], usage| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("glow stones"), contents, usage });
    let (paths, how) = (init(marks, wgpu::BufferUsages::STORAGE), init(bytemuck::cast_slice(how), wgpu::BufferUsages::UNIFORM));
    let size = u64::from(w * h) * 16;
    let empty = |usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some("glow stones"), size, usage, mapped_at_creation: false });
    let told = empty(wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC);
    let read = empty(wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST);
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("glow stones"), source: wgpu::ShaderSource::Wgsl(src.into()) });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("glow stones"),
        layout: None,
        module: &module,
        entry_point: Some("look"),
        compilation_options: Default::default(),
        cache: None,
    });
    let marks = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("glow stones"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[wgpu::BindGroupEntry { binding: 14, resource: paths.as_entire_binding() }],
    });
    let view = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("glow stones"),
        layout: &pipeline.get_bind_group_layout(1),
        entries: &[wgpu::BindGroupEntry { binding: 0, resource: how.as_entire_binding() }, wgpu::BindGroupEntry { binding: 1, resource: told.as_entire_binding() }],
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &marks, &[]);
        pass.set_bind_group(1, &view, &[]);
        pass.dispatch_workgroups(w.div_ceil(8), h.div_ceil(8), 1);
    }
    encoder.copy_buffer_to_buffer(&told, 0, &read, 0, size);
    queue.submit([encoder.finish()]);
    read.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("the picture can be read"));
    device.poll(wgpu::PollType::wait_indefinitely()).expect("the card finishes");
    let bytes = read.slice(..).get_mapped_range().expect("mapped").to_vec();
    bytemuck::cast_slice(&bytes).to_vec()
}

/// Writes what was seen (light in the render's units) as the eye that got used to it shows it, tests/snapshots/`name`.png.
pub(crate) fn save(name: &str, seen: &[[f32; 4]], look: &Look, (w, h): (u32, u32)) {
    let nits = seen.iter().map(|c| light::luminance([c[0], c[1], c[2]])).sum::<f32>() / seen.len() as f32 * light::LUX_PER_UNIT;
    let gain = look.exposure_for(nits);
    let bytes = seen.iter().flat_map(|c| {
        let to = |v: f32| humanity_terrain::planet_albedo::linear_to_srgb_byte(tone_curve(v * gain));
        [to(c[0]), to(c[1]), to(c[2]), 255]
    });
    let path = format!("tests/snapshots/{name}.png");
    image::RgbaImage::from_raw(w, h, bytes.collect()).expect("a picture").save(&path).expect("it is written");
    println!("{path}: {nits:.3} nits");
}
