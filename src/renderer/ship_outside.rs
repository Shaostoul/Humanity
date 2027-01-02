//! THE SHIP'S OUTSIDE (master plan 1.31 and 1.33 rung 5): the still rings, the plates over the drums' hulls, the posts, the lotus of
//! armor, and the lamps (assets/shaders/ship_outside.wgsl).
//!
//! No mesh here either: a face that goes all round the ship is four numbers, a post's bar eight, a petal its place, a lamp its place
//! and its light; the shader turns them round the ship and with their drum. So turning rings and a shutting lotus cost what a
//! still ship does, and what a hull looks like is drawn by rule, as sharp from 50 metres as from 50 kilometres.
//!
//! They are drawn in one pass, right after the leaves, and once more as the star sees them, for the shade (ship_shade.rs). NOT YET: a mirror
//! or a camera screen shows none.
//!
//! What stands where comes from the engine: engine/ship_outside_fill.rs.

use glam::Mat4;

use super::hand_in::TakesWork;
use super::ship_paint::{Paint, PAINT, PAINTER};
use super::{big_leaves, scene_target::SCENE_FORMAT, ship_shade, taa, Renderer};

pub const BODY: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/ship_outside.wgsl"));
const METAL: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/ship_metal.wgsl"));

/// LOCKSTEP with the shader: what stands still and the most drums; the pieces round the ship and round a bar; a petal's
/// lines and its pieces across, and the most petals' rows; the most letters and strokes of the ship's name.
pub const DRUMS: usize = 4;
pub const PARTS: usize = DRUMS + 1;
pub const ROUND: usize = 1024;
pub const SIDES: usize = 16;
pub const PETAL_LINES: usize = 33;
pub const PETAL_ACROSS: usize = 16;
pub const PETAL_ROWS: usize = 3;
/// The girders on the inside of a petal of armor: ribs across it, beams along it; and the squares of its number's sign, each way.
pub const RIBS: usize = 28;
pub const BEAMS: usize = 9;
pub const SIGN: usize = 6;
pub const LETTERS: usize = 24;
pub const STROKES: usize = 160;

/// The shader's `Outside`, all but its strokes and its petals' lines, which come after it.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Told {
    pub now: [[[f32; 4]; 4]; PARTS],
    pub before: [[[f32; 4]; 4]; PARTS],
    pub lit: [f32; 4],
    pub right: [f32; 4],
    pub up: [f32; 4],
    pub waves: [f32; 4],
    pub leaf_light: [[f32; 4]; 9],
    pub stations: [f32; 4],
    pub drums: [[f32; 4]; DRUMS],
    pub sizes: [f32; 4],
    pub paint: [f32; 4],
    pub paint_too: [f32; 4],
    pub frame: [f32; 4],
    pub band: [f32; 4],
    pub gold: [f32; 4],
    pub glows: [f32; 4],
    pub marks: [f32; 4],
    pub name: [f32; 4],
    pub more: [f32; 4],
    pub stripe_a: [f32; 4],
    pub stripe_b: [f32; 4],
    pub still_a: [f32; 4],
    pub still_b: [f32; 4],
    pub number: [f32; 4],
    pub petal_foot: [f32; 4],
    pub petal_point: [f32; 4],
    pub petal_rim: [f32; 4],
    pub petal_glows: [f32; 4],
    pub bare: [[f32; 4]; 10],
    pub floods: [[[f32; 4]; 3]; DRUMS],
    pub letters: [[f32; 4]; LETTERS],
}

/// One line across a petal: the shader's `PetalLine`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct PetalLine {
    pub now: [f32; 4],
    pub before: [f32; 4],
    pub shape: [f32; 4],
    pub more: [f32; 4],
}

/// All of the shader's `Outside`, bytes.
pub const TOLD: usize = PETALS_AT + PETAL_ROWS * PETAL_LINES * std::mem::size_of::<PetalLine>();
const STROKES_AT: usize = std::mem::size_of::<Told>();
const PETALS_AT: usize = STROKES_AT + STROKES * 16;

/// A face all round the ship, or a bar of a post: the shader's `Piece`.
pub type Piece = [[f32; 4]; 4];
/// The sine and cosine of a petal's place round the ship, its row, its number less one.
pub type Petal = [f32; 4];
/// Where a lamp hangs in its part's own metres and which part that is; its light and its size; the arc it shines into and how much brighter
/// it is by day; its beat: the shader's `Lamp`.
pub type Lamp = [[f32; 4]; 4];

struct Step {
    hoop: wgpu::RenderPipeline,
    bar: wgpu::RenderPipeline,
    petal: wgpu::RenderPipeline,
    /// The girders, edge and sign of a petal of bare steel.
    frame: wgpu::RenderPipeline,
    lamp: wgpu::RenderPipeline,
    /// The star's view of hoops, bars and petals.
    shade: [wgpu::RenderPipeline; 3],
    group: wgpu::BindGroup,
    told: wgpu::Buffer,
    paint: wgpu::Buffer,
}

/// The renderer's own.
#[derive(Default)]
pub struct ShipOutside {
    pub told: Option<Told>,
    /// The paint on its plates; None for none.
    pub paint: Option<Box<Paint>>,
    pub strokes: Vec<[f32; 4]>,
    /// `PETAL_LINES` for each row.
    pub lines: Vec<PetalLine>,
    /// Every hoop, and then every bar.
    pub pieces: Vec<Piece>,
    pub hoops: u32,
    pub petals: Vec<Petal>,
    pub lamps: Vec<Lamp>,
    /// The pieces, petals and lamps are not those of the last frame.
    // reuse: only asks for the card's copies to be written again in full
    pub changed: bool,
    step: Option<Step>,
    /// The card's copies of pieces, petals and lamps.
    // reuse: site: with reuse off the engine sets `changed` every frame, so they are written every frame
    held: [Option<wgpu::Buffer>; 3],
}

/// The whole shader: what it shares with the megashader and with the leaves', then its own.
pub fn source() -> String {
    let leaves = big_leaves::source();
    let mut out = String::new();
    for start in [
        "struct CameraUniforms {",
        "fn taa_jitter(",
        "fn taa_hash_threshold(",
        "fn taa_motion(",
        "struct FragOut {",
        "const LIGHT_MAX: f32",
        "fn sun_shown(",
        "fn covers(",
        "fn from_mark(",
        "fn any_of(",
        "fn stroke(",
        "fn digit(",
        "fn number_on(",
        "fn star_light(",
        "fn drawn(",
    ] {
        out.push_str(super::clear_vessels::block(&leaves, start));
        out.push('\n');
    }
    out.push_str(&super::clear_vessels::block(&big_leaves::SHARED.replace("\r\n", "\n"), "fn planet_shines_on("));
    out.push('\n');
    out.push_str(&big_leaves::shade_text());
    out.push_str(&PAINTER.replace("\r\n", "\n"));
    out.push_str(&METAL.replace("\r\n", "\n"));
    out.push_str(&BODY.replace("\r\n", "\n"));
    out
}

/// It as the star sees it.
pub fn shade_source() -> String {
    big_leaves::from_the_star(&source())
}

fn uniform(binding: u32, visibility: wgpu::ShaderStages) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility,
        ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
        count: None,
    }
}

fn build(device: &wgpu::Device, camera: &wgpu::BindGroupLayout) -> Step {
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("ship_outside"),
        entries: &[uniform(0, wgpu::ShaderStages::VERTEX_FRAGMENT), uniform(1, wgpu::ShaderStages::FRAGMENT)],
    });
    let [told, paint] = [TOLD, PAINT].map(|size| {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("ship_outside"),
            size: size as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    });
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("ship_outside"),
        layout: &layout,
        entries: &[wgpu::BindGroupEntry { binding: 0, resource: told.as_entire_binding() }, wgpu::BindGroupEntry { binding: 1, resource: paint.as_entire_binding() }],
    });
    let module = |text: String| device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("ship_outside"), source: wgpu::ShaderSource::Wgsl(text.into()) });
    let (eye, star) = (module(source()), module(shade_source()));
    let whole = |first: &wgpu::BindGroupLayout| {
        device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("ship_outside"), bind_group_layouts: &[Some(first), Some(&layout)], immediate_size: 0 })
    };
    let (by_eye, by_star) = (whole(camera), whole(&ship_shade::view_layout(device)));
    const ROWS: [wgpu::VertexAttribute; 4] = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4];
    // `rows`: how many rows of four numbers one of them is. Without a `fragment` it is what the star sees: a depth alone.
    let pipeline = |vertex: &str, fragment: Option<&str>, rows: usize, cull_mode: Option<wgpu::Face>, solid: bool| {
        let (whole, module) = if fragment.is_some() { (&by_eye, &eye) } else { (&by_star, &star) };
        let add = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add };
        let blend = if solid { wgpu::BlendState::REPLACE } else { wgpu::BlendState { color: add, alpha: add } };
        let targets = taa::scene_targets(SCENE_FORMAT, blend, solid);
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("ship_outside"),
            layout: Some(whole),
            vertex: wgpu::VertexState {
                module,
                entry_point: Some(vertex),
                buffers: &[Some(wgpu::VertexBufferLayout { array_stride: 16 * rows as u64, step_mode: wgpu::VertexStepMode::Instance, attributes: &ROWS[..rows] })],
                compilation_options: Default::default(),
            },
            fragment: fragment.is_some().then_some(wgpu::FragmentState { module, entry_point: fragment, targets: &targets, compilation_options: Default::default() }),
            primitive: wgpu::PrimitiveState { cull_mode, ..Default::default() },
            // As everything solid in the scene: the larger depth is the nearer. In the star's view the smaller is.
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(solid),
                depth_compare: Some(if fragment.is_some() { wgpu::CompareFunction::Greater } else { wgpu::CompareFunction::Less }),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        })
    };
    Step {
        hoop: pipeline("vs_hoop", Some("fs_solid"), 4, Some(wgpu::Face::Back), true),
        bar: pipeline("vs_bar", Some("fs_solid"), 4, Some(wgpu::Face::Back), true),
        // A petal has no thickness, so both its sides are the same corners.
        petal: pipeline("vs_petal", Some("fs_petal"), 1, None, true),
        frame: pipeline("vs_frame", Some("fs_frame"), 1, None, true),
        lamp: pipeline("vs_lamp", Some("fs_lamp"), 4, None, false),
        shade: [("vs_hoop", 4), ("vs_bar", 4), ("vs_petal", 1)].map(|(vertex, rows)| pipeline(vertex, None, rows, None, true)),
        group,
        told,
        paint,
    }
}

impl ShipOutside {
    /// This frame's numbers to the card.
    pub fn send(&mut self, device: &wgpu::Device, queue: &impl TakesWork, camera: &wgpu::BindGroupLayout) {
        let Some(told) = &self.told else { return };
        let step = self.step.get_or_insert_with(|| build(device, camera));
        queue.write_buffer(&step.told, 0, bytemuck::bytes_of(told));
        if let Some(paint) = &self.paint {
            queue.write_buffer(&step.paint, 0, bytemuck::bytes_of(&**paint));
        }
        queue.write_buffer(&step.told, STROKES_AT as u64, bytemuck::cast_slice(&self.strokes[..self.strokes.len().min(STROKES)]));
        queue.write_buffer(&step.told, PETALS_AT as u64, bytemuck::cast_slice(&self.lines[..self.lines.len().min(PETAL_ROWS * PETAL_LINES)]));
        if std::mem::take(&mut self.changed) {
            let all: [&[u8]; 3] = [bytemuck::cast_slice(&self.pieces), bytemuck::cast_slice(&self.petals), bytemuck::cast_slice(&self.lamps)];
            for (held, bytes) in self.held.iter_mut().zip(all) {
                if bytes.is_empty() {
                    continue;
                }
                if held.as_ref().is_none_or(|b| b.size() < bytes.len() as u64) {
                    *held = Some(device.create_buffer(&wgpu::BufferDescriptor {
                        label: Some("ship_outside"),
                        size: bytes.len().next_power_of_two() as u64,
                        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                        mapped_at_creation: false,
                    }));
                }
                if let Some(held) = held {
                    queue.write_buffer(held, 0, bytes);
                }
            }
        }
    }

    /// Everything of it, into a pass that has the scene's targets: what is solid, and then the lamps.
    pub fn paint(&self, pass: &mut wgpu::RenderPass, camera: &wgpu::BindGroup) {
        let Some(step) = &self.step else { return };
        pass.set_bind_group(0, camera, &[]);
        pass.set_bind_group(1, &step.group, &[]);
        let (hoops, pieces) = (self.hoops, self.pieces.len() as u32);
        let draws = [
            (0, &step.hoop, HOOP_CORNERS, 0..hoops),
            (0, &step.bar, BAR_CORNERS, hoops..pieces),
            (1, &step.petal, PETAL_CORNERS, 0..self.petals.len() as u32),
            (1, &step.frame, FRAME_CORNERS, 0..if self.framed() { self.petals.len() as u32 } else { 0 }),
            (2, &step.lamp, 6, 0..self.lamps.len() as u32),
        ];
        for (held, pipeline, corners, these) in draws {
            if let (Some(held), false) = (&self.held[held], these.is_empty()) {
                pass.set_vertex_buffer(0, held.slice(..));
                pass.set_pipeline(pipeline);
                pass.draw(0..corners, these);
            }
        }
    }

    /// What of it is solid, as the star sees it (ship_shade.rs), into a pass with a depth alone, its viewport set. A hoop is one face, so
    /// both its sides count here.
    pub fn shade(&self, pass: &mut wgpu::RenderPass, view: &wgpu::BindGroup) {
        let (Some(step), Some(_)) = (&self.step, &self.told) else { return };
        pass.set_bind_group(0, view, &[]);
        pass.set_bind_group(1, &step.group, &[]);
        let [hoop, bar, petal] = &step.shade;
        let (hoops, pieces) = (self.hoops, self.pieces.len() as u32);
        for (held, pipeline, corners, these) in [(0, hoop, HOOP_CORNERS, 0..hoops), (0, bar, BAR_CORNERS, hoops..pieces), (1, petal, PETAL_CORNERS, 0..self.petals.len() as u32)] {
            if let (Some(held), false) = (&self.held[held], these.is_empty()) {
                pass.set_vertex_buffer(0, held.slice(..));
                pass.set_pipeline(pipeline);
                pass.draw(0..corners, these);
            }
        }
    }

    /// Whether the armor's girders are drawn: on bare steel, and not at the simplest level.
    fn framed(&self) -> bool {
        self.told.is_some_and(|t| t.bare[0][3] > 0.5 && t.bare[1][3] > 0.5)
    }

    /// Nothing of it this frame.
    pub fn none(&mut self) {
        self.told = None;
        self.lines.clear();
    }

    /// How many faces, bars, petals and lamps are drawn, and how many triangles they are.
    pub fn drawn(&self) -> ([usize; 4], usize) {
        if self.told.is_none() {
            return ([0; 4], 0);
        }
        let n = [self.hoops as usize, self.pieces.len() - self.hoops as usize, self.petals.len(), self.lamps.len()];
        (n, n.iter().zip([HOOP_CORNERS, BAR_CORNERS, PETAL_CORNERS, 6]).map(|(n, corners)| n * corners as usize / 3).sum())
    }
}

const HOOP_CORNERS: u32 = ROUND as u32 * 6;
/// A bar's walls, and the lids at its two ends.
const BAR_CORNERS: u32 = SIDES as u32 * (6 + 3 + 3);
const PETAL_CORNERS: u32 = (PETAL_LINES as u32 - 1) * PETAL_ACROSS as u32 * 6;
/// Every rib and beam is a web and the flange on it; each of its two edges the plate's own cut, a web and a flange.
const FRAME_CORNERS: u32 = ((RIBS * PETAL_ACROSS * 2 + BEAMS * (PETAL_LINES - 1) * 2 + 2 * (PETAL_LINES - 1) * 3 + SIGN * SIGN) * 6) as u32;

impl Renderer {
    /// Draw it over `view`, with the rest of what is solid.
    pub fn render_ship_outside_onto(&mut self, view: &wgpu::TextureView) {
        let _cost = humanity_core::frame_costs::stage("cpu.ship_outside");
        let mut o = std::mem::take(&mut self.ship_outside);
        if let Some(told) = o.told.as_mut() {
            // Where each part stood in the last picture, for anti-aliasing.
            for (part, (now, before)) in told.now.iter().zip(told.before.iter_mut()).enumerate() {
                *before = self.taa_prev_model(MOTION_NAME - part, Mat4::from_cols_array_2d(now), Some(false)).to_cols_array_2d();
            }
            o.send(&self.device, &self.queue, &self.pipeline.camera_bind_group_layout);
            let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("ship_outside") });
            {
                let [motion, near, surf] = self.motion_attachments(taa::MotionLoad::Load);
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("ship_outside"),
                    timestamp_writes: self.pass_timer("gpu.ship_outside"),
                    color_attachments: &[
                        Some(wgpu::RenderPassColorAttachment {
                            view,
                            depth_slice: None,
                            resolve_target: None,
                            ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                        }),
                        motion,
                        near,
                        surf,
                    ],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: &self.depth_view,
                        depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store }),
                        stencil_ops: None,
                    }),
                    ..Default::default()
                });
                o.paint(&mut pass, &self.camera_bind_group);
            }
            self.queue.hand_in(encoder);
        }
        self.ship_outside = o;
    }

    /// Hulls, still rings, posts and petals (ship_shade.rs), in the shadow atlas's depth pass, the viewport set.
    pub(super) fn shade_solids(&self, pass: &mut wgpu::RenderPass<'_>, view: &wgpu::BindGroup) {
        self.ship_outside.shade(pass, view);
    }

    /// Toward the Sun itself, in render space.
    pub fn toward_the_sun(&self) -> glam::Vec3 {
        self.true_sun
    }
}

/// Their names in anti-aliasing's book of what moved (`MotionBook`), which no mesh has: this and the next `PARTS` - 1 below it.
/// The leaves have the one above.
const MOTION_NAME: usize = usize::MAX - 40;
