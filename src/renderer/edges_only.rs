//! EDGES ONLY (2026-12-23, rung 1c of docs/design/renderer-roadmap.md, section 3.5): the simpler anti-aliasing. It
//! smooths the stair-steps of one finished frame and keeps nothing for the next, so nothing trails and nothing goes
//! soft; thin things still shimmer as they move, which only Temporal steadies. assets/shaders/edges_only.wgsl says
//! how, and which papers it comes from.
//!
//! It stands where Temporal's resolve stands (renderer/taa.rs `taa_resolve`): after everything in the world, before
//! the lines, the labels and the particles. Its two pictures are made while it is chosen and dropped when it is not.

use crate::renderer::Renderer;

/// Its name in Settings > Graphics > Anti-aliasing.
pub const MODE: &str = "edges";
/// The scene's own format: the light is copied, since a pass cannot read the picture it draws into.
const LIGHT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
/// Which pixels an edge runs beside: to their left, above them.
const EDGES: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

#[derive(Default)]
pub struct EdgesOnly {
    steps: Option<Steps>,
    pictures: Option<Pictures>,
}

struct Steps {
    find: wgpu::ComputePipeline,
    smooth: wgpu::RenderPipeline,
}

struct Pictures {
    size: (u32, u32),
    copy: wgpu::Texture,
    copy_view: wgpu::TextureView,
    edges_view: wgpu::TextureView,
}

/// The two passes' timers, where the card has them.
#[derive(Default)]
struct Timers<'a> {
    find: Option<wgpu::ComputePassTimestampWrites<'a>>,
    smooth: Option<wgpu::RenderPassTimestampWrites<'a>>,
}

fn build(device: &wgpu::Device) -> Steps {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("edges_only"),
        source: wgpu::ShaderSource::Wgsl(
            super::tone_curve::with_curve(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/edges_only.wgsl"))).into(),
        ),
    });
    let find = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("edges_only find"),
        layout: None,
        module: &module,
        entry_point: Some("cs_edges"),
        compilation_options: Default::default(),
        cache: None,
    });
    let smooth = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("edges_only smooth"),
        layout: None,
        vertex: wgpu::VertexState { module: &module, entry_point: Some("vs_whole"), buffers: &[], compilation_options: Default::default() },
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs_smooth"),
            // The scene's alpha stays what the world's passes wrote (exposure_meter.wgsl reads it).
            targets: &[Some(wgpu::ColorTargetState { format: LIGHT, blend: None, write_mask: wgpu::ColorWrites::COLOR })],
            compilation_options: Default::default(),
        }),
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    });
    Steps { find, smooth }
}

fn make(device: &wgpu::Device, size: (u32, u32)) -> Pictures {
    let picture = |label: &str, format, usage| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: usage | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
    };
    let copy = picture("edges_only copy", LIGHT, wgpu::TextureUsages::COPY_DST);
    let edges = picture("edges_only edges", EDGES, wgpu::TextureUsages::STORAGE_BINDING);
    Pictures { size, copy_view: copy.create_view(&Default::default()), copy, edges_view: edges.create_view(&Default::default()) }
}

impl EdgesOnly {
    /// Ready for a frame of `size`, or, with None, all given back.
    pub(super) fn prepare(&mut self, device: &wgpu::Device, size: Option<(u32, u32)>) {
        let Some(size) = size else {
            self.pictures = None;
            return;
        };
        if self.pictures.as_ref().is_none_or(|p| p.size != size) {
            self.pictures = Some(make(device, size));
        }
        self.steps.get_or_insert_with(|| build(device));
    }

    /// The video memory it holds now.
    pub fn vram_bytes(&self) -> u64 {
        self.pictures.as_ref().map_or(0, |p| 12 * u64::from(p.size.0) * u64::from(p.size.1))
    }

    /// Smooth `scene` where it stands. False with nothing prepared.
    fn encode(&self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder, scene: &wgpu::Texture, view: &wgpu::TextureView, timers: Timers) -> bool {
        let (Some(steps), Some(p)) = (&self.steps, &self.pictures) else { return false };
        encoder.copy_texture_to_texture(scene.as_image_copy(), p.copy.as_image_copy(), scene.size());
        let find = &steps.find;
        let found = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("edges_only find"),
            layout: &find.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&p.copy_view) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&p.edges_view) },
            ],
        });
        let smooth = &steps.smooth;
        let smoothed = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("edges_only smooth"),
            layout: &smooth.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&p.copy_view) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&p.edges_view) },
            ],
        });
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("Edges Only Find"), timestamp_writes: timers.find });
            pass.set_pipeline(find);
            pass.set_bind_group(0, &found, &[]);
            pass.dispatch_workgroups(p.size.0.div_ceil(8), p.size.1.div_ceil(8), 1);
        }
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Edges Only Smooth"),
            timestamp_writes: timers.smooth,
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
            })],
            ..Default::default()
        });
        pass.set_pipeline(smooth);
        pass.set_bind_group(0, &smoothed, &[]);
        pass.draw(0..3, 0..1);
        true
    }
}

impl Renderer {
    /// Smooth this frame's edges, where that is the mode (`taa_resolve` calls it in place of its own work).
    pub(super) fn smooth_edges(&self) {
        let _cost = humanity_core::frame_costs::stage("cpu.edges_only");
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("Edges Only Encoder") });
        let timers = Timers { find: self.compute_pass_timer("gpu.edges_only"), smooth: self.pass_timer("gpu.edges_only") };
        if self.taa.edges.encode(&self.device, &mut encoder, &self.scene.texture, self.scene.view(), timers) {
            self.queue.submit([encoder.finish()]);
        }
    }
}

#[cfg(all(test, feature = "native"))]
#[path = "edges_only_tests.rs"]
mod tests;
