//! WHAT A CAMERA BLURS (2026-12-23, docs/design/camera-blur.md): what is out of focus, and what moved while the
//! shutter was open. Both are off until a person turns them on (the operator, 2026-11-12 and 2026-12-22): an eye
//! refocuses wherever it looks and does not smear a turning view, so in play they are a camera's look.
//!
//! The lens is a real one: a focal length that follows from the field of view on a full-frame picture, an f-number
//! and a distance in focus give each distance its circle of confusion. The motion is what every surface wrote for
//! the anti-aliasing (renderer/taa.rs; asked for here whichever kind is on), over a shutter time. Both read the joined
//! distances (renderer/view_distance.rs). The steps and their sources: assets/shaders/camera_blur.wgsl.
//!
//! It runs over the finished picture's light, after the particles and before the glow and the tone curve, for the
//! window only. Its pictures are made while it is on and dropped when it is not. One number is kept from frame to
//! frame, the distance in focus: the state of a lens that turns, as the eyes' brightness is.

use std::cell::Cell;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;

use glam::{Mat4, Vec4};
use humanity_core::embedded_data::load_data_or_embedded;
use serde::Deserialize;

use super::camera::Camera;
use super::Renderer;

/// Its file under the data folder.
pub const FILE: &str = "lighting/camera_blur.ron";
/// When things out of focus are blurred (Settings), by id.
pub const FOCUS_CHOICES: &[&str] = &["off", "photo", "always"];
/// What motion is blurred (Settings), by id.
pub const MOTION_CHOICES: &[&str] = &["off", "things", "all"];
/// Both are off until a person turns them on.
pub const DEFAULT_CHOICE: &str = "off";
pub const DEFAULT_STRENGTH: f32 = 1.0;
pub const MAX_STRENGTH: f32 = 2.0;
/// The f-numbers a photograph may be taken at.
pub const F_NUMBERS: std::ops::RangeInclusive<f32> = 1.2..=22.0;
const WGSL: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/camera_blur.wgsl"));
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
/// A tile of the picture, pixels (`TILE` in the shader, in half-size texels).
const TILE_PX: u32 = 64;

/// data/lighting/camera_blur.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Look {
    pub f_number: f32,
    pub sensor_mm: f32,
    pub widest: f32,
    pub rings: u32,
    pub focus_s: f32,
    pub shutter_s: f32,
    pub longest: f32,
}

impl Look {
    pub(crate) fn parse(text: &str) -> Result<Self, String> {
        let l: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        if !F_NUMBERS.contains(&l.f_number) {
            return Err(format!("f_number: from {} to {}", F_NUMBERS.start(), F_NUMBERS.end()));
        }
        if !(4.0..=100.0).contains(&l.sensor_mm) {
            return Err("sensor_mm: from 4 to 100".into());
        }
        if !(1..=6).contains(&l.rings) {
            return Err("rings: from 1 to 6".into());
        }
        // Past a tile either side the blur would reach over tiles nobody looked at.
        if ![l.widest, l.longest].iter().all(|w| (0.0..=0.04).contains(w)) {
            return Err("widest and longest: from 0 to 0.04 of the picture's height".into());
        }
        if ![l.focus_s, l.shutter_s].iter().all(|s| (0.0..=1.0).contains(s)) {
            return Err("focus_s and shutter_s: from 0 to 1 second".into());
        }
        Ok(l)
    }

    fn read() -> Self {
        load_data_or_embedded(&humanity_core::storage::data_dir(), FILE, |b| Self::parse(std::str::from_utf8(b).map_err(|e| e.to_string())?))
            .expect("the built-in lighting/camera_blur.ron reads (a test reads it)")
    }

    /// The focal length that gives a picture `sensor_mm` high a view `fov` radians high, millimetres.
    pub fn focal_mm(&self, fov: f32) -> f32 {
        0.5 * self.sensor_mm / (0.5 * fov).tan().max(1.0e-3)
    }

    /// The field of view, radians high, of a lens `focal_mm` long.
    pub fn fov(&self, focal_mm: f32) -> f32 {
        2.0 * (0.5 * self.sensor_mm / focal_mm.max(1.0)).atan()
    }

    /// The shader's `lens` for a view `fov` high at `f_number`, in a picture `height` pixels high: the width of a
    /// circle of confusion at endless distance is the opening times the focal length over (focus - focal length).
    fn lens(&self, fov: f32, f_number: f32, height: f32) -> [f32; 4] {
        let focal = self.focal_mm(fov) * 0.001;
        let opening = focal / f_number.max(0.5);
        [opening * focal / (self.sensor_mm * 0.001) * height, focal, (self.widest * height).min(TILE_PX as f32), self.rings as f32]
    }

    /// The width of the circle of confusion, pixels, of a thing `far` metres off with the focus at `focus`: the
    /// shader's `circle` twice over, unlimited.
    #[cfg(all(test, feature = "native"))]
    fn circle_px(&self, fov: f32, f_number: f32, height: f32, focus: f32, far: f32) -> f32 {
        let l = self.lens(fov, f_number, height);
        l[0] / (focus - l[1]) * (1.0 - focus / far)
    }
}

/// The lens a photograph is taken with (engine/photo_mode.rs), while photo mode is open.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PhotoLens {
    pub f_number: f32,
    /// Metres; 0: what is at `at`.
    pub focus_m: f32,
    /// The place in the picture that is in focus, 0..1 from its top left.
    pub at: [f32; 2],
}

/// What this frame blurs.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Wanted {
    /// The f-number, the distance and the place in focus.
    focus: Option<(f32, f32, [f32; 2])>,
    /// Everything (true) or only what moves in the world, and how strongly.
    motion: Option<(bool, f32)>,
}

/// The uniform (`Blur` in the shader).
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Block {
    size: [f32; 4],
    motion: [f32; 4],
    lens: [f32; 4],
    focus: [f32; 4],
    then_home: [[f32; 4]; 4],
    then_planet: [[f32; 4]; 4],
}

/// Where a still place was on last frame's screen, for the shader's (x ahead, y ahead, ahead, 1): `then` is last
/// frame's view-projection in this frame's render space, `view` and `proj` this frame's.
fn still(then: Mat4, view: Mat4, proj: Mat4) -> Mat4 {
    let wide = Vec4::new(1.0 / proj.x_axis.x, 0.0, 0.0, 0.0);
    let high = Vec4::new(0.0, 1.0 / proj.y_axis.y, 0.0, 0.0);
    then * view.inverse() * Mat4::from_cols(wide, high, Vec4::NEG_Z, Vec4::W)
}

struct Steps {
    half: wgpu::ComputePipeline,
    focus: wgpu::ComputePipeline,
    tiles: wgpu::ComputePipeline,
    around: wgpu::ComputePipeline,
    circles: wgpu::ComputePipeline,
    near_tiles: wgpu::ComputePipeline,
    gather: wgpu::ComputePipeline,
    over_motion: wgpu::RenderPipeline,
    over_focus: wgpu::RenderPipeline,
    block: wgpu::Buffer,
    /// The distance in focus (`lens_now`).
    lens: wgpu::Buffer,
    sampler: wgpu::Sampler,
    /// One reading of `lens` at a time, for the photo page's number.
    reading: (wgpu::Buffer, Arc<AtomicU8>),
}

struct Pictures {
    size: (u32, u32),
    half: wgpu::TextureView,
    tiles: [wgpu::TextureView; 2],
    /// Focus: the circles, and what the gather makes of them.
    circles: Option<[wgpu::TextureView; 2]>,
    /// Motion: the picture as it was.
    sharp: Option<(wgpu::Texture, wgpu::TextureView)>,
    bytes: u64,
}

const FREE: u8 = 0;
const SENT: u8 = 1;
const READY: u8 = 2;

/// The renderer's own.
pub struct CameraBlur {
    look: Look,
    /// Settings: when what is out of focus is blurred (`FOCUS_CHOICES`), what motion is (`MOTION_CHOICES`), and how
    /// strongly.
    pub focus: String,
    pub motion: String,
    pub strength: f32,
    /// The showcase pins `depth_of_field` and `motion_blur`: a choice whatever Settings says.
    pub focus_pin: Option<String>,
    pub motion_pin: Option<String>,
    /// The photograph's lens while photo mode is open.
    pub photo: Option<PhotoLens>,
    /// Seconds since the last frame.
    pub dt: f32,
    /// The distance in focus, metres, as last read back.
    in_focus: Cell<Option<f32>>,
    steps: Option<Steps>,
    pictures: Option<Pictures>,
}

impl Default for CameraBlur {
    fn default() -> Self {
        Self {
            look: Look::read(),
            focus: DEFAULT_CHOICE.to_string(),
            motion: DEFAULT_CHOICE.to_string(),
            strength: DEFAULT_STRENGTH,
            focus_pin: None,
            motion_pin: None,
            photo: None,
            dt: 1.0 / 60.0,
            in_focus: Cell::new(None),
            steps: None,
            pictures: None,
        }
    }
}

impl CameraBlur {
    /// The numbers of data/lighting/camera_blur.ron.
    pub fn look(&self) -> &Look {
        &self.look
    }

    /// The distance in focus, metres; None until something was.
    pub fn in_focus_m(&self) -> Option<f32> {
        self.in_focus.get()
    }

    /// data/lighting/camera_blur.ron was saved.
    pub fn reread(&mut self) {
        self.look = Look::read();
    }

    fn asks(&self) -> Wanted {
        let focus = match (self.focus_pin.as_deref().unwrap_or(&self.focus), self.photo) {
            ("photo" | "always", Some(p)) => Some((p.f_number, p.focus_m, p.at)),
            ("always", None) => Some((self.look.f_number, 0.0, [0.5, 0.5])),
            _ => None,
        };
        let motion = match self.motion_pin.as_deref().unwrap_or(&self.motion) {
            "things" => Some(false),
            "all" => Some(true),
            _ => None,
        };
        let strength = if self.strength.is_finite() { self.strength.clamp(0.0, MAX_STRENGTH) } else { DEFAULT_STRENGTH };
        Wanted { focus, motion: motion.filter(|_| strength > 0.0 && self.look.shutter_s > 0.0).map(|all| (all, strength)) }
    }

    /// Whether anything is blurred: the distances are joined for it (renderer/view_distance.rs).
    pub fn wanted(&self) -> bool {
        self.asks() != Wanted::default()
    }

    /// Whether the surfaces must write how they moved (renderer/taa.rs).
    pub fn wants_motion(&self) -> bool {
        self.asks().motion.is_some()
    }

    /// The video memory it holds now.
    pub fn vram_bytes(&self) -> u64 {
        self.pictures.as_ref().map_or(0, |p| p.bytes)
    }

    fn read_back(&self) {
        let Some((read, state)) = self.steps.as_ref().map(|s| (&s.reading.0, &s.reading.1)) else { return };
        if state.load(Ordering::Acquire) != READY {
            return;
        }
        if let Ok(v) = read.slice(..).get_mapped_range() {
            let one_over = f32::from_le_bytes([v[0], v[1], v[2], v[3]]);
            self.in_focus.set((one_over > 0.0).then(|| 1.0 / one_over));
        }
        read.unmap();
        state.store(FREE, Ordering::Release);
    }
}

fn build(device: &wgpu::Device, scene: wgpu::TextureFormat) -> Steps {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("camera_blur"), source: wgpu::ShaderSource::Wgsl(WGSL.into()) });
    let compute = |entry: &str| {
        device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("camera_blur"),
            layout: None,
            module: &module,
            entry_point: Some(entry),
            compilation_options: Default::default(),
            cache: None,
        })
    };
    let over = |entry: &str, blend: Option<wgpu::BlendState>| {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("camera_blur"),
            layout: None,
            vertex: wgpu::VertexState { module: &module, entry_point: Some("vs_whole"), buffers: &[], compilation_options: Default::default() },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some(entry),
                targets: &[Some(wgpu::ColorTargetState { format: scene, blend, write_mask: wgpu::ColorWrites::COLOR })],
                compilation_options: Default::default(),
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        })
    };
    let buffer = |label, size, usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size, usage, mapped_at_creation: false });
    use wgpu::BufferUsages as U;
    Steps {
        half: compute("cs_half"),
        focus: compute("cs_focus"),
        tiles: compute("cs_tiles"),
        around: compute("cs_around"),
        circles: compute("cs_circles"),
        near_tiles: compute("cs_near_tiles"),
        gather: compute("cs_gather"),
        over_motion: over("fs_motion", None),
        over_focus: over("fs_focus", Some(wgpu::BlendState::ALPHA_BLENDING)),
        block: buffer("camera_blur_block", std::mem::size_of::<Block>() as u64, U::UNIFORM | U::COPY_DST),
        lens: buffer("camera_blur_lens", 16, U::STORAGE | U::UNIFORM | U::COPY_SRC),
        sampler: device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("camera_blur"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        }),
        reading: (buffer("camera_blur_reading", 16, U::COPY_DST | U::MAP_READ), Arc::new(AtomicU8::new(FREE))),
    }
}

fn make(device: &wgpu::Device, scene: wgpu::TextureFormat, (w, h): (u32, u32), wanted: &Wanted) -> Pictures {
    let mut bytes = 0;
    let mut picture = |size: (u32, u32), format: wgpu::TextureFormat, usage: wgpu::TextureUsages| {
        let t = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("camera_blur"),
            size: wgpu::Extent3d { width: size.0.max(1), height: size.1.max(1), depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: usage | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        bytes += crate::renderer::gpu_costs::texture_bytes(&t);
        let v = t.create_view(&Default::default());
        (t, v)
    };
    let (half, tiles) = ((w.div_ceil(2), h.div_ceil(2)), (w.div_ceil(TILE_PX), h.div_ceil(TILE_PX)));
    let worked = wgpu::TextureUsages::STORAGE_BINDING;
    let (half_view, tile_views) = (picture(half, FORMAT, worked).1, [picture(tiles, FORMAT, worked).1, picture(tiles, FORMAT, worked).1]);
    let circles = wanted.focus.map(|_| [picture(half, FORMAT, worked).1, picture(half, FORMAT, worked).1]);
    let sharp = wanted.motion.map(|_| picture((w, h), scene, wgpu::TextureUsages::COPY_DST));
    Pictures { size: (w, h), half: half_view, tiles: tile_views, circles, sharp, bytes }
}

/// What the blur reads, and the light it is laid over.
struct From<'a> {
    scene: &'a wgpu::Texture,
    scene_view: &'a wgpu::TextureView,
    motion: &'a wgpu::TextureView,
    far: &'a wgpu::TextureView,
}

/// The stopwatches of the working passes and of the ones that lay the result over the picture.
#[derive(Default)]
struct Timers<'a> {
    focus: (Option<wgpu::ComputePassTimestampWrites<'a>>, Option<wgpu::RenderPassTimestampWrites<'a>>),
    motion: (Option<wgpu::ComputePassTimestampWrites<'a>>, Option<wgpu::RenderPassTimestampWrites<'a>>),
}

impl Steps {
    /// Record what `p` has pictures for: the focus first (the lens), then the motion (the shutter).
    fn encode(&self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder, p: &Pictures, from: &From<'_>, timers: Timers<'_>) {
        use wgpu::BindingResource as R;
        let (s, (w, h)) = (self, p.size);
        let (block, lens, smooth) = (s.block.as_entire_binding(), s.lens.as_entire_binding(), R::Sampler(&s.sampler));
        let half = (w.div_ceil(2).div_ceil(8), h.div_ceil(2).div_ceil(8));
        let tiles = (w.div_ceil(TILE_PX).div_ceil(8), h.div_ceil(TILE_PX).div_ceil(8));
        if let Some([circles, blurred]) = &p.circles {
            let focus = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("camera_blur_focus"),
                layout: &s.focus.get_bind_group_layout(0),
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: block.clone() },
                    wgpu::BindGroupEntry { binding: 3, resource: R::TextureView(from.far) },
                    wgpu::BindGroupEntry { binding: 9, resource: lens.clone() },
                ],
            });
            let round = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("camera_blur_circles"),
                layout: &s.circles.get_bind_group_layout(0),
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: block.clone() },
                    wgpu::BindGroupEntry { binding: 1, resource: R::TextureView(from.scene_view) },
                    wgpu::BindGroupEntry { binding: 3, resource: R::TextureView(from.far) },
                    wgpu::BindGroupEntry { binding: 8, resource: R::TextureView(circles) },
                    wgpu::BindGroupEntry { binding: 10, resource: lens.clone() },
                ],
            });
            let near = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("camera_blur_near_tiles"),
                layout: &s.near_tiles.get_bind_group_layout(0),
                entries: &[
                    wgpu::BindGroupEntry { binding: 7, resource: R::TextureView(circles) },
                    wgpu::BindGroupEntry { binding: 8, resource: R::TextureView(&p.tiles[0]) },
                ],
            });
            let around = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("camera_blur_around"),
                layout: &s.around.get_bind_group_layout(0),
                entries: &[
                    wgpu::BindGroupEntry { binding: 6, resource: R::TextureView(&p.tiles[0]) },
                    wgpu::BindGroupEntry { binding: 8, resource: R::TextureView(&p.tiles[1]) },
                ],
            });
            let gather = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("camera_blur_gather"),
                layout: &s.gather.get_bind_group_layout(0),
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: block.clone() },
                    wgpu::BindGroupEntry { binding: 4, resource: smooth.clone() },
                    wgpu::BindGroupEntry { binding: 6, resource: R::TextureView(&p.tiles[1]) },
                    wgpu::BindGroupEntry { binding: 7, resource: R::TextureView(circles) },
                    wgpu::BindGroupEntry { binding: 8, resource: R::TextureView(blurred) },
                ],
            });
            let over = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("camera_blur_over"),
                layout: &s.over_focus.get_bind_group_layout(0),
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: block.clone() },
                    wgpu::BindGroupEntry { binding: 3, resource: R::TextureView(from.far) },
                    wgpu::BindGroupEntry { binding: 4, resource: smooth.clone() },
                    wgpu::BindGroupEntry { binding: 7, resource: R::TextureView(blurred) },
                    wgpu::BindGroupEntry { binding: 10, resource: lens.clone() },
                ],
            });
            {
                let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("depth_of_field"), timestamp_writes: timers.focus.0 });
                for (step, group, (x, y)) in [
                    (&s.focus, &focus, (1, 1)),
                    (&s.circles, &round, half),
                    (&s.near_tiles, &near, tiles),
                    (&s.around, &around, tiles),
                    (&s.gather, &gather, half),
                ] {
                    pass.set_pipeline(step);
                    pass.set_bind_group(0, group, &[]);
                    pass.dispatch_workgroups(x, y, 1);
                }
            }
            lay_over(encoder, from.scene_view, &s.over_focus, &over, timers.focus.1);
            if s.reading.1.load(Ordering::Acquire) == FREE {
                encoder.copy_buffer_to_buffer(&s.lens, 0, &s.reading.0, 0, 16);
            }
        }
        if let Some((sharp, sharp_view)) = &p.sharp {
            let moved = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("camera_blur_half"),
                layout: &s.half.get_bind_group_layout(0),
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: block.clone() },
                    wgpu::BindGroupEntry { binding: 2, resource: R::TextureView(from.motion) },
                    wgpu::BindGroupEntry { binding: 3, resource: R::TextureView(from.far) },
                    wgpu::BindGroupEntry { binding: 8, resource: R::TextureView(&p.half) },
                ],
            });
            let longest = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("camera_blur_tiles"),
                layout: &s.tiles.get_bind_group_layout(0),
                entries: &[
                    wgpu::BindGroupEntry { binding: 5, resource: R::TextureView(&p.half) },
                    wgpu::BindGroupEntry { binding: 8, resource: R::TextureView(&p.tiles[0]) },
                ],
            });
            let around = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("camera_blur_around"),
                layout: &s.around.get_bind_group_layout(0),
                entries: &[
                    wgpu::BindGroupEntry { binding: 6, resource: R::TextureView(&p.tiles[0]) },
                    wgpu::BindGroupEntry { binding: 8, resource: R::TextureView(&p.tiles[1]) },
                ],
            });
            let over = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("camera_blur_over"),
                layout: &s.over_motion.get_bind_group_layout(0),
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: block },
                    wgpu::BindGroupEntry { binding: 1, resource: R::TextureView(sharp_view) },
                    wgpu::BindGroupEntry { binding: 4, resource: smooth },
                    wgpu::BindGroupEntry { binding: 5, resource: R::TextureView(&p.half) },
                    wgpu::BindGroupEntry { binding: 6, resource: R::TextureView(&p.tiles[1]) },
                ],
            });
            encoder.copy_texture_to_texture(from.scene.as_image_copy(), sharp.as_image_copy(), sharp.size());
            {
                let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("motion_blur"), timestamp_writes: timers.motion.0 });
                for (step, group, (x, y)) in [(&s.half, &moved, half), (&s.tiles, &longest, tiles), (&s.around, &around, tiles)] {
                    pass.set_pipeline(step);
                    pass.set_bind_group(0, group, &[]);
                    pass.dispatch_workgroups(x, y, 1);
                }
            }
            lay_over(encoder, from.scene_view, &s.over_motion, &over, timers.motion.1);
        }
    }
}

/// One picture over the scene's light.
fn lay_over(encoder: &mut wgpu::CommandEncoder, scene: &wgpu::TextureView, step: &wgpu::RenderPipeline, group: &wgpu::BindGroup, timer: Option<wgpu::RenderPassTimestampWrites<'_>>) {
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("camera_blur"),
        timestamp_writes: timer,
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: scene,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
        })],
        ..Default::default()
    });
    pass.set_pipeline(step);
    pass.set_bind_group(0, group, &[]);
    pass.draw(0..3, 0..1);
}

impl Renderer {
    /// Blur the window's finished light. Call after everything drawn into the scene and before the present.
    pub fn render_camera_blur(&mut self, camera: &Camera) {
        let wanted = self.camera_blur.asks();
        self.camera_blur.read_back();
        if wanted == Wanted::default() {
            self.camera_blur.pictures = None;
            humanity_core::frame_costs::set_vram("vram.camera_blur", 0);
            return;
        }
        let _cost = humanity_core::frame_costs::stage("cpu.camera_blur");
        let (device, size, format) = (self.device.clone(), self.scene.size(), self.scene_format());
        if self.camera_blur.steps.is_none() {
            self.camera_blur.steps = Some(build(&device, format));
        }
        let fits = |p: &Pictures| p.size == size && p.circles.is_some() == wanted.focus.is_some() && p.sharp.is_some() == wanted.motion.is_some();
        if !self.camera_blur.pictures.as_ref().is_some_and(fits) {
            self.camera_blur.pictures = Some(make(&device, format, size, &wanted));
        }
        humanity_core::frame_costs::set_vram("vram.camera_blur", self.camera_blur.vram_bytes());
        let b = &self.camera_blur;
        let (Some(s), Some(p), Some(far)) = (&b.steps, &b.pictures, self.taa.scale.far_view().or(self.view_distance.view())) else { return };
        let (w, h) = (size.0 as f32, size.1 as f32);
        let proj = camera.projection_matrix();
        let fov = 2.0 * (1.0 / proj.y_axis.y.max(1.0e-3)).atan();
        let (n, metres, at) = wanted.focus.unwrap_or((b.look.f_number, 0.0, [0.5; 2]));
        let (all, strength) = wanted.motion.unwrap_or((false, 0.0));
        // A frame longer than a quarter of a second is a stall, not a shutter's.
        let open = 0.5 * strength * b.look.shutter_s / b.dt.clamp(1.0e-3, 0.25);
        let now = self.taa.now.get();
        self.queue.write_buffer(
            &s.block,
            0,
            bytemuck::bytes_of(&Block {
                size: [w, h, 1.0 / w, 1.0 / h],
                motion: [w * open, h * open, (b.look.longest * h).min(TILE_PX as f32), if all { 2.0 } else { 1.0 }],
                lens: b.look.lens(fov, n, h),
                focus: [at[0], at[1], metres, if b.look.focus_s > 0.0 { 1.0 - (-b.dt / b.look.focus_s).exp() } else { 1.0 }],
                then_home: still(now.prev_scene, camera.view_matrix(), proj).to_cols_array_2d(),
                then_planet: still(now.prev_cel, camera.view_matrix(), proj).to_cols_array_2d(),
            }),
        );
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("camera_blur") });
        let from = From { scene: &self.scene.texture, scene_view: self.scene.view(), motion: &self.beside.motion_view, far };
        let timers = Timers {
            focus: (self.compute_pass_timer("gpu.depth_of_field"), self.pass_timer("gpu.depth_of_field")),
            motion: (self.compute_pass_timer("gpu.motion_blur"), self.pass_timer("gpu.motion_blur")),
        };
        s.encode(&device, &mut encoder, p, &from, timers);
        let (read, state) = &s.reading;
        if p.circles.is_some() && state.compare_exchange(FREE, SENT, Ordering::AcqRel, Ordering::Acquire).is_ok() {
            let state = state.clone();
            // Read once the pass was sent, whenever that is (renderer/hand_in.rs).
            encoder.map_buffer_on_submit(read, wgpu::MapMode::Read, .., move |r| state.store(if r.is_ok() { READY } else { FREE }, Ordering::Release));
        }
        self.queue.hand_in(encoder);
    }
}

#[cfg(all(test, feature = "native"))]
#[path = "camera_blur_tests.rs"]
mod tests;
