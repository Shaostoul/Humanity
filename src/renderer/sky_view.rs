//! The sky's pass (2026-08; three pictures since 2026-12-22, BUG-141): how bright the sky is in every
//! direction from the camera, drawn again every frame the camera is near a planet with air.
//!
//! First a small picture of the light air gives other air after the first bounce (96x32), then the sky
//! itself (200x100), which reads it, then that sky's light added up (7 texels), which are copied under
//! the sky as one more row, so a reader binds one picture. The clouds' shade (`cloud_shade.rs`) is copied in
//! right of them for the same reason. All are worked out in
//! `assets/shaders/sky_view_lut.wgsl`, a transcription of the tested CPU twin `atmo_luts::AirParams`.
//! Everything lit by the sky reads them through `assets/shaders/pbr/08-sky-light.wgsl`. Nothing is kept
//! between frames.
//!
//! While the Moon leads (`key_lights::leading_moon`) the sky and its sums are drawn again as the Moon
//! lights the air, under the first ([`MOON_ROW`]).

use super::hand_in::TakesWork;
use super::atmo_luts::{AirParams, MS_LUT_H, MS_LUT_W};

/// Uniform block matching `SkyViewUniform` in sky_view_lut.wgsl.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct SkyViewUniform {
    /// rgb = how strongly each colour scatters, a = how much air there is.
    pub tint_density: [f32; 4],
    /// x = the camera's radius, y = the light's cosine from straight up there, z = the planet's
    /// surface, w = the air's scale height (lengths in shell units).
    pub geom: [f32; 4],
    /// x = how much ozone, 1 for Earth's; y = the picture's row its sky begins at; z = the haze straight down.
    pub air: [f32; 4],
}

impl SkyViewUniform {
    pub fn new(air: &AirParams, cam_r: f32, mu_s: f32) -> Self {
        Self {
            tint_density: [air.tint[0], air.tint[1], air.tint[2], air.density_mul],
            geom: [cam_r, mu_s, air.rp, air.h],
            air: [air.ozone, 0.0, air.haze, 0.0],
        }
    }

    /// The same air lit by the Moon at cosine `mu` from straight up, in the rows under the Sun's.
    fn by_the_moon(self, mu: f32) -> Self {
        Self { geom: [self.geom[0], mu, self.geom[2], self.geom[3]], air: [self.air[0], MOON_ROW as f32, self.air[2], 0.0], ..self }
    }

    /// The air this frame's sky is drawn for (the dev scene dump's twin of it).
    pub fn air_params(&self) -> AirParams {
        AirParams {
            tint: [self.tint_density[0], self.tint_density[1], self.tint_density[2]],
            density_mul: self.tint_density[3],
            rp: self.geom[2],
            h: self.geom[3],
            ozone: self.air[0],
            haze: self.air[2],
        }
    }
}

/// The sky's texels across and up (`SKY_COLS`, `SKY_ROWS` in the shaders). Its light added up is the row
/// under them.
pub const SKY_VIEW_W: u32 = 200;
pub const SKY_VIEW_H: u32 = 100;
/// The whole picture (`SKY_PICTURE`): the sky, and right of it the clouds' shade.
pub const PICTURE_W: u32 = SKY_VIEW_W + super::cloud_shade::MAP;
pub const PICTURE_H: u32 = super::cloud_shade::MAP;
/// Where the sky by the Moon begins, with its own row of sums under it (`MOON_ROW` in the shaders).
pub const MOON_ROW: u32 = SKY_VIEW_H + 1;
/// The sums in that row (`fs_light`).
pub const SKY_LIGHT_TERMS: u32 = 7;

pub struct SkyViewPass {
    pub target_view: wgpu::TextureView,
    target: wgpu::Texture,
    second: wgpu::Texture,
    second_view: wgpu::TextureView,
    /// The air as the Sun lights it, and as the Moon does.
    uniform_buffers: [wgpu::Buffer; 2],
    /// The sky's light added up, before it is copied into the sky's last row (a pass may not read the
    /// picture it draws into).
    light: wgpu::Texture,
    light_view: wgpu::TextureView,
    /// The clouds' shade, drawn by the clouds' own pipeline and copied in after (`put_clouds`).
    clouds: wgpu::Texture,
    pub clouds_view: wgpu::TextureView,
    /// What each picture reads: the uniform, and the picture before it (the first, a black texel).
    first_group: wgpu::BindGroup,
    sky_groups: [wgpu::BindGroup; 2],
    light_groups: [wgpu::BindGroup; 2],
    second_pipeline: wgpu::RenderPipeline,
    sky_pipeline: wgpu::RenderPipeline,
    light_pipeline: wgpu::RenderPipeline,
}

fn table(device: &wgpu::Device, label: &str, width: u32, height: u32) -> (wgpu::Texture, wgpu::TextureView) {
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba16Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
    (tex, view)
}

impl SkyViewPass {
    pub fn new(device: &wgpu::Device) -> Self {
        let (target, target_view) = table(device, "Sky-View Table", PICTURE_W, PICTURE_H);
        let (clouds, clouds_view) = table(device, "Clouds' Shade", super::cloud_shade::MAP, super::cloud_shade::MAP);
        let (light, light_view) = table(device, "Sky's Light", SKY_LIGHT_TERMS, 1);
        let (second, second_view) = table(device, "Second Light Table", MS_LUT_W as u32, MS_LUT_H as u32);
        // The first picture may not read itself while it is drawn: it is given one black texel.
        let (_, nothing) = table(device, "Second Light Table, before it is drawn", 1, 1);

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Sky-View Sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let uniform_buffers = ["Sky-View Uniform", "Sky-View Uniform, the Moon's"].map(|label| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: std::mem::size_of::<SkyViewUniform>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        });
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Sky-View BGL"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let group = |label: &str, uniform: &wgpu::Buffer, view: &wgpu::TextureView| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some(label),
                layout: &bgl,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: uniform.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(view) },
                    wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&sampler) },
                ],
            })
        };
        let first_group = group("Second Light BG", &uniform_buffers[0], &nothing);
        let sky_groups = [0, 1].map(|i| group("Sky-View BG", &uniform_buffers[i], &second_view));
        let light_groups = [0, 1].map(|i| group("Sky's Light BG", &uniform_buffers[i], &target_view));

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Sky-View Shader"),
            source: wgpu::ShaderSource::Wgsl(
                include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/sky_view_lut.wgsl")).into(),
            ),
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Sky-View Pipeline Layout"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        let pipeline = |entry: &str| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("Sky-View Pipeline"),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_main"),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(entry),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: wgpu::TextureFormat::Rgba16Float,
                        blend: None,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        let second_pipeline = pipeline("fs_second");
        let sky_pipeline = pipeline("fs_sky");
        let light_pipeline = pipeline("fs_light");
        Self {
            target_view,
            target,
            second,
            second_view,
            uniform_buffers,
            light,
            light_view,
            clouds,
            clouds_view,
            first_group,
            sky_groups,
            light_groups,
            second_pipeline,
            sky_pipeline,
            light_pipeline,
        }
    }

    /// The pictures' video memory.
    pub fn vram_bytes(&self) -> u64 {
        [&self.target, &self.second, &self.light, &self.clouds].into_iter().map(super::gpu_costs::texture_bytes).sum()
    }

    /// Draw this frame's sky, and while the Moon leads (`moon`: its cosine from straight up) the sky as the
    /// Moon lights it.
    ///
    /// `timestamp_writes` is one slot pair from the renderer's frame-cost
    /// timers (`Renderer::pass_timer("gpu.sky_view")`), threaded in from the
    /// caller the way the post-process passes get theirs, so the refresh
    /// is a number on the Performance page. `None` = untimed.
    pub fn encode(
        &self,
        queue: &impl TakesWork,
        encoder: &mut wgpu::CommandEncoder,
        uniform: &SkyViewUniform,
        moon: Option<f32>,
        timestamp_writes: Option<wgpu::RenderPassTimestampWrites<'_>>,
    ) {
        queue.write_buffer(&self.uniform_buffers[0], 0, bytemuck::bytes_of(uniform));
        if let Some(mu) = moon {
            queue.write_buffer(&self.uniform_buffers[1], 0, bytemuck::bytes_of(&uniform.by_the_moon(mu)));
        }
        // One timer over all the pictures: the first pass starts it, the last ends it.
        let (begin, end) = match timestamp_writes {
            Some(t) => (
                Some(wgpu::RenderPassTimestampWrites {
                    query_set: t.query_set,
                    beginning_of_pass_write_index: t.beginning_of_pass_write_index,
                    end_of_pass_write_index: None,
                }),
                Some(wgpu::RenderPassTimestampWrites {
                    query_set: t.query_set,
                    beginning_of_pass_write_index: None,
                    end_of_pass_write_index: t.end_of_pass_write_index,
                }),
            ),
            None => (None, None),
        };
        draw(encoder, None, &self.second_view, &self.second_pipeline, &self.first_group, begin);
        let skies = if moon.is_some() { 2 } else { 1 };
        let mut end = end;
        for i in 0..skies {
            let row = i as u32 * MOON_ROW;
            draw(encoder, Some(row), &self.target_view, &self.sky_pipeline, &self.sky_groups[i], None);
            let timer = if i + 1 == skies { end.take() } else { None };
            draw(encoder, None, &self.light_view, &self.light_pipeline, &self.light_groups[i], timer);
            encoder.copy_texture_to_texture(
                self.light.as_image_copy(),
                wgpu::TexelCopyTextureInfo { origin: wgpu::Origin3d { x: 0, y: row + SKY_VIEW_H, z: 0 }, ..self.target.as_image_copy() },
                wgpu::Extent3d { width: SKY_LIGHT_TERMS, height: 1, depth_or_array_layers: 1 },
            );
        }
    }

    /// Copy the clouds' shade into this frame's picture, after `encode` (which clears the whole of it: a
    /// frame with no clouds leaves black there, which is no shade).
    pub fn put_clouds(&self, encoder: &mut wgpu::CommandEncoder) {
        encoder.copy_texture_to_texture(
            self.clouds.as_image_copy(),
            wgpu::TexelCopyTextureInfo { origin: wgpu::Origin3d { x: SKY_VIEW_W, y: 0, z: 0 }, ..self.target.as_image_copy() },
            self.clouds.size(),
        );
    }
}

/// One of the pass's pictures: the whole of `view`, or a sky from `row` down in the shared one (the first,
/// at row 0, clears all of it).
fn draw(encoder: &mut wgpu::CommandEncoder, row: Option<u32>, view: &wgpu::TextureView, pipeline: &wgpu::RenderPipeline, group: &wgpu::BindGroup, timer: Option<wgpu::RenderPassTimestampWrites<'_>>) {
    let load = if row.unwrap_or(0) == 0 { wgpu::LoadOp::Clear(wgpu::Color::BLACK) } else { wgpu::LoadOp::Load };
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("Sky-View Pass"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations { load, store: wgpu::StoreOp::Store },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: timer,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    if let Some(row) = row {
        pass.set_viewport(0.0, row as f32, SKY_VIEW_W as f32, SKY_VIEW_H as f32, 0.0, 1.0);
    }
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, group, &[]);
    pass.draw(0..3, 0..1);
}

#[cfg(all(test, feature = "native"))]
#[path = "sky_view_tests.rs"]
mod tests;
