//! THE BIG LEAVES (master plan 1.31 and 1.33 rung 4): the 39 leaves of colored solar film round the ship, and their keels.
//!
//! One pipeline of its own for all of them, drawn over everything solid (assets/shaders/big_leaves.wgsl). There is no mesh: each
//! frame has the lines across a leaf of each crown, worked out by the ship crate from data/ship/flower.ron and from how far the
//! leaves are turned, and the shader puts its corners on them. So a moving leaf costs what a still one does. What the glass looks
//! like is drawn by rule in the pixel shader, as sharp at 20 metres as at 20 kilometres.
//!
//! THREE LEVELS: every line, every other, every fourth, as soon as the flat pieces of the next are within half a pixel of the
//! round leaf. A leaf out of view is not drawn at all.
//!
//! NOT YET: a leaf throws no shade on the ship nor on another leaf, and a mirror or a camera screen shows none.
//!
//! Where they stand comes from the engine, every frame: engine/big_leaves.rs says how, engine/big_leaves_fill.rs works out the
//! numbers here.

use glam::Mat4;

use super::{scene_target::SCENE_FORMAT, taa, Renderer};

pub const BODY: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/big_leaves.wgsl"));
const BINDINGS: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/00-bindings-vertex.wgsl"));
const TONE: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/07-tone-curve.wgsl"));
const SHARED: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/80-fragment-shared.wgsl"));

/// LOCKSTEP with the shader: the pieces a leaf is long and wide, how many crowns there is room for, and colors in one.
pub const PIECES: usize = 64;
pub const LINES: usize = PIECES + 1;
pub const ACROSS: usize = 24;
pub const CROWNS: usize = 3;
pub const GLASS: usize = 7;
/// The lines of a sleeve.
pub const SLEEVE: usize = 5;
/// How far a flat piece of each level is from the round leaf at most, metres: 1080 m of curl over 1500 m, in 12 pieces, 6 and 3.
pub const LEVELS: [(u32, f64); 3] = [(1, 1.2), (2, 4.7), (4, 19.0)];

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Line {
    pub now: [f32; 4],
    pub before: [f32; 4],
    pub size: [f32; 4],
    pub film: [f32; 4],
    pub keel: [f32; 4],
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Crown {
    pub glass: [[f32; 4]; GLASS],
    pub afar: [f32; 4],
    pub glows: [f32; 4],
    pub out: [f32; 4],
}

/// The shader's `Leaves`, all but its lines, which come after it.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Told {
    pub now: [[f32; 4]; 4],
    pub before: [[f32; 4]; 4],
    pub lets: [f32; 4],
    pub waves: [f32; 4],
    pub film: [f32; 4],
    pub parts: [f32; 4],
    pub stripe_a: [f32; 4],
    pub stripe_b: [f32; 4],
    pub number: [f32; 4],
    pub crowns: [Crown; CROWNS],
}

/// All of the shader's `Leaves`, bytes.
pub const TOLD: usize = std::mem::size_of::<Told>() + ALL_LINES * std::mem::size_of::<Line>();
pub const ALL_LINES: usize = CROWNS * (LINES + SLEEVE);

/// One leaf: the sine and cosine of its place round the ship, its crown and number; how coarse it is drawn.
pub type Leaf = [f32; 8];

struct Step {
    leaf: wgpu::RenderPipeline,
    keel: wgpu::RenderPipeline,
    sleeve: wgpu::RenderPipeline,
    group: wgpu::BindGroup,
    told: wgpu::Buffer,
    leaves: wgpu::Buffer,
}

/// The renderer's own.
#[derive(Default)]
pub struct BigLeaves {
    pub told: Option<Told>,
    /// `LINES` for each crown, then `SLEEVE` for each.
    pub lines: Vec<Line>,
    /// This frame's leaves in view, each level's after the other's, then the keels, and then every leaf once.
    pub leaves: Vec<Leaf>,
    pub levels: [std::ops::Range<u32>; 3],
    pub keels: std::ops::Range<u32>,
    /// Every leaf, in view or not, as coarse as can be: what throws a shade need not be seen.
    pub all: std::ops::Range<u32>,
    step: Option<Step>,
}

/// The whole shader: the megashader's own text for what it shares with it, then its own.
pub fn source() -> String {
    let (bindings, tone, shared) = (BINDINGS.replace("\r\n", "\n"), TONE.replace("\r\n", "\n"), SHARED.replace("\r\n", "\n"));
    let mut out = String::new();
    for (src, start) in [
        (&bindings, "struct CameraUniforms {"),
        (&bindings, "fn taa_jitter("),
        (&bindings, "fn taa_hash_threshold("),
        (&bindings, "fn taa_motion("),
        (&bindings, "struct FragOut {"),
        (&tone, "const LIGHT_MAX: f32"),
        (&shared, "fn sun_shown("),
    ] {
        out.push_str(super::clear_vessels::block(src, start));
        out.push('\n');
    }
    out.push_str(BODY);
    out
}

fn build(device: &wgpu::Device, camera: &wgpu::BindGroupLayout, most: usize) -> Step {
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("big_leaves"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
            count: None,
        }],
    });
    let buffer = |size: usize, usage: wgpu::BufferUsages| {
        device.create_buffer(&wgpu::BufferDescriptor { label: Some("big_leaves"), size: size as u64, usage: usage | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false })
    };
    let told = buffer(TOLD, wgpu::BufferUsages::UNIFORM);
    let leaves = buffer(most * std::mem::size_of::<Leaf>(), wgpu::BufferUsages::VERTEX);
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("big_leaves"),
        layout: &layout,
        entries: &[wgpu::BindGroupEntry { binding: 0, resource: told.as_entire_binding() }],
    });
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("big_leaves"), source: wgpu::ShaderSource::Wgsl(source().into()) });
    let whole = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("big_leaves"),
        bind_group_layouts: &[Some(camera), Some(&layout)],
        immediate_size: 0,
    });
    let pipeline = |vertex: &str, fragment: &str| {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("big_leaves"),
            layout: Some(&whole),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some(vertex),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Leaf>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4],
                })],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some(fragment),
                targets: &taa::scene_targets(SCENE_FORMAT, wgpu::BlendState::REPLACE, true),
                compilation_options: Default::default(),
            }),
            // A film has two sides and both are seen.
            primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
            // As everything solid in the scene: the larger depth is the nearer.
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
    };
    Step { leaf: pipeline("vs_leaf", "fs_leaf"), keel: pipeline("vs_keel", "fs_keel"), sleeve: pipeline("vs_sleeve", "fs_sleeve"), group, told, leaves }
}

impl BigLeaves {
    /// This frame's numbers to the card.
    pub fn send(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, camera: &wgpu::BindGroupLayout) {
        let Some(told) = &self.told else { return };
        let room = self.leaves.len();
        if self.step.as_ref().is_none_or(|s| s.leaves.size() < (room * std::mem::size_of::<Leaf>()) as u64) {
            self.step = Some(build(device, camera, room.next_power_of_two().max(128)));
        }
        let step = self.step.as_ref().expect("built just now");
        queue.write_buffer(&step.told, 0, bytemuck::bytes_of(told));
        queue.write_buffer(&step.told, std::mem::size_of::<Told>() as u64, bytemuck::cast_slice(&self.lines));
        queue.write_buffer(&step.leaves, 0, bytemuck::cast_slice(&self.leaves));
    }

    /// The leaves in view and their keels, into a pass that has the scene's targets.
    pub fn paint(&self, pass: &mut wgpu::RenderPass, camera: &wgpu::BindGroup) {
        let Some(step) = &self.step else { return };
        pass.set_bind_group(0, camera, &[]);
        pass.set_bind_group(1, &step.group, &[]);
        pass.set_vertex_buffer(0, step.leaves.slice(..));
        pass.set_pipeline(&step.leaf);
        for (range, (every, _)) in self.levels.iter().zip(LEVELS) {
            if !range.is_empty() {
                pass.draw(0..corners(every), range.clone());
            }
        }
        if !self.keels.is_empty() {
            pass.set_pipeline(&step.keel);
            pass.draw(0..KEEL_CORNERS, self.keels.clone());
            pass.set_pipeline(&step.sleeve);
            pass.draw(0..SLEEVE_CORNERS, self.keels.clone());
        }
    }

    /// No leaves this frame.
    pub fn none(&mut self) {
        self.told = None;
        self.lines.clear();
        self.leaves.clear();
    }

    /// How many leaves this frame has in view, and how many triangles they and their keels are.
    pub fn drawn(&self) -> (usize, usize) {
        let leaves: usize = self.levels.iter().map(|r| r.len()).sum();
        let film: usize = self.levels.iter().zip(LEVELS).map(|(r, (step, _))| r.len() * corners(step) as usize / 3).sum();
        (leaves, film + self.keels.len() * (KEEL_CORNERS + SLEEVE_CORNERS) as usize / 3)
    }
}

/// The corners of a leaf with every `step`th line, and of a keel.
const fn corners(step: u32) -> u32 {
    (PIECES as u32 / step) * (ACROSS as u32 / step) * 6
}
const KEEL_CORNERS: u32 = PIECES as u32 * 4 * 6;
const SLEEVE_CORNERS: u32 = (SLEEVE as u32 - 1) * 4 * 6;

impl Renderer {
    /// Draw the leaves over `view`. Call when everything solid of the scene is drawn, before its distances are read.
    pub fn render_big_leaves_onto(&mut self, view: &wgpu::TextureView) {
        let _cost = humanity_core::frame_costs::stage("cpu.big_leaves");
        let mut b = std::mem::take(&mut self.big_leaves);
        if let Some(told) = b.told.as_mut().filter(|_| b.levels.iter().any(|r| !r.is_empty())) {
            // Where the ship stood in the last picture, for anti-aliasing: they are the only thing of this shape.
            told.before = self.taa_prev_model(MOTION_NAME, Mat4::from_cols_array_2d(&told.now), Some(false)).to_cols_array_2d();
            b.send(&self.device, &self.queue, &self.pipeline.camera_bind_group_layout);
            let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("big_leaves") });
            {
                let [motion, near] = self.motion_attachments(taa::MotionLoad::Load);
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("big_leaves"),
                    timestamp_writes: self.pass_timer("gpu.big_leaves"),
                    color_attachments: &[
                        Some(wgpu::RenderPassColorAttachment {
                            view,
                            depth_slice: None,
                            resolve_target: None,
                            ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                        }),
                        motion,
                        near,
                    ],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: &self.depth_view,
                        depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store }),
                        stencil_ops: None,
                    }),
                    ..Default::default()
                });
                b.paint(&mut pass, &self.camera_bind_group);
            }
            self.queue.submit([encoder.finish()]);
        }
        self.big_leaves = b;
    }
}

/// Their name in anti-aliasing's book of what moved (`MotionBook`), which no mesh has.
const MOTION_NAME: usize = usize::MAX - 39;
