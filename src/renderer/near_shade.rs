//! THE NEAR SHADE (2026-12-23, renderer roadmap rung 9, docs/design/near-shade.md): what a thing a hand's breadth away
//! keeps off a place. The dark under a table and along a skirting board, and the last few centimetres of a
//! shadow where a cup meets its shelf, without which things seem to float.
//!
//! It reads the picture of how far off everything is (view_distance.rs), so a foot in the home's frame and the
//! planet's ground under it shade each other. Light comes from everywhere or from one lamp, and only the first
//! is less in a corner: every surface says how much of its light was which (`g_near`, 80-fragment-shared.wgsl),
//! and each answer dims its own share. Two passes on the finished picture, after everything that is not
//! see-through and before what is: the answers, then the multiplying (assets/shaders/near_shade.wgsl).
//!
//! It took the place of an ambient occlusion that only a planet's ground had, and that dimmed sunlight too.

use bytemuck::{Pod, Zeroable};
use serde::Deserialize;

use super::{shader_loader, Camera, Renderer};
use humanity_core::embedded_data::load_data_or_embedded;

/// Its path under data/.
pub const FILE: &str = "lighting/near_shade.ron";
/// What a new player gets, and what an unknown id falls back to.
pub const DEFAULT_LEVEL: &str = "full";
/// Every surface's word on its light: how much of it came from everywhere (8 bits) and from the lamp or the Sun
/// that lights it most (8 bits), and which that is (0 none, 1 the key light, 2 and on the lamps).
pub const SHARE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rg16Uint;
const SHADE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const WGSL: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/near_shade.wgsl"));

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Level {
    /// Its name is `graphics.near_shade_choice.<id>`.
    pub id: String,
    pub lines: u32,
    pub steps: u32,
    pub contact_steps: u32,
}

impl Level {
    pub fn on(&self) -> bool {
        self.lines > 0
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Look {
    shades_m: f32,
    thick_m: f32,
    contact_m: f32,
    contact_thick_m: f32,
    pale: f32,
    smooth_px: u32,
    pub levels: Vec<Level>,
}

impl Look {
    pub(crate) fn parse(text: &str) -> Result<Self, String> {
        let l: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        let lengths = [l.shades_m, l.thick_m, l.contact_m, l.contact_thick_m];
        if lengths.iter().any(|v| !(0.005..=20.0).contains(v)) || !(0.0..=0.95).contains(&l.pale) || l.smooth_px > 4 {
            return Err("lengths go from 0.005 to 20 m, pale from 0 to 0.95 and smooth_px from 0 to 4".into());
        }
        if !l.levels.iter().any(|v| v.id == DEFAULT_LEVEL) {
            return Err(format!("there is no level called {DEFAULT_LEVEL}"));
        }
        match l.levels.iter().find(|v| v.lines > 8 || v.steps > 32 || v.contact_steps > 64 || (v.on() && v.steps == 0)) {
            Some(v) => Err(format!("{}: at most 8 lines, 32 steps and 64 contact steps, and steps where there are lines", v.id)),
            None => Ok(l),
        }
    }

    fn read() -> Self {
        load_data_or_embedded(&humanity_core::storage::data_dir(), FILE, |b| Self::parse(std::str::from_utf8(b).map_err(|e| e.to_string())?))
            .expect("the built-in lighting/near_shade.ron reads (a test reads it)")
    }

    /// The level `id` names, or the default's.
    pub fn level(&self, id: &str) -> &Level {
        let named = |id: &str| self.levels.iter().find(|l| l.id == id);
        named(id).or_else(|| named(DEFAULT_LEVEL)).expect("parse wants the default")
    }
}

/// The levels Settings offers, read once a run.
pub fn levels() -> &'static [Level] {
    static LEVELS: std::sync::OnceLock<Vec<Level>> = std::sync::OnceLock::new();
    LEVELS.get_or_init(|| Look::read().levels)
}

/// near_shade.wgsl `NearShade`.
#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct Block {
    right: [f32; 4],
    up: [f32; 4],
    ahead: [f32; 4],
    reach: [f32; 4],
    slope: [f32; 4],
    more: [f32; 4],
}

fn block(look: &Look, level: &Level, view: glam::Mat4, proj: glam::Mat4, size: (u32, u32), frame: u32) -> Block {
    let axis = |i: usize, k: f32, w: f32| [view.row(i).x * k, view.row(i).y * k, view.row(i).z * k, w];
    let (w, h) = (size.0 as f32, size.1 as f32);
    Block {
        right: axis(0, 1.0, level.steps as f32),
        up: axis(1, 1.0, level.lines as f32),
        ahead: axis(2, -1.0, (frame % 64) as f32),
        reach: [look.shades_m, look.thick_m, look.contact_m, level.contact_steps as f32],
        slope: [1.0 / proj.x_axis.x, 1.0 / proj.y_axis.y, 1.0 / w, 1.0 / h],
        more: [w * 0.5 * proj.x_axis.x, look.contact_thick_m, look.pale, look.smooth_px as f32],
    }
}

/// The two passes and what they are bound by.
struct Passes {
    shade_layout: wgpu::BindGroupLayout,
    over_layout: wgpu::BindGroupLayout,
    shade: wgpu::RenderPipeline,
    over: wgpu::RenderPipeline,
    block: wgpu::Buffer,
}

impl Passes {
    /// `source` is the surface shader with near_shade.wgsl after it. Slow (a second or more): on a thread of its own.
    fn new(device: &wgpu::Device, source: String, camera: &wgpu::BindGroupLayout, scene_format: wgpu::TextureFormat) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("near_shade"), source: wgpu::ShaderSource::Wgsl(source.into()) });
        let block = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: wgpu::BufferSize::new(size_of::<Block>() as u64) },
            count: None,
        };
        let picture = |binding, sample_type| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture { sample_type, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false },
            count: None,
        };
        let plain = wgpu::TextureSampleType::Float { filterable: false };
        let shade_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("near_shade"),
            entries: &[block(0), picture(1, plain), picture(2, wgpu::TextureSampleType::Uint)],
        });
        let over_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("near_shade_over"),
            entries: &[block(0), picture(1, plain), picture(2, wgpu::TextureSampleType::Uint), picture(3, plain)],
        });
        let pipeline = |entry: &str, groups: &[Option<&wgpu::BindGroupLayout>], target: wgpu::ColorTargetState| {
            let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("near_shade"), bind_group_layouts: groups, immediate_size: 0 });
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(entry),
                layout: Some(&layout),
                vertex: wgpu::VertexState { module: &module, entry_point: Some("vs_near"), buffers: &[], compilation_options: Default::default() },
                fragment: Some(wgpu::FragmentState { module: &module, entry_point: Some(entry), targets: &[Some(target)], compilation_options: Default::default() }),
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        use wgpu::{BlendComponent, BlendFactor as F, BlendOperation::Add};
        let multiply = wgpu::BlendState {
            color: BlendComponent { src_factor: F::Dst, dst_factor: F::Zero, operation: Add },
            alpha: BlendComponent { src_factor: F::Zero, dst_factor: F::One, operation: Add },
        };
        Self {
            shade: pipeline("fs_near", &[Some(camera), Some(&shade_layout)], SHADE_FORMAT.into()),
            over: pipeline("fs_near_over", &[None, Some(&over_layout)], wgpu::ColorTargetState { format: scene_format, blend: Some(multiply), write_mask: wgpu::ColorWrites::COLOR }),
            block: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("near_shade"),
                size: size_of::<Block>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            shade_layout,
            over_layout,
        }
    }

    /// Both passes over `onto`. `far` is the picture of how far off everything is, `share` each surface's word.
    #[allow(clippy::too_many_arguments)]
    fn encode(
        &self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder, camera: &wgpu::BindGroup, far: &wgpu::TextureView,
        share: &wgpu::TextureView, shade: &wgpu::TextureView, onto: &wgpu::TextureView, timers: [Option<wgpu::RenderPassTimestampWrites<'_>>; 2],
    ) {
        let view = wgpu::BindingResource::TextureView;
        let shade_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("near_shade"),
            layout: &self.shade_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: self.block.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: view(far) },
                wgpu::BindGroupEntry { binding: 2, resource: view(share) },
            ],
        });
        let over_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("near_shade_over"),
            layout: &self.over_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: self.block.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: view(far) },
                wgpu::BindGroupEntry { binding: 2, resource: view(share) },
                wgpu::BindGroupEntry { binding: 3, resource: view(shade) },
            ],
        });
        let [first_timer, second_timer] = timers;
        let target = |view, load| Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load, store: wgpu::StoreOp::Store } });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("near_shade"),
                timestamp_writes: first_timer,
                color_attachments: &[target(shade, wgpu::LoadOp::Clear(wgpu::Color::WHITE))],
                ..Default::default()
            });
            pass.set_pipeline(&self.shade);
            pass.set_bind_group(0, camera, &[]);
            pass.set_bind_group(1, &shade_group, &[]);
            pass.draw(0..3, 0..1);
        }
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("near_shade_over"),
            timestamp_writes: second_timer,
            color_attachments: &[target(onto, wgpu::LoadOp::Load)],
            ..Default::default()
        });
        pass.set_pipeline(&self.over);
        pass.set_bind_group(1, &over_group, &[]);
        pass.draw(0..3, 0..1);
    }
}

fn shade_picture(device: &wgpu::Device, size: (u32, u32)) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("near_shade"),
            size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: SHADE_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&Default::default())
}

/// The near shade's state on the renderer.
pub struct NearShade {
    pub look: Look,
    /// The level in force (Settings, or the showcase pin).
    pub level: String,
    /// The showcase pin `near_shade`: a level's id, whatever Settings says.
    pub pin: Option<String>,
    passes: Option<Passes>,
    format: Option<wgpu::TextureFormat>,
    building: Option<std::sync::mpsc::Receiver<Passes>>,
    picture: Option<((u32, u32), wgpu::TextureView)>,
    frame: u32,
}

impl Default for NearShade {
    fn default() -> Self {
        Self { look: Look::read(), level: DEFAULT_LEVEL.into(), pin: None, passes: None, format: None, building: None, picture: None, frame: 0 }
    }
}

impl NearShade {
    fn now(&self) -> &Level {
        self.look.level(self.pin.as_deref().unwrap_or(&self.level))
    }

    /// The video memory it holds now, the picture of distances left out (view_distance.rs counts that).
    pub fn vram_bytes(&self) -> u64 {
        self.picture.as_ref().map_or(0, |((w, h), _)| 4 * u64::from(*w) * u64::from(*h))
    }
}

impl Renderer {
    /// data/lighting/near_shade.ron was saved.
    pub fn reread_near_shade(&mut self) {
        self.near_shade.look = Look::read();
    }

    /// Get the passes ready. Whether they will want the picture of distances this frame.
    pub fn near_shade_wanted(&mut self) -> bool {
        let format = self.scene_format();
        let n = &mut self.near_shade;
        if !n.now().on() {
            n.picture = None; // Off holds no memory (Settings says so).
            return false;
        }
        if n.format != Some(format) {
            (n.passes, n.building, n.format) = (None, None, Some(format));
        }
        if n.passes.is_none() {
            let Some(rx) = &n.building else {
                let (tx, rx) = std::sync::mpsc::channel();
                let (device, camera) = (self.device.clone(), self.pipeline.camera_bind_group_layout.clone());
                std::thread::Builder::new()
                    .name("near-shade-shaders".into())
                    .spawn(move || {
                        let _ = tx.send(Passes::new(&device, format!("{}{WGSL}", shader_loader::boot_pbr_source()), &camera, format));
                    })
                    .expect("a thread for the near shade's shaders");
                n.building = Some(rx);
                return false;
            };
            let Ok(passes) = rx.try_recv() else { return false };
            (n.passes, n.building) = (Some(passes), None);
        }
        true
    }

    /// Dim what stands close to something. Call when everything that is not see-through is drawn and its
    /// distances are read ([`Renderer::view_distance_scene`]).
    pub fn render_near_shade_onto(&mut self, camera: &Camera, view: &wgpu::TextureView) {
        let _cost = humanity_core::frame_costs::stage("cpu.near_shade");
        let size = self.depth_size();
        let still = !self.taa.now.get().live;
        let n = &mut self.near_shade;
        if !n.now().on() || n.passes.is_none() || self.view_distance.view().is_none() {
            humanity_core::frame_costs::set_vram("vram.near_shade", n.vram_bytes());
            return;
        }
        if n.picture.as_ref().is_none_or(|(s, _)| *s != size) {
            n.picture = Some((size, shade_picture(&self.device, size)));
        }
        // With no anti-aliasing over frames to average it, the grain stands still.
        n.frame = if still { 0 } else { n.frame.wrapping_add(1) };
        humanity_core::frame_costs::set_vram("vram.near_shade", n.vram_bytes());
        let n = &self.near_shade;
        let (Some(passes), Some((_, shade)), Some(far)) = (&n.passes, &n.picture, self.view_distance.view()) else { return };
        let b = block(&n.look, n.now(), camera.view_matrix(), camera.projection_matrix(), size, n.frame);
        self.queue.write_buffer(&passes.block, 0, bytemuck::bytes_of(&b));
        // The scene's own camera block, whatever was drawn last.
        self.queue.write_buffer(&self.camera_buffer, 0, bytemuck::bytes_of(&self.transparent_uniform(camera, false)));
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("near_shade") });
        let timers = [self.pass_timer("gpu.near_shade"), self.pass_timer("gpu.near_shade_over")];
        passes.encode(&self.device, &mut encoder, &self.camera_bind_group, far, &self.beside.near_view, shade, view, timers);
        self.queue.submit([encoder.finish()]);
    }
}

#[cfg(all(test, feature = "native"))]
#[path = "near_shade_tests.rs"]
mod tests;
