//! PICTURES OF THE EFFECTS WITHOUT THE GAME (2026-12-23): every effect of `data/effects` and every row of
//! `data/particles.ron`, played in a bare room and painted by the game's own passes, at four moments of its life.
//! For looking at what a file does before anybody walks up to its stand, on a computer that is busy with other
//! things, or on GitHub's machines, which have no graphics card:
//!
//!     just snapshot effects          tests/snapshots/effects_1.png and on
//!     just snapshot particle_rows    tests/snapshots/particle_rows_1.png and on
//!     gh workflow run pictures.yml --ref <branch> -f names="effects particle_rows"
//!
//! Two effects to a line, four moments of each from left to right; which effect is where is printed. The room is
//! a floor and a wall in tiles of half a metre, lit by a little daylight and by the effect's own lights, and what
//! points somewhere points to the right. The picture is light, shown through the game's tone curve. What the rest of
//! the frame adds is not here: the glow round bright things, the looks over a whole picture.

use super::*;
use crate::renderer::effect_bend::BendPass;
use crate::renderer::effect_pictures::Pictures;
use crate::renderer::effect_shapes::{Piece, ShapePass};
use crate::renderer::particle_pool::tests::on_the_card::{camera_layout, half, pool, read, scene_format};
use crate::renderer::particle_pool::{light_at, Draw, ParticlePool};
use crate::renderer::particles::Scene;
use crate::renderer::test_gpu::{open, Ask, Gpu};
use crate::renderer::tone_curve::tone_curve;

/// One moment is this many dots across and down.
const DOTS: u32 = 256;
const MOMENTS: usize = 4;
const ACROSS: usize = 2;
/// How many lines of effects one picture holds.
const LINES: usize = 5;
const FRAME: f32 = 1.0 / 30.0;
/// Where the eye is and what it looks at, metres; the wall stands at `WALL_Z`.
const EYE: Vec3 = Vec3::new(0.0, 1.5, 3.4);
const AT: Vec3 = Vec3::new(0.0, 0.9, 0.0);
const WALL_Z: f32 = -1.6;
const DAYLIGHT: f32 = 0.45;
/// What light is multiplied by in the pictures: an eye used to a room under a few ceiling lamps.
const EXPOSURE: f32 = 1.0 / crate::renderer::effect_player::A_POWER;
/// How far from the middle a row of particles may start, in metres.
const WIDEST_M: f32 = 1.0;
/// The way the effects point: across the picture, a little toward the eye.
const ALONG: Vec3 = Vec3::new(1.0, 0.0, 0.25);

/// The floor and the wall, for their depth alone: what they look like is worked out here (`room_at`).
const ROOM: &str = "
struct Camera { view_proj: mat4x4<f32>, view_pos: vec4<f32> };
@group(0) @binding(0) var<uniform> camera: Camera;
@vertex fn vs_main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let across = (f32(i & 1u) - 0.5) * 80.0;
    let along = f32((i >> 1u) & 1u) * 40.0;
    let floor = vec3<f32>(across, 0.0, WALL_Z + along);
    let wall = vec3<f32>(across, along, WALL_Z);
    return camera.view_proj * vec4<f32>(select(wall, floor, i < 4u), 1.0);
}";

/// The room and the passes that paint in it.
struct Studio {
    pool: ParticlePool,
    shapes: ShapePass,
    bends: BendPass,
    room: wgpu::RenderPipeline,
    camera: wgpu::BindGroup,
    seen: wgpu::BindGroup,
    color: wgpu::Texture,
    depth: wgpu::TextureView,
    /// From the picture's own square back to the scene.
    back: glam::Mat4,
}

impl Studio {
    fn new(gpu: &Gpu) -> Self {
        let device = &gpu.device;
        let layout = camera_layout(device);
        let pool = pool(gpu);
        let scene_format = scene_format();
        let projection = glam::camera::rh::proj::directx::perspective_infinite_reverse(55f32.to_radians(), 1.0, 0.05);
        let view_proj = projection * glam::camera::rh::view::look_at_mat4(EYE, AT, Vec3::Y);
        let mut numbers = view_proj.to_cols_array().to_vec();
        numbers.extend(EYE.extend(1.0).to_array());
        let buffer = device.create_buffer(&wgpu::BufferDescriptor { label: Some("Gallery camera"), size: 80, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        gpu.queue.write_buffer(&buffer, 0, bytemuck::cast_slice(&numbers));
        let camera = device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &layout, entries: &[wgpu::BindGroupEntry { binding: 0, resource: buffer.as_entire_binding() }] });
        let target = |format, more| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some("Gallery"),
                size: wgpu::Extent3d { width: DOTS, height: DOTS, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING | more,
                view_formats: &[],
            })
        };
        let color = target(scene_format, wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::COPY_DST);
        let depth = target(wgpu::TextureFormat::Depth32Float, wgpu::TextureUsages::empty()).create_view(&Default::default());
        let look = (AT - EYE).normalize();
        let right = look.cross(Vec3::Y).normalize();
        let seen = pool.view_group(device, &gpu.queue, right, right.cross(look), &projection, true, &depth);
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("Gallery room"), source: wgpu::ShaderSource::Wgsl(ROOM.replace("WALL_Z", &format!("({WALL_Z:?})")).into()) });
        let room = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Gallery room"),
            layout: Some(&device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&layout)], immediate_size: 0 })),
            vertex: wgpu::VertexState { module: &module, entry_point: Some("vs_main"), compilation_options: Default::default(), buffers: &[] },
            fragment: None,
            primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleStrip, ..Default::default() },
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
        });
        Self {
            shapes: ShapePass::new(device, &gpu.queue, scene_format, &layout, pool.seen_layout()),
            bends: BendPass::new(device, scene_format, &layout, pool.seen_layout()),
            pool,
            room,
            camera,
            seen,
            color,
            depth,
            back: view_proj.inverse(),
        }
    }

    /// The light that comes from the room at a dot of the picture, in `lamps`' light.
    fn room_at(&self, x: u32, y: u32, lamps: &[RoomLight]) -> Vec3 {
        let square = |v: u32| (v as f32 + 0.5) / DOTS as f32 * 2.0 - 1.0;
        let way = (self.back.project_point3(Vec3::new(square(x), -square(y), 0.5)) - EYE).normalize();
        let reach = |far: f32| if far > 0.0 { far } else { f32::INFINITY };
        let (floor, wall) = (reach(-EYE.y / way.y), reach((WALL_Z - EYE.z) / way.z));
        let at = EYE + way * floor.min(wall);
        let tile = if floor < wall { at.x.div_euclid(0.5) + at.z.div_euclid(0.5) } else { at.x.div_euclid(0.5) + at.y.div_euclid(0.5) };
        Vec3::from(light_at(at, lamps, [DAYLIGHT / EXPOSURE; 3])) * EXPOSURE * if tile.rem_euclid(2.0) < 1.0 { 0.22 } else { 0.30 }
    }

    /// Step the particles by a frame.
    fn step(&mut self, gpu: &Gpu, ps: &ParticleSystem) {
        let (sources, _, used) = ps.told();
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        self.pool.step(&gpu.device, &gpu.queue, &mut enc, sources, used, [0.0; 4], None);
        gpu.queue.submit(Some(enc.finish()));
    }

    /// The moment as it is now, each dot red, green and blue as a screen takes them.
    fn paint(&mut self, gpu: &Gpu, lamps: &[RoomLight], pieces: &Pieces, draws: &[Draw]) -> Vec<[u8; 3]> {
        let (device, queue) = (&gpu.device, &gpu.queue);
        let dots: Vec<u16> = (0..DOTS * DOTS).flat_map(|i| self.room_at(i % DOTS, i / DOTS, lamps).extend(1.0).to_array().map(to_half)).collect();
        let rows = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(DOTS * 8), rows_per_image: Some(DOTS) };
        queue.write_texture(self.color.as_image_copy(), bytemuck::cast_slice(&dots), rows, self.color.size());
        self.shapes.write(device, queue, pieces, glam::Vec3::splat(0.02), 1.0);
        let mut enc = device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&self.room);
            pass.set_bind_group(0, &self.camera, &[]);
            pass.draw(0..4, 0..1);
            pass.draw(4..8, 0..1);
        }
        {
            let view = self.color.create_view(&Default::default());
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store } })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: &self.depth, depth_ops: None, stencil_ops: None }),
                ..Default::default()
            });
            // Farthest first, as the game draws them (`Renderer::draw_effects_onto`).
            enum Next<'a> {
                Particles(&'a Draw),
                Piece(Piece),
            }
            let mut all: Vec<(f32, Next)> = draws.iter().map(|d| (d.away, Next::Particles(d))).collect();
            all.extend(pieces.sorted().into_iter().map(|p| (p.away, Next::Piece(p))));
            all.sort_by(|a, b| b.0.total_cmp(&a.0));
            for (_, next) in &all {
                match next {
                    Next::Particles(d) => self.pool.draw(&mut pass, &self.camera, &self.seen, std::slice::from_ref(*d)),
                    Next::Piece(p) => self.shapes.draw(&mut pass, &self.camera, &self.seen, p),
                }
            }
        }
        self.bends.apply(device, queue, &mut enc, &self.color, &self.camera, &self.seen, &pieces.bends, [None, None]);
        let back = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Gallery picture"),
            size: u64::from(DOTS * DOTS * 8),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        enc.copy_texture_to_buffer(self.color.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &back, layout: rows }, self.color.size());
        queue.submit(Some(enc.finish()));
        read(gpu, &back).chunks_exact(8).map(|d| std::array::from_fn(|k| to_screen(half(u16::from_le_bytes([d[k * 2], d[k * 2 + 1]]))))).collect()
    }
}

/// A number from nothing to 65,000 in half precision.
fn to_half(v: f32) -> u16 {
    if v < 6.2e-5 {
        return 0;
    }
    let bits = v.min(65_000.0).to_bits();
    (((bits >> 23) - 112) << 10 | bits >> 13 & 0x3ff) as u16
}

/// Light as the screen's own number for it: through the tone curve, as the game shows it, and sRGB.
fn to_screen(v: f32) -> u8 {
    let v = tone_curve(v);
    let v = if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
    (v * 255.0).round() as u8
}

/// Play each of `names` (an effect, or with `rows` a row of the particles alone) and write what it looks like to
/// `tests/snapshots/<sheet>_<n>.png`.
fn write(sheet: &str, names: &[String], rows: bool) {
    let Some(gpu) = open(Ask::new("effect gallery")) else { return };
    println!("gallery: drawn by {}", gpu.describe());
    let data = Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let mut studio = Studio::new(&gpu);
    let wide = DOTS * (MOMENTS * ACROSS) as u32;
    std::fs::create_dir_all("tests/snapshots").unwrap();
    for (n, on_sheet) in names.chunks(ACROSS * LINES).enumerate() {
        let mut out = image::RgbImage::new(wide, DOTS * on_sheet.len().div_ceil(ACROSS) as u32);
        for (i, name) in on_sheet.iter().enumerate() {
            let (mut player, mut ps) = super::tests::shipped();
            ps.pictures = Pictures::read(&data);
            let mut lasts_s = 0.0;
            let mut row = None;
            if rows {
                let mut def = ps.def(name).unwrap().clone();
                let mut from = Vec3::Y * 0.8;
                if def.spawn_radius > WIDEST_M {
                    // One that fills the air around you (rain, drifting leaves): as much of it as the room holds.
                    from.y = if def.direction.y < 0.0 { 2.2 } else { 1.0 };
                    def.spawn_radius = WIDEST_M;
                    def.spawn_rate = def.spawn_rate.min(80.0);
                    ps.defs.set(name, def);
                }
                let id = ps.start(name, from, Space::Home);
                ps.get_mut(id).unwrap().floor = Some(0.0);
                row = Some(id);
            } else {
                player.play(name, Place::home(Vec3::ZERO).facing(ALONG)).unwrap();
                lasts_s = player.get(name).unwrap().lasts_s;
            }
            let bursts = rows && ps.def(name).unwrap().burst > 0;
            let mut age_s = 0.0;
            for m in 0..MOMENTS {
                // One that ends, through its life; one that goes on, as it starts and as it stays.
                let until_s = if bursts {
                    [0.07, 0.3, 0.8, 1.6][m]
                } else if lasts_s > 0.0 {
                    lasts_s * [0.12, 0.35, 0.6, 0.85][m]
                } else {
                    [0.3, 1.0, 2.5, 5.0][m]
                };
                let mut lamps = Vec::new();
                while age_s < until_s {
                    if bursts && age_s == 0.0 {
                        ps.burst(row.unwrap());
                    }
                    player.step(FRAME, false, &mut ps, &mut |_| Some(1));
                    ps.tick(FRAME);
                    lamps = player.lights(false, &Frames::default());
                    ps.prepare(&Scene { frames: Frames::default(), eye: EYE, look: (AT - EYE).normalize(), lamps: &lamps, sky: [DAYLIGHT / EXPOSURE; 3], exposure: EXPOSURE, measured: Vec::new() });
                    studio.step(&gpu, &ps);
                    age_s += FRAME;
                }
                let pieces = player.pieces(false, &Frames::default(), EYE, None);
                let picture = studio.paint(&gpu, &lamps, &pieces, ps.told().1);
                let (x0, y0) = (((i % ACROSS) * MOMENTS + m) as u32 * DOTS, (i / ACROSS) as u32 * DOTS);
                for (k, dot) in picture.iter().enumerate() {
                    let (x, y) = (k as u32 % DOTS, k as u32 / DOTS);
                    // A dark line between one effect and the next.
                    let edge = y + 2 >= DOTS || (m + 1 == MOMENTS && x + 2 >= DOTS);
                    out.put_pixel(x0 + x, y0 + y, image::Rgb(if edge { [0; 3] } else { *dot }));
                }
            }
        }
        let path = format!("tests/snapshots/{sheet}_{}.png", n + 1);
        out.save(&path).unwrap();
        for (line, two) in on_sheet.chunks(ACROSS).enumerate() {
            println!("gallery: {path}, line {}: {}", line + 1, two.join(" | "));
        }
    }
}

#[test]
#[ignore]
fn snapshot_effects() {
    let names: Vec<String> = super::tests::shipped().0.names().map(str::to_string).collect();
    write("effects", &names, false);
}

#[test]
#[ignore]
fn snapshot_particle_rows() {
    let names: Vec<String> = super::tests::shipped().1.defs.ids().map(|n| n.to_string()).collect();
    write("particle_rows", &names, true);
}
