//! AIR THAT HOLDS LIGHT, the graphics half (2026-12-23, docs/design/lit-air.md): dust in a sunbeam, fog
//! round a lamp, smoke over a fire (assets/shaders/lit_air.wgsl, lit_air_through.wgsl). What is in the
//! air, and where, is engine/air.rs.
//!
//! HOW. The room in front of the eye is cut into cells, 160 x 90 across the picture and 64 deep at Full,
//! narrow near by and deeper far off (Wronski 2014, "Volumetric Fog: Unified Compute Shader Based
//! Solution to Atmospheric Scattering", SIGGRAPH). Each frame:
//!
//! 1. `keep_ground`: how far off a planet's ground is, read before the scene pass clears that depth;
//! 2. the cells: what each sends toward the eye per metre and what it takes, one plain fragment pass over
//!    a flat picture of all of them, blended with the last frame's where it knows the same place;
//! 3. the sums: front to back along each column (Hillaire 2015), into a 3D picture;
//! 4. laid over the drawn scene, before anti-aliasing.
//!
//! Step 2 runs the surface shader's own functions, so a lamp, a floor or a shadow is the same to the air
//! as to the wall behind it ([`source`]). It is compiled on a thread of its own the first time it is
//! wanted, so nobody waits for it at start and a player with it off pays nothing.

use super::{shader_loader, Camera, Renderer};
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use serde::Deserialize;

/// A row of data/air/levels.ron: Settings > Graphics > Light in the air.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AirLevel {
    pub id: String,
    /// Cells across, down and deep. (0, 0, 0) is Off.
    pub cells: (u32, u32, u32),
    /// How far off the last layer ends, m.
    pub reach_m: f32,
    /// Whether a lamp's shadow is cast through the air (a post in front of a lamp in fog).
    pub lamp_shadows: bool,
}

impl AirLevel {
    pub fn on(&self) -> bool {
        self.cells.0 > 0
    }
    /// The flat picture's size, texels: [`TILES`] layers a row.
    pub fn flat(&self) -> (u32, u32) {
        (self.cells.0 * TILES, self.cells.1 * self.cells.2.div_ceil(TILES))
    }
    /// The video memory its pictures take: two flat ones and the sums, 8 bytes a texel.
    pub fn bytes(&self) -> u64 {
        let (w, h) = self.flat();
        8 * (2 * u64::from(w) * u64::from(h) + u64::from(self.cells.0) * u64::from(self.cells.1) * u64::from(self.cells.2))
    }
}

/// The level a new player gets, and the one an unknown id falls back to.
pub const DEFAULT_LEVEL: &str = "full";
/// Layers side by side in the flat picture.
const TILES: u32 = 8;
/// Where the nearest layer starts, m: before it nothing is drawn.
const NEAR_M: f32 = 0.25;
/// How much of the last frame's answer stays: about ten frames' worth is seen at once.
const KEPT: f32 = 0.9;
/// The most plumes at once (the shader's array).
pub const PLUMES: usize = 16;

pub(crate) fn parse_levels(text: &str) -> Result<Vec<AirLevel>, String> {
    let l: Vec<AirLevel> = ron::from_str(text).map_err(|e| e.to_string())?;
    if !l.iter().any(|l| l.id == DEFAULT_LEVEL) {
        return Err(format!("there is no level called {DEFAULT_LEVEL}"));
    }
    for l in l.iter().filter(|l| l.on()) {
        let (w, h) = l.flat();
        if l.cells.1 == 0 || l.cells.2 == 0 || w > 4096 || h > 4096 {
            return Err(format!("{}: cells must be 1 or more each way, and at most 512 across and 4096 / down x 8 deep", l.id));
        }
        if !(4.0..=1000.0).contains(&l.reach_m) {
            return Err(format!("{}: reach_m goes from 4 to 1000", l.id));
        }
    }
    Ok(l)
}

/// The levels Settings offers, read once a run.
pub fn levels() -> &'static [AirLevel] {
    static LEVELS: std::sync::OnceLock<Vec<AirLevel>> = std::sync::OnceLock::new();
    LEVELS.get_or_init(|| {
        humanity_core::embedded_data::load_data_or_embedded(&humanity_core::storage::data_dir(), "air/levels.ron", |b| parse_levels(std::str::from_utf8(b).map_err(|e| e.to_string())?))
            .expect("the built-in air/levels.ron reads (a test reads it)")
    })
}

/// The level `id` names, or the default's.
pub fn level(id: &str) -> &'static AirLevel {
    let all = levels();
    all.iter().find(|l| l.id == id).or_else(|| all.iter().find(|l| l.id == DEFAULT_LEVEL)).expect("parse_levels wants the default")
}

/// Something that scatters light, and how it does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Haze {
    /// What it scatters of each colour, per metre.
    pub scatters: Vec3,
    /// What it takes, per metre: what it scatters and what it soaks up.
    pub takes: f32,
    /// How far it throws light forward, -1 to 1 (Henyey and Greenstein's g).
    pub forward: f32,
}

/// Smoke or steam going up from one place (render space).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plume {
    pub base: Vec3,
    pub up: Vec3,
    /// How wide it is where it starts (its radius) and how much wider it grows per metre up.
    pub radius_m: f32,
    pub widens: f32,
    pub height_m: f32,
    /// How far the wind carries it per metre up.
    pub lean: Vec3,
    pub rises_m_s: f32,
    /// The size of its billows where it starts, m.
    pub billow_m: f32,
    /// Where it starts.
    pub haze: Haze,
}

/// What is in the air this frame.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AirNow {
    /// The dust of every room; none in space.
    pub dust: Option<Haze>,
    /// How far weather fog throws light forward.
    pub fog_forward: f32,
    pub plumes: Vec<Plume>,
    /// The plumes' clock, s.
    pub seconds: f32,
}

/// Metres ahead at layer `k` of `deep` (lit_air.wgsl `air_ahead`).
pub fn ahead_at(k: f32, deep: u32, reach_m: f32) -> f32 {
    NEAR_M * (reach_m / NEAR_M).powf(k / deep as f32)
}

/// How much of the light turned aside goes `cos_a` from straight on, per steradian (Henyey and
/// Greenstein 1941; lit_air.wgsl `air_phase`).
#[cfg(test)]
fn phase(cos_a: f32, g: f32) -> f32 {
    let d = 1.0 + g * g - 2.0 * g * cos_a;
    (1.0 - g * g) / (4.0 * std::f32::consts::PI * d * d.sqrt())
}

/// What `p` scatters per metre at `at`, its billows left out (lit_air.wgsl `plume_scatters`, whose
/// billows average 1).
#[cfg(test)]
fn plume_at(p: &Plume, at: Vec3) -> f32 {
    let d = at - p.base;
    let h = d.dot(p.up);
    if h <= 0.0 || h >= p.height_m {
        return 0.0;
    }
    let r = p.radius_m + p.widens * h;
    let away = (d - p.up * h - p.lean * h).length_squared() / (r * r);
    if away > 4.0 {
        return 0.0;
    }
    let thin = p.radius_m / r;
    p.haze.scatters.y * thin * thin * (-2.0 * away).exp()
}

/// Light and what is left of the picture behind, after `layers` of (light per metre, taken per metre,
/// metres) front to back (lit_air_through.wgsl `cs_through`).
#[cfg(test)]
fn through(layers: &[(f32, f32, f32)]) -> (f32, f32) {
    layers.iter().fold((0.0, 1.0), |(sum, left), &(light, takes, thick)| {
        let passes = (-takes * thick).exp();
        let adds = if takes * thick > 1.0e-4 { light * (1.0 - passes) / takes.max(1.0e-9) } else { light * thick };
        (sum + adds * left, left * passes)
    })
}

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct PlumeRow {
    base: [f32; 4],
    up: [f32; 4],
    lean: [f32; 4],
    look: [f32; 4],
    colour: [f32; 4],
}

/// lit_air.wgsl `Air`.
#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct AirUniforms {
    right: [f32; 4],
    up: [f32; 4],
    ahead: [f32; 4],
    grid: [f32; 4],
    jitter: [f32; 4],
    dust: [f32; 4],
    ways: [f32; 4],
    weather: [f32; 4],
    plumes: [PlumeRow; PLUMES],
}

/// lit_air_through.wgsl `Through`.
#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct ThroughUniforms {
    grid: [f32; 4],
    view: [f32; 4],
    proj: [f32; 4],
    more: [f32; 4],
}

fn plume_row(p: &Plume) -> PlumeRow {
    let s = p.haze.scatters.y.max(1.0e-9);
    let row = |v: Vec3, w: f32| [v.x, v.y, v.z, w];
    PlumeRow {
        base: row(p.base, p.radius_m.max(0.01)),
        up: row(p.up, p.height_m),
        lean: row(p.lean, p.widens),
        look: [s, p.haze.forward, p.rises_m_s, p.billow_m.max(0.01)],
        // (Beside green, which stands for all three when the phases are mixed.)
        colour: row(p.haze.scatters / s, p.haze.takes / s),
    }
}

/// The first `n` of the sequence of [`super::taa::halton`] in the three directions, -0.5 to 0.5.
fn cell_jitter(frame: u32) -> [f32; 3] {
    let i = frame % 16 + 1;
    [2, 3, 5].map(|b| super::taa::halton(i, b) - 0.5)
}

/// The cells' module: the surface shader, whole, and lit_air.wgsl after it. The backend compiles only what
/// fs_air reaches.
fn source(surface: &str) -> String {
    format!("{surface}{CELLS_WGSL}")
}
const CELLS_WGSL: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/lit_air.wgsl"));
const THROUGH_WGSL: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/lit_air_through.wgsl"));

struct Pipelines {
    cells: wgpu::RenderPipeline,
    ground: wgpu::ComputePipeline,
    through: wgpu::ComputePipeline,
    over: wgpu::RenderPipeline,
}

struct Pictures {
    cells: (u32, u32, u32),
    flat: [wgpu::TextureView; 2],
    sums: wgpu::TextureView,
}

struct Ground {
    size: (u32, u32),
    view: wgpu::TextureView,
}

/// The air's state on the renderer.
#[derive(Default)]
pub struct LitAir {
    /// What is in the air (engine/air.rs, every frame).
    pub now: AirNow,
    /// The level in force (Settings, or the showcase pin): engine/air.rs.
    pub level: String,
    pipelines: Option<Pipelines>,
    format: Option<wgpu::TextureFormat>,
    building: Option<std::sync::mpsc::Receiver<Pipelines>>,
    layouts: Option<Layouts>,
    pictures: Option<Pictures>,
    ground: Option<Ground>,
    /// This frame's ground was kept.
    ground_now: bool,
    frame: u32,
    /// The flat picture written last frame holds the same cells as this frame's.
    before: bool,
}

struct Layouts {
    cells: wgpu::BindGroupLayout,
    through: wgpu::BindGroupLayout,
    air: wgpu::Buffer,
    sums: wgpu::Buffer,
    sampler: wgpu::Sampler,
}

fn texture_entry(binding: u32, visibility: wgpu::ShaderStages, sample_type: wgpu::TextureSampleType, view_dimension: wgpu::TextureViewDimension) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry { binding, visibility, ty: wgpu::BindingType::Texture { sample_type, view_dimension, multisampled: false }, count: None }
}
fn uniform_entry(binding: u32, visibility: wgpu::ShaderStages, size: usize) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility,
        ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: wgpu::BufferSize::new(size as u64) },
        count: None,
    }
}
fn store_entry(binding: u32, format: wgpu::TextureFormat, view_dimension: wgpu::TextureViewDimension) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::StorageTexture { access: wgpu::StorageTextureAccess::WriteOnly, format, view_dimension },
        count: None,
    }
}

impl Layouts {
    fn new(device: &wgpu::Device) -> Self {
        use wgpu::{ShaderStages as S, TextureSampleType as T, TextureViewDimension as D};
        let soft = T::Float { filterable: true };
        let sampler_entry = |binding, visibility| wgpu::BindGroupLayoutEntry { binding, visibility, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None };
        let buffer = |label, size: usize| {
            device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size: size as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false })
        };
        Self {
            cells: device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("lit_air_cells"),
                entries: &[uniform_entry(3, S::FRAGMENT, size_of::<AirUniforms>()), texture_entry(4, S::FRAGMENT, soft, D::D2), sampler_entry(5, S::FRAGMENT)],
            }),
            // Every step's group is made to this one shape: what a step does not use is bound all the same,
            // but the two that are written cannot be read in the same pass, so they have groups of their own.
            through: device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("lit_air_over"),
                entries: &[
                    uniform_entry(0, S::FRAGMENT, size_of::<ThroughUniforms>()),
                    texture_entry(3, S::FRAGMENT, soft, D::D3),
                    sampler_entry(4, S::FRAGMENT),
                    texture_entry(5, S::FRAGMENT, T::Depth, D::D2),
                    texture_entry(7, S::FRAGMENT, T::Float { filterable: false }, D::D2),
                ],
            }),
            air: buffer("lit_air_cells", size_of::<AirUniforms>()),
            sums: buffer("lit_air_sums", size_of::<ThroughUniforms>()),
            sampler: device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("lit_air"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            }),
        }
    }
    fn ground_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
        use wgpu::{ShaderStages as S, TextureSampleType as T, TextureViewDimension as D};
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("lit_air_ground"),
            entries: &[
                uniform_entry(0, S::COMPUTE, size_of::<ThroughUniforms>()),
                texture_entry(5, S::COMPUTE, T::Depth, D::D2),
                store_entry(6, wgpu::TextureFormat::R32Float, D::D2),
            ],
        })
    }
    fn sums_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
        use wgpu::{ShaderStages as S, TextureSampleType as T, TextureViewDimension as D};
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("lit_air_sums"),
            entries: &[
                uniform_entry(0, S::COMPUTE, size_of::<ThroughUniforms>()),
                texture_entry(1, S::COMPUTE, T::Float { filterable: true }, D::D2),
                store_entry(2, wgpu::TextureFormat::Rgba16Float, D::D3),
            ],
        })
    }
}

fn picture(device: &wgpu::Device, label: &str, size: (u32, u32, u32), format: wgpu::TextureFormat, dimension: wgpu::TextureDimension, usage: wgpu::TextureUsages) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: size.2 },
            mip_level_count: 1,
            sample_count: 1,
            dimension,
            format,
            usage: usage | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&Default::default())
}

const FLAT_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

/// All four pipelines. Slow (a second or more): on a thread of its own.
fn build(device: &wgpu::Device, scene_format: wgpu::TextureFormat, camera: &wgpu::BindGroupLayout, textures: &wgpu::BindGroupLayout) -> Pipelines {
    let layouts = Layouts::new(device);
    let module = |label, source: String| device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(label), source: wgpu::ShaderSource::Wgsl(source.into()) });
    let layout = |groups: &[Option<&wgpu::BindGroupLayout>]| device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("lit_air"), bind_group_layouts: groups, immediate_size: 0 });
    let cells = module("lit_air", source(&shader_loader::boot_pbr_source()));
    let after = module("lit_air_through", super::tone_curve::with_curve(THROUGH_WGSL));
    let full_screen = |label, layout: &wgpu::PipelineLayout, module: &wgpu::ShaderModule, vs: &str, fs: &str, format, blend| {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(layout),
            vertex: wgpu::VertexState { module, entry_point: Some(vs), buffers: &[], compilation_options: Default::default() },
            fragment: Some(wgpu::FragmentState {
                module,
                entry_point: Some(fs),
                targets: &[Some(wgpu::ColorTargetState { format, blend, write_mask: wgpu::ColorWrites::ALL })],
                compilation_options: Default::default(),
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        })
    };
    let compute = |label, group: &wgpu::BindGroupLayout, entry: &str| {
        device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some(label),
            layout: Some(&layout(&[Some(group)])),
            module: &after,
            entry_point: Some(entry),
            compilation_options: Default::default(),
            cache: None,
        })
    };
    use wgpu::{BlendComponent, BlendFactor as F, BlendOperation::Add};
    let over = wgpu::BlendState {
        color: BlendComponent { src_factor: F::One, dst_factor: F::SrcAlpha, operation: Add },
        alpha: BlendComponent { src_factor: F::Zero, dst_factor: F::One, operation: Add },
    };
    Pipelines {
        cells: full_screen("lit_air_cells", &layout(&[Some(camera), Some(&layouts.cells), None, Some(textures)]), &cells, "vs_air", "fs_air", FLAT_FORMAT, None),
        ground: compute("lit_air_ground", &Layouts::ground_layout(device), "cs_ground"),
        through: compute("lit_air_sums", &Layouts::sums_layout(device), "cs_through"),
        over: full_screen("lit_air_over", &layout(&[Some(&layouts.through)]), &after, "vs_over", "fs_over", scene_format, Some(over)),
    }
}

impl LitAir {
    /// The video memory it holds now.
    pub fn vram_bytes(&self) -> u64 {
        let ground = self.ground.as_ref().map_or(0, |g| 4 * u64::from(g.size.0) * u64::from(g.size.1));
        self.pictures.as_ref().map_or(0, |_| level(&self.level).bytes()) + ground
    }
}

impl Renderer {
    /// Nothing in the air to show this frame, or no lamp nor Sun to show it by.
    fn air_idle(&self) -> bool {
        let fog = self.aerial_sigma > 2.0e-4;
        !level(&self.lit_air.level).on() || (self.lit_air.now.dust.is_none() && self.lit_air.now.plumes.is_empty() && !fog)
    }

    /// Get the pipelines and the pictures ready. False while they are not.
    fn air_ready(&mut self) -> bool {
        let format = self.scene_format();
        if self.lit_air.format != Some(format) {
            self.lit_air.pipelines = None;
            self.lit_air.building = None;
            self.lit_air.format = Some(format);
        }
        if self.lit_air.pipelines.is_none() {
            let Some(rx) = &self.lit_air.building else {
                let (tx, rx) = std::sync::mpsc::channel();
                let (device, camera, textures) = (self.device.clone(), self.pipeline.camera_bind_group_layout.clone(), self.pipeline.texture_bind_group_layout.clone());
                std::thread::Builder::new()
                    .name("lit-air-shaders".into())
                    .spawn(move || {
                        let _ = tx.send(build(&device, format, &camera, &textures));
                    })
                    .expect("a thread for the air's shaders");
                self.lit_air.building = Some(rx);
                return false;
            };
            match rx.try_recv() {
                Ok(p) => {
                    self.lit_air.pipelines = Some(p);
                    self.lit_air.building = None;
                }
                Err(_) => return false,
            }
        }
        if self.lit_air.layouts.is_none() {
            self.lit_air.layouts = Some(Layouts::new(&self.device));
        }
        let l = level(&self.lit_air.level);
        if self.lit_air.pictures.as_ref().is_none_or(|p| p.cells != l.cells) {
            let (w, h) = l.flat();
            let flat = || picture(&self.device, "lit_air_cells", (w, h, 1), FLAT_FORMAT, wgpu::TextureDimension::D2, wgpu::TextureUsages::RENDER_ATTACHMENT);
            self.lit_air.pictures = Some(Pictures {
                cells: l.cells,
                flat: [flat(), flat()],
                sums: picture(&self.device, "lit_air_sums", l.cells, FLAT_FORMAT, wgpu::TextureDimension::D3, wgpu::TextureUsages::STORAGE_BINDING),
            });
            self.lit_air.before = false;
        }
        true
    }

    /// Keep how far off a planet's ground is, before the scene pass clears its depth. Call after the
    /// celestial passes; `ground` is false where there is none near enough to matter.
    pub fn air_keep_ground(&mut self, camera: &Camera, ground: bool) {
        self.lit_air.ground_now = false;
        if self.air_idle() {
            // Off: give the memory back (Settings says what Off costs: nothing).
            if !level(&self.lit_air.level).on() {
                self.lit_air.pictures = None;
                self.lit_air.ground = None;
            }
            self.lit_air.before = false;
            return;
        }
        if !self.air_ready() {
            return;
        }
        let size = (self.config.width.max(1).div_ceil(2), self.config.height.max(1).div_ceil(2));
        if self.lit_air.ground.as_ref().is_none_or(|g| g.size != size) {
            let view = picture(&self.device, "lit_air_ground", (size.0, size.1, 1), wgpu::TextureFormat::R32Float, wgpu::TextureDimension::D2, wgpu::TextureUsages::STORAGE_BINDING);
            self.lit_air.ground = Some(Ground { size, view });
        }
        // One write for the frame's two later steps as well: they read the same block.
        let u = self.through_uniforms(camera, ground);
        let (Some(layouts), Some(p), Some(kept)) = (&self.lit_air.layouts, &self.lit_air.pipelines, &self.lit_air.ground) else { return };
        self.queue.write_buffer(&layouts.sums, 0, bytemuck::bytes_of(&u));
        if !ground {
            return;
        }
        let group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("lit_air_ground"),
            layout: &p.ground.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: layouts.sums.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::TextureView(&self.depth_view) },
                wgpu::BindGroupEntry { binding: 6, resource: wgpu::BindingResource::TextureView(&kept.view) },
            ],
        });
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("lit_air_ground") });
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("lit_air_ground"), timestamp_writes: self.compute_pass_timer("gpu.lit_air_ground") });
            pass.set_pipeline(&p.ground);
            pass.set_bind_group(0, &group, &[]);
            pass.dispatch_workgroups(size.0.div_ceil(8), size.1.div_ceil(8), 1);
        }
        self.queue.submit([encoder.finish()]);
        self.lit_air.ground_now = true;
    }

    fn through_uniforms(&self, camera: &Camera, ground: bool) -> ThroughUniforms {
        let l = level(&self.lit_air.level);
        let (scene, sky) = (camera.projection_matrix(), camera.celestial_projection());
        ThroughUniforms {
            grid: [l.cells.0 as f32, l.cells.1 as f32, l.cells.2 as f32, TILES as f32],
            view: [NEAR_M, l.reach_m, 1.0 / scene.x_axis.x, 1.0 / scene.y_axis.y],
            proj: [scene.z_axis.z, scene.w_axis.z, sky.z_axis.z, sky.w_axis.z],
            more: [camera.exposure, self.aerial_sigma, f32::from(u8::from(ground)), 0.0],
        }
    }

    /// Light the cells, add them up and lay them over `view`. Call when the scene and its see-through
    /// things are drawn, before the anti-aliasing resolve.
    pub fn render_lit_air_onto(&mut self, camera: &Camera, view: &wgpu::TextureView) {
        humanity_core::frame_costs::set_vram("vram.lit_air", self.lit_air.vram_bytes());
        let flat_view = camera.projection_matrix().w_axis.w > 0.5; // orthographic: a drawing, not an eye
        if self.air_idle() || flat_view || self.lit_air.pipelines.is_none() {
            self.lit_air.before = false;
            return;
        }
        let taa = self.taa.now.get();
        // With no anti-aliasing over frames to smooth it, each frame stands alone and nothing is jittered.
        let kept = if self.lit_air.before && taa.live && !taa.reset && humanity_core::reuse::enabled() { KEPT } else { 0.0 };
        let keeps = taa.live && humanity_core::reuse::enabled();
        self.lit_air.frame = self.lit_air.frame.wrapping_add(1);
        let l = level(&self.lit_air.level);
        let vm = camera.view_matrix();
        let axis = |i: usize| Vec3::new(vm.row(i).x, vm.row(i).y, vm.row(i).z);
        let proj = camera.projection_matrix();
        let row = |v: Vec3, w: f32| [v.x, v.y, v.z, w];
        let j = if keeps { cell_jitter(self.lit_air.frame) } else { [0.0; 3] };
        let now = &self.lit_air.now;
        let dust = now.dust.unwrap_or(Haze { scatters: Vec3::ZERO, takes: 0.0, forward: 0.0 });
        let mut plumes = [PlumeRow::zeroed(); PLUMES];
        for (r, p) in plumes.iter_mut().zip(&now.plumes) {
            *r = plume_row(p);
        }
        let u = AirUniforms {
            right: row(axis(0) / proj.x_axis.x, NEAR_M),
            up: row(axis(1) / proj.y_axis.y, l.reach_m),
            ahead: row(-axis(2), kept),
            grid: [l.cells.0 as f32, l.cells.1 as f32, l.cells.2 as f32, TILES as f32],
            jitter: [j[0], j[1], j[2], now.seconds],
            dust: row(dust.scatters, dust.takes),
            ways: [dust.forward, now.fog_forward, now.plumes.len().min(PLUMES) as f32, f32::from(u8::from(l.lamp_shadows))],
            weather: [self.aerial_sigma, 0.0, 0.0, 0.0],
            plumes,
        };
        let (Some(layouts), Some(p), Some(pictures), Some(ground)) = (&self.lit_air.layouts, &self.lit_air.pipelines, &self.lit_air.pictures, &self.lit_air.ground) else { return };
        self.queue.write_buffer(&layouts.air, 0, bytemuck::bytes_of(&u));
        // The scene's own camera block, whatever was drawn last.
        self.queue.write_buffer(&self.camera_buffer, 0, bytemuck::bytes_of(&self.transparent_uniform(camera, false)));
        let at = (self.lit_air.frame & 1) as usize;
        let view_of = |v| wgpu::BindingResource::TextureView(v);
        let cells = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("lit_air_cells"),
            layout: &layouts.cells,
            entries: &[
                wgpu::BindGroupEntry { binding: 3, resource: layouts.air.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 4, resource: view_of(&pictures.flat[1 - at]) },
                wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::Sampler(&layouts.sampler) },
            ],
        });
        let sums = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("lit_air_sums"),
            layout: &p.through.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: layouts.sums.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: view_of(&pictures.flat[at]) },
                wgpu::BindGroupEntry { binding: 2, resource: view_of(&pictures.sums) },
            ],
        });
        let over = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("lit_air_over"),
            layout: &layouts.through,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: layouts.sums.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 3, resource: view_of(&pictures.sums) },
                wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::Sampler(&layouts.sampler) },
                wgpu::BindGroupEntry { binding: 5, resource: view_of(&self.depth_view) },
                wgpu::BindGroupEntry { binding: 7, resource: view_of(&ground.view) },
            ],
        });
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("lit_air") });
        let onto = |view, load| Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load, store: wgpu::StoreOp::Store } });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("lit_air_cells"),
                timestamp_writes: self.pass_timer("gpu.lit_air"),
                color_attachments: &[onto(&pictures.flat[at], wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT))],
                ..Default::default()
            });
            pass.set_pipeline(&p.cells);
            pass.set_bind_group(0, &self.camera_bind_group, &[]);
            pass.set_bind_group(1, &cells, &[]);
            pass.set_bind_group(3, &self.default_texture_bind_group, &[]);
            pass.draw(0..3, 0..1);
        }
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("lit_air_sums"), timestamp_writes: self.compute_pass_timer("gpu.lit_air_sums") });
            pass.set_pipeline(&p.through);
            pass.set_bind_group(0, &sums, &[]);
            pass.dispatch_workgroups(l.cells.0.div_ceil(8), l.cells.1.div_ceil(8), 1);
        }
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("lit_air_over"),
                timestamp_writes: self.pass_timer("gpu.lit_air_over"),
                color_attachments: &[onto(view, wgpu::LoadOp::Load)],
                ..Default::default()
            });
            pass.set_pipeline(&p.over);
            pass.set_bind_group(0, &over, &[]);
            pass.draw(0..3, 0..1);
        }
        self.queue.submit([encoder.finish()]);
        self.lit_air.before = keeps;
    }
}

#[cfg(test)]
#[path = "lit_air_tests.rs"]
mod tests;
