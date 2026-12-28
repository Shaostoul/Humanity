//! One pool of particles on the graphics card, shared by every effect that is playing (2026-12-22,
//! docs/design/visual-effects.md, block 2; the shaders are particle_pool.wgsl and
//! particle_sprites.wgsl, and particle_pool.wgsl's header says how a particle is born and ends).
//!
//! The processor keeps no particle. For each running effect (a SOURCE) it says once a frame where
//! it is, how many are born and what light falls on it ([`Source`]), and the card does the rest: one
//! step for them all, then one draw for each source, farthest first.
//!
//! ROOM. The slots are handed out in blocks of [`BLOCK`] ([`Blocks`]). A source asks for as many as it
//! can have alive at once, so a new particle never takes the place of one still in the air. A pool
//! with no room left grows, up to [`MOST_BLOCKS`]; past that a source gets what is left
//! (`Blocks::take_up_to`) and shows fewer, and the log says so once.

use super::hand_in::TakesWork;
use bytemuck::{Pod, Zeroable};
use glam::Vec3;

use super::effect_pictures::Pictures;
use super::light::{falloff, RoomLight};
use super::tone_curve::with_curve;

/// Slots in a block; `@workgroup_size` in the shader.
pub const BLOCK: u32 = 64;
/// Blocks a new pool has: 16,384 particles, 1.3 MB on the card.
const FIRST_BLOCKS: u32 = 256;
/// The most: 262,144 particles, 21 MB.
pub const MOST_BLOCKS: u32 = 4096;
/// The most that one source gets, so that a snowstorm leaves room for what starts in it.
const MOST_FOR_ONE: u32 = MOST_BLOCKS / 4 * 3;
/// Whose block nobody has.
const NOBODY: u32 = u32::MAX;

/// A particle on the card: place, age, speed, life (`Particle` in the shader).
const STATE_BYTES: u64 = 32;
/// A particle as it is drawn: 12 words (`SPRITE_WORDS`).
const SPRITE_BYTES: u64 = 48;

/// One running effect, as the card reads it. The fields are said at `Source` in particle_pool.wgsl,
/// which must keep this order; a test walks both.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct Source {
    pub origin_radius: [f32; 4],
    pub dir_spread: [f32; 4],
    pub gravity_dt: [f32; 4],
    pub speed_life: [f32; 4],
    pub turn: [f32; 4],
    pub step_streak: [f32; 4],
    pub shift: [f32; 4],
    pub floor: [f32; 4],
    pub air: [f32; 4],
    pub lit: [f32; 4],
    pub look: [f32; 4],
    pub slots: [u32; 4],
    pub births: [u32; 4],
    pub colors: [[f32; 4]; 8],
    pub sizes: [f32; 8],
}

/// A run of blocks handed to a source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Run {
    pub block: u32,
    pub blocks: u32,
}

impl Run {
    pub fn first(self) -> u32 {
        self.block * BLOCK
    }

    pub fn slots(self) -> u32 {
        self.blocks * BLOCK
    }
}

/// Who has which block. First fit: the lowest run of free blocks that is long enough, so the pool
/// stays packed at its start and the step's dispatch short.
#[derive(Clone, Debug, Default)]
pub struct Blocks {
    taken: Vec<bool>,
}

impl Blocks {
    /// Hand out room for `slots` particles; None when there is no run that long even in a pool grown
    /// to its most.
    pub fn take(&mut self, slots: u32) -> Option<Run> {
        let n = slots.div_ceil(BLOCK).max(1) as usize;
        let mut from = 0;
        let mut at = None;
        for i in 0..self.taken.len() {
            if self.taken[i] {
                from = i + 1;
            } else if i + 1 - from == n {
                at = Some(from);
                break;
            }
        }
        // None free: on from the end, over whatever is free there already.
        let at = at.unwrap_or(from);
        if at + n > MOST_BLOCKS as usize {
            return None;
        }
        if self.taken.len() < at + n {
            self.taken.resize(at + n, false);
        }
        self.taken[at..at + n].fill(true);
        Some(Run { block: at as u32, blocks: n as u32 })
    }

    /// `take`, or as much of it as one may have (`MOST_FOR_ONE`) and as there is in one piece; None when the
    /// pool is full to the last block.
    pub fn take_up_to(&mut self, slots: u32) -> Option<Run> {
        let mut want = slots.min(MOST_FOR_ONE * BLOCK);
        loop {
            match self.take(want) {
                None if want > BLOCK => want = want * 3 / 4,
                run => return run,
            }
        }
    }

    pub fn give_back(&mut self, run: Run) {
        self.taken[run.block as usize..(run.block + run.blocks) as usize].fill(false);
        while self.taken.last() == Some(&false) {
            self.taken.pop();
        }
    }

    /// Up to the last block anyone has.
    pub fn used(&self) -> u32 {
        self.taken.len() as u32
    }
}

/// Where a lamp's light comes from for a place: the nearest point of a strip, or the lamp itself.
pub fn shines_from(l: &RoomLight, at: Vec3) -> Vec3 {
    if l.cos_outer >= -1.5 {
        return l.pos;
    }
    let ab = l.dir - l.pos;
    l.pos + ab * ((at - l.pos).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0)
}

/// The lamps' and the sky's light at a place, one number for each colour: the main shader's own
/// falloff (80-fragment-shared.wgsl), for something with no side of its own, so with no angle. The
/// room's shadows are not asked: a puff of smoke behind a crate is lit as the crate's front is.
pub fn light_at(at: Vec3, lamps: &[RoomLight], sky: [f32; 3]) -> [f32; 3] {
    let mut out = Vec3::from_array(sky);
    for l in lamps {
        let to = shines_from(l, at) - at;
        let d = to.length();
        if d >= l.range {
            continue;
        }
        let mut a = l.intensity * falloff(d, l.range);
        if l.cos_outer > -1.0 {
            let c = l.dir.dot(-to / d.max(0.001));
            let t = ((c - l.cos_outer) / (l.cos_inner - l.cos_outer).max(1e-4)).clamp(0.0, 1.0);
            a *= t * t * (3.0 - 2.0 * t);
        }
        // Over pi, as a plain wall gives back what falls on it.
        out += Vec3::from_array(l.color) * (a * std::f32::consts::FRAC_1_PI);
    }
    out.to_array()
}

/// Eight evenly spaced steps through a list of any length, as the card reads a colour or a size over
/// a particle's life. An empty list is nothing at all.
pub fn eight<const N: usize>(keys: &[[f32; N]]) -> [[f32; N]; 8] {
    let mut out = [[0.0; N]; 8];
    let Some(last) = keys.len().checked_sub(1) else { return out };
    for (i, o) in out.iter_mut().enumerate() {
        let x = i as f32 / 7.0 * last as f32;
        let (a, b) = (keys[x as usize], keys[(x as usize + 1).min(last)]);
        for k in 0..N {
            o[k] = a[k] + (b[k] - a[k]) * x.fract();
        }
    }
    out
}

/// One source's draw, in the order given.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Draw {
    pub run: Run,
    /// How far from the eye it is, for its place among everything else that is drawn.
    pub away: f32,
    /// Drawn in a pass of its own, so the frame's timers read what it costs (the effects row).
    pub measured: bool,
}

/// The pool's things on the graphics card.
pub struct ParticlePool {
    blocks: u32,
    state: wgpu::Buffer,
    sprites: wgpu::Buffer,
    owners: wgpu::Buffer,
    sources: wgpu::Buffer,
    sources_cap: usize,
    frame: wgpu::Buffer,
    /// The sky's picture with the sums of its light (renderer/sky_view.rs).
    sky: wgpu::TextureView,
    step_layout: wgpu::BindGroupLayout,
    step_group: Option<wgpu::BindGroup>,
    step: wgpu::ComputePipeline,
    draw_layout: wgpu::BindGroupLayout,
    draw: wgpu::RenderPipeline,
    view: wgpu::Buffer,
    sampler: wgpu::Sampler,
    pictures: wgpu::TextureView,
    /// Which reading of the folder those are, and what they take on the card.
    pictures_read: u32,
    pictures_bytes: u64,
    salt: u32,
}

fn buffer(device: &wgpu::Device, label: &str, size: u64, usage: wgpu::BufferUsages) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size, usage, mapped_at_creation: false })
}

fn entry(binding: u32, visibility: wgpu::ShaderStages, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry { binding, visibility, ty, count: None }
}

fn whole(ty: wgpu::BufferBindingType) -> wgpu::BindingType {
    wgpu::BindingType::Buffer { ty, has_dynamic_offset: false, min_binding_size: None }
}

const STORED: wgpu::BufferUsages = wgpu::BufferUsages::STORAGE.union(wgpu::BufferUsages::COPY_DST).union(wgpu::BufferUsages::COPY_SRC);

impl ParticlePool {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat, camera: &wgpu::BindGroupLayout, sky: &wgpu::TextureView) -> Self {
        // The plain soft dot, until the folder's own are shown (`show`).
        let dot = Pictures::default();
        use wgpu::{BufferBindingType as B, ShaderStages as S};
        let shader = |label, text: String| device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(label), source: wgpu::ShaderSource::Wgsl(text.into()) });
        let step_shader = shader("Particle pool step", include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/particle_pool.wgsl")).into());
        let draw_shader = shader("Particle pool draw", with_curve(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/particle_sprites.wgsl"))));
        let step_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Particle pool step"),
            entries: &[
                entry(0, S::COMPUTE, whole(B::Uniform)),
                entry(1, S::COMPUTE, whole(B::Storage { read_only: true })),
                entry(2, S::COMPUTE, whole(B::Storage { read_only: true })),
                entry(3, S::COMPUTE, whole(B::Storage { read_only: false })),
                entry(4, S::COMPUTE, whole(B::Storage { read_only: false })),
                entry(5, S::COMPUTE, wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: false }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }),
            ],
        });
        let step = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("Particle pool step"),
            layout: Some(&device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("Particle pool step"), bind_group_layouts: &[Some(&step_layout)], immediate_size: 0 })),
            module: &step_shader,
            entry_point: Some("cs_main"),
            compilation_options: Default::default(),
            cache: None,
        });
        let picture = |sample_type, view_dimension| wgpu::BindingType::Texture { sample_type, view_dimension, multisampled: false };
        let draw_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Particle pool draw"),
            entries: &[
                entry(0, S::VERTEX_FRAGMENT, whole(B::Uniform)),
                entry(1, S::FRAGMENT, picture(wgpu::TextureSampleType::Float { filterable: true }, wgpu::TextureViewDimension::D2Array)),
                entry(2, S::FRAGMENT, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
                entry(3, S::FRAGMENT, picture(wgpu::TextureSampleType::Depth, wgpu::TextureViewDimension::D2)),
            ],
        });
        let draw = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Particle pool draw"),
            layout: Some(&device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("Particle pool draw"), bind_group_layouts: &[Some(camera), Some(&draw_layout)], immediate_size: 0 })),
            vertex: wgpu::VertexState {
                module: &draw_shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: SPRITE_BYTES,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32, 2 => Float16x4, 3 => Float32x3, 4 => Float16x2, 5 => Float32, 6 => Float16x2],
                })],
            },
            fragment: Some(wgpu::FragmentState {
                module: &draw_shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    // What comes out is already light times how solid it is (particle_sprites.wgsl).
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleStrip, ..Default::default() },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                // Read here and by the shader in the same pass, so never written.
                depth_write_enabled: Some(false),
                depth_compare: Some(wgpu::CompareFunction::Greater),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Particle pictures"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        let uniform = wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST;
        Self {
            blocks: FIRST_BLOCKS,
            state: buffer(device, "Particle pool state", Self::slots(FIRST_BLOCKS) * STATE_BYTES, STORED),
            sprites: buffer(device, "Particle pool sprites", Self::slots(FIRST_BLOCKS) * SPRITE_BYTES, STORED | wgpu::BufferUsages::VERTEX),
            owners: buffer(device, "Particle pool owners", u64::from(MOST_BLOCKS) * 4, STORED),
            sources: buffer(device, "Particle pool sources", 64 * std::mem::size_of::<Source>() as u64, STORED),
            sources_cap: 64,
            frame: buffer(device, "Particle pool frame", 32, uniform),
            sky: sky.clone(),
            step_layout,
            step_group: None,
            step,
            draw_layout,
            draw,
            view: buffer(device, "Particle pool view", 48, uniform),
            sampler,
            pictures: dot.upload(device, queue),
            pictures_read: dot.read_no(),
            pictures_bytes: dot.bytes(),
            salt: 0,
        }
    }

    /// The group that says how the effects are seen (`view_group`), for the others that draw with it.
    pub fn seen_layout(&self) -> &wgpu::BindGroupLayout {
        &self.draw_layout
    }

    fn slots(blocks: u32) -> u64 {
        u64::from(blocks * BLOCK)
    }

    /// Put the pictures on the card, when they are not the ones that are there already.
    pub fn show(&mut self, device: &wgpu::Device, queue: &impl TakesWork, pictures: &Pictures) {
        if self.pictures_read != pictures.read_no() {
            self.pictures = pictures.upload(device, queue.bare());
            (self.pictures_read, self.pictures_bytes) = (pictures.read_no(), pictures.bytes());
        }
    }

    /// A pool with a camera of its own, for the tests.
    #[cfg(test)]
    pub fn bare(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let camera = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &[entry(0, wgpu::ShaderStages::VERTEX, whole(wgpu::BufferBindingType::Uniform))] });
        Self::new(device, queue, wgpu::TextureFormat::Rgba16Float, &camera, &tests::a_sky(device, queue, 0.0))
    }

    /// What it holds on the card, in bytes, for the frame-cost page.
    pub fn bytes(&self) -> u64 {
        self.state.size() + self.sprites.size() + self.owners.size() + self.sources.size() + self.pictures_bytes
    }

    /// Step every source by one frame. `used` is `Blocks::used`; a source's `slots` names its run; `sky` is
    /// `Renderer::sky_told`.
    #[allow(clippy::too_many_arguments)]
    pub fn step(&mut self, device: &wgpu::Device, queue: &impl TakesWork, encoder: &mut wgpu::CommandEncoder, sources: &[Source], used: u32, sky: [f32; 4], timing: Option<wgpu::ComputePassTimestampWrites<'_>>) {
        if sources.is_empty() || used == 0 {
            return;
        }
        if used > self.blocks {
            // Twice the room, with everything in the air carried over.
            let blocks = used.next_power_of_two().min(MOST_BLOCKS);
            let state = buffer(device, "Particle pool state", Self::slots(blocks) * STATE_BYTES, STORED);
            let sprites = buffer(device, "Particle pool sprites", Self::slots(blocks) * SPRITE_BYTES, STORED | wgpu::BufferUsages::VERTEX);
            encoder.copy_buffer_to_buffer(&self.state, 0, &state, 0, self.state.size());
            (self.state, self.sprites, self.blocks, self.step_group) = (state, sprites, blocks, None);
            log::info!("[Particles] the pool has room for {} now ({:.1} MB)", blocks * BLOCK, self.bytes() as f64 / 1.0e6);
        }
        if sources.len() > self.sources_cap {
            self.sources_cap = sources.len().next_power_of_two();
            self.sources = buffer(device, "Particle pool sources", (self.sources_cap * std::mem::size_of::<Source>()) as u64, STORED);
            self.step_group = None;
        }
        let mut owners = vec![NOBODY; used as usize];
        for (i, s) in sources.iter().enumerate() {
            let first = (s.slots[2] / BLOCK) as usize;
            let run = first..(first + s.slots[3].div_ceil(BLOCK) as usize).min(owners.len());
            owners[run].fill(i as u32);
        }
        self.salt = self.salt.wrapping_add(1);
        queue.write_buffer(&self.owners, 0, bytemuck::cast_slice(&owners));
        queue.write_buffer(&self.sources, 0, bytemuck::cast_slice(sources));
        queue.write_buffer(&self.frame, 0, bytemuck::cast_slice(&[self.salt, 0, 0, 0, sky[0].to_bits(), sky[1].to_bits(), sky[2].to_bits(), sky[3].to_bits()]));
        let group = self.step_group.get_or_insert_with(|| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("Particle pool step"),
                layout: &self.step_layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: self.frame.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: self.sources.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 2, resource: self.owners.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 3, resource: self.state.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 4, resource: self.sprites.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::TextureView(&self.sky) },
                ],
            })
        });
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("Particle pool step"), timestamp_writes: timing });
        pass.set_pipeline(&self.step);
        pass.set_bind_group(0, &*group, &[]);
        pass.dispatch_workgroups(used, 1, 1);
    }

    /// The view the next draws are seen from, and the scene's depth they fade against. `soft` off is
    /// the simple version for a weaker card: hard edges, and nothing read back from the scene.
    pub fn view_group(&self, device: &wgpu::Device, queue: &impl TakesWork, right: Vec3, up: Vec3, projection: &glam::Mat4, soft: bool, depth: &wgpu::TextureView) -> wgpu::BindGroup {
        // How many metres one pixel is, a metre away: a beam is never thinner than that.
        let pixel = 2.0 / (projection.y_axis.y.abs() * depth.texture().height() as f32).max(1.0e-6);
        let v: [[f32; 4]; 3] = [
            right.extend(pixel).to_array(),
            up.extend(0.0).to_array(),
            [projection.z_axis.z, projection.w_axis.z, if soft { 1.0 } else { 0.0 }, 0.0],
        ];
        queue.write_buffer(&self.view, 0, bytemuck::cast_slice(&v));
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Particle pool draw"),
            layout: &self.draw_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: self.view.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&self.pictures) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&self.sampler) },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(depth) },
            ],
        })
    }

    /// Draw them in the order given, into a pass whose depth is read-only.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>, camera: &wgpu::BindGroup, view: &wgpu::BindGroup, draws: &[Draw]) {
        pass.set_pipeline(&self.draw);
        pass.set_bind_group(0, camera, &[]);
        pass.set_bind_group(1, view, &[]);
        pass.set_vertex_buffer(0, self.sprites.slice(..));
        for d in draws {
            pass.draw(0..4, d.run.first()..d.run.first() + d.run.slots());
        }
    }
}

#[cfg(test)]
#[path = "particle_pool_tests.rs"]
pub(in crate::renderer) mod tests;
