//! RENDER SCALE (2026-12-23; docs/design/render-scale.md): the world drawn smaller than the window, and built up to
//! its size by the Temporal anti-aliasing. Native, every pixel drawn, until a person chooses otherwise.
//!
//! TWO SETS OF PICTURES. While a smaller world is drawn the renderer's own scene, depth and motion pictures are the
//! world's size and the window's set waits in [`RenderScale::other`]. The blend (`upscale`, in place of
//! `taa_resolve`'s own) fills the window's set from them and the two change places, so everything drawn after it,
//! the lines, the particles, a camera's blur, the present, works at the window's size and knows nothing of this.
//! `start_world_size` changes them back at the next frame. At Native there is one set and none of this runs.
//!
//! The levels are data/lighting/render_scale.ron.

use std::sync::{Arc, RwLock};

use humanity_core::embedded_data::load_data_or_embedded;
use serde::Deserialize;

use super::{FrameNow, SceneBuffers, TaaParams, BLEND_FLOOR, MOTION_FORMAT};
use crate::renderer::scene_target::SceneTarget;
use crate::renderer::Renderer;

/// The data file, under the data folder.
pub const FILE: &str = "lighting/render_scale.ron";
/// Every pixel drawn: what a new player has.
pub const NATIVE: &str = "native";
/// Fewer lines than this are blurry however they are built up, and Settings says so.
pub const BLURRY_LINES: u32 = 720;
const FAR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R32Float;
/// What a sample on a pixel's very middle weighs against all the pixel can hold. A smaller world tells each pixel less
/// a frame than a whole one, so each sample weighs a little more than at Native.
const FLOOR: f32 = BLEND_FLOOR * 1.5;

/// One level of the file.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Level {
    pub id: String,
    /// The share of the window's width, and of its height, that is drawn.
    pub share: f32,
}

fn parse(text: &str) -> Result<Vec<Level>, String> {
    let levels: Vec<Level> = ron::from_str(text).map_err(|e| e.to_string())?;
    if !levels.iter().any(|l| l.id == NATIVE && l.share == 1.0) {
        return Err("a level \"native\" with a share of 1 must be there".into());
    }
    match levels.iter().find(|l| !(0.33..=1.0).contains(&l.share)) {
        Some(l) => Err(format!("level {:?}: share must be from 0.33 to 1", l.id)),
        None => Ok(levels),
    }
}

static LEVELS: RwLock<Option<Arc<Vec<Level>>>> = RwLock::new(None);

/// The levels Settings offers.
pub fn levels() -> Arc<Vec<Level>> {
    if let Some(l) = LEVELS.read().ok().and_then(|l| l.clone()) {
        return l;
    }
    reread()
}

/// Read the file again: after a save to it (engine/hot_reload_gates.rs), and the first time.
pub fn reread() -> Arc<Vec<Level>> {
    let read = load_data_or_embedded(&humanity_core::storage::data_dir(), FILE, |b| parse(std::str::from_utf8(b).map_err(|e| e.to_string())?));
    let l = Arc::new(read.expect("the built-in lighting/render_scale.ron reads (a test reads it)"));
    if let Ok(mut kept) = LEVELS.write() {
        *kept = Some(l.clone());
    }
    l
}

/// The size a world of `share` is drawn at for a window of `window` pixels.
pub fn size_at(window: (u32, u32), share: f32) -> (u32, u32) {
    let side = |v: u32| ((v as f32 * share).round() as u32).clamp(1, v.max(1));
    (side(window.0), side(window.1))
}

/// The jitter's phases for a world drawn at `share`: eight samples for every pixel of the window.
pub(super) fn phases(share: f32) -> u32 {
    (super::JITTER_PHASES as f32 / (share * share)).ceil() as u32
}

/// `upscale.wgsl`'s own numbers.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Up {
    world: [f32; 4],
    shift: [f32; 4],
}

/// The world's or the window's own pictures.
struct Side {
    scene: SceneTarget,
    depth: (wgpu::Texture, wgpu::TextureView),
    beside: SceneBuffers,
}

struct Steps {
    blend: wgpu::ComputePipeline,
    stretch: wgpu::RenderPipeline,
    up: wgpu::Buffer,
    /// Where no distances were worked out this frame.
    no_far: wgpu::TextureView,
}

/// The setting, and the second set of pictures.
#[derive(Default)]
pub struct RenderScale {
    /// Settings > Graphics > Image: a level's id.
    pub level: String,
    /// A rig's showcase pin; None is the setting.
    pub pin: Option<String>,
    /// The set the renderer is not drawing into; None at Native.
    other: Option<Side>,
    /// The renderer's own set is the window's now, after the blend.
    shown: bool,
    /// The distances at the window's size (a camera's blur reads them).
    far: Option<(wgpu::Texture, wgpu::TextureView)>,
    /// The size the world is drawn at this frame; None before the first.
    world: Option<(u32, u32)>,
    steps: Option<Steps>,
}

impl RenderScale {
    /// The share in force.
    pub fn share(&self) -> f32 {
        let id = self.pin.as_deref().unwrap_or(&self.level);
        levels().iter().find(|l| l.id == id).map_or(1.0, |l| l.share)
    }

    /// The video memory the set the renderer is not drawing into holds, with the window's distances.
    pub fn vram_bytes(&self) -> u64 {
        let of = crate::renderer::gpu_costs::texture_bytes;
        self.other.as_ref().map_or(0, |s| of(&s.scene.texture) + of(&s.depth.0) + s.beside.bytes()) + self.far.as_ref().map_or(0, |(t, _)| of(t))
    }

    /// The distances at the window's size, while the window's set is the renderer's.
    pub fn far_view(&self) -> Option<&wgpu::TextureView> {
        self.far.as_ref().filter(|_| self.shown).map(|(_, v)| v)
    }

    /// The window's scene picture, `own` being the renderer's.
    pub(in crate::renderer) fn window_scene_or<'a>(&'a self, own: &'a SceneTarget) -> &'a SceneTarget {
        self.other.as_ref().filter(|_| !self.shown).map_or(own, |s| &s.scene)
    }

    /// The window's scene picture, while the renderer's own is the world's.
    pub(in crate::renderer) fn window_scene(&mut self) -> Option<&mut SceneTarget> {
        self.other.as_mut().filter(|_| !self.shown).map(|s| &mut s.scene)
    }
}

/// What the blend and the stretch read and write.
struct Pictures<'a> {
    scene: &'a wgpu::TextureView,
    motion: &'a wgpu::TextureView,
    depth: &'a wgpu::TextureView,
    far: Option<&'a wgpu::TextureView>,
    history: [&'a wgpu::TextureView; 2],
    sampler: &'a wgpu::Sampler,
    params: &'a wgpu::Buffer,
    /// The window's: its motion, its near shade words, its distances, its scene and its depth (the motion and the
    /// depth are the last frame's until the stretch writes this one's).
    out: [&'a wgpu::TextureView; 5],
}

impl Steps {
    fn new(device: &wgpu::Device) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Upscale Shader"),
            source: wgpu::ShaderSource::Wgsl(
                [super::shader_source().as_str(), include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/upscale.wgsl"))].concat().into(),
            ),
        });
        let blend = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("Upscale Pipeline"),
            layout: None,
            module: &module,
            entry_point: Some("cs_upscale"),
            compilation_options: Default::default(),
            cache: None,
        });
        let target = |format, write_mask| Some(wgpu::ColorTargetState { format, blend: None, write_mask });
        let all = wgpu::ColorWrites::ALL;
        let stretch = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Upscale Stretch Pipeline"),
            layout: None,
            vertex: wgpu::VertexState { module: &module, entry_point: Some("vs_full"), buffers: &[], compilation_options: Default::default() },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_stretch"),
                targets: &[
                    target(MOTION_FORMAT, all),
                    target(crate::renderer::near_shade::SHARE_FORMAT, all),
                    target(FAR_FORMAT, all),
                    target(crate::renderer::scene_target::SCENE_FORMAT, wgpu::ColorWrites::ALPHA),
                ],
                compilation_options: Default::default(),
            }),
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
        let up = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Upscale Params"),
            size: std::mem::size_of::<Up>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self { blend, stretch, up, no_far: picture(device, "Upscale No Distances", (1, 1), FAR_FORMAT).1 }
    }

    /// Blend the world's frame into the window's history, and stretch what goes beside it.
    fn encode(&self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder, p: &Pictures, window: (u32, u32), timers: (Option<wgpu::ComputePassTimestampWrites>, Option<wgpu::RenderPassTimestampWrites>)) {
        let (blend, stretch) = (&self.blend, &self.stretch);
        let blended = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Upscale BG"),
            layout: &blend.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(p.scene) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(p.motion) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(p.depth) },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(p.history[0]) },
                wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::TextureView(p.history[1]) },
                wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::Sampler(p.sampler) },
                wgpu::BindGroupEntry { binding: 6, resource: p.params.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 8, resource: self.up.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 10, resource: wgpu::BindingResource::TextureView(p.out[4]) },
                wgpu::BindGroupEntry { binding: 11, resource: wgpu::BindingResource::TextureView(p.out[0]) },
            ],
        });
        let stretched = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Upscale Stretch BG"),
            layout: &stretch.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(p.scene) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(p.motion) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(p.depth) },
                wgpu::BindGroupEntry { binding: 6, resource: p.params.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 8, resource: self.up.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 9, resource: wgpu::BindingResource::TextureView(p.far.unwrap_or(&self.no_far)) },
            ],
        });
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("Upscale Pass"), timestamp_writes: timers.0 });
            pass.set_pipeline(blend);
            pass.set_bind_group(0, &blended, &[]);
            pass.dispatch_workgroups(window.0.div_ceil(8), window.1.div_ceil(8), 1);
        }
        let ops = wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store };
        let to = |view| Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops });
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Upscale Stretch Pass"),
            timestamp_writes: timers.1,
            color_attachments: &[to(p.out[0]), to(p.out[1]), to(p.out[2]), to(p.out[3])],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: p.out[4],
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Store }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        pass.set_pipeline(stretch);
        pass.set_bind_group(0, &stretched, &[]);
        pass.draw(0..3, 0..1);
    }
}

fn picture(device: &wgpu::Device, label: &str, size: (u32, u32), format: wgpu::TextureFormat) -> (wgpu::Texture, wgpu::TextureView) {
    let t = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let v = t.create_view(&Default::default());
    (t, v)
}

impl Up {
    /// For a world of `world` pixels in a window of `window`, drawn `jitter` pixels to one side.
    fn new(world: (u32, u32), window: (u32, u32), jitter: glam::Vec2) -> Self {
        let (w, h) = (world.0 as f32, world.1 as f32);
        Self { world: [w, h, 1.0 / w, 1.0 / h], shift: [jitter.x, jitter.y, window.0 as f32 / w, window.1 as f32 / h] }
    }
}

impl Renderer {
    /// The size the world is drawn at this frame: the window's, unless Settings asks for less.
    pub fn world_size(&self) -> (u32, u32) {
        self.taa.scale.world.unwrap_or_else(|| self.surface_size())
    }

    /// The places the frame is drawn to one side in, before they come round again.
    pub(super) fn world_phases(&self) -> u32 {
        let (world, window) = (self.world_size(), self.surface_size());
        if world == window { super::JITTER_PHASES } else { phases(world.1 as f32 / window.1.max(1) as f32) }
    }

    /// Change the renderer's own pictures for `side`'s; what they were comes back.
    fn change_side(&mut self, side: Side) -> Side {
        Side {
            scene: std::mem::replace(&mut self.scene, side.scene),
            depth: (std::mem::replace(&mut self.depth_texture, side.depth.0), std::mem::replace(&mut self.depth_view, side.depth.1)),
            beside: std::mem::replace(&mut self.beside, side.beside),
        }
    }

    /// Before the frame's first pass, and after the anti-aliasing's setting: the pictures the world is drawn into.
    pub fn start_world_size(&mut self) {
        // Last frame ended with the window's set in the renderer: put the world's back.
        if std::mem::take(&mut self.taa.scale.shown) {
            if let Some(world) = self.taa.scale.other.take() {
                self.taa.scale.other = Some(self.change_side(world));
            }
        }
        let window = self.surface_size();
        let want = size_at(window, if self.taa_on() { self.taa.scale.share() } else { 1.0 });
        self.taa.scale.world = Some(want);
        if want == window {
            // One set: the window's.
            if let Some(side) = self.taa.scale.other.take() {
                self.change_side(side);
                self.taa.scale.far = None;
            }
        } else if self.taa.scale.other.is_none() || self.scene.size() != want {
            let world = Side {
                scene: SceneTarget::new(&self.device, &self.present, want.0, want.1),
                depth: Self::create_depth_texture(&self.device, want.0, want.1),
                beside: SceneBuffers::new(&self.device, want.0, want.1),
            };
            let was = self.change_side(world);
            if self.taa.scale.other.is_none() {
                self.taa.scale.other = Some(was);
                self.taa.scale.far = Some(picture(&self.device, "Window Distances", window, FAR_FORMAT));
            }
            self.taa.scale.steps.get_or_insert_with(|| Steps::new(&self.device));
        }
    }

    /// The window changed size (`resize`): back to one set, which it makes afresh.
    pub(in crate::renderer) fn end_world_size(&mut self) {
        let shown = std::mem::take(&mut self.taa.scale.shown);
        if let Some(side) = self.taa.scale.other.take() {
            if !shown {
                self.change_side(side);
            }
        }
        (self.taa.scale.far, self.taa.scale.world) = (None, None);
    }

    /// Whether this frame's world is drawn smaller than the window, and not built up yet.
    pub(super) fn world_is_smaller(&self) -> bool {
        self.taa.scale.other.is_some() && !self.taa.scale.shown
    }

    /// `taa_resolve` for a smaller world: the blend into the window's history, what goes beside it stretched, the
    /// sharpen into the window's scene, and the two sets change places.
    pub(super) fn upscale(&mut self, f: &FrameNow) {
        let _cost = humanity_core::frame_costs::stage("cpu.taa");
        let window = self.surface_size();
        let world = self.scene.size();
        let t = &self.taa;
        let (Some(history), Some((sharpen, _)), Some(params), Some(sampler), Some(steps), Some(to), Some(far)) =
            (t.history.as_ref(), t.sharpen_pso.as_ref(), t.params.as_ref(), t.sampler.as_ref(), t.scale.steps.as_ref(), t.scale.other.as_ref(), t.scale.far.as_ref())
        else {
            return;
        };
        let (read, write) = (t.cur.get(), 1 - t.cur.get());
        let (w, h) = (window.0 as f32, window.1 as f32);
        let p = TaaParams {
            size: [w, h, 1.0 / w, 1.0 / h],
            ctl: [if f.reset { 1.0 } else { 0.0 }, t.sharpen.clamp(0.0, 1.0), super::dev_view() as f32, FLOOR],
            sky_reproj: (f.prev_cel * f.cur_cel.inverse()).to_cols_array_2d(),
            light: [f.exposure / t.history_exposure.replace(f.exposure), 0.0, 0.0, 0.0],
        };
        self.queue.write_buffer(params, 0, bytemuck::bytes_of(&p));
        let jitter = glam::Vec2::new(f.jitter_ndc[0] * world.0 as f32, -f.jitter_ndc[1] * world.1 as f32) * 0.5;
        self.queue.write_buffer(&steps.up, 0, bytemuck::bytes_of(&Up::new(world, window, jitter)));
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("Upscale Encoder") });
        let pictures = Pictures {
            scene: self.scene.view(),
            motion: &self.beside.motion_view,
            depth: &self.depth_view,
            far: self.view_distance.view(),
            history: [&history[read].1, &history[write].1],
            sampler,
            params,
            out: [&to.beside.motion_view, &to.beside.near_view, &far.1, to.scene.view(), &to.depth.1],
        };
        steps.encode(&self.device, &mut encoder, &pictures, window, (self.compute_pass_timer("gpu.taa"), self.pass_timer("gpu.taa")));
        let sharp = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Upscale Sharpen BG"),
            layout: &sharpen.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&to.beside.motion_view) },
                wgpu::BindGroupEntry { binding: 6, resource: params.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 7, resource: wgpu::BindingResource::TextureView(&history[write].1) },
            ],
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Upscale Sharpen Pass"),
                timestamp_writes: self.pass_timer("gpu.taa"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: to.scene.view(),
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                })],
                ..Default::default()
            });
            pass.set_pipeline(sharpen);
            pass.set_bind_group(0, &sharp, &[]);
            pass.draw(0..3, 0..1);
        }
        self.queue.submit([encoder.finish()]);
        t.cur.set(write);
        t.settled.set(t.settled.get().saturating_add(1));
        if let Some(to) = self.taa.scale.other.take() {
            self.taa.scale.other = Some(self.change_side(to));
            self.taa.scale.shown = true;
        }
    }
}

#[cfg(all(test, feature = "native"))]
#[path = "render_scale_tests.rs"]
mod tests;
