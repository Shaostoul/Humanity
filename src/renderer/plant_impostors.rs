//! THE PLANT IMPOSTORS (docs/design/plant-impostors.md, rung 1, 2026-12-21): a garden's lone plants
//! past the far mesh level, out to 600 m, as pictures lit live.
//!
//! WHY. The gardens' meshes stop at 72 m (`engine/plot_gardens.rs`, `humanity_ship::gardens::FAR_M`), so from any home on the
//! steel ship ten of the eleven other gardens stood bare, ground and nothing on it. The fidelity
//! review of 2026-12-20 chose the impostor, the picture of the real plant taken from many directions
//! ahead of time, as what a 2030 renderer without virtualized geometry draws there.
//!
//! WHAT IT IS.
//! - **A picture a plant and growth**: the plant built from its recipe (or its stage model), seen
//!   from the 64 directions of a hemi-octahedral grid over the upper half of the sphere
//!   (`FRAMES` x `FRAMES`), each into a 64 px frame of a 512 px square: its colour with coverage
//!   (`colour`, sRGB) and its normal in the plant's own frame with its depth from the frame's centre
//!   plane (`normal_depth`). Each picture is one layer of the two arrays, so every impostor of the
//!   frame is ONE instanced draw. The mips are made on the CPU, view by view, so a coarse level never
//!   mixes two views and the coverage of each level is level 0's (`billboard_bake::build_mip_chain`):
//!   without that a far plant thins as it shrinks.
//! - **The draw** (`assets/shaders/plant_impostor.wgsl`): one quad a plant facing the eye, the three
//!   views nearest the eye's direction blended, lit live as the megashader lights a plant, its own
//!   depth written, dissolving in and out through the mesh levels' threshold (the instance's fade).
//! - **Its own pipeline and bind group** (the orchestrator, 2026-12-20): the megashader binds 15 of
//!   its 16 sampled textures and the ship generator's rung 3b takes the last. The layout is
//!   `[the camera's group 0, the pictures' group 1]`; it draws into the scene targets after the scene
//!   pass, in a pass of its own so its cost has its own line (`gpu.impostors`, `cpu.impostors`).
//!
//! THE BAKE runs on the frame, one picture at a time (the engine asks, `plot_gardens::prepare_pictures`): about
//! 64 small draws and a readback mapped without waiting, its mips made on the frame it lands
//! (`finish_impostor_bake`), so no picture stalls the frame on the GPU. The pictures are memory reused across frames, so they carry the
//! version of what they were baked from (`want`), and with the Dev page's "turn off all reuse"
//! switch off they are baked again, one a frame, all the time (`next_to_bake`, CLAUDE.md's reuse rule).

use glam::{Mat4, Vec2, Vec3};
use humanity_core::vertex::Vertex;
use std::cell::RefCell;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;
use wgpu::util::DeviceExt;

use super::rows::Rows;
use super::Renderer;

/// Views a side of a picture's grid: 8 x 8 = 64 directions over the upper half of the sphere. The
/// shader's `FRAMES` (kept equal by `the_shader_grid_is_the_rusts`).
pub const FRAMES: u32 = 8;
/// Texels a side of one view (docs/design/plant-impostors.md section 6: at the 72 m hand-off a
/// 2.5 m tree is 33 px tall, so 64 is twice what it needs).
pub const FRAME_PX: u32 = 64;
/// Texels a side of a picture.
pub const PICTURE_PX: u32 = FRAMES * FRAME_PX;
/// Mip levels a picture keeps: 512 down to 32, a view 64 down to 4 texels (`build_mip_chain`'s floor,
/// `billboard_bake::CLUSTER_MIP_MIN_PX`). At 600 m a tree is about 4 px tall.
pub const MIPS: u32 = 5;
/// The coverage cut the mips keep level 0's coverage against: the shader's hard cut without
/// temporal anti-aliasing.
const COVER_CUTOFF: f32 = 0.5;
const COLOUR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const NORMAL_DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
/// A view's bake uniform, padded to the dynamic-offset alignment.
const FRAME_STRIDE: u64 = 256;
const DRAW_WGSL: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/plant_impostor.wgsl"));
const BAKE_WGSL: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/plant_impostor_bake.wgsl"));

/// A direction in the upper half of the sphere (y up) to the square [-1, 1]^2: the octahedron's
/// upper half pressed flat and turned 45 degrees, straight up at the centre, the horizon at the edge.
/// The shader's twin.
pub fn hemi_oct_encode(d: Vec3) -> Vec2 {
    let s = d.x.abs() + d.y.abs() + d.z.abs();
    let p = Vec2::new(d.x, d.z) / s.max(1.0e-12);
    Vec2::new(p.x + p.y, p.x - p.y)
}

/// The square back to a direction (the shader's twin).
pub fn hemi_oct_decode(e: Vec2) -> Vec3 {
    let px = (e.x + e.y) * 0.5;
    let pz = (e.x - e.y) * 0.5;
    Vec3::new(px, 1.0 - px.abs() - pz.abs(), pz).normalize()
}

/// The direction view (i, j) of the grid is taken from, in the plant's frame.
pub fn frame_dir(i: u32, j: u32) -> Vec3 {
    let e = (Vec2::new(i as f32, j as f32) + Vec2::splat(0.5)) / FRAMES as f32 * 2.0 - Vec2::ONE;
    hemi_oct_decode(e)
}

/// A view's right and up in the plant's frame: its right is level, so no view rolls (the shader's
/// `frame_right`, its up `cross(d, right)`).
pub fn frame_basis(d: Vec3) -> (Vec3, Vec3) {
    let right = Vec3::new(d.z, 0.0, -d.x).normalize();
    (right, d.cross(right))
}

/// Where a part's colour comes from (the bake shader's `centre.w`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartColour {
    /// The picture this material draws: a stage model.
    Picture(usize),
    /// Packed in the UV channel (`plant_mesh`, type 20).
    Packed,
    /// The picture of a twig that this material draws, darker the deeper in the crown (type 21): the cards of one of the
    /// planet's own trees (`tree_garden`).
    Twig(usize),
}

/// One part of a plant to picture: its vertices in the plant's own metres (its foot at the origin,
/// y up), and where its colour comes from.
pub struct PicturePart<'a> {
    pub vertices: &'a [Vertex],
    pub indices: &'a [u32],
    pub colour: PartColour,
}

impl<'a> PicturePart<'a> {
    pub fn of(mesh: &'a humanity_terrain::plant_mesh::PlantMeshBuilder, colour: PartColour) -> Self {
        Self { vertices: &mesh.vertices, indices: &mesh.indices, colour }
    }
}

/// Where a picture stands on its plant: the centre of the views, in the plant's own metres, and the
/// radius each view frames about it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PictureFrame {
    pub centre: Vec3,
    pub radius: f32,
}

impl PictureFrame {
    /// The frame that holds every vertex of `parts`: the centre of their box, and the farthest vertex
    /// from it. None for parts with no vertices.
    pub fn of(parts: &[PicturePart<'_>]) -> Option<Self> {
        let mut lo = Vec3::splat(f32::MAX);
        let mut hi = Vec3::splat(f32::MIN);
        for v in parts.iter().flat_map(|p| p.vertices) {
            let p = Vec3::from(v.position);
            lo = lo.min(p);
            hi = hi.max(p);
        }
        if lo.x > hi.x {
            return None;
        }
        let centre = (lo + hi) * 0.5;
        let radius = parts.iter().flat_map(|p| p.vertices).map(|v| (Vec3::from(v.position) - centre).length()).fold(0.0_f32, f32::max);
        (radius > 1.0e-4).then_some(Self { centre, radius })
    }
}

/// One impostor to draw: the shader's `ImpostorIn`, 48 bytes.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct ImpostorInstance {
    /// xyz = the picture's centre (render frame, m), w = its radius (m).
    pub centre_radius: [f32; 4],
    /// xyz = the plant's up, w = its fade (`RenderObject::fade`).
    pub up_fade: [f32; 4],
    /// xyz = the plant's forward (its +z, at right angles to its up), w = the picture's layer.
    pub fwd_layer: [f32; 4],
}

impl ImpostorInstance {
    /// The instance attributes, one step a plant.
    fn layout() -> wgpu::VertexBufferLayout<'static> {
        const ATTRS: [wgpu::VertexAttribute; 3] = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4];
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<ImpostorInstance>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &ATTRS,
        }
    }
}

/// The two picture arrays and the bind group that reads them.
struct Pictures {
    colour: wgpu::Texture,
    normal_depth: wgpu::Texture,
    layers: u32,
    bind_group: wgpu::BindGroup,
}

/// A picture's bake in flight: drawn and copied, waiting for its two readbacks to map
/// (`PlantImpostors::finish`).
struct PendingBake {
    layer: usize,
    frame: PictureFrame,
    /// The version it was asked for under (`PlantImpostors::want`).
    version: u64,
    colour: wgpu::Buffer,
    normal_depth: wgpu::Buffer,
    /// `LANDED_*` bits, set by the readbacks' callbacks.
    landed: Arc<AtomicU8>,
}

const LANDED_COLOUR: u8 = 1;
const LANDED_NORMAL_DEPTH: u8 = 2;
const LANDED_FAILED: u8 = 4;

/// The bake's pipeline and what every bake shares.
struct BakeKit {
    pipeline: wgpu::RenderPipeline,
    frame_bgl: wgpu::BindGroupLayout,
    part_bgl: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    /// A 1x1 texture for the packed-colour parts, which read none (the layout wants one bound).
    fallback: wgpu::TextureView,
}

/// The impostors' pipeline, pictures and instances (`Renderer::plant_impostors`).
pub struct PlantImpostors {
    pipeline: wgpu::RenderPipeline,
    bgl: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    // reuse: pictures: kept across frames under `version`; with the reuse switch off every picture is
    // baked again, one a frame, all the time (`next_to_bake`).
    pictures: Option<Pictures>,
    /// The pictures wanted, by key (the engine's: a plant and its growth), in layer order.
    keys: Vec<String>,
    /// Each picture's frame once baked; None until then.
    frames: Vec<Option<PictureFrame>>,
    /// What the pictures were asked for under (the engine's hash of the keys and the recipes' file).
    version: u64,
    /// The next picture baked again with the reuse switch off.
    rebake: usize,
    /// The bake in flight, if any: one at a time.
    pending: Option<PendingBake>,
    /// The instance buffer and how many instances it holds.
    instances: RefCell<Option<(wgpu::Buffer, usize)>>,
    /// None drawn or baked: Settings > Graphics > Far gardens off, or the showcase pin `impostors`
    /// "0" (the red twin); a garden past the far mesh level is then its ground and beds only. Set each
    /// frame from the two (frame_world_passes).
    pub off: bool,
    /// The showcase pin `impostors`: Some(false) "0", Some(true) "1", None "auto" (the setting).
    pub pin: Option<bool>,
    kit: BakeKit,
}

impl PlantImpostors {
    /// Built with the renderer: the draw pipeline over the camera's group 0 (`camera_bgl`) and the
    /// pictures' group 1, into the scene targets (`scene_format`), and the bake's pipeline.
    pub fn new(device: &wgpu::Device, scene_format: wgpu::TextureFormat, camera_bgl: &wgpu::BindGroupLayout) -> Self {
        let picture = wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2Array,
            multisampled: false,
        };
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("plant_impostor_bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry { binding: 0, visibility: wgpu::ShaderStages::FRAGMENT, ty: picture, count: None },
                wgpu::BindGroupLayoutEntry { binding: 1, visibility: wgpu::ShaderStages::FRAGMENT, ty: picture, count: None },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pipeline = draw_pipeline(device, scene_format, camera_bgl, &bgl);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("plant_impostor_sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        Self {
            pipeline,
            bgl,
            sampler,
            pictures: None,
            keys: Vec::new(),
            frames: Vec::new(),
            version: 0,
            rebake: 0,
            pending: None,
            instances: RefCell::new(None),
            off: false,
            pin: None,
            kit: BakeKit::new(device),
        }
    }

    /// The pictures this frame's gardens want, in layer order, under `version` (a hash of the keys
    /// and of what they are baked from). A new version starts again: every picture unbaked, the
    /// arrays made again when they hold too few layers.
    pub fn want(&mut self, device: &wgpu::Device, keys: &[String], version: u64) {
        if version == self.version && keys == self.keys.as_slice() {
            return;
        }
        self.version = version;
        self.keys = keys.to_vec();
        self.frames = vec![None; keys.len()];
        self.rebake = 0;
        self.pending = None;
        let need = keys.len().max(1) as u32;
        if self.pictures.as_ref().is_none_or(|p| p.layers < need) {
            self.pictures = Some(self.make_pictures(device, need));
        }
    }

    /// The next picture to bake: the next not yet baked, in turn, or with the reuse switch off, once
    /// all are, each in turn again.
    pub fn next_to_bake(&mut self) -> Option<String> {
        let n = self.keys.len();
        let unbaked = self.frames.iter().any(Option::is_none);
        if n == 0 || self.pending.is_some() || (!unbaked && humanity_core::reuse::enabled()) {
            return None;
        }
        let i = (0..n).map(|k| (self.rebake + k) % n).find(|&i| !unbaked || self.frames[i].is_none())?;
        self.rebake = i + 1;
        Some(self.keys[i].clone())
    }

    /// The frame of the picture in `layer` (its place in the keys `want` was given), for its instances;
    /// None until it is baked, and for one baked from nothing (its plant built no geometry, radius 0).
    pub fn picture(&self, layer: usize) -> Option<PictureFrame> {
        self.frames.get(layer).copied().flatten().filter(|f| f.radius > 0.0)
    }

    /// Video memory the pictures hold now (`gpu_costs`, `vram.impostors`).
    pub fn vram_bytes(&self) -> u64 {
        self.pictures.as_ref().map_or(0, |p| picture_bytes(p.layers))
    }

    /// How many pictures are baked, of how many wanted.
    pub fn baked(&self) -> (usize, usize) {
        (self.frames.iter().filter(|f| f.is_some()).count(), self.keys.len())
    }

    fn make_pictures(&self, device: &wgpu::Device, layers: u32) -> Pictures {
        let make = |label: &str, format: wgpu::TextureFormat| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d { width: PICTURE_PX, height: PICTURE_PX, depth_or_array_layers: layers },
                mip_level_count: MIPS,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            })
        };
        let colour = make("plant_impostor_colour", COLOUR_FORMAT);
        let normal_depth = make("plant_impostor_normal_depth", NORMAL_DEPTH_FORMAT);
        let array = |t: &wgpu::Texture| {
            t.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() })
        };
        let colour_view = array(&colour);
        let normal_depth_view = array(&normal_depth);
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("plant_impostor_bg"),
            layout: &self.bgl,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&colour_view) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&normal_depth_view) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&self.sampler) },
            ],
        });
        Pictures { colour, normal_depth, layers, bind_group }
    }
}

/// The draw pipeline into the scene targets of `scene_format`, over the camera's group 0 and the
/// pictures' group 1 (`PlantImpostors::new`, and again on a scene format switch).
fn draw_pipeline(device: &wgpu::Device, scene_format: wgpu::TextureFormat, camera_bgl: &wgpu::BindGroupLayout, bgl: &wgpu::BindGroupLayout) -> wgpu::RenderPipeline {
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("plant_impostor_layout"),
        bind_group_layouts: &[Some(camera_bgl), Some(bgl)],
        immediate_size: 0,
    });
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("plant_impostor"),
        source: wgpu::ShaderSource::Wgsl(super::tone_curve::with_curve(DRAW_WGSL).into()),
    });
    let targets = super::taa::scene_targets(scene_format, wgpu::BlendState::REPLACE, true);
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("plant_impostor_pipeline"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_impostor"),
            buffers: &[Some(ImpostorInstance::layout())],
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_impostor"),
            targets: &targets,
            compilation_options: Default::default(),
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleStrip,
            cull_mode: None,
            ..Default::default()
        },
        // As every opaque scene pipeline: reverse-Z, depth written.
        depth_stencil: Some(wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth32Float,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Greater),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    })
}

/// Video memory the pictures take: two arrays of `layers` 512 px layers with their mips, 4 bytes a
/// texel (about 2.8 MB a picture).
pub fn picture_bytes(layers: u32) -> u64 {
    let texels: u64 = (0..MIPS).map(|l| u64::from(PICTURE_PX >> l).pow(2)).sum();
    texels * 4 * 2 * u64::from(layers)
}

impl BakeKit {
    fn new(device: &wgpu::Device) -> Self {
        let frame_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("plant_impostor_bake_frame_bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: wgpu::BufferSize::new(96),
                },
                count: None,
            }],
        });
        let part_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("plant_impostor_bake_part_bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("plant_impostor_bake_layout"),
            bind_group_layouts: &[Some(&frame_bgl), Some(&part_bgl)],
            immediate_size: 0,
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("plant_impostor_bake"),
            source: wgpu::ShaderSource::Wgsl(BAKE_WGSL.into()),
        });
        let target = |format| Some(wgpu::ColorTargetState { format, blend: None, write_mask: wgpu::ColorWrites::ALL });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("plant_impostor_bake_pipeline"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_bake"),
                buffers: &[Some(super::mesh::vertex_layout())],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_bake"),
                targets: &[target(COLOUR_FORMAT), target(NORMAL_DEPTH_FORMAT)],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("plant_impostor_bake_sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let fallback = device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("plant_impostor_bake_fallback"),
                size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8UnormSrgb,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&Default::default());
        Self { pipeline, frame_bgl, part_bgl, sampler, fallback }
    }
}

/// A one-texel sRGB texture of linear colour `c`: an untextured stage model's base colour, sampled
/// as a textured one is.
fn one_texel(device: &wgpu::Device, queue: &wgpu::Queue, c: [f32; 4]) -> wgpu::TextureView {
    let srgb = |x: f32| {
        let x = x.clamp(0.0, 1.0);
        let s = if x <= 0.003_130_8 { x * 12.92 } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 };
        (s * 255.0).round() as u8
    };
    device
        .create_texture_with_data(
            queue,
            &wgpu::TextureDescriptor {
                label: Some("plant_impostor_base_colour"),
                size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8UnormSrgb,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
            wgpu::util::TextureDataOrder::LayerMajor,
            &[srgb(c[0]), srgb(c[1]), srgb(c[2]), 255],
        )
        .create_view(&Default::default())
}

/// One view's bake uniform: the shader's `BakeFrame` (96 bytes, padded to `FRAME_STRIDE`).
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct BakeFrameUniform {
    mvp: [[f32; 4]; 4],
    dir: [f32; 4],
    centre: [f32; 4],
}

/// The clip transform of view `d` of a picture framed by `frame`: orthographic, looking at the
/// centre from `d`, the frame's radius a half-side, standard Z over the sphere's depth.
pub fn view_matrix(frame: &PictureFrame, d: Vec3) -> Mat4 {
    let (_, up) = frame_basis(d);
    let r = frame.radius;
    let eye = frame.centre + d * (2.0 * r);
    let view = glam::camera::rh::view::look_at_mat4(eye, frame.centre, up);
    // WebGPU's depth, 0 at the near plane and 1 at the far.
    let proj = glam::camera::rh::proj::directx::orthographic(-r, r, -r, r, r * 0.5, r * 3.5);
    proj * view
}

/// The texels of a picture, view by view, down to each view's mips, put back together: level `l`
/// of the picture holds every view's level `l` in its place of the grid. `colour` keeps each
/// level's coverage at level 0's (`build_mip_chain`); `normal_depth` is averaged by coverage.
pub fn picture_mips(colour: &[u8], normal_depth: &[u8]) -> (Vec<Vec<u8>>, Vec<Vec<u8>>) {
    let side = PICTURE_PX as usize;
    let fp = FRAME_PX as usize;
    let mut out_c: Vec<Vec<u8>> = (0..MIPS).map(|l| vec![0; (side >> l) * (side >> l) * 4]).collect();
    let mut out_n: Vec<Vec<u8>> = (0..MIPS).map(|l| vec![0; (side >> l) * (side >> l) * 4]).collect();
    for j in 0..FRAMES as usize {
        for i in 0..FRAMES as usize {
            let cut = |src: &[u8]| -> Vec<u8> {
                let mut t = Vec::with_capacity(fp * fp * 4);
                for y in 0..fp {
                    let row = ((j * fp + y) * side + i * fp) * 4;
                    t.extend_from_slice(&src[row..row + fp * 4]);
                }
                t
            };
            let tc = cut(colour);
            let chain = super::billboard_bake::build_mip_chain(&tc, FRAME_PX, COVER_CUTOFF, true);
            let mut tn = cut(normal_depth);
            let mut weights: Vec<f32> = tc.chunks_exact(4).map(|p| f32::from(p[3]) / 255.0).collect();
            for l in 0..MIPS as usize {
                let w = fp >> l;
                let at = |out: &mut Vec<u8>, src: &[u8]| {
                    let s = side >> l;
                    for y in 0..w {
                        let dst = ((j * w + y) * s + i * w) * 4;
                        out[dst..dst + w * 4].copy_from_slice(&src[y * w * 4..(y + 1) * w * 4]);
                    }
                };
                at(&mut out_c[l], chain.get(l).map_or(&[][..], |v| v.as_slice()));
                at(&mut out_n[l], &tn);
                if l + 1 < MIPS as usize {
                    let (n, ww) = down_by_cover(&tn, &weights, w);
                    tn = n;
                    weights = ww;
                }
            }
        }
    }
    (out_c, out_n)
}

/// A normal-and-depth level halved, each texel the coverage-weighted mean of its four (a texel
/// nothing covers keeps the plain mean, so a coarse edge never reads a zero normal), with the
/// coverage halved alongside.
fn down_by_cover(src: &[u8], cover: &[f32], w: usize) -> (Vec<u8>, Vec<f32>) {
    let h = w / 2;
    let mut out = vec![0u8; h * h * 4];
    let mut cov = vec![0.0f32; h * h];
    for y in 0..h {
        for x in 0..h {
            let ids = [(2 * y) * w + 2 * x, (2 * y) * w + 2 * x + 1, (2 * y + 1) * w + 2 * x, (2 * y + 1) * w + 2 * x + 1];
            let total: f32 = ids.iter().map(|&k| cover[k]).sum();
            for ch in 0..4 {
                let v: f32 = if total > 1.0e-6 {
                    ids.iter().map(|&k| f32::from(src[k * 4 + ch]) * cover[k]).sum::<f32>() / total
                } else {
                    ids.iter().map(|&k| f32::from(src[k * 4 + ch])).sum::<f32>() / 4.0
                };
                out[(y * h + x) * 4 + ch] = v.round().clamp(0.0, 255.0) as u8;
            }
            cov[y * h + x] = total / 4.0;
        }
    }
    (out, cov)
}

// On the impostors themselves and not the renderer, so a test runs the real bake and the real draw
// on a device of its own (`a_drawn_picture_is_the_plant`).
impl PlantImpostors {
    /// Start picture `key`'s bake from `parts`: the 64 views drawn into two scratch targets and copied
    /// out to be read back; `finish` writes it into its layer once they land. `colour_of` is a
    /// material's colour as a texture (`PartColour`); a part whose material is gone is read as packed. Returns the picture's frame, or None
    /// when the key is not wanted or the parts hold nothing (then marked baked and empty, so it is not
    /// asked for again under this version).
    pub fn bake(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, key: &str, parts: &[PicturePart<'_>], colour_of: &dyn Fn(usize) -> Option<wgpu::TextureView>) -> Option<PictureFrame> {
        let layer = self.keys.iter().position(|k| k == key)?;
        let Some(frame) = PictureFrame::of(parts) else {
            // Baked, from nothing: not asked for again under this version (`picture` skips it).
            self.frames[layer] = Some(PictureFrame { centre: Vec3::ZERO, radius: 0.0 });
            return None;
        };
        let kit = &self.kit;
        let target = |label: &str, format: wgpu::TextureFormat, usage: wgpu::TextureUsages| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d { width: PICTURE_PX, height: PICTURE_PX, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage,
                view_formats: &[],
            })
        };
        let read = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC;
        let colour = target("plant_impostor_bake_colour", COLOUR_FORMAT, read);
        let normal_depth = target("plant_impostor_bake_normal_depth", NORMAL_DEPTH_FORMAT, read);
        let depth = target("plant_impostor_bake_depth", wgpu::TextureFormat::Depth32Float, wgpu::TextureUsages::RENDER_ATTACHMENT);
        // Every view's uniform in one buffer, read at its offset; and how a part's colour is read rides the centre's w, so
        // each way of reading one (`PartColour`) has a buffer of its own.
        let frame_groups = [0.0f32, 1.0, 2.0].map(|way| {
            let mut staging = vec![0u8; (FRAME_STRIDE * u64::from(FRAMES * FRAMES)) as usize];
            for j in 0..FRAMES {
                for i in 0..FRAMES {
                    let d = frame_dir(i, j);
                    let u = BakeFrameUniform {
                        mvp: view_matrix(&frame, d).to_cols_array_2d(),
                        dir: [d.x, d.y, d.z, frame.radius],
                        centre: [frame.centre.x, frame.centre.y, frame.centre.z, way],
                    };
                    let at = ((j * FRAMES + i) as u64 * FRAME_STRIDE) as usize;
                    staging[at..at + std::mem::size_of::<BakeFrameUniform>()].copy_from_slice(bytemuck::bytes_of(&u));
                }
            }
            let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("plant_impostor_bake_frames"),
                contents: &staging,
                usage: wgpu::BufferUsages::UNIFORM,
            });
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("plant_impostor_bake_frame_bg"),
                layout: &kit.frame_bgl,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer: &buffer, offset: 0, size: wgpu::BufferSize::new(96) }),
                }],
            })
        });
        struct Drawn {
            vb: wgpu::Buffer,
            ib: wgpu::Buffer,
            n: u32,
            group: wgpu::BindGroup,
            /// Which of `frame_groups` it is drawn with.
            way: usize,
        }
        let mut drawn: Vec<Drawn> = Vec::new();
        for p in parts {
            if p.vertices.is_empty() || p.indices.is_empty() {
                continue;
            }
            let (material, way) = match p.colour {
                PartColour::Picture(m) => (Some(m), 0),
                PartColour::Packed => (None, 1),
                PartColour::Twig(m) => (Some(m), 2),
            };
            let view = material.and_then(colour_of);
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("plant_impostor_bake_part_bg"),
                layout: &kit.part_bgl,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(view.as_ref().unwrap_or(&kit.fallback)) },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&kit.sampler) },
                ],
            });
            drawn.push(Drawn {
                vb: device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("plant_impostor_bake_vb"), contents: bytemuck::cast_slice(p.vertices), usage: wgpu::BufferUsages::VERTEX }),
                ib: device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("plant_impostor_bake_ib"), contents: bytemuck::cast_slice(p.indices), usage: wgpu::BufferUsages::INDEX }),
                n: p.indices.len() as u32,
                group,
                way: if view.is_some() { way } else { 1 },
            });
        }
        let colour_view = colour.create_view(&Default::default());
        let nd_view = normal_depth.create_view(&Default::default());
        let depth_view = depth.create_view(&Default::default());
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("plant_impostor_bake") });
        {
            fn attach(view: &wgpu::TextureView, clear: wgpu::Color) -> wgpu::RenderPassColorAttachment<'_> {
                wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(clear), store: wgpu::StoreOp::Store },
                }
            }
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("plant_impostor_bake_pass"),
                color_attachments: &[
                    Some(attach(&colour_view, wgpu::Color::TRANSPARENT)),
                    // A texel nothing covers: a level normal, depth at the centre plane.
                    Some(attach(&nd_view, wgpu::Color { r: 0.5, g: 1.0, b: 0.5, a: 0.5 })),
                ],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &depth_view,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Discard }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&kit.pipeline);
            for j in 0..FRAMES {
                for i in 0..FRAMES {
                    pass.set_viewport((i * FRAME_PX) as f32, (j * FRAME_PX) as f32, FRAME_PX as f32, FRAME_PX as f32, 0.0, 1.0);
                    let offset = ((j * FRAMES + i) as u64 * FRAME_STRIDE) as u32;
                    for d in &drawn {
                        pass.set_bind_group(0, &frame_groups[d.way], &[offset]);
                        pass.set_bind_group(1, &d.group, &[]);
                        pass.set_vertex_buffer(0, d.vb.slice(..));
                        pass.set_index_buffer(d.ib.slice(..), wgpu::IndexFormat::Uint32);
                        pass.draw_indexed(0..d.n, 0, 0..1);
                    }
                }
            }
        }
        // Both pictures back to the CPU for their mips, without waiting: mapped when the GPU gets there,
        // finished on a later frame (`finish`), so a picture never stalls the frame.
        let row = PICTURE_PX * 4; // 2048 bytes: already the copy's 256-byte row alignment
        let readback = |label: &str, texture: &wgpu::Texture, encoder: &mut wgpu::CommandEncoder| {
            let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: u64::from(row * PICTURE_PX),
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            encoder.copy_texture_to_buffer(
                wgpu::TexelCopyTextureInfo { texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
                wgpu::TexelCopyBufferInfo {
                    buffer: &buffer,
                    layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(PICTURE_PX) },
                },
                wgpu::Extent3d { width: PICTURE_PX, height: PICTURE_PX, depth_or_array_layers: 1 },
            );
            buffer
        };
        let colour_buf = readback("plant_impostor_readback_colour", &colour, &mut encoder);
        let nd_buf = readback("plant_impostor_readback_normal_depth", &normal_depth, &mut encoder);
        queue.submit([encoder.finish()]);
        let landed = Arc::new(AtomicU8::new(0));
        for (buffer, bit) in [(&colour_buf, LANDED_COLOUR), (&nd_buf, LANDED_NORMAL_DEPTH)] {
            let landed = landed.clone();
            buffer.slice(..).map_async(wgpu::MapMode::Read, move |res| {
                landed.fetch_or(if res.is_ok() { bit } else { LANDED_FAILED }, Ordering::SeqCst);
            });
        }
        self.pending = Some(PendingBake { layer, frame, version: self.version, colour: colour_buf, normal_depth: nd_buf, landed });
        Some(frame)
    }

    /// Finish the picture whose bake has landed, if it has (`PlantImpostors::pending`): its views read
    /// back, their mips made view by view (`picture_mips`) and written into its layer. Never blocks
    /// (`PollType::Poll` only runs the callbacks of work the GPU has done). A readback that failed (a
    /// lost device) leaves the picture unbaked, to be asked for again. Returns whether one finished.
    pub fn finish(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) -> bool {
        let Some(pending) = self.pending.as_ref() else { return false };
        let _ = device.poll(wgpu::PollType::Poll);
        let landed = pending.landed.load(Ordering::SeqCst);
        if landed & LANDED_FAILED != 0 {
            log::warn!("[Impostors] a picture's readback failed; it is taken again");
            self.pending = None;
            return false;
        }
        if landed & (LANDED_COLOUR | LANDED_NORMAL_DEPTH) != (LANDED_COLOUR | LANDED_NORMAL_DEPTH) {
            return false;
        }
        let Some(p) = self.pending.take() else { return false };
        let read = |buffer: &wgpu::Buffer| {
            let px = buffer.slice(..).get_mapped_range().map(|d| d.to_vec());
            buffer.unmap();
            px.map_err(|e| log::warn!("[Impostors] a picture's readback did not map: {e}")).ok()
        };
        let (Some(colour_px), Some(nd_px)) = (read(&p.colour), read(&p.normal_depth)) else { return false };
        // Asked for under an older version, its layer may hold another plant now.
        if p.version != self.version {
            return false;
        }
        let (levels_c, levels_n) = picture_mips(&colour_px, &nd_px);
        let Some(pictures) = self.pictures.as_ref() else { return false };
        for (texture, levels) in [(&pictures.colour, &levels_c), (&pictures.normal_depth, &levels_n)] {
            for (l, bytes) in levels.iter().enumerate() {
                let s = PICTURE_PX >> l;
                queue.write_texture(
                    wgpu::TexelCopyTextureInfo {
                        texture,
                        mip_level: l as u32,
                        origin: wgpu::Origin3d { x: 0, y: 0, z: p.layer as u32 },
                        aspect: wgpu::TextureAspect::All,
                    },
                    bytes,
                    wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(s * 4), rows_per_image: Some(s) },
                    wgpu::Extent3d { width: s, height: s, depth_or_array_layers: 1 },
                );
            }
        }
        self.frames[p.layer] = Some(p.frame);
        true
    }

    /// A buffer with room for `count` instances, whose rows the caller writes before the draw is handed in.
    fn room_for(&self, device: &wgpu::Device, count: usize) -> wgpu::Buffer {
        let mut slot = self.instances.borrow_mut();
        if slot.as_ref().is_none_or(|(_, cap)| *cap < count) {
            let cap = count.next_power_of_two().max(256);
            let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("plant_impostor_instances"),
                size: (cap * std::mem::size_of::<ImpostorInstance>()) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            *slot = Some((buffer, cap));
        }
        slot.as_ref().map(|(buffer, _)| buffer.clone()).expect("made above")
    }

    /// The impostors' one draw, into a pass on the scene's colour, motion and depth: `camera` is the
    /// scene passes' group 0. Nothing without pictures or instances.
    fn draw(&self, pass: &mut wgpu::RenderPass<'_>, camera: &wgpu::BindGroup, instances: &wgpu::Buffer, count: usize) {
        let Some(pictures) = self.pictures.as_ref() else { return };
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, camera, &[]);
        pass.set_bind_group(1, &pictures.bind_group, &[]);
        pass.set_vertex_buffer(0, instances.slice(..));
        pass.draw(0..4, 0..count as u32);
    }
}

impl Renderer {
    /// Start picture `key`'s bake (`PlantImpostors::bake`): a stage model's colour is the picture its
    /// material draws, or for a material with none its base colour as a one-texel texture (sampled the
    /// same way).
    pub fn bake_impostor(&mut self, key: &str, parts: &[PicturePart<'_>]) -> Option<PictureFrame> {
        let (device, queue, materials) = (&self.device, &self.queue, &self.materials);
        let colour_of = |m: usize| {
            materials.get(m).map(|m| match m.albedo_bind_group.as_ref() {
                Some(drawn) => drawn.picture.clone(),
                None => one_texel(device, queue, m.base_color),
            })
        };
        self.plant_impostors.bake(device, queue, key, parts, &colour_of)
    }

    /// Finish the picture whose bake has landed, if it has (`PlantImpostors::finish`).
    pub fn finish_impostor_bake(&mut self) -> bool {
        self.plant_impostors.finish(&self.device, &self.queue)
    }

    /// Draw this frame's impostors over the scene pass (in render space), in a pass of
    /// their own: colour and motion and depth loaded, one instanced draw. Call straight after
    /// `render_scene_onto`, while the camera buffer holds its uniform (the jitter, last frame's view).
    /// `cuts` and `write`: the instances in pieces, written by as many cores as there are (renderer/rows.rs).
    pub fn render_impostors_onto(&self, cuts: &[usize], write: &(impl Fn(usize, &mut Rows<'_, ImpostorInstance>) + Sync), view: &wgpu::TextureView) {
        let imp = &self.plant_impostors;
        let count = cuts.last().copied().unwrap_or(0);
        if imp.off || imp.pictures.is_none() || count == 0 {
            return;
        }
        let instances = imp.room_for(&self.device, count);
        self.write_rows(&instances, cuts, write);
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("plant_impostor_encoder") });
        {
            let [motion, near, surf] = self.motion_attachments(super::taa::MotionLoad::Load);
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("plant_impostor_pass"),
                timestamp_writes: self.pass_timer("gpu.impostors"),
                color_attachments: &[
                    Some(wgpu::RenderPassColorAttachment {
                        view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                    }),
                    motion, near, surf,
                ],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            imp.draw(&mut pass, &self.camera_bind_group, &instances, count);
        }
        self.queue.hand_in(encoder);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pbr() -> String {
        let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("assets/shaders/pbr");
        ["00-bindings-vertex.wgsl", "10-lighting-patterns.wgsl", "50-brdf.wgsl", "80-fragment-shared.wgsl", "81-leaves.wgsl", "90-fragment-main.wgsl"]
            .iter()
            .map(|f| std::fs::read_to_string(dir.join(f)).expect("a megashader part").replace("\r\n", "\n"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// The text from `start` to the first `end` after it, which must occur once in `src`.
    fn block<'a>(src: &'a str, start: &str, end: &str) -> &'a str {
        let i = src.find(start).unwrap_or_else(|| panic!("no {start:?}"));
        assert!(src[i + 1..].find(start).is_none(), "{start:?} occurs twice");
        let j = src[i..].find(end).unwrap_or_else(|| panic!("no end after {start:?}")) + i + end.len();
        &src[i..j]
    }

    /// THE COPIES ARE THE MEGASHADER'S. The impostor's shader is not the megashader and WGSL has no
    /// include, so it carries copies of the camera uniform and of every function it lights and
    /// dissolves with: a copy that drifts from the megashader would light the pictures unlike the
    /// meshes they hand over to, a step at 72 m the eye catches (the brightness step billboard_bake's
    /// crown-depth copy exists to prevent). Each copy must match the megashader's text exactly.
    /// Seen red 2026-12-21 with one space added to the impostor's `evaluate_light`: "the impostor's
    /// evaluate_light is the megashader's".
    #[test]
    fn the_copies_are_the_megashaders() {
        let pbr = pbr();
        let mine = DRAW_WGSL.replace("\r\n", "\n");
        let structs = [("struct CameraUniforms {", "\n};\n"), ("struct LeafShares {", "\n};\n")];
        let lines = ["const PI: f32 = ", "const AMBIENT_FLOOR: vec3<f32> = ", "const RING_PLANT_SEEN: f32 = ", "const LEAF_THROUGH: u32 = ", "var<private> g_gsaa_kernel: f32 = "];
        let fns = ["taa_jitter", "taa_hashed", "taa_hash_threshold", "taa_motion", "sun_shown", "ring_up", "key_light_dir", "key_light", "ring_env", "ring_along", "leaves_have", "leaf_green", "leaf_shares", "gsaa_roughness", "evaluate_light", "distribution_ggx", "geometry_schlick_ggx", "geometry_smith", "fresnel_schlick"];
        for (s, e) in structs {
            assert_eq!(block(&mine, s, e), block(&pbr, s, e), "the impostor's {s} is the megashader's");
        }
        for l in lines {
            assert_eq!(block(&mine, l, "\n"), block(&pbr, l, "\n"), "the impostor's {l} is the megashader's");
        }
        for f in fns {
            let s = format!("fn {f}(");
            assert_eq!(block(&mine, &s, "\n}\n"), block(&pbr, &s, "\n}\n"), "the impostor's {f} is the megashader's");
        }
        // Both write their light through the one guard, and neither carries a tone curve.
        assert!(mine.contains("light_out(color * camera.exposure.x)"), "a far plant writes light at the frame's exposure");
        assert!(pbr.contains("light_seen(color)") && pbr.contains("return light_out(c * camera.exposure.x);"), "and so does a near one");
        // The fade's Bayer table and the packed-colour decode, as the megashader writes them.
        for line in [
            "let bayer_i = (bx % 2u) * 8u + (by % 2u) * 4u + ((bx / 2u) % 2u) * 2u + (by / 2u) % 2u;",
            "if (t >= fade) { discard; }",
        ] {
            assert!(mine.contains(line), "the impostor's fade has {line:?}");
        }
        assert!(pbr.contains("let bayer_i = (bx % 2u) * 8u + (by % 2u) * 4u + ((bx / 2u) % 2u) * 2u + (by / 2u) % 2u;"), "the megashader's Bayer table");
        // The megashader's fragment stage reads the packed colour from its varying `in.pack`, the
        // bake's from the vertex's own `in.uv`: the same decode of the same two numbers.
        let bake = BAKE_WGSL.replace("\r\n", "\n");
        for line in ["let packed = u32(round(max(in.uv.x, 0.0)));", "f32((packed >> 8u) & 255u) / 255.0,", "f32(packed & 255u) / 255.0,", "clamp(in.uv.y, 0.0, 1.0),"] {
            assert!(bake.contains(line), "the bake decodes the packed colour: {line:?}");
            assert!(pbr.contains(&line.replace("in.uv", "in.pack")), "the megashader decodes it the same way: {line:?}");
        }
        // A twig's picture is as dark in the crown as the twig itself, and the bake reads what a corner is told as the near mesh does.
        for s in ["fn crown_depth_shade(", "struct Corner {", "fn corner_of(", "struct LeafCorner {", "fn leaf_corner_of("] {
            assert_eq!(block(&bake, s, "\n}"), block(&pbr, s, "\n}"), "the bake's {s} is the megashader's");
        }
    }

    /// The shaders parse and validate (naga, as wgpu will), so a typo is a test failure and not a
    /// world that never draws.
    #[test]
    fn the_shaders_validate() {
        let draw = super::super::tone_curve::with_curve(DRAW_WGSL);
        for (name, src) in [("plant_impostor.wgsl", draw.as_str()), ("plant_impostor_bake.wgsl", BAKE_WGSL)] {
            let module = wgpu::naga::front::wgsl::parse_str(src).unwrap_or_else(|e| panic!("{name} parses: {}", e.emit_to_string(src)));
            let mut v = wgpu::naga::valid::Validator::new(wgpu::naga::valid::ValidationFlags::all(), wgpu::naga::valid::Capabilities::all());
            v.validate(&module).unwrap_or_else(|e| panic!("{name} validates: {e:?}"));
        }
    }

    /// The shader's grid is the Rust's, and its instance is the Rust's 48 bytes.
    #[test]
    fn the_shader_grid_is_the_rusts() {
        for (name, rust) in [("FRAMES", FRAMES), ("FRAME_PX", FRAME_PX), ("LAST_MIP", MIPS - 1)] {
            assert!(DRAW_WGSL.contains(&format!("const {name}: f32 = {rust}.0;")), "the shader's {name} is {rust}");
        }
        assert_eq!(std::mem::size_of::<ImpostorInstance>(), 48);
        assert_eq!(std::mem::size_of::<BakeFrameUniform>(), 96, "the bake uniform's three rows (mvp, dir, centre)");
        assert!(BAKE_WGSL.contains("mvp: mat4x4<f32>,") && BAKE_WGSL.contains("dir: vec4<f32>,") && BAKE_WGSL.contains("centre: vec4<f32>,"));
    }

    /// EVERY VIEW OF THE GRID LOOKS FROM THE UPPER HALF OF THE SPHERE, AND THE MAP COMES BACK. The
    /// hemi-octahedral map: a direction encoded and decoded is itself; the 64 views cover the upper
    /// half (the lowest a little above the horizon, the highest a little off straight up, none twice),
    /// and each view's right is level and at right angles to it, so no view rolls.
    #[test]
    fn the_views_cover_the_upper_half_of_the_sphere() {
        for k in 0..500 {
            let a = k as f32 * 0.7;
            let el = (k % 23) as f32 / 22.0 * std::f32::consts::FRAC_PI_2;
            let d = Vec3::new(a.cos() * el.cos(), el.sin(), a.sin() * el.cos());
            let back = hemi_oct_decode(hemi_oct_encode(d));
            assert!((back - d).length() < 1.0e-4, "{d:?} came back as {back:?}");
        }
        let mut dirs = Vec::new();
        for j in 0..FRAMES {
            for i in 0..FRAMES {
                let d = frame_dir(i, j);
                assert!((d.length() - 1.0).abs() < 1.0e-5);
                assert!(d.y > 0.0 && d.y < 0.999, "view ({i}, {j}) looks from {d:?}");
                let (r, u) = frame_basis(d);
                assert!(r.y.abs() < 1.0e-6 && r.dot(d).abs() < 1.0e-5 && u.dot(d).abs() < 1.0e-5 && u.y > 0.0, "view ({i}, {j})'s right and up");
                dirs.push(d);
            }
        }
        for (a, da) in dirs.iter().enumerate() {
            for db in &dirs[a + 1..] {
                assert!(da.dot(*db) < 0.9999, "two views look from one direction");
            }
        }
    }

    /// A PICTURE'S MIPS KEEP EACH VIEW TO ITSELF AND ITS COVERAGE. Each level of a picture holds every
    /// view's own mip in the view's place, so a coarse level never mixes two views; a view's coverage
    /// at its coarsest level is about its coverage at level 0, so a far plant never thins.
    #[test]
    fn a_pictures_mips_keep_each_view_to_itself() {
        let side = PICTURE_PX as usize;
        let mut colour = vec![0u8; side * side * 4];
        let mut nd = vec![128u8; side * side * 4];
        // View (2, 3): a disc covering a fifth of the view; every other view empty.
        let (vi, vj) = (2usize, 3usize);
        let fp = FRAME_PX as usize;
        for y in 0..fp {
            for x in 0..fp {
                let (dx, dy) = (x as f32 - 31.5, y as f32 - 31.5);
                if dx * dx + dy * dy < 16.0 * 16.0 {
                    let at = ((vj * fp + y) * side + vi * fp + x) * 4;
                    colour[at..at + 4].copy_from_slice(&[200, 120, 40, 255]);
                    nd[at..at + 4].copy_from_slice(&[128, 255, 128, 200]);
                }
            }
        }
        let (c, n) = picture_mips(&colour, &nd);
        assert_eq!(c.len(), MIPS as usize);
        assert_eq!(n.len(), MIPS as usize);
        for l in 0..MIPS as usize {
            let s = side >> l;
            let w = fp >> l;
            assert_eq!(c[l].len(), s * s * 4);
            let mut covered = 0usize;
            for y in 0..s {
                for x in 0..s {
                    let a = c[l][(y * s + x) * 4 + 3];
                    let mine = x / w == vi && y / w == vj;
                    assert!(mine || a == 0, "level {l}: texel ({x}, {y}) of another view is covered");
                    if mine && f32::from(a) / 255.0 >= COVER_CUTOFF {
                        covered += 1;
                    }
                }
            }
            let share = covered as f32 / (w * w) as f32;
            assert!((share - 0.196).abs() < 0.08, "level {l}: the view covers {share:.3} of itself, level 0 about 0.196");
        }
    }

    /// The frame of a plant holds every vertex, and a picture's memory is what the design says.
    #[test]
    fn a_frame_holds_its_plant_and_a_picture_costs_what_the_design_says() {
        let v = |x: f32, y: f32, z: f32| Vertex { position: [x, y, z], normal: [0.0, 1.0, 0.0], uv: [0.0, 0.0] };
        let verts = [v(-0.5, 0.0, -0.2), v(0.7, 2.6, 0.3), v(0.1, 1.2, -0.6)];
        let part = PicturePart { vertices: &verts, indices: &[0, 1, 2], colour: PartColour::Packed };
        let f = PictureFrame::of(&[part]).expect("a frame");
        for p in &verts {
            assert!((Vec3::from(p.position) - f.centre).length() <= f.radius + 1.0e-5);
        }
        assert!(PictureFrame::of(&[]).is_none());
        // docs/design/plant-impostors.md section 4: about 2.8 MB a picture.
        let mb = picture_bytes(1) as f64 / 1.0e6;
        assert!((2.7..2.9).contains(&mb), "a picture takes {mb:.2} MB");
    }

    /// Each view's clip transform puts the picture's centre at the middle of its frame and its sphere
    /// inside the frame's depth.
    #[test]
    fn a_views_transform_frames_the_sphere() {
        let f = PictureFrame { centre: Vec3::new(0.2, 1.4, -0.1), radius: 1.3 };
        for (i, j) in [(0, 0), (3, 5), (7, 7), (4, 3)] {
            let d = frame_dir(i, j);
            let m = view_matrix(&f, d);
            let c = m.project_point3(f.centre);
            assert!(c.x.abs() < 1.0e-4 && c.y.abs() < 1.0e-4, "the centre stands mid-frame: {c:?}");
            for p in [f.centre + d * f.radius, f.centre - d * f.radius] {
                let z = m.project_point3(p).z;
                assert!((0.0..=1.0).contains(&z), "the sphere is inside the frame's depth: {z}");
            }
            let (r, _) = frame_basis(d);
            let side = m.project_point3(f.centre + r * f.radius);
            assert!((side.x - 1.0).abs() < 1.0e-4, "the radius reaches the frame's right edge: {side:?}");
        }
    }

    /// The test plant: a red trunk, a green crown and a blue arm on its +x side only, so a picture
    /// drawn upside down, mirrored or turned is a different picture.
    #[cfg(feature = "native")]
    const BOXES: [([f32; 3], [f32; 3], [u8; 3]); 3] = [
        ([-0.12, 0.0, -0.12], [0.12, 1.4, 0.12], [255, 0, 0]),
        ([-0.6, 1.4, -0.6], [0.6, 2.4, 0.6], [0, 255, 0]),
        ([0.12, 0.5, -0.2], [1.0, 0.9, 0.2], [0, 0, 255]),
    ];

    /// The boxes' faces, their colour packed as a recipe plant's is, and each corner told how open it stands as a plant's is
    /// (leaf_depth.rs): 0.6 every way, which leaves the picture's colours as they are.
    #[cfg(feature = "native")]
    fn box_plant() -> (Vec<Vertex>, Vec<u32>) {
        let (mut vs, mut is) = (Vec::new(), Vec::new());
        for (lo, hi, rgb) in BOXES {
            let uv = [f32::from(rgb[0]) * 256.0 + f32::from(rgb[1]), f32::from(rgb[2]) / 255.0];
            for axis in 0..3 {
                for (face, sign) in [(lo, -1.0), (hi, 1.0)] {
                    let mut normal = [0.0f32; 3];
                    normal[axis] = sign;
                    let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
                    let base = vs.len() as u32;
                    for (a, b) in [(lo, lo), (hi, lo), (hi, hi), (lo, hi)] {
                        let mut position = face;
                        position[u] = a[u];
                        position[v] = b[v];
                        let mut v = Vertex { position, normal, uv };
                        v.tell_plant([0.6; 4], Default::default());
                        vs.push(v);
                    }
                    is.extend([0, 1, 2, 0, 2, 3].map(|k| base + k));
                }
            }
        }
        (vs, is)
    }

    /// The box a ray meets first, and how far along it.
    #[cfg(feature = "native")]
    fn first_box(o: Vec3, d: Vec3) -> Option<(usize, f32)> {
        let hits = BOXES.iter().enumerate().filter_map(|(i, (lo, hi, _))| {
            let (a, b) = ((Vec3::from(*lo) - o) / d, (Vec3::from(*hi) - o) / d);
            let (near, far) = (a.min(b).max_element(), a.max(b).min_element());
            (near > 0.0 && near <= far).then_some((i, near))
        });
        hits.min_by(|x, y| x.1.total_cmp(&y.1))
    }

    /// A DRAWN PICTURE IS THE PLANT. A plant of three coloured boxes is baked and drawn by the game's
    /// own pipelines on a real device, standing on tilted ground, from the picture's own directions,
    /// from between them, from eye level, and far enough to read a coarse mip; and every pixel is held
    /// against a ray cast through the boxes themselves: the plant covers what it should, each part
    /// where it is, at its own distance. Runs on the GPU (skipped, and said, when it may not).
    ///
    /// Seen red 2026-12-22 on the shader as it was first written, which asked whether a point is inside
    /// a view's frame at the quad's four corners, all of them past it: "its own view, low: the plant
    /// covers 2288 px, its picture 0", and the same in every case (the game drew no far plant, with
    /// every other test here green). And with the shader's picture upside down (overlap 0.242),
    /// mirrored (0.401), its depth reversed ("distance off 1.718 m") and the first layer read for
    /// every plant ("its picture 0").
    #[test]
    #[cfg(feature = "native")]
    fn a_drawn_picture_is_the_plant() {
        use crate::renderer::test_gpu::{open, Ask};
        const PX: u32 = 128;
        let Some(gpu) = open(Ask::new("plant impostor test")) else {
            println!("the plant impostor test needs a GPU it may use: not run");
            return;
        };
        let (device, queue) = (&gpu.device, &gpu.queue);
        let scene_format = wgpu::TextureFormat::Rgba8Unorm;
        let camera_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("camera"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                count: None,
            }],
        });
        let mut imp = PlantImpostors::new(device, scene_format, &camera_bgl);
        let (vertices, indices) = box_plant();
        // Two pictures, the plant's the second, so its layer is not the zero a mistake would read.
        imp.want(device, &["empty".to_string(), "plant".to_string()], 1);
        let started = std::time::Instant::now();
        for want in ["empty", "plant"] {
            assert_eq!(imp.next_to_bake().as_deref(), Some(want));
            let parts = [PicturePart { vertices: &vertices, indices: &indices, colour: PartColour::Packed }];
            if imp.bake(device, queue, want, &parts[..usize::from(want == "plant")], &|_| None).is_none() {
                continue;
            }
            while !imp.finish(device, queue) {
                assert!(started.elapsed().as_secs() < 60, "the bake never landed");
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
        }
        assert!(imp.picture(0).is_none(), "a picture of nothing draws nothing");
        let layer = 1;
        let frame = imp.picture(layer).expect("the plant's picture");
        // The plant's own axes in the world: its up tilted, as a plant round the drum's is.
        let up = Vec3::new(0.3, 0.9, -0.2).normalize();
        let side = up.cross(Vec3::new(0.5, 0.1, 0.8)).normalize();
        let turn = glam::Mat3::from_cols(side, up, side.cross(up));
        let foot = Vec3::new(4.0, -2.0, 30.0);
        let centre = foot + turn * frame.centre;
        let fwd = turn * Vec3::Z;
        let instance = ImpostorInstance {
            centre_radius: [centre.x, centre.y, centre.z, frame.radius],
            up_fade: [up.x, up.y, up.z, 0.0],
            fwd_layer: [fwd.x, fwd.y, fwd.z, layer as f32],
        };
        let target = |format: wgpu::TextureFormat| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some("plant impostor test target"),
                size: wgpu::Extent3d { width: PX, height: PX, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
            })
        };
        let (colour, motion, near, surf, depth) = (target(scene_format), target(crate::renderer::taa::MOTION_FORMAT), target(crate::renderer::near_shade::SHARE_FORMAT), target(crate::renderer::reflect::SURF_FORMAT), target(wgpu::TextureFormat::Depth32Float));
        // The picture seen from `dir` (plant frame), 100 m off, the frame's radius `share` of half the
        // image; each pixel's (box drawn, its distance along the view) and the same by ray cast.
        type Seen = Option<(usize, f32)>;
        let shoot = |dir: Vec3, share: f32| -> Vec<(Seen, Seen)> {
            let dist = 100.0;
            let half = frame.radius / share / dist;
            let to_eye = turn * dir;
            let eye = centre + to_eye * dist;
            let view = glam::camera::rh::view::look_at_mat4(eye, centre, up);
            let proj = humanity_terrain::celestial_projection::celestial_projection(half.atan().to_degrees() * 2.0, 1.0);
            let mut cam: crate::renderer::camera::CameraUniforms = bytemuck::Zeroable::zeroed();
            cam.view_proj = (proj * view).to_cols_array_2d();
            cam.prev_view_proj = cam.view_proj;
            cam.view_pos = [eye.x, eye.y, eye.z, 1.0];
            // The light from beside the eye, so every side in sight is lit.
            let sun = (to_eye + up * 0.3).normalize();
            cam.sun_direction = [sun.x, sun.y, sun.z, 3.0];
            cam.sun_color = [1.0; 4];
            // Light as it is: at the zeroed exposure every pixel is black.
            cam.exposure = [1.0, 1.0, 0.0, 0.0];
            let cam = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("camera"), contents: bytemuck::bytes_of(&cam), usage: wgpu::BufferUsages::UNIFORM });
            let camera = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("camera"),
                layout: &camera_bgl,
                entries: &[wgpu::BindGroupEntry { binding: 0, resource: cam.as_entire_binding() }],
            });
            let views = [&colour, &motion, &depth, &near, &surf].map(|t| t.create_view(&Default::default()));
            let clear = |view| {
                Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store },
                })
            };
            let instances = imp.room_for(device, 1);
            queue.write_buffer(&instances, 0, bytemuck::bytes_of(&instance));
            let mut encoder = device.create_command_encoder(&Default::default());
            {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("plant impostor test"),
                    color_attachments: &[clear(&views[0]), clear(&views[1]), clear(&views[3]), clear(&views[4])],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: &views[2],
                        // Reverse-Z, as the scene's: nothing is 0.
                        depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Store }),
                        stencil_ops: None,
                    }),
                    ..Default::default()
                });
                imp.draw(&mut pass, &camera, &instances, 1);
            }
            let read = [&colour, &depth].map(|texture| {
                let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("read back"),
                    size: u64::from(PX * PX * 4),
                    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                    mapped_at_creation: false,
                });
                encoder.copy_texture_to_buffer(
                    wgpu::TexelCopyTextureInfo { texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
                    wgpu::TexelCopyBufferInfo {
                        buffer: &buffer,
                        layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(PX * 4), rows_per_image: Some(PX) },
                    },
                    wgpu::Extent3d { width: PX, height: PX, depth_or_array_layers: 1 },
                );
                buffer
            });
            queue.submit([encoder.finish()]);
            for b in &read {
                b.slice(..).map_async(wgpu::MapMode::Read, |_| {});
            }
            let _ = device.poll(wgpu::PollType::wait_indefinitely());
            let [colours, depths] = read.map(|b| b.slice(..).get_mapped_range().expect("the readback is mapped").to_vec());
            let p = proj.to_cols_array_2d();
            // The pixel's ray, in the plant's own frame, one metre along the view for each unit.
            let ahead = -dir;
            let right = ahead.cross(Vec3::Y).normalize();
            let above = right.cross(ahead);
            let from = frame.centre + dir * dist;
            (0..PX * PX)
                .map(|k| {
                    let at = k as usize * 4;
                    let c = &colours[at..at + 4];
                    let z = f32::from_ne_bytes([depths[at], depths[at + 1], depths[at + 2], depths[at + 3]]);
                    let part = (0..3).max_by_key(|&i| c[i]).unwrap_or(0);
                    let drawn = (c[3] > 0).then(|| (part, p[3][2] / (z + p[2][2])));
                    let (x, y) = (((k % PX) as f32 + 0.5) / PX as f32 * 2.0 - 1.0, 1.0 - ((k / PX) as f32 + 0.5) / PX as f32 * 2.0);
                    (drawn, first_box(from, ahead + (right * x + above * y) * half))
                })
                .collect()
        };
        let level = |a: f32| Vec3::new(a.cos(), 0.02, a.sin()).normalize();
        // (where from, direction, share of the image, least overlap, least share of the right part,
        // most the middle pixel's distance is off, m). A view of its own the picture shows as it was
        // taken; between views it blends three taken up to 12 degrees away, so its edges are softer.
        let own = (0.85, 0.95, 0.06);
        let between = (0.8, 0.9, 0.2);
        let cases = [
            ("its own view, low", frame_dir(0, 0), 0.87, own),
            ("its own view, low, a quarter round", frame_dir(7, 0), 0.87, own),
            ("its own view, half up", frame_dir(2, 5), 0.87, own),
            ("its own view, from above", frame_dir(4, 3), 0.87, own),
            ("between views, half up", (frame_dir(1, 4) + frame_dir(2, 5) + frame_dir(1, 5)).normalize(), 0.87, between),
            ("between views, high", (frame_dir(3, 3) + frame_dir(4, 3)).normalize(), 0.87, between),
            ("eye level, ahead", level(1.4), 0.87, between),
            ("eye level, behind", level(4.3), 0.87, between),
            ("far off, 16 pixels", frame_dir(2, 5), 0.125, (0.8, 0.9, 0.2)),
        ];
        let mut wrong = Vec::new();
        for (name, dir, share, (overlap, part, off)) in cases {
            let px = shoot(dir, share);
            let want = px.iter().filter(|(_, w)| w.is_some()).count();
            let got = px.iter().filter(|(g, _)| g.is_some()).count();
            let both: Vec<((usize, f32), (usize, f32))> = px.iter().filter_map(|(g, w)| Some(((*g)?, (*w)?))).collect();
            let iou = both.len() as f32 / (want + got - both.len()).max(1) as f32;
            let right: Vec<f32> = both.iter().filter(|(g, w)| g.0 == w.0).map(|(g, w)| (g.1 - w.1).abs()).collect();
            let named = right.len() as f32 / both.len().max(1) as f32;
            let mut offs = right.clone();
            offs.sort_by(f32::total_cmp);
            let mid = offs.get(offs.len() / 2).copied().unwrap_or(f32::MAX);
            let line = format!("{name}: the plant covers {want} px, its picture {got}, overlap {iou:.3} (least {overlap}), the right part {named:.3} (least {part}), distance off {mid:.3} m (most {off})");
            println!("{line}");
            if !(iou >= overlap && named >= part && mid <= off) {
                wrong.push(line);
            }
        }
        assert!(wrong.is_empty(), "the drawn picture is not the plant:\n{}", wrong.join("\n"));
    }
}
