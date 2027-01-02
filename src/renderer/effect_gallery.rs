//! PICTURES OF THE EFFECTS WITHOUT THE GAME (2026-12-23): every effect of `data/effects` and every row of
//! `data/particles.ron`, played in a bare room and painted by the game's own passes, at four moments of its life.
//! For looking at what a file does before anybody walks up to its stand, on a computer that is busy with other
//! things, or on GitHub's machines, which have no graphics card:
//!
//!     just snapshot effects          tests/snapshots/effects_1.png and on
//!     just snapshot particle_rows    tests/snapshots/particle_rows_1.png and on
//!     just snapshot effects_through  tests/snapshots/effects_through_1.png: a portal with a fire and a beam beyond it
//!     just snapshot player_suns      tests/snapshots/player_suns_1.png and _2: a dozen players' suns, and five hundred
//!     gh workflow run pictures.yml --ref <branch> -f names="effects particle_rows"
//!
//! Two effects to a line, four moments of each from left to right; which effect is where is printed. The room is
//! a floor and a wall in tiles of half a metre, lit by a little daylight and by the effect's own lights, and what
//! points somewhere points to the right. The picture is light, shown through the game's tone curve. What the rest of
//! the frame adds is not here: the glow round bright things, the looks over a whole picture.

use super::*;
use crate::renderer::effect_bend::BendPass;
use crate::renderer::effect_pictures::Pictures;
use crate::renderer::camera::OffAxis;
use crate::renderer::effect_shapes::{farthest_first, Next, ShapePass};
use crate::renderer::particle_pool::tests::on_the_card::{camera_layout, half, pool, read, scene_format};
use crate::renderer::particle_pool::{light_at, Draw, ParticlePool};
use crate::renderer::particles::Scene;
use crate::renderer::player_suns::{SunKinds, Standing, FILE};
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
    layout: wgpu::BindGroupLayout,
}

/// An eye in the room, and the picture it sees.
struct Eye {
    /// How it sees the room, and which way a flat thing faces that faces it.
    view: OffAxis,
    axes: (Vec3, Vec3),
    size: (u32, u32),
    /// How bright the day is in the room it sees.
    day: f32,
    /// Its numbers for the room's own metres, and for the effects'.
    cameras: [wgpu::BindGroup; 2],
    color: wgpu::Texture,
    depth: wgpu::TextureView,
    /// From the picture's own square back to the room.
    back: glam::Mat4,
}

/// An eye at `eye` that looks at `at`, in a picture as wide as it is high.
fn looking(eye: Vec3, at: Vec3) -> OffAxis {
    let proj = glam::camera::rh::proj::directx::perspective_infinite_reverse(55f32.to_radians(), 1.0, 0.05);
    OffAxis { view: glam::camera::rh::view::look_at_mat4(eye, at, Vec3::Y), proj, eye }
}

impl Eye {
    /// `at` is the middle of what it looks at, and `home` where the effects' own metres lie to the room's.
    fn new(gpu: &Gpu, studio: &Studio, view: OffAxis, at: Vec3, size: (u32, u32), home: (Quat, Vec3)) -> Self {
        let device = &gpu.device;
        let told = view.moved(home);
        let cameras = [view, told].map(|v| {
            let mut numbers = (v.proj * v.view).to_cols_array().to_vec();
            numbers.extend(v.eye.extend(1.0).to_array());
            let buffer = device.create_buffer(&wgpu::BufferDescriptor { label: Some("Gallery camera"), size: 80, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
            gpu.queue.write_buffer(&buffer, 0, bytemuck::cast_slice(&numbers));
            device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &studio.layout, entries: &[wgpu::BindGroupEntry { binding: 0, resource: buffer.as_entire_binding() }] })
        });
        let target = |format, more| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some("Gallery"),
                size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING | more,
                view_formats: &[],
            })
        };
        let color = target(scene_format(), wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::COPY_DST);
        let depth = target(wgpu::TextureFormat::Depth32Float, wgpu::TextureUsages::empty()).create_view(&Default::default());
        Self { axes: told.facing(home.0 * at + home.1), back: (view.proj * view.view).inverse(), view, size, day: DAYLIGHT, cameras, color, depth }
    }

    /// The way a dot of its picture is seen in.
    fn way(&self, x: u32, y: u32) -> Vec3 {
        let square = |v: u32, of: u32| (v as f32 + 0.5) / of as f32 * 2.0 - 1.0;
        (self.back.project_point3(Vec3::new(square(x, self.size.0), -square(y, self.size.1), 0.5)) - self.view.eye).normalize()
    }

    /// The light that comes from the room at a dot of the picture, in `lamps`' light.
    fn room_at(&self, x: u32, y: u32, lamps: &[RoomLight]) -> Vec3 {
        let (eye, way) = (self.view.eye, self.way(x, y));
        let reach = |far: f32| if far > 0.0 { far } else { f32::INFINITY };
        let (floor, wall) = (reach(-eye.y / way.y), reach((WALL_Z - eye.z) / way.z));
        let at = eye + way * floor.min(wall);
        let tile = if floor < wall { at.x.div_euclid(0.5) + at.z.div_euclid(0.5) } else { at.x.div_euclid(0.5) + at.y.div_euclid(0.5) };
        Vec3::from(light_at(at, lamps, [self.day / EXPOSURE; 3])) * EXPOSURE * if tile.rem_euclid(2.0) < 1.0 { 0.22 } else { 0.30 }
    }
}

impl Studio {
    fn new(gpu: &Gpu) -> Self {
        let device = &gpu.device;
        let layout = camera_layout(device);
        let pool = pool(gpu);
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
            shapes: ShapePass::new(device, &gpu.queue, scene_format(), &layout, pool.seen_layout()),
            bends: BendPass::new(device, scene_format(), &layout, pool.seen_layout()),
            pool,
            room,
            layout,
        }
    }

    /// Step the particles by a frame.
    fn step(&mut self, gpu: &Gpu, ps: &ParticleSystem) {
        let (sources, _, used) = ps.told();
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        self.pool.step(&gpu.device, &gpu.queue, &mut enc, sources, used, [0.0; 4], None);
        gpu.queue.submit(Some(enc.finish()));
    }

    /// The moment as `eye` sees it, each dot's light.
    fn paint(&mut self, gpu: &Gpu, eye: &Eye, lamps: &[RoomLight], pieces: &Pieces, draws: &[Draw]) -> Vec<Vec3> {
        let (device, queue) = (&gpu.device, &gpu.queue);
        let (wide, high) = eye.size;
        let dots: Vec<u16> = (0..wide * high).flat_map(|i| eye.room_at(i % wide, i / wide, lamps).extend(1.0).to_array().map(to_half)).collect();
        let rows = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(wide * 8), rows_per_image: Some(high) };
        queue.write_texture(eye.color.as_image_copy(), bytemuck::cast_slice(&dots), rows, eye.color.size());
        self.shapes.write(device, queue, pieces, glam::Vec3::splat(0.02), 1.0);
        let seen = self.pool.view_group(device, queue, eye.axes.0, eye.axes.1, &eye.view.proj, true, &eye.depth);
        let mut enc = device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &eye.depth,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&self.room);
            pass.set_bind_group(0, &eye.cameras[0], &[]);
            pass.draw(0..4, 0..1);
            pass.draw(4..8, 0..1);
        }
        {
            let view = eye.color.create_view(&Default::default());
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store } })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: &eye.depth, depth_ops: None, stencil_ops: None }),
                ..Default::default()
            });
            for (_, next) in &farthest_first(draws, pieces) {
                match next {
                    Next::Smoke(..) => {}
                    Next::Particles(d) => self.pool.draw(&mut pass, &eye.cameras[1], &seen, std::slice::from_ref(*d)),
                    Next::Piece(p) => self.shapes.draw(&mut pass, &eye.cameras[1], &seen, p),
                }
            }
        }
        self.bends.apply(device, queue, &mut enc, &eye.color, &eye.cameras[1], &seen, &pieces.bends, [None, None]);
        let back = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Gallery picture"),
            size: u64::from(wide * high * 8),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        enc.copy_texture_to_buffer(eye.color.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &back, layout: rows }, eye.color.size());
        queue.submit(Some(enc.finish()));
        read(gpu, &back).chunks_exact(8).map(|d| Vec3::from_array(std::array::from_fn(|k| half(u16::from_le_bytes([d[k * 2], d[k * 2 + 1]]))))).collect()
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

/// A dot's light as a screen takes it.
fn on_screen(light: Vec3) -> image::Rgb<u8> {
    image::Rgb(light.to_array().map(to_screen))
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
    let eye = Eye::new(&gpu, &studio, looking(EYE, AT), AT, (DOTS, DOTS), (Quat::IDENTITY, Vec3::ZERO));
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
                    ps.prepare(&Scene { frames: Frames::default(), eye: EYE, look: (AT - EYE).normalize(), lamps: &lamps, street: None, sky: [DAYLIGHT / EXPOSURE; 3], exposure: EXPOSURE, measured: Vec::new() });
                    studio.step(&gpu, &ps);
                    age_s += FRAME;
                }
                let pieces = player.pieces(false, &Frames::default(), EYE, None);
                let picture = studio.paint(&gpu, &eye, &lamps, &pieces, ps.told().1);
                let (x0, y0) = (((i % ACROSS) * MOMENTS + m) as u32 * DOTS, (i / ACROSS) as u32 * DOTS);
                for (k, dot) in picture.iter().enumerate() {
                    let (x, y) = (k as u32 % DOTS, k as u32 / DOTS);
                    // A dark line between one effect and the next.
                    let edge = y + 2 >= DOTS || (m + 1 == MOMENTS && x + 2 >= DOTS);
                    out.put_pixel(x0 + x, y0 + y, if edge { image::Rgb([0; 3]) } else { on_screen(*dot) });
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

/// A portal in the room, 1.2 m wide and 2.2 m high: where it stands, and where the one it leads to does from there.
const FRAME_AT: Vec3 = Vec3::new(-0.6, 2.2, -0.4);
const BEYOND: Vec3 = Vec3::new(30.0, 0.0, 2.8);
const WIDE: Vec3 = Vec3::new(1.2, 0.0, 0.0);
const DOWN: Vec3 = Vec3::new(0.0, -2.2, 0.0);

/// WHAT BURNS AND GLOWS BEYOND A PORTAL IS SEEN IN IT, AS AN EYE THERE WOULD SEE IT (BUG-836): a campfire and a beam 30 m
/// away, on a home that is turned and far from the middle of the scene. In the portal's picture each dot has the light an
/// eye that much farther on has there; without the effects the two are far apart. Writes the portal without and with
/// them, side by side, to `tests/snapshots/effects_through_1.png`.
#[test]
#[ignore]
fn snapshot_effects_through() {
    let Some(gpu) = open(Ask::new("effects through a portal")) else { return };
    println!("gallery: drawn by {}", gpu.describe());
    let mut studio = Studio::new(&gpu);
    let (mut player, mut ps) = super::tests::shipped();
    ps.pictures = Pictures::read(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data"));
    player.play("campfire", Place::home(Vec3::new(1.0, 0.0, -0.2))).unwrap();
    player.play("campfire", Place::home(BEYOND + Vec3::new(-0.15, 0.0, -1.7))).unwrap();
    player.play("beam", Place::home(BEYOND + Vec3::new(-1.6, 1.3, -1.0)).facing(Vec3::X)).unwrap();
    let home = (Quat::from_rotation_y(0.7), Vec3::new(120.0, -8.0, 45.0));
    let frames = Frames::flat(home);
    let there = |p: Vec3| home.0 * p + home.1;
    let mut lamps = Vec::new();
    for _ in 0..90 {
        player.step(FRAME, false, &mut ps, &mut |_| Some(1));
        ps.tick(FRAME);
        // The room is lit in its own metres, the smoke in the scene's.
        lamps = player.lights(false, &Frames::default());
        ps.prepare(&Scene { frames: frames.clone(), eye: there(EYE), look: home.0 * (AT - EYE).normalize(), lamps: &player.lights(false, &frames), street: None, sky: [DAYLIGHT / EXPOSURE; 3], exposure: EXPOSURE, measured: Vec::new() });
        studio.step(&gpu, &ps);
    }
    let middle = FRAME_AT + (WIDE + DOWN) * 0.5;
    let through = crate::renderer::mirror::through_view(FRAME_AT, WIDE, DOWN, Vec3::Z, BEYOND, EYE, 100.0).unwrap();
    let mut seen = |view: OffAxis, at: Vec3, size: (u32, u32), effects: bool| {
        let eye = Eye::new(&gpu, &studio, view, at, size, home);
        let told = view.moved((ps.told_in().unwrap().home)(at));
        let (draws, mut pieces) = if effects { (ps.seen_from(told.eye, told.look()), player.pieces(false, &frames, told.eye, None)) } else { Default::default() };
        // What bends the picture is left out of a portal's.
        pieces.bends.clear();
        let picture = studio.paint(&gpu, &eye, if effects { &lamps } else { &[] }, &pieces, &draws);
        (eye, picture)
    };
    let size = (384, 704);
    let [without, with] = [false, true].map(|e| seen(through, middle + BEYOND, size, e).1);
    let (eye, here) = seen(looking(EYE, AT), AT, (512, 512), true);
    let (_, direct) = seen(looking(EYE + BEYOND, AT + BEYOND), AT + BEYOND, (512, 512), true);
    let mut out = image::RgbImage::new(1024, 512);
    let (mut off, mut plain, mut dots) = (0.0, 0.0, 0.0);
    for (i, dot) in here.iter().enumerate() {
        let (x, y) = (i as u32 % 512, i as u32 / 512);
        let way = eye.way(x, y);
        let at = EYE + way * ((FRAME_AT.z - EYE.z) / way.z);
        let (u, v) = ((at.x - FRAME_AT.x) / WIDE.x, (at.y - FRAME_AT.y) / DOWN.y);
        let rim = |r: f32| (-r / WIDE.x..1.0 + r / WIDE.x).contains(&u) && (-r / 2.2..1.0 + r / 2.2).contains(&v);
        let [a, b] = [&without, &with].map(|p| {
            if rim(0.0) {
                p[(v * size.1 as f32) as usize * size.0 as usize + (u * size.0 as f32) as usize]
            } else if rim(0.05) {
                Vec3::splat(0.03)
            } else {
                *dot
            }
        });
        out.put_pixel(x, y, on_screen(a));
        out.put_pixel(512 + x, y, on_screen(b));
        if rim(-0.02) {
            let apart = |p: Vec3| on_screen(p).0.iter().zip(on_screen(direct[i]).0).map(|(a, b)| f32::from(a.abs_diff(b))).sum::<f32>() / 3.0;
            off += apart(b);
            plain += apart(a);
            dots += 1.0;
        }
    }
    std::fs::create_dir_all("tests/snapshots").unwrap();
    out.save("tests/snapshots/effects_through_1.png").unwrap();
    println!("gallery: in the portal {:.2} of 255 from what an eye there sees, {:.2} without the effects, {dots} dots", off / dots, plain / dots);
    assert!(off / dots < 3.0 && plain / dots > 8.0, "{:.2} with them, {:.2} without", off / dots, plain / dots);
}

/// A DOZEN PLAYERS' SUNS side by side, two of each kind, then five hundred over a map 24 m across as a person at its edge
/// sees them, both in a dark hall. None flickers: from one tenth of a second to the next no
/// patch of 32 by 32 dots changes by a tenth of white. (A single dot may: the ball turns, and its edge goes over it.)
#[test]
#[ignore]
fn snapshot_player_suns() {
    let Some(gpu) = open(Ask::new("player suns")) else { return };
    println!("gallery: drawn by {}", gpu.describe());
    let mut studio = Studio::new(&gpu);
    let kinds = SunKinds::parse(&std::fs::read_to_string(Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(FILE)).unwrap()).unwrap();
    let mut dozen: Vec<(u64, String, f32)> = Vec::new();
    for seed in 0..500 {
        let star = kinds.star(seed).unwrap();
        if dozen.iter().filter(|d| d.1 == star.kind).count() < 2 {
            dozen.push((seed, star.kind, star.temperature_k));
        }
    }
    dozen.sort_by(|a, b| a.2.total_cmp(&b.2));
    let near = dozen.iter().enumerate().map(|(i, d)| Standing { seed: d.0, at: Vec3::new((i % 4) as f32 * 0.15 - 0.225, 1.35 - (i / 4) as f32 * 0.15, 0.0), there: 1.0 });
    // As leaves are laid round a stem, so that they are spread evenly; on the side of the eye where the room has no wall.
    let crowd = (0..500).map(|i| {
        let (far, round) = (12.0 * (i as f32 / 500.0).sqrt(), i as f32 * 2.399_963);
        Standing { seed: i, at: Vec3::new(far * round.cos(), 0.25, far * round.sin() + 13.0), there: 1.0 }
    });
    println!("gallery: from the left, line by line: {}", dozen.iter().map(|d| format!("{} {:.0} K", d.1, d.2)).collect::<Vec<_>>().join(", "));
    std::fs::create_dir_all("tests/snapshots").unwrap();
    let views = [(near.collect::<Vec<_>>(), Vec3::new(0.0, 1.2, 0.47), Vec3::new(0.0, 1.2, 0.0)), (crowd.collect(), Vec3::new(0.0, 1.7, 0.0), Vec3::new(0.0, 0.4, 8.0))];
    for (n, (standing, from, at)) in views.into_iter().enumerate() {
        let size = (1024, 768);
        let mut view = looking(from, at);
        view.proj = glam::camera::rh::proj::directx::perspective_infinite_reverse(55f32.to_radians(), 4.0 / 3.0, 0.05);
        let mut eye = Eye::new(&gpu, &studio, view, at, size, (Quat::IDENTITY, Vec3::ZERO));
        eye.day = 0.06;
        let mut player = EffectPlayer::default();
        player.suns.set_kinds(kinds.clone());
        player.suns.stand(standing);
        let pictures = [0, 1].map(|_| {
            player.suns.step(0.1);
            let pieces = player.pieces(false, &Frames::default(), from, None);
            studio.paint(&gpu, &eye, &[], &pieces, &[]).into_iter().map(on_screen).collect::<Vec<_>>()
        });
        let patch = |picture: &[image::Rgb<u8>], n: u32| {
            let (x, y) = (n % (size.0 / 32) * 32, n / (size.0 / 32) * 32);
            let dots = (0..32 * 32).map(|i| picture[((y + i / 32) * size.0 + x + i % 32) as usize].0);
            dots.flat_map(|d| d.map(u32::from)).sum::<u32>() / (32 * 32 * 3)
        };
        let most = (0..size.0 * size.1 / 1024).map(|n| patch(&pictures[0], n).abs_diff(patch(&pictures[1], n))).max().unwrap();
        let lit = pictures[0].iter().filter(|d| d.0.into_iter().max() > Some(120)).count();
        let path = format!("tests/snapshots/player_suns_{}.png", n + 1);
        image::RgbImage::from_fn(size.0, size.1, |x, y| pictures[0][(y * size.0 + x) as usize]).save(&path).unwrap();
        println!("gallery: {path}, {lit} dots are bright, and a patch changes by {most} of 255 at most in a tenth of a second");
        assert!(lit > 500 && most < 26, "{lit} bright dots, {most} of 255");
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
