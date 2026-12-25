//! THE SEA'S WAVES ON THE GRAPHICS CARD (2026-12-23; docs/design/sea-waves.md): every frame, four squares of water of
//! different sizes, 256 by 256 points each, worked out by assets/shaders/sea_waves.wgsl from the numbers of
//! `humanity_terrain::sea_waves`, which also tells what floats how high the same water stands.
//!
//! The megashader reads one texture of twelve layers (group 3, binding 15; pbr/94-sea-waves.wgsl): how far the water of
//! each size has moved this frame, the same for the last frame (for the motion of the picture), and its slopes; each
//! with smaller copies for water that is far away.

use super::Renderer;
use bytemuck::{Pod, Zeroable};
use humanity_terrain::sea_waves::{SeaWaves, N, ROUND_S, SIZES};

const WGSL: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/sea_waves.wgsl"));
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const LAYERS: u32 = 3 * SIZES as u32;
/// The full size and this many smaller copies, each half the last: past the seventh a wave is one flat colour.
const LEVELS: u32 = 7;
const POINTS: u64 = (SIZES * N * N) as u64;

/// sea_waves.wgsl `SeaNow`.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct SeaNow {
    sea: humanity_terrain::sea_waves::Sea,
    clock: [f32; 4],
    turn: [f32; 4],
    size: [[f32; 4]; SIZES],
}

/// The texture the megashader reads: made with the renderer, a calm sea until the first waves are worked out.
pub struct SeaPicture {
    pub texture: wgpu::Texture,
    pub all: wgpu::TextureView,
}

impl SeaPicture {
    pub fn new(device: &wgpu::Device) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Sea waves"),
            size: wgpu::Extent3d { width: N as u32, height: N as u32, depth_or_array_layers: LAYERS },
            mip_level_count: LEVELS,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            // COPY_SRC: the tests read it back.
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let all = texture.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() });
        Self { texture, all }
    }

    fn level(&self, level: u32) -> wgpu::TextureView {
        self.texture.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            base_mip_level: level,
            mip_level_count: Some(1),
            ..Default::default()
        })
    }
}

/// The five steps and what they are bound by.
struct Steps {
    share: wgpu::ComputePipeline,
    waves: wgpu::ComputePipeline,
    rows: wgpu::ComputePipeline,
    columns: wgpu::ComputePipeline,
    smaller: wgpu::ComputePipeline,
    sea_layout: wgpu::BindGroupLayout,
    smaller_layout: wgpu::BindGroupLayout,
}

impl Steps {
    /// Slow (the shader compiler): on a thread of its own.
    fn new(device: &wgpu::Device) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("sea_waves"), source: wgpu::ShaderSource::Wgsl(WGSL.into()) });
        let buffer = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer { ty, has_dynamic_offset: false, min_binding_size: None },
            count: None,
        };
        let work = wgpu::BufferBindingType::Storage { read_only: false };
        let write = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::StorageTexture { access: wgpu::StorageTextureAccess::WriteOnly, format: FORMAT, view_dimension: wgpu::TextureViewDimension::D2Array },
            count: None,
        };
        let sea_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("sea_waves"),
            entries: &[buffer(0, wgpu::BufferBindingType::Uniform), buffer(1, work), buffer(2, work), buffer(3, work), buffer(4, work), write(5)],
        });
        let smaller_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("sea_waves_smaller"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2Array,
                        multisampled: false,
                    },
                    count: None,
                },
                write(1),
            ],
        });
        let pipeline = |entry: &str, groups: &[Option<&wgpu::BindGroupLayout>]| {
            let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("sea_waves"), bind_group_layouts: groups, immediate_size: 0 });
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(entry),
                layout: Some(&layout),
                module: &module,
                entry_point: Some(entry),
                // Each round of the transform writes a whole row before it reads one.
                compilation_options: wgpu::PipelineCompilationOptions { zero_initialize_workgroup_memory: false, ..Default::default() },
                cache: None,
            })
        };
        Self {
            share: pipeline("cs_share", &[Some(&sea_layout)]),
            waves: pipeline("cs_waves", &[Some(&sea_layout)]),
            rows: pipeline("cs_rows", &[Some(&sea_layout)]),
            columns: pipeline("cs_columns", &[Some(&sea_layout)]),
            smaller: pipeline("cs_smaller", &[None, Some(&smaller_layout)]),
            sea_layout,
            smaller_layout,
        }
    }
}

/// The water being worked out: 21 MB, held only while the real waves are on.
struct Water {
    now: wgpu::Buffer,
    group: wgpu::BindGroup,
    smaller: Vec<wgpu::BindGroup>,
    bytes: u64,
    /// Whose random numbers are in it, and which making of the sea (`SeaWaves::made`).
    seed: u64,
    made: Option<u64>,
}

impl Water {
    fn new(device: &wgpu::Device, queue: &wgpu::Queue, steps: &Steps, picture: &SeaPicture, sea: &SeaWaves) -> Self {
        let buffer = |label, bytes: u64, usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size: bytes, usage, mapped_at_creation: false });
        let work = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST;
        let now = buffer("Sea now", size_of::<SeaNow>() as u64, wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST);
        let waves = buffer("Sea wave table", 16 * POINTS, work);
        let (a, b) = (buffer("Sea work a", 16 * POINTS, work), buffer("Sea work b", 16 * POINTS, work));
        let foam = buffer("Sea foam", 4 * POINTS, work);
        let table: Vec<[f32; 4]> = sea.table.iter().map(|&[x, y]| [x, y, 0.0, 0.0]).collect();
        queue.write_buffer(&waves, 0, bytemuck::cast_slice(&table));
        let levels: Vec<wgpu::TextureView> = (0..LEVELS).map(|l| picture.level(l)).collect();
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("sea_waves"),
            layout: &steps.sea_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: now.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: waves.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 2, resource: a.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 3, resource: b.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 4, resource: foam.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::TextureView(&levels[0]) },
            ],
        });
        let smaller = levels
            .windows(2)
            .map(|w| {
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("sea_waves_smaller"),
                    layout: &steps.smaller_layout,
                    entries: &[
                        wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&w[0]) },
                        wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&w[1]) },
                    ],
                })
            })
            .collect();
        let bytes = [&now, &waves, &a, &b, &foam].iter().map(|x| x.size()).sum();
        Self { now, group, smaller, bytes, seed: sea.seed, made: None }
    }
}

/// The waves' state on the renderer.
#[derive(Default)]
pub struct SeaWater {
    steps: Option<Steps>,
    building: Option<std::sync::mpsc::Receiver<Steps>>,
    water: Option<Water>,
    /// Which half of the movement layers is this frame's.
    turn: u32,
    /// The last frame's half holds the last frame.
    before: bool,
    /// A rig's word on whether these waves are drawn, over the setting's.
    pub pin: Option<bool>,
}

/// All five steps for one frame.
fn encode(pass: &mut wgpu::ComputePass<'_>, steps: &Steps, water: &Water, shares: bool) {
    let n = N as u32;
    let sizes = SIZES as u32;
    pass.set_bind_group(0, &water.group, &[]);
    if shares {
        pass.set_pipeline(&steps.share);
        pass.dispatch_workgroups(n / 8, n / 8, sizes);
    }
    pass.set_pipeline(&steps.waves);
    pass.dispatch_workgroups(n / 8, n / 8, sizes);
    pass.set_pipeline(&steps.rows);
    pass.dispatch_workgroups(n, sizes, 1);
    pass.set_pipeline(&steps.columns);
    pass.dispatch_workgroups(n, sizes, 1);
    pass.set_pipeline(&steps.smaller);
    for (i, group) in water.smaller.iter().enumerate() {
        let side = (n >> (i + 1)).div_ceil(8);
        pass.set_bind_group(1, group, &[]);
        pass.dispatch_workgroups(side, side, LAYERS);
    }
}

fn sea_now(sea: &SeaWaves, step_s: f32, turn: u32, before: bool) -> SeaNow {
    let breaks = sea.breaks_at();
    SeaNow {
        sea: sea.sea,
        clock: [sea.round, step_s, sea.look.sideways, sea.look.foam_s],
        turn: [turn as f32, if before { 0.0 } else { 1.0 }, ROUND_S as f32, 0.0],
        size: std::array::from_fn(|c| {
            let (shortest, longest) = sea.look.band(c);
            [sea.look.sizes[c].every_m, shortest, longest, breaks[c]]
        }),
    }
}

impl Renderer {
    /// Work out this frame's sea, `step_s` seconds after the last. None: there is none to see, or the simple waves are
    /// chosen, and the memory goes back. Gives which half of the movement layers is this frame's, once there is one.
    pub fn work_out_sea(&mut self, sea: Option<(&SeaWaves, f32)>) -> Option<u32> {
        let mut w = std::mem::take(&mut self.sea_water);
        let turn = sea.and_then(|(sea, step_s)| self.work_out(&mut w, sea, step_s));
        if turn.is_none() {
            w.before = false;
            if sea.is_none() {
                w.water = None;
            }
        }
        self.sea_water = w;
        humanity_core::frame_costs::set_vram("vram.sea_waves", self.sea_waves_vram_bytes());
        turn
    }

    /// The video memory of the waves: the texture the megashader reads, and the water being worked out.
    pub fn sea_waves_vram_bytes(&self) -> u64 {
        super::gpu_costs::texture_bytes(&self.sea_picture.texture) + self.sea_water.water.as_ref().map_or(0, |w| w.bytes)
    }

    fn work_out(&self, w: &mut SeaWater, sea: &SeaWaves, step_s: f32) -> Option<u32> {
        let _cost = humanity_core::frame_costs::stage("cpu.sea_waves");
        if w.steps.is_none() {
            let Some(rx) = &w.building else {
                let (tx, rx) = std::sync::mpsc::channel();
                let device = self.device.clone();
                std::thread::Builder::new()
                    .name("sea-wave-shaders".into())
                    .spawn(move || {
                        let _ = tx.send(Steps::new(&device));
                    })
                    .expect("a thread for the waves' shaders");
                w.building = Some(rx);
                return None;
            };
            (w.steps, w.building) = (Some(rx.try_recv().ok()?), None);
        }
        let steps = w.steps.as_ref()?;
        if w.water.as_ref().is_none_or(|x| x.seed != sea.seed) {
            w.water = Some(Water::new(&self.device, &self.queue, steps, &self.sea_picture, sea));
            w.before = false;
        }
        let water = w.water.as_mut()?;
        w.turn = 1 - w.turn;
        self.queue.write_buffer(&water.now, 0, bytemuck::bytes_of(&sea_now(sea, step_s, w.turn, w.before)));
        let shares = water.made != Some(sea.made);
        water.made = Some(sea.made);
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("sea_waves") });
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("sea_waves"), timestamp_writes: self.compute_pass_timer("gpu.sea_waves") });
            encode(&mut pass, steps, water, shares);
        }
        self.queue.submit([encoder.finish()]);
        w.before = true;
        Some(w.turn)
    }
}

#[cfg(all(test, feature = "native"))]
#[path = "sea_waves_tests.rs"]
mod tests;
