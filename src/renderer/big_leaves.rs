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
//! THEIR SHADE (ship_shade.rs) on the ship and on each other: the star has a view of its own over the whole ship. Into it goes what
//! each leaf lets through, by the same shader with the star in the eye's place. All of them multiplied fall on the ship behind them;
//! for the shade of one leaf on the next the nearest to the star is drawn once more by itself, into a texture kept here.
//!
//! NOT YET: a mirror or a camera screen shows none.
//!
//! Where they stand comes from the engine, every frame: engine/big_leaves.rs says how, engine/big_leaves_fill.rs works out the
//! numbers here.

use glam::Mat4;

use super::hand_in::TakesWork;
use super::shadow_transmit::{NOTHING_M, TRANSMIT_FORMAT};
use super::ship_paint::{Paint, PAINT, PAINTER};
use super::{scene_target::SCENE_FORMAT, ship_shade, taa, Renderer};

/// How finely the ship's outside is drawn (Settings > Graphics, `outside_detail`): each level draws the layers of the one before it and
/// more (leaf_film.wgsl, leaf_wing.wgsl and ship_metal.wgsl say which).
pub const OUTSIDE_LEVELS: [&str; 3] = ["simplified", "detailed", "full"];
pub const OUTSIDE_LEVEL: &str = "full";

pub const BODY: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/big_leaves.wgsl"));
const WING: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/leaf_wing.wgsl"));
const FILM: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/leaf_film.wgsl"));
const BINDINGS: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/00-bindings-vertex.wgsl"));
const TONE: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/07-tone-curve.wgsl"));
const SHIP_SHADE: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/09-ship-shade.wgsl"));
const SHIP_VIEW: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/ship_view.wgsl"));
const SHADE: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/leaves_shade.wgsl"));
pub(super) const SHARED: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/80-fragment-shared.wgsl"));

/// LOCKSTEP with the shader: the pieces a leaf is long and wide, how many crowns there is room for.
pub const PIECES: usize = 64;
pub const LINES: usize = PIECES + 1;
pub const ACROSS: usize = 24;
pub const CROWNS: usize = 3;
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
    pub colors: [[f32; 4]; 4],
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
    pub number: [f32; 4],
    pub through: [f32; 4],
    pub wing: [[f32; 4]; 6],
    pub bare: [[f32; 4]; 11],
    pub crowns: [Crown; CROWNS],
}

/// All of the shader's `Leaves`, bytes.
pub const TOLD: usize = std::mem::size_of::<Told>() + ALL_LINES * std::mem::size_of::<Line>();
pub const ALL_LINES: usize = CROWNS * (LINES + SLEEVE);

/// One leaf: the sine and cosine of its place round the ship, its crown and number; how coarse it is drawn.
pub type Leaf = [f32; 8];

/// The nearest leaf to the star, pixels a side: 34 m each over the whole ship. 12 MB with its depth.
const NEAREST: u32 = 1024;

struct Step {
    leaf: wgpu::RenderPipeline,
    painted: wgpu::RenderPipeline,
    /// The bare film, which one sees through: what is behind it times what it lets through, its own light on top, and once all are drawn how
    /// far off the nearest is.
    film: [wgpu::RenderPipeline; 3],
    keel: wgpu::RenderPipeline,
    sleeve: wgpu::RenderPipeline,
    /// The star's view: all that the leaves let through, and the nearest by itself, with where that is drawn.
    through: wgpu::RenderPipeline,
    nearest: wgpu::RenderPipeline,
    onto: [wgpu::TextureView; 2],
    group: wgpu::BindGroup,
    /// Without the picture of the nearest, for the passes that draw it.
    alone: wgpu::BindGroup,
    told: wgpu::Buffer,
    paint: wgpu::Buffer,
    leaves: wgpu::Buffer,
}

/// The renderer's own.
#[derive(Default)]
pub struct BigLeaves {
    pub told: Option<Told>,
    /// The paint they wear; None for none.
    pub paint: Option<Box<Paint>>,
    /// `LINES` for each crown, then `SLEEVE` for each.
    pub lines: Vec<Line>,
    /// This frame's leaves in view, each level's after the other's, then the keels, and then every leaf once.
    pub leaves: Vec<Leaf>,
    pub levels: [std::ops::Range<u32>; 3],
    /// Every leaf in view, the farthest first: its level and which of `leaves` it is. For leaves one sees through.
    pub far_first: Vec<(usize, u32)>,
    pub keels: std::ops::Range<u32>,
    /// Every leaf, in view or not, as coarse as can be: what throws a shade need not be seen.
    pub all: std::ops::Range<u32>,
    step: Option<Step>,
}

/// What the ship's outside asks its shade of (pbr/09-ship-shade.wgsl), and that part itself.
pub(super) fn shade_text() -> String {
    let bindings = BINDINGS.replace("\r\n", "\n");
    let held = ["@group(0) @binding(8) ", "@group(0) @binding(9) ", "@group(0) @binding(10) ", "@group(0) @binding(11) "];
    let held: Vec<&str> = held.iter().map(|start| bindings.lines().find(|l| l.starts_with(start)).unwrap_or_else(|| panic!("no {start}"))).collect();
    format!("{}\n{}\n", held.join("\n"), SHIP_SHADE.replace("\r\n", "\n"))
}

/// A shader of the ship's outside with the star in the eye's place: its corners go through the star's view over the ship
/// (ship_view.wgsl). Nothing it draws there may ask the camera for anything: it holds zeros.
pub(super) fn from_the_star(whole: &str) -> String {
    let mut text = whole.to_string();
    for (eye, star) in EYE_AND_STAR {
        text = text.replace(eye, star);
    }
    format!("{}\n{text}", SHIP_VIEW.replace("\r\n", "\n"))
}

/// What is said otherwise there. Each stands once in both shaders (all_shaders_tests.rs).
pub(super) const EYE_AND_STAR: [(&str, &str); 3] = [
    ("@group(0) @binding(0) var<uniform> camera: CameraUniforms;", "var<private> camera: CameraUniforms;"),
    ("let clip = camera.view_proj * world;", "let clip = ship_view.view_proj * world;"),
    ("s.clip = taa_jitter(clip);", "s.clip = clip;"),
];

/// The leaves as the star sees them.
pub fn shade_source() -> String {
    format!("{}\n{}", from_the_star(&source()), SHADE.replace("\r\n", "\n"))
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
    out.push_str(&shade_text());
    out.push_str(&PAINTER.replace("\r\n", "\n"));
    out.push_str(&WING.replace("\r\n", "\n"));
    out.push_str(&FILM.replace("\r\n", "\n"));
    out.push_str(&BODY.replace("\r\n", "\n"));
    out
}

fn build(device: &wgpu::Device, camera: &wgpu::BindGroupLayout, most: usize) -> Step {
    let told_all = wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None };
    let picture = wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: false }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false };
    let entry = |binding: u32, visibility: wgpu::ShaderStages, ty: wgpu::BindingType| wgpu::BindGroupLayoutEntry { binding, visibility, ty, count: None };
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("big_leaves"),
        entries: &[entry(0, wgpu::ShaderStages::VERTEX_FRAGMENT, told_all), entry(1, wgpu::ShaderStages::FRAGMENT, picture), entry(2, wgpu::ShaderStages::FRAGMENT, told_all)],
    });
    let layout_alone = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("big_leaves from the star"),
        entries: &[entry(0, wgpu::ShaderStages::VERTEX_FRAGMENT, told_all), entry(2, wgpu::ShaderStages::FRAGMENT, told_all)],
    });
    let onto = [TRANSMIT_FORMAT, wgpu::TextureFormat::Depth32Float].map(|format| {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("nearest leaf"),
            size: wgpu::Extent3d { width: NEAREST, height: NEAREST, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        texture.create_view(&Default::default())
    });
    let buffer = |size: usize, usage: wgpu::BufferUsages| {
        device.create_buffer(&wgpu::BufferDescriptor { label: Some("big_leaves"), size: size as u64, usage: usage | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false })
    };
    let told = buffer(TOLD, wgpu::BufferUsages::UNIFORM);
    let paint = buffer(PAINT, wgpu::BufferUsages::UNIFORM);
    let leaves = buffer(most * std::mem::size_of::<Leaf>(), wgpu::BufferUsages::VERTEX);
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("big_leaves"),
        layout: &layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: told.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&onto[0]) },
            wgpu::BindGroupEntry { binding: 2, resource: paint.as_entire_binding() },
        ],
    });
    let alone = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("big_leaves from the star"),
        layout: &layout_alone,
        entries: &[wgpu::BindGroupEntry { binding: 0, resource: told.as_entire_binding() }, wgpu::BindGroupEntry { binding: 2, resource: paint.as_entire_binding() }],
    });
    let module = |text: String| device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("big_leaves"), source: wgpu::ShaderSource::Wgsl(text.into()) });
    let (eye, star) = (module(source()), module(shade_source()));
    let whole = |first: &wgpu::BindGroupLayout, second: &wgpu::BindGroupLayout| {
        device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("big_leaves"), bind_group_layouts: &[Some(first), Some(second)], immediate_size: 0 })
    };
    let (by_eye, by_star) = (whole(camera, &layout), whole(&ship_shade::view_layout(device), &layout_alone));
    let nearer = |depth_compare| {
        Some(wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth32Float,
            depth_write_enabled: Some(true),
            depth_compare: Some(depth_compare),
            stencil: Default::default(),
            bias: Default::default(),
        })
    };
    let pipeline = |whole: &wgpu::PipelineLayout, module: &wgpu::ShaderModule, vertex: &str, fragment: &str, targets: &[Option<wgpu::ColorTargetState>], depth_stencil: Option<wgpu::DepthStencilState>| {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("big_leaves"),
            layout: Some(whole),
            vertex: wgpu::VertexState {
                module,
                entry_point: Some(vertex),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Leaf>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4],
                })],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState { module, entry_point: Some(fragment), targets, compilation_options: Default::default() }),
            // A film has two sides and both are seen.
            primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
            depth_stencil,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        })
    };
    // As everything solid in the scene: the larger depth is the nearer. In the star's view the smaller is.
    let targets = taa::scene_targets(SCENE_FORMAT, wgpu::BlendState::REPLACE, true);
    let solid = |vertex: &str, fragment: &str| pipeline(&by_eye, &eye, vertex, fragment, &targets, nearer(wgpu::CompareFunction::Greater));
    // The bare film stands behind what is solid and nearer, but no leaf hides another; the last pass leaves the nearest one's distance.
    let one = |src_factor, dst_factor| wgpu::BlendComponent { src_factor, dst_factor, operation: wgpu::BlendOperation::Add };
    let keeps = one(wgpu::BlendFactor::Zero, wgpu::BlendFactor::One);
    // Its own light marks the place as something seen (alpha 1): the eye measures a petal before the stars as a petal and not as empty sky.
    let marks = one(wgpu::BlendFactor::One, wgpu::BlendFactor::Zero);
    let film = |fragment: &str, blend: Option<(wgpu::BlendComponent, wgpu::BlendComponent)>| {
        let mut targets = targets.clone();
        for (n, t) in targets.iter_mut().enumerate() {
            let t = t.as_mut().expect("every one of the scene's targets");
            match (n, blend) {
                (0, Some((color, alpha))) => t.blend = Some(wgpu::BlendState { color, alpha }),
                (0, None) | (_, Some(_)) => t.write_mask = wgpu::ColorWrites::empty(),
                _ => {}
            }
        }
        let depth = nearer(wgpu::CompareFunction::Greater).map(|d| wgpu::DepthStencilState { depth_write_enabled: Some(blend.is_none()), ..d });
        pipeline(&by_eye, &eye, "vs_leaf", fragment, &targets, depth)
    };
    // What each lets through times what the others do, and the nearest one's distance, as the panes of glass there (shadow_transmit.rs).
    let times = wgpu::BlendState {
        color: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::Dst, dst_factor: wgpu::BlendFactor::Zero, operation: wgpu::BlendOperation::Add },
        alpha: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Min },
    };
    let light = |blend| [Some(wgpu::ColorTargetState { format: TRANSMIT_FORMAT, blend, write_mask: wgpu::ColorWrites::ALL })];
    Step {
        leaf: solid("vs_leaf", "fs_leaf"),
        painted: solid("vs_leaf", "fs_painted"),
        film: [
            film("fs_film_lets", Some((one(wgpu::BlendFactor::Dst, wgpu::BlendFactor::Zero), keeps))),
            film("fs_film", Some((one(wgpu::BlendFactor::One, wgpu::BlendFactor::One), marks))),
            film("fs_film_mark", None),
        ],
        keel: solid("vs_keel", "fs_keel"),
        sleeve: solid("vs_sleeve", "fs_sleeve"),
        through: pipeline(&by_star, &star, "vs_leaf", "fs_through", &light(Some(times)), None),
        nearest: pipeline(&by_star, &star, "vs_leaf", "fs_nearest", &light(None), nearer(wgpu::CompareFunction::Less)),
        onto,
        group,
        alone,
        told,
        paint,
        leaves,
    }
}

impl BigLeaves {
    /// This frame's numbers to the card.
    pub fn send(&mut self, device: &wgpu::Device, queue: &impl TakesWork, camera: &wgpu::BindGroupLayout) {
        let Some(told) = &self.told else { return };
        let room = self.leaves.len();
        if self.step.as_ref().is_none_or(|s| s.leaves.size() < (room * std::mem::size_of::<Leaf>()) as u64) {
            self.step = Some(build(device, camera, room.next_power_of_two().max(128)));
        }
        let step = self.step.as_ref().expect("built just now");
        queue.write_buffer(&step.told, 0, bytemuck::bytes_of(told));
        queue.write_buffer(&step.told, std::mem::size_of::<Told>() as u64, bytemuck::cast_slice(&self.lines));
        if let Some(paint) = &self.paint {
            queue.write_buffer(&step.paint, 0, bytemuck::bytes_of(&**paint));
        }
        queue.write_buffer(&step.leaves, 0, bytemuck::cast_slice(&self.leaves));
    }

    /// The leaves in view and their keels, into a pass that has the scene's targets and in which everything solid is drawn: one may see it
    /// through them.
    pub fn paint(&self, pass: &mut wgpu::RenderPass, camera: &wgpu::BindGroup) {
        let Some(step) = &self.step else { return };
        pass.set_bind_group(0, camera, &[]);
        pass.set_bind_group(1, &step.group, &[]);
        pass.set_vertex_buffer(0, step.leaves.slice(..));
        let clear = self.paint.is_none() && self.told.is_some_and(|t| t.wing[5][3] > 0.5);
        let all = |pass: &mut wgpu::RenderPass, pipeline: &wgpu::RenderPipeline| {
            pass.set_pipeline(pipeline);
            for (range, (every, _)) in self.levels.iter().zip(LEVELS) {
                if !range.is_empty() {
                    pass.draw(0..corners(every), range.clone());
                }
            }
        };
        if self.paint.is_some() {
            // The nearest first: a petal behind another then costs nothing, and its paint is the dear part.
            pass.set_pipeline(&step.painted);
            for (level, leaf) in self.far_first.iter().rev() {
                pass.draw(0..corners(LEVELS[*level].0), *leaf..*leaf + 1);
            }
        } else if !clear {
            all(pass, &step.leaf);
        }
        if !self.keels.is_empty() {
            pass.set_pipeline(&step.keel);
            pass.draw(0..KEEL_CORNERS, self.keels.clone());
            pass.set_pipeline(&step.sleeve);
            pass.draw(0..SLEEVE_CORNERS, self.keels.clone());
        }
        if clear {
            for (level, leaf) in &self.far_first {
                for pipeline in &step.film[..2] {
                    pass.set_pipeline(pipeline);
                    pass.draw(0..corners(LEVELS[*level].0), *leaf..*leaf + 1);
                }
            }
            all(pass, &step.film[2]);
        }
    }

    /// Every leaf once, as the star sees it. `view`: the star's (ship_view.wgsl).
    fn as_the_star_sees(&self, pass: &mut wgpu::RenderPass, view: &wgpu::BindGroup, step: &Step, pipeline: &wgpu::RenderPipeline) {
        pass.set_bind_group(0, view, &[]);
        pass.set_bind_group(1, &step.alone, &[]);
        pass.set_vertex_buffer(0, step.leaves.slice(..));
        pass.set_pipeline(pipeline);
        pass.draw(0..corners(LEVELS[LEVELS.len() - 1].0), self.all.clone());
    }

    /// What all of them let through, into the pass of the panes of glass, its viewport set.
    pub fn shade(&self, pass: &mut wgpu::RenderPass, view: &wgpu::BindGroup) {
        if let (Some(step), Some(_)) = (&self.step, &self.told) {
            self.as_the_star_sees(pass, view, step, &step.through);
        }
    }

    /// The nearest of them by itself, for the shade of one leaf on the next.
    pub fn shade_nearest(&self, encoder: &mut wgpu::CommandEncoder, view: &wgpu::BindGroup, timer: Option<wgpu::RenderPassTimestampWrites>) {
        let (Some(step), Some(_)) = (&self.step, &self.told) else { return };
        let nothing = wgpu::Color { r: 1.0, g: 1.0, b: 1.0, a: f64::from(NOTHING_M) };
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("nearest leaf"),
            timestamp_writes: timer,
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &step.onto[0],
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(nothing), store: wgpu::StoreOp::Store },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &step.onto[1],
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Discard }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        self.as_the_star_sees(&mut pass, view, step, &step.nearest);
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
    /// The numbers of the ship's outside to the card ahead of the frame's shadows, which draw it as the star sees it. How it moved
    /// since the last picture comes with the picture itself.
    pub fn send_ship_outside(&mut self) {
        self.big_leaves.send(&self.device, &self.queue, &self.pipeline.camera_bind_group_layout);
        self.ship_outside.send(&self.device, &self.queue, &self.pipeline.camera_bind_group_layout);
    }

    /// The nearest leaf's color and distance (ship_shade.rs), in a pass and a texture of the leaves' own.
    pub(super) fn shade_nearest(&self, encoder: &mut wgpu::CommandEncoder, view: &wgpu::BindGroup) {
        self.big_leaves.shade_nearest(encoder, view, self.pass_timer("gpu.shadow_ship_leaves"));
    }

    /// Every leaf (ship_shade.rs), in the transmittance atlas's pass, the viewport set.
    pub(super) fn shade_leaves(&self, pass: &mut wgpu::RenderPass<'_>, view: &wgpu::BindGroup) {
        self.big_leaves.shade(pass, view);
    }

    /// Draw the leaves over `view`. Call when everything solid of the scene is drawn and has its near shade and its mirrors, for it shows
    /// through them.
    pub fn render_big_leaves_onto(&mut self, view: &wgpu::TextureView) {
        let _cost = humanity_core::frame_costs::stage("cpu.big_leaves");
        let mut b = std::mem::take(&mut self.big_leaves);
        if let Some(told) = b.told.as_mut().filter(|_| b.levels.iter().any(|r| !r.is_empty())) {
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
