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
//! Where they stand comes from engine/big_leaves.rs, every frame.

use glam::{DVec3, Mat4};
use humanity_ship::floor::Pose;
use humanity_ship::leaves_and_armor::{LeavesAndArmor, Stands};

use super::camera::Camera;
use super::light::{luminance, LUX_PER_UNIT};
use super::{scene_target::SCENE_FORMAT, taa, Renderer};

const BODY: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/big_leaves.wgsl"));
const BINDINGS: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/00-bindings-vertex.wgsl"));
const TONE: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/07-tone-curve.wgsl"));
const SHARED: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/80-fragment-shared.wgsl"));

/// LOCKSTEP with the shader: the pieces a leaf is long and wide, how many crowns there is room for, and colors in one.
const PIECES: usize = 64;
const LINES: usize = PIECES + 1;
const ACROSS: usize = 24;
pub const CROWNS: usize = 3;
const GLASS: usize = 7;
/// The lines of a sleeve, how wide and deep it is, metres (study: flower.js), and its bands.
const SLEEVE: usize = 5;
const SLEEVE_HALF_M: f64 = 42.0;
const SLEEVE_DEEP_M: f64 = 154.0;
const SLEEVE_BANDS: f64 = 8.0;
/// From how far away its whole keel is less than a hundredth of a pixel's shade, metres.
const KEEL_TO_M: f64 = 60_000.0;
/// How far a flat piece of each level is from the round leaf at most, metres: 1080 m of curl over 1500 m, in 12 pieces, 6 and 3.
const LEVELS: [(u32, f64); 3] = [(1, 1.2), (2, 4.7), (4, 19.0)];

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default, bytemuck::Pod, bytemuck::Zeroable)]
struct Line {
    now: [f32; 4],
    before: [f32; 4],
    size: [f32; 4],
    film: [f32; 4],
    keel: [f32; 4],
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default, bytemuck::Pod, bytemuck::Zeroable)]
struct Crown {
    glass: [[f32; 4]; GLASS],
    afar: [f32; 4],
    glows: [f32; 4],
    out: [f32; 4],
}

/// The shader's `Leaves`, all but its lines, which come after it.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default, bytemuck::Pod, bytemuck::Zeroable)]
struct Told {
    now: [[f32; 4]; 4],
    before: [[f32; 4]; 4],
    lets: [f32; 4],
    waves: [f32; 4],
    film: [f32; 4],
    parts: [f32; 4],
    stripe_a: [f32; 4],
    stripe_b: [f32; 4],
    number: [f32; 4],
    crowns: [Crown; CROWNS],
}

/// All of the shader's `Leaves`, bytes.
const TOLD: usize = std::mem::size_of::<Told>() + ALL_LINES * std::mem::size_of::<Line>();
const ALL_LINES: usize = CROWNS * (LINES + SLEEVE);

/// One leaf: the sine and cosine of its place round the ship, its crown and number; how coarse it is drawn.
type Leaf = [f32; 8];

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
    told: Option<Told>,
    /// `LINES` for each crown, then `SLEEVE` for each.
    lines: Vec<Line>,
    /// This frame's leaves in view, each level's after the other's, and then the keels.
    leaves: Vec<Leaf>,
    levels: [std::ops::Range<u32>; 3],
    keels: std::ops::Range<u32>,
    step: Option<Step>,
}

/// How the leaves stand this frame.
pub struct Stand<'a> {
    pub parts: &'a LeavesAndArmor,
    /// How far aft the middle of their still ring is in the plan, and the plan of what does not turn in render space.
    pub ring_x: f64,
    pub to_render: Pose,
    /// How each crown stands (`Flower::opened`).
    pub crowns: &'a [Stands],
    /// How much of the star is seen from here, 0 to 1: a planet may stand before it.
    pub lit: f32,
    /// The clock of the glow's waves, seconds.
    pub clock_s: f64,
}

/// The whole shader: the megashader's own text for what it shares with it, then its own.
pub(super) fn source() -> String {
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

fn four(c: [f32; 3], w: f32) -> [f32; 4] {
    [c[0], c[1], c[2], w]
}

impl BigLeaves {
    /// This frame's numbers to the card.
    fn send(&mut self, device: &wgpu::Device, queue: &impl super::hand_in::TakesWork, camera: &wgpu::BindGroupLayout) {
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
    fn paint(&self, pass: &mut wgpu::RenderPass, camera: &wgpu::BindGroup) {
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

    /// This frame's leaves, as many of them as are in view. Call before the scene is drawn. `half_pixel`: how many metres half a
    /// pixel is for each metre of distance.
    pub fn set(&mut self, camera: &Camera, half_pixel: f64, s: &Stand) {
        let (flower, look) = (&s.parts.flower, &s.parts.look);
        let crowns = flower.crowns.len().min(look.leaves.len()).min(s.crowns.len()).min(CROWNS);
        self.leaves.clear();
        self.levels = Default::default();
        self.keels = 0..0;

        let last = std::mem::replace(&mut self.lines, vec![Line::default(); ALL_LINES]);
        let mut told = Told::default();
        let mut lines = Vec::with_capacity(crowns);
        for crown in 0..crowns {
            let stands = s.crowns[crown];
            let rows: Vec<_> = flower.rows(crown, stands, PIECES).collect();
            let long = flower.crowns[crown].long_m;
            for (i, row) in rows.iter().enumerate() {
                let deep = flower.keel_deep_m(crown, row.along);
                let (sin, cos) = humanity_core::det_math::sin_cos(row.on.lean);
                let now = [(s.ring_x + row.on.x) as f32, row.on.r as f32, sin as f32, cos as f32];
                let (half, curl) = (row.half_m as f32, row.curl_m as f32);
                let cells = (1.0 - (flower.drawn_out(crown, row.along) - flower.film.cells_to_m) / 260.0 - 0.5).clamp(0.0, 1.0);
                // Where the drawing counts its columns the stem and the last tip count as the blade beside them.
                let counted = flower.wide_m(crown, row.along.clamp(0.12 * long, 0.998 * long)) / 2.0;
                let k = crown * LINES + i;
                let before = last.get(k).map_or((now, [half, curl]), |l| (l.now, [l.size[0], l.size[1]]));
                self.lines[k] = Line {
                    now,
                    before: before.0,
                    size: [half, curl, row.along as f32, cells as f32],
                    film: [before.1[0], before.1[1], row.whole_half_m as f32, 0.0],
                    keel: [deep as f32, flower.keel_half_m(crown, row.along) as f32, flower.keel_bays(crown, row.along) as f32, counted as f32],
                };
            }
            for i in 0..SLEEVE {
                let share = i as f64 / (SLEEVE - 1) as f64;
                let on = flower.arc(crown, flower.keel.sleeve_m[crown] * share, stands.turn_deg);
                let (sin, cos) = humanity_core::det_math::sin_cos(on.lean);
                let (now, k) = ([(s.ring_x + on.x) as f32, on.r as f32, sin as f32, cos as f32], CROWNS * LINES + crown * SLEEVE + i);
                self.lines[k] = Line { now, before: last.get(k).map_or(now, |l| l.now), keel: [SLEEVE_DEEP_M, SLEEVE_HALF_M, SLEEVE_BANDS * share, 0.0].map(|v| v as f32), ..Default::default() };
            }
            told.crowns[crown].out = [stands.out_m as f32, 0.0, 0.0, 0.0];
            let (l, all) = (&look.leaves[crown], look.shares.iter().take(GLASS).sum::<f32>().max(f32::MIN_POSITIVE));
            let mut sum = 0.0;
            for (k, to) in told.crowns[crown].glass.iter_mut().enumerate() {
                sum += look.shares.get(k).copied().unwrap_or(0.0) / all;
                let c = l.glass.get(k).copied().unwrap_or_default();
                *to = [c.0, c.1, c.2, sum];
            }
            let glows = [l.glows.0, l.glows.1, l.glows.2];
            let field = flower.film.field_m.get(crown).copied().unwrap_or(640.0) as f32;
            told.crowns[crown].afar = four(look.from_afar(crown), field);
            told.crowns[crown].glows = four(glows.map(|v| v / luminance(glows).max(1.0e-3)), long as f32);
            lines.push(rows);
        }
        let (stripes, numbers, film) = (&look.stripes.moves, &look.numbers, &flower.film);
        let rgb = |c: humanity_ship::leaves_and_armor::Color| [c.0, c.1, c.2];
        told.now = Mat4::from_rotation_translation(s.to_render.turn.as_quat(), s.to_render.off.as_vec3()).to_cols_array_2d();
        told.before = told.now;
        told.lets = [look.film_lets_through, look.cells_let_through, s.lit, look.glow_cd_m2(s.lit) / LUX_PER_UNIT];
        // The clock is wrapped at a whole number of waves: an f32 of seconds since 1970 stands still.
        let clock = s.clock_s.rem_euclid(look.waves.every_s * 1000.0);
        told.waves = [look.waves.every_s as f32, look.waves.long_m as f32, look.waves.least as f32, clock as f32];
        told.film = [film.pane_m as f32, film.strong_tape_m as f32, film.strip_m as f32, look.glow.clear_m as f32];
        told.parts = [film.field_wide_m as f32, flower.keel.tube_m as f32, stripes.wide_m as f32, stripes.pair_m as f32];
        told.stripe_a = four(rgb(stripes.colors.0), numbers.on_leaf.tall_m as f32);
        told.stripe_b = four(rgb(stripes.colors.1), numbers.on_leaf.at);
        told.number = four(rgb(numbers.color), 0.0);
        self.told = Some(told);

        // Which are in view, how near, and so how fine.
        let view = camera.view_projection_matrix().transpose();
        let planes = [view.w_axis + view.x_axis, view.w_axis - view.x_axis, view.w_axis + view.y_axis, view.w_axis - view.y_axis, view.w_axis];
        let eye = camera.position.as_dvec3();
        let mut found: Vec<(usize, bool, Leaf)> = Vec::new();
        for (crown, rows) in lines.iter().enumerate() {
            let (first, mid, end) = (rows[0].on, rows[PIECES / 2], rows[PIECES].on);
            for leaf in 0..flower.leaves as usize {
                let theta = flower.theta(crown, leaf);
                let (sin, cos) = humanity_core::det_math::sin_cos(theta);
                let at = |x: f64, r: f64| s.to_render.point(DVec3::new(s.ring_x + x, r * cos, r * sin));
                let middle = at(mid.on.x, mid.on.r);
                let ball = at(first.x, first.r).distance(middle).max(at(end.x, end.r).distance(middle)).max(mid.half_m + mid.curl_m) + 200.0;
                if planes.iter().any(|p| p.dot(middle.as_vec3().extend(1.0)) < -(ball as f32) * p.truncate().length()) {
                    continue;
                }
                let far = (eye.distance(middle) - ball).max(1.0);
                let level = LEVELS.iter().rposition(|(_, off)| *off <= far * half_pixel).unwrap_or(0);
                let place = [sin as f32, cos as f32, crown as f32, (crown * flower.leaves as usize + leaf) as f32, LEVELS[level].0 as f32, 0.0, 0.0, 0.0];
                found.push((level, far < KEEL_TO_M, place));
            }
        }
        for level in 0..LEVELS.len() {
            let first = self.leaves.len() as u32;
            self.leaves.extend(found.iter().filter(|f| f.0 == level).map(|f| f.2));
            self.levels[level] = first..self.leaves.len() as u32;
        }
        let first = self.leaves.len() as u32;
        self.leaves.extend(found.iter().filter(|f| f.1).map(|f| f.2));
        self.keels = first..self.leaves.len() as u32;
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
        if let Some(told) = b.told.as_mut().filter(|_| !b.leaves.is_empty()) {
            // Where the ship stood in the last picture, for anti-aliasing: they are the only thing of this shape.
            told.before = self.taa_prev_model(MOTION_NAME, Mat4::from_cols_array_2d(&told.now), Some(false)).to_cols_array_2d();
            b.send(&self.device, &self.queue, &self.pipeline.camera_bind_group_layout);
            let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("big_leaves") });
            {
                let [motion, near, surf] = self.motion_attachments(taa::MotionLoad::Load);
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
                        surf,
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
            self.queue.hand_in(encoder);
        }
        self.big_leaves = b;
    }
}

/// Their name in anti-aliasing's book of what moved (`MotionBook`), which no mesh has.
const MOTION_NAME: usize = usize::MAX - 39;

#[cfg(all(test, feature = "native"))]
#[path = "big_leaves_tests.rs"]
mod tests;
