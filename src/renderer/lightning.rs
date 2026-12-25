//! A FLASH OF LIGHTNING, as the picture has it (2026-12-23, docs/design/lightning.md). What flashes when is
//! `engine/lightning.rs`; this draws one:
//!
//! - THE CLOUD LIT FROM INSIDE. Most lightning never leaves its cloud, and what anybody sees of it is the cloud, bright
//!   round a channel that is hidden in it. Light wanders through a cloud as heat does through a wall, so how bright its
//!   near side is follows from how far that is from the channel (`lightning.wgsl`), read from the clouds' own picture.
//! - THE BOLT, where one comes down: a crooked strip that is never thinner than a pixel, behind the hills in front of it.
//! - ITS LIGHT ON EVERYTHING under the open sky, sea, rain and fog too: two numbers in the shadow uniform, added where
//!   every surface asks for the sky's light (`08-sky-light.wgsl` `flash_on`).
//!
//! Drawn only while there is a flash, straight after the clouds, with the land's depth. It has no shadow of its own.

use bytemuck::{Pod, Zeroable};
use glam::{Mat3, Mat4, Vec3};
use wgpu::util::DeviceExt;

use super::camera::Camera;
use super::Renderer;

const WGSL: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/lightning.wgsl"));
/// Its colour, a little blue (Orville 1968: air of 25,000 degrees and more). `FLASH_COLOR` in 08-sky-light.wgsl.
pub const COLOR: [f32; 3] = [0.88, 0.96, 1.2];

/// One strip of a bolt, from its top down, render space.
#[derive(Clone, Debug, PartialEq)]
pub struct Strip {
    pub points: Vec<Vec3>,
    pub width_m: f32,
    /// How bright it is across that width, in the scene's units.
    pub light: f32,
}

/// The flash of this frame, in render space.
#[derive(Clone, Debug, PartialEq)]
pub struct Flash {
    /// Where its light comes from, and how much: on a place facing it `r` metres off, over pi, `power / r^2`.
    pub at: Vec3,
    pub power: f32,
    /// The channel in the cloud.
    pub ends: [Vec3; 2],
    /// How far light goes in cloud before it has forgotten its way, and about how deep the cloud is, metres.
    pub free_m: f32,
    pub reaches_m: f32,
    pub strips: Vec<Strip>,
}

impl Flash {
    /// The row of the shadow uniform (`ShadowUniforms.flash`).
    pub fn row(&self) -> [f32; 4] {
        self.at.extend(self.power).to_array()
    }

    /// Its light at `eye` on something with no side of its own (a raindrop), over pi.
    pub fn round(&self, eye: Vec3) -> Vec3 {
        Vec3::from(COLOR) * (0.5 * self.power / self.at.distance_squared(eye).max(NEAREST_M * NEAREST_M))
    }
}

/// Never counted as nearer than this, metres (`FLASH_NEAREST_M` in 08-sky-light.wgsl).
pub const NEAREST_M: f32 = 60.0;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniform {
    right: [f32; 4],
    up: [f32; 4],
    ahead: [f32; 4],
    view_proj: [[f32; 4]; 4],
    depth: [f32; 4],
    one_end: [f32; 4],
    other_end: [f32; 4],
    color: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Corner {
    at: [f32; 3],
    side: f32,
    along: [f32; 3],
    half_m: f32,
    light: f32,
}

/// How the camera sees it.
struct Seen {
    eye: Vec3,
    /// The camera's right, up and ahead.
    axes: [Vec3; 3],
    fov: f32,
    aspect: f32,
    projection: Mat4,
    height_px: f32,
    exposure: f32,
    /// How much of the clouds' picture is shown.
    clouds: f32,
}

impl Flash {
    fn uniform(&self, s: &Seen) -> Uniform {
        let [right, up, ahead] = s.axes;
        let tall = (s.fov * 0.5).tan();
        let turn = Mat4::from_mat3(Mat3::from_cols(right, up, -ahead).transpose());
        let p = s.projection.to_cols_array_2d();
        // A cloud's side lit by a point in it that gives `power`: three quarters of it over the free way and the way
        // from it (diffusion's fluence, 3 P / (4 pi l r), seen as a white wall would be).
        let glow = 0.75 * self.power / self.free_m.max(1.0) * s.exposure;
        Uniform {
            right: right.extend(tall * s.aspect).to_array(),
            up: up.extend(tall).to_array(),
            ahead: ahead.extend(2.0 * tall / s.height_px.max(1.0)).to_array(),
            view_proj: (s.projection * turn).to_cols_array_2d(),
            depth: [p[2][2], p[3][2], s.clouds, 0.0],
            one_end: (self.ends[0] - s.eye).extend(glow).to_array(),
            other_end: (self.ends[1] - s.eye).extend(1.0 / self.reaches_m.max(1.0)).to_array(),
            color: [COLOR[0], COLOR[1], COLOR[2], 0.0],
        }
    }

    fn corners(&self, eye: Vec3, exposure: f32) -> Vec<Corner> {
        let mut out = Vec::new();
        for s in &self.strips {
            let last = s.points.len().saturating_sub(1);
            let end = |i: usize| {
                let way = (s.points[(i + 1).min(last)] - s.points[i.saturating_sub(1)]).normalize_or(Vec3::Y);
                [-1.0, 1.0].map(|side| Corner { at: (s.points[i] - eye).to_array(), side, along: way.to_array(), half_m: s.width_m * 0.5, light: s.light * exposure })
            };
            for i in 0..last {
                let ([a, b], [c, d]) = (end(i), end(i + 1));
                out.extend([a, b, c, c, b, d]);
            }
        }
        out
    }
}

/// The two draws.
pub struct FlashPass {
    layout: wgpu::BindGroupLayout,
    glow: wgpu::RenderPipeline,
    bolt: wgpu::RenderPipeline,
    smooth: wgpu::Sampler,
}

impl FlashPass {
    /// `format` is the scene target's.
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("lightning"), source: wgpu::ShaderSource::Wgsl(WGSL.into()) });
        let picture = |binding: u32, sample_type: wgpu::TextureSampleType| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture { sample_type, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false },
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("lightning"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                    count: None,
                },
                picture(1, wgpu::TextureSampleType::Depth),
                picture(2, wgpu::TextureSampleType::Float { filterable: true }),
                picture(3, wgpu::TextureSampleType::Float { filterable: false }),
                wgpu::BindGroupLayoutEntry { binding: 4, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None },
            ],
        });
        let pipes = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("lightning"), bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
        let corner = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Corner>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32, 2 => Float32x3, 3 => Float32, 4 => Float32],
        };
        let make = |vertex: &str, fragment: &str, buffers: &[Option<wgpu::VertexBufferLayout>]| {
            // Light on top of light.
            let add = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add };
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("lightning"),
                layout: Some(&pipes),
                vertex: wgpu::VertexState { module: &module, entry_point: Some(vertex), buffers, compilation_options: Default::default() },
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some(fragment),
                    targets: &[Some(wgpu::ColorTargetState { format, blend: Some(wgpu::BlendState { color: add, alpha: add }), write_mask: wgpu::ColorWrites::COLOR })],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState::default(),
                // The land's depth is read as a picture.
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        let smooth = device.create_sampler(&wgpu::SamplerDescriptor { label: Some("lightning"), mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default() });
        Self { glow: make("vs_glow", "fs_glow", &[]), bolt: make("vs_bolt", "fs_bolt", &[Some(corner)]), layout, smooth }
    }

    /// Draw `flash` into `view`. `clouds` is their picture and how far off each begins, None with none drawn.
    #[allow(clippy::too_many_arguments)]
    fn draw(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        flash: &Flash,
        seen: &Seen,
        depth: &wgpu::TextureView,
        clouds: [&wgpu::TextureView; 2],
        view: &wgpu::TextureView,
        timing: Option<wgpu::RenderPassTimestampWrites>,
    ) {
        let uniform = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("lightning"), contents: bytemuck::bytes_of(&flash.uniform(seen)), usage: wgpu::BufferUsages::UNIFORM });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("lightning"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: uniform.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(depth) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(clouds[0]) },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(clouds[1]) },
                wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::Sampler(&self.smooth) },
            ],
        });
        let corners = flash.corners(seen.eye, seen.exposure);
        let strips = (!corners.is_empty())
            .then(|| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("lightning"), contents: bytemuck::cast_slice(&corners), usage: wgpu::BufferUsages::VERTEX }));
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("lightning"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: timing,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_bind_group(0, &group, &[]);
        if seen.clouds > 0.0 {
            pass.set_pipeline(&self.glow);
            pass.draw(0..3, 0..1);
        }
        if let Some(b) = &strips {
            pass.set_pipeline(&self.bolt);
            pass.set_vertex_buffer(0, b.slice(..));
            pass.draw(0..corners.len() as u32, 0..1);
        }
    }
}

/// What the renderer keeps of lightning.
#[derive(Default)]
pub struct Lightning {
    /// This frame's flash.
    pub now: Option<Flash>,
    pass: Option<FlashPass>,
}

impl Lightning {
    /// The row of the shadow uniform; nought without a flash.
    pub fn row(&self) -> [f32; 4] {
        self.now.as_ref().map_or([0.0; 4], Flash::row)
    }

    /// Its light on something with no side of its own at `eye` (`Flash::round`).
    pub fn round(&self, eye: Vec3) -> Vec3 {
        self.now.as_ref().map_or(Vec3::ZERO, |f| f.round(eye))
    }
}

impl Renderer {
    /// A storm that flashes is here: what draws it is made ahead of the first flash, which would else come late.
    pub fn expect_lightning(&mut self) {
        if self.lightning.pass.is_none() {
            self.lightning.pass = Some(FlashPass::new(&self.device, super::scene_target::SCENE_FORMAT));
        }
    }

    /// Draw this frame's flash over the sky, the land and the clouds. After the celestial pass, before the scene pass
    /// clears its depth.
    pub fn render_flash_onto(&mut self, camera: &Camera, view: &wgpu::TextureView) {
        if self.lightning.now.is_none() {
            return;
        }
        self.expect_lightning();
        let (Some(flash), Some(pass)) = (&self.lightning.now, &self.lightning.pass) else { return };
        let _cost = humanity_core::frame_costs::stage("cpu.lightning");
        let drawn = self.cloud_mode_near && self.cloud_composite_frame.is_some() && self.cloud_temporal_mat.is_some() && self.pipeline.clouds_ready();
        let clouds = self.cloud_screen.as_ref().filter(|_| drawn);
        let m = camera.view_matrix();
        let axis = |i: usize| m.row(i).truncate();
        let seen = Seen {
            eye: camera.drawn_from(),
            axes: [axis(0), axis(1), -axis(2)],
            fov: camera.fov_degrees.to_radians(),
            aspect: camera.aspect,
            projection: camera.celestial_projection(),
            height_px: self.world_size().1 as f32,
            exposure: camera.exposure,
            clouds: clouds.map_or(0.0, |_| self.cloud_near_mix),
        };
        let pictures = clouds.map_or([&self.white_view; 2], |c| [&c.views[c.cur.get()], &c.dist_view]);
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("lightning") });
        pass.draw(&self.device, &mut encoder, flash, &seen, &self.depth_view, pictures, view, self.pass_timer("gpu.lightning"));
        self.queue.submit(std::iter::once(encoder.finish()));
    }
}

#[cfg(all(test, feature = "native"))]
#[path = "lightning_tests.rs"]
mod tests;
