//! THE SHIPS OUT THERE, up to 160,000 of them and more (docs/design/ship-generator.md section 12).
//!
//! WHAT IS KEPT WHERE. The graphics card keeps a few bytes a ship: what it is (`Look`, 16 bytes, the end of the ship's
//! 32-byte record, written once) and where it was and how it moved when the processor last worked it out (24 bytes, a slice
//! of the ships a frame: src/engine/far_ships.rs). No ship costs the processor a draw.
//!
//! WHAT A FRAME DOES. A compute pass (`choose` in assets/shaders/far_ships.wgsl) looks at every ship, drops what is out of
//! the picture, works out how much light the rest send to the eye and lists them for one indirect draw, the way the tree
//! cards are chosen (tree_card_cull.rs). Then the spots are drawn over the sky and the planets, before the scene, so our own
//! hull and roof cover them. A spot is four by four pixels whose shares of the light always add up to one (a cubic
//! B-spline), so it glides instead of twinkling, with or without anti-aliasing over time.
//!
//! THE LIGHT is in real units: the star's light on the ship's hull, ends and sail, dimmed by the planet's shadow, its own
//! day seen in at an open end, and its lamps by night, all worked out in closed form ([`light_of`]).
//!
//! WHERE IN THE FRAME. Out in space: after the planets, against their depth, so a planet hides what is behind it and a ship
//! before it shows. Under a planet's air: with the stars, before the planet's pass, so the air and the clouds lie over it.

use bytemuck::{Pod, Zeroable};
use glam::Vec3;

use super::Renderer;

pub const FAR_SHIPS_WGSL: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/far_ships.wgsl"));

/// How many slices the ships are cut into; each frame the processor works one of them out anew.
pub const SLICES: usize = 128;
/// How many moments of a day the light aboard is given for.
pub const HOURS: usize = 64;
/// How many colours of sail there is room for.
pub const SAILS: usize = 16;

/// What a ship is: the last 12 bytes of its record (radius and ring, then rings, parts, facing and clock, then hull, sail,
/// state and how much of it is lived in) and the low half of its seed.
pub type Look = [u32; 4];
/// Where a ship was when it was last worked out, and what that changes by for each radian our own ship goes round: metres.
pub type Place = [f32; 6];

/// The bits of a ship's parts that change its light (the shader's, and `humanity_ship::fleet::parts`).
const DISC: u32 = 1;
const SAIL: u32 = 8;
const BAND: u32 = 16;

/// What the shader's `Frame` holds; its comments say what each is.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct FarFrame {
    pub to_clip: [[f32; 4]; 4],
    pub sun: [f32; 4],
    pub planet: [f32; 4],
    pub eye: [f32; 4],
    pub rules: [f32; 4],
    pub more: [f32; 4],
    pub lamps: [f32; 4],
    pub inside: [f32; 4],
    pub slices: [[f32; 4]; SLICES],
}

/// What does not change from frame to frame: the light aboard through a day (w = how far the lamps are up), the sails'
/// colours and the hulls' paint, in the order the shader reads them.
pub fn tables(hours: &[[f32; 4]; HOURS], sails: &[[f32; 3]], hulls: &[[f32; 3]]) -> Vec<[f32; 4]> {
    let color = |c: &[f32; 3]| [c[0], c[1], c[2], 0.0];
    let mut all = hours.to_vec();
    all.extend((0..SAILS).map(|i| sails.get(i).map_or([0.0; 4], color)));
    all.extend(hulls.iter().map(color));
    all
}

/// How many ships a slice holds, the last one fewer.
pub fn slice_len(ships: usize) -> usize {
    ships.div_ceil(SLICES).max(1)
}

/// The points' indirect draw: four corners, no ship yet.
const NO_POINTS: [u32; 4] = [4, 0, 0, 0];
const POINT_BYTES: u64 = 20;

struct Buffers {
    ships: u32,
    frame: wgpu::Buffer,
    places: wgpu::Buffer,
    point_draw: wgpu::Buffer,
    points: wgpu::Buffer,
    /// What the shader reads, and what `choose` writes.
    read: wgpu::BindGroup,
    lists: wgpu::BindGroup,
    bytes: u64,
}

/// The passes' pipelines and the ships' buffers. Nothing is made until ships are asked for.
#[derive(Default)]
pub struct FarShips {
    kit: Option<Kit>,
    ships: Option<Buffers>,
}

struct Kit {
    read_layout: wgpu::BindGroupLayout,
    lists_layout: wgpu::BindGroupLayout,
    choose: wgpu::ComputePipeline,
    /// The points against the planets' depth, and with none.
    points: wgpu::RenderPipeline,
    points_behind_air: wgpu::RenderPipeline,
}

impl Kit {
    fn new(device: &wgpu::Device, scene_format: wgpu::TextureFormat) -> Self {
        use wgpu::BufferBindingType as B;
        use wgpu::ShaderStages as At;
        let entry = |binding, visibility, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility,
            ty: wgpu::BindingType::Buffer { ty, has_dynamic_offset: false, min_binding_size: None },
            count: None,
        };
        let layout = |label, entries: &[wgpu::BindGroupLayoutEntry]| device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some(label), entries });
        let read = B::Storage { read_only: true };
        let read_layout = layout(
            "far_ships_read",
            &[
                entry(0, At::COMPUTE | At::VERTEX_FRAGMENT, B::Uniform),
                entry(1, At::COMPUTE | At::VERTEX, read),
                entry(2, At::COMPUTE | At::VERTEX, read),
                entry(3, At::COMPUTE | At::VERTEX_FRAGMENT, read),
            ],
        );
        let write = B::Storage { read_only: false };
        let lists_layout = layout("far_ships_lists", &[entry(0, At::COMPUTE, write), entry(1, At::COMPUTE, write)]);
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("far_ships"),
            source: wgpu::ShaderSource::Wgsl(super::tone_curve::with_curve(FAR_SHIPS_WGSL).into()),
        });
        let over = |label, groups: &[Option<&wgpu::BindGroupLayout>]| device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some(label), bind_group_layouts: groups, immediate_size: 0 });
        let choose = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("far_ships_choose"),
            layout: Some(&over("far_ships_choose_layout", &[Some(&read_layout), Some(&lists_layout)])),
            module: &shader,
            entry_point: Some("choose"),
            compilation_options: Default::default(),
            cache: None,
        });
        let draw_layout = over("far_ships_draw_layout", &[Some(&read_layout)]);
        // Light on light, and the alpha left alone: it says how much of a pixel is something other than sky
        // (exposure_meter.wgsl), and a spot of light is sky.
        let one = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add };
        let target = Some(wgpu::ColorTargetState { format: scene_format, blend: Some(wgpu::BlendState { color: one, alpha: one }), write_mask: wgpu::ColorWrites::COLOR });
        let points = |label, depth_stencil| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&draw_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_point"),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: POINT_BYTES,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Uint32x2],
                    })],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState { module: &shader, entry_point: Some("fs_point"), targets: std::slice::from_ref(&target), compilation_options: Default::default() }),
                primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleStrip, cull_mode: None, ..Default::default() },
                depth_stencil,
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        // Reverse-Z, as everything in the scene: a nearer thing is deeper. A spot hides nothing.
        let depth = wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth32Float,
            depth_write_enabled: Some(false),
            depth_compare: Some(wgpu::CompareFunction::GreaterEqual),
            stencil: Default::default(),
            bias: Default::default(),
        };
        let (points, points_behind_air) = (points("far_ships_points", Some(depth)), points("far_ships_points_behind_air", None));
        Kit { read_layout, lists_layout, choose, points, points_behind_air }
    }
}

impl FarShips {
    /// These ships from now on, wherever they were before; none takes everything away.
    pub fn set(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, scene_format: wgpu::TextureFormat, looks: &[Look], tables: &[[f32; 4]]) {
        self.ships = None;
        if looks.is_empty() {
            return;
        }
        use wgpu::BufferUsages as U;
        let kit = self.kit.get_or_insert_with(|| Kit::new(device, scene_format));
        let mut bytes = 0;
        let mut buffer = |label, size: u64, usage| {
            bytes += size;
            device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size, usage, mapped_at_creation: false })
        };
        let n = looks.len() as u64;
        let frame = buffer("far_ships_frame", std::mem::size_of::<FarFrame>() as u64, U::UNIFORM | U::COPY_DST);
        let look = buffer("far_ships_looks", n * 16, U::STORAGE | U::COPY_DST);
        let places = buffer("far_ships_places", n * 24, U::STORAGE | U::COPY_DST);
        let table = buffer("far_ships_tables", std::mem::size_of_val(tables) as u64, U::STORAGE | U::COPY_DST);
        let point_draw = buffer("far_ships_point_draw", 16, U::STORAGE | U::INDIRECT | U::COPY_DST | U::COPY_SRC);
        let points = buffer("far_ships_points", n * POINT_BYTES, U::STORAGE | U::VERTEX | U::COPY_SRC);
        queue.write_buffer(&look, 0, bytemuck::cast_slice(looks));
        queue.write_buffer(&table, 0, bytemuck::cast_slice(tables));
        let group = |label, layout, all: &[&wgpu::Buffer]| {
            let entries: Vec<wgpu::BindGroupEntry> = all.iter().enumerate().map(|(i, b)| wgpu::BindGroupEntry { binding: i as u32, resource: b.as_entire_binding() }).collect();
            device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some(label), layout, entries: &entries })
        };
        let read = group("far_ships_read", &kit.read_layout, &[&frame, &look, &places, &table]);
        let lists = group("far_ships_lists", &kit.lists_layout, &[&point_draw, &points]);
        self.ships = Some(Buffers { ships: looks.len() as u32, frame, places, point_draw, points, read, lists, bytes });
    }

    /// Ship `first` and those after it as the processor just worked them out.
    pub fn place(&self, queue: &wgpu::Queue, first: usize, places: &[Place]) {
        if let Some(b) = &self.ships {
            queue.write_buffer(&b.places, first as u64 * 24, bytemuck::cast_slice(places));
        }
    }

    pub fn vram_bytes(&self) -> u64 {
        self.ships.as_ref().map_or(0, |b| b.bytes)
    }

    /// Choose what this eye sees of them.
    fn choose<'t>(&self, queue: &wgpu::Queue, encoder: &mut wgpu::CommandEncoder, frame: &FarFrame, timer: Option<wgpu::ComputePassTimestampWrites<'t>>) {
        let (Some(kit), Some(b)) = (&self.kit, &self.ships) else { return };
        queue.write_buffer(&b.frame, 0, bytemuck::bytes_of(frame));
        queue.write_buffer(&b.point_draw, 0, bytemuck::cast_slice(&NO_POINTS));
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("Far Ships Choose"), timestamp_writes: timer });
        pass.set_pipeline(&kit.choose);
        pass.set_bind_group(0, &b.read, &[]);
        pass.set_bind_group(1, &b.lists, &[]);
        pass.dispatch_workgroups(b.ships.div_ceil(64), 1, 1);
    }

    fn draw(&self, pass: &mut wgpu::RenderPass<'_>, behind_air: bool) {
        let (Some(kit), Some(b)) = (&self.kit, &self.ships) else { return };
        pass.set_pipeline(if behind_air { &kit.points_behind_air } else { &kit.points });
        pass.set_bind_group(0, &b.read, &[]);
        pass.set_vertex_buffer(0, b.points.slice(..));
        pass.draw_indirect(&b.point_draw, 0);
    }
}

impl Renderer {
    /// The ships out there from now on ([`FarShips::set`]).
    pub fn set_far_ships(&mut self, looks: &[Look], tables: &[[f32; 4]]) {
        let format = self.scene_format();
        self.far_ships.set(&self.device, &self.queue, format, looks, tables);
    }

    /// A slice of them as just worked out ([`FarShips::place`]).
    pub fn place_far_ships(&self, first: usize, places: &[Place]) {
        self.far_ships.place(&self.queue, first, places);
    }

    /// Draw the ships out there into `view`, as the module's words say: `behind_air` right after the stars, else right after
    /// the planets, whose depth is still there.
    pub fn render_far_ships_onto(&self, frame: &FarFrame, behind_air: bool, view: &wgpu::TextureView) {
        if self.far_ships.ships.is_none() {
            return;
        }
        let _cost = humanity_core::frame_costs::stage("cpu.far_ships");
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("Far Ships Encoder") });
        self.far_ships.choose(&self.queue, &mut encoder, frame, self.compute_pass_timer("gpu.far_ships_choose"));
        {
            let depth = wgpu::RenderPassDepthStencilAttachment {
                view: &self.depth_view,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store }),
                stencil_ops: None,
            };
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Far Ships Pass"),
                timestamp_writes: self.pass_timer("gpu.far_ships"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: (!behind_air).then_some(depth),
                ..Default::default()
            });
            self.far_ships.draw(&mut pass, behind_air);
        }
        self.queue.submit([encoder.finish()]);
    }
}

// ─────────────────────────────── The shader's sums, for the processor ───────────────────────────────

#[cfg(test)]
#[path = "far_ships_tests.rs"]
mod tests;

/// A ship's look taken apart, as `ship_of` in the shader does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ship {
    pub radius: f32,
    pub ring: f32,
    pub rings: f32,
    pub parts: u32,
    pub facing: u32,
    pub clock: u32,
    pub hull: u32,
    pub sail: u32,
    pub state: u32,
    pub lived: f32,
}

impl Ship {
    pub fn of([size, has, paint, _]: Look) -> Self {
        Ship {
            radius: (size & 0xffff) as f32 * 0.25,
            ring: (size >> 16) as f32 * 0.25,
            rings: (has & 0xff) as f32,
            parts: (has >> 8) & 0xff,
            facing: (has >> 16) & 0xff,
            clock: has >> 24,
            hull: paint & 0xff,
            sail: (paint >> 8) & 0xff,
            state: (paint >> 16) & 0xff,
            lived: (paint >> 24) as f32 / 255.0,
        }
    }
}

fn xyz(v: [f32; 4]) -> Vec3 {
    Vec3::new(v[0], v[1], v[2])
}

/// Which way a ship's bow points. Twin of the shader's.
pub fn axis_of(f: &FarFrame, s: &Ship) -> Vec3 {
    let a = match s.facing & 3 {
        0 => -xyz(f.sun),
        2 => Vec3::Z,
        _ => Vec3::Y,
    };
    let k = (s.facing >> 2) as f32 + 0.5;
    let lean = f.rules[3] * (k / 64.0).sqrt();
    let round = k * 2.399_963_2;
    let up = if a.z.abs() > 0.7 { Vec3::X } else { Vec3::Z };
    let u = up.cross(a).normalize();
    let w = a.cross(u);
    (a * lean.cos() + (u * round.cos() + w * round.sin()) * lean.sin()).normalize()
}

/// How much of the star a ship at `at` sees past the planet. Twin of the shader's.
pub fn sunlit(f: &FarFrame, at: Vec3) -> f32 {
    let (from_planet, sun) = (at - xyz(f.planet), xyz(f.sun));
    let ahead = from_planet.dot(sun);
    if ahead >= 0.0 {
        return 1.0;
    }
    let off = (from_planet - sun * ahead).length();
    let edge = -ahead * 0.00465;
    let t = ((off - (f.planet[3] - edge)) / (2.0 * edge)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The light aboard at a ship's hour, and how far its lamps are up. Twin of the shader's.
pub fn aboard(f: &FarFrame, tables: &[[f32; 4]], s: &Ship) -> [f32; 4] {
    let t = (f.more[0] + s.clock as f32 / 256.0).fract() * HOURS as f32;
    let i = t as usize;
    let (a, b, k) = (tables[i % HOURS], tables[(i + 1) % HOURS], t - i as f32);
    std::array::from_fn(|c| a[c] + (b[c] - a[c]) * k)
}

/// All the light a ship sends toward the eye. Twin of the shader's, whose words say what the parts are.
pub fn light_of(f: &FarFrame, tables: &[[f32; 4]], s: &Ship, to_eye: Vec3, lit: f32) -> Vec3 {
    use std::f32::consts::PI;
    let (axis, sun) = (axis_of(f, s), xyz(f.sun));
    let (sa, va) = (axis.dot(sun), axis.dot(to_eye));
    let (ls, vs) = ((1.0 - sa * sa).max(0.0).sqrt(), (1.0 - va * va).max(0.0).sqrt());
    let c = ((sun.dot(to_eye) - sa * va) / (ls * vs).max(1e-4)).clamp(-1.0, 1.0);
    let side = ls * vs * 0.5 * ((PI - c.acos()) * c + (1.0 - c * c).max(0.0).sqrt());
    let long = s.rings * s.ring;
    let end = PI * s.radius * s.radius;
    let open_bow = s.parts & BAND != 0;
    let open_stern = open_bow && s.parts & DISC == 0;
    let (hull, inside) = (xyz(tables[HOURS + SAILS + s.hull as usize]), xyz(f.inside));
    let bow = sa.max(0.0) * va.max(0.0);
    let stern = (-sa).max(0.0) * (-va).max(0.0);
    let mut by_the_star = hull * side * s.radius * long;
    by_the_star += (if open_bow { inside } else { hull }) * end * bow;
    by_the_star += (if open_stern { inside } else { hull }) * end * stern;
    if s.parts & SAIL != 0 {
        let wide = s.radius * (f.more[2] + (f.more[3] - f.more[2]) * (s.sail >> 4) as f32 / 15.0);
        by_the_star += xyz(tables[HOURS + (s.sail & 15) as usize]) * (f.lamps[3] * PI * wide * wide * sa.abs() * va.abs());
    }
    let day = aboard(f, tables, s);
    let seen = if open_bow { va.max(0.0) } else { 0.0 } + if open_stern { (-va).max(0.0) } else { 0.0 };
    by_the_star * (f.sun[3] * lit / PI) + inside * xyz(day) * (end * seen / PI) + xyz(f.lamps) * (day[3] * s.lived * s.radius * long * 0.5)
}
