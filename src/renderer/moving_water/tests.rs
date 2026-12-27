//! The water's shaders: read as the game puts them together, held against flight.rs on a graphics card, and a picture
//! of a whole fountain without the game:
//!
//!     just snapshot fountain         tests/snapshots/fountain_1.png and on
//!     gh workflow run pictures.yml --ref <branch> -f names="fountain"

use std::path::Path;

use glam::{Quat, Vec3};
use wgpu::util::DeviceExt;

use super::draw::{draw, look_source, Bits, Blocks, Eye, Into, Kit, Lamp, Onto, Pictures, Shot, WaterRow, FLY, LAMPS, WATER};
use super::pool::buffer_entry;
use super::*;
use crate::renderer::scene_copy::SceneCopy;
use crate::renderer::test_gpu::{self, Ask, Gpu};
use crate::renderer::tone_curve::tone_curve;
use crate::renderer::{near_shade, scene_target, taa};

const SEA: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/92-clear-water.wgsl"));

fn ring() -> Fall {
    Fall { turn: Vec3::X * -(9.80665f32 / 2286.0).sqrt(), pull: 9.80665 }
}

fn all() -> pieces::Pieces {
    pieces::Pieces::read(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data"))
}

pub(super) fn town() -> (Setup, fountain::Look) {
    let f = Fountains::parse(humanity_core::embedded_data::WATER_FOUNTAINS_RON).expect("the shipped file reads");
    (f.setups["town"].clone(), f.look)
}

#[test]
fn the_shaders_validate_as_the_game_puts_them_together() {
    let surface_shader = crate::renderer::shader_loader::assembled_pbr_source();
    for (name, src) in sources(surface_shader).into_iter().chain([("the look in the test's place", look_source(&surface(), Some(PLAIN_PLACE)))]) {
        let module = wgpu::naga::front::wgsl::parse_str(&src).unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(&src)));
        wgpu::naga::valid::Validator::new(wgpu::naga::valid::ValidationFlags::all(), wgpu::naga::valid::Capabilities::all())
            .validate(&module)
            .unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(&src)));
    }
}

/// A shader may read sixteen pictures. The tests of the look have a small stand-in for the surface shader's groups, so here it is made
/// with the game's own, and with its own light: on 2026-12-26 the joined game refused it, and every fountain stood dry.
/// Seen red (run 52050446363) with eight pictures more in its light: "Too many bindings of type SampledTextures in Stage ShaderStages(FRAGMENT),
/// limit is 16, count was 18"
#[test]
fn the_look_fits_beside_the_games_own_groups() {
    let Some(gpu) = test_gpu::open(Ask::new("the_look_fits_beside_the_games_own_groups")) else { return };
    let device = &gpu.device;
    let (camera, textures) = (crate::renderer::pipeline::scene_camera_layout(device), draw::light_layout(device));
    let into = Into { scene_format: scene_target::SCENE_FORMAT, depth_format: wgpu::TextureFormat::Depth32Float, camera: &camera, textures: &textures };
    let look = look_source(crate::renderer::shader_loader::assembled_pbr_source(), None);
    let kit = Kit::new(device, look.clone(), &into);
    draw::RoomKit::new(device, &look, &into, &kit.shared());
}

/// The blocks are as long here as there: a number more or less moves all that follow it.
#[test]
fn the_shaders_rows_are_these() {
    let src = WATER;
    let at = src.find("struct Water {").expect("the block");
    let body = &src[at..at + src[at..].find("\n}").expect("its end")];
    let rows = body.matches(": vec4<").count() + 4 * body.matches(": mat4x4<").count() + 2 * LAMPS;
    assert!(body.contains(&format!("array<Lamp, {LAMPS}>")));
    assert_eq!(size_of::<WaterRow>(), 16 * rows, "Water is {} bytes, its row {}", 16 * rows, size_of::<WaterRow>());
    assert!(FLY.contains(&format!("array<Piece, {}>", draw::PIECES)));
}

/// What `body` writes into `answers`, run once on a card after 00-water.wgsl.
fn ask(gpu: &Gpu, fall: Fall, body: &str, answers: usize) -> Vec<[f32; 4]> {
    let device = &gpu.device;
    let source = format!(
        "{}\n@group(0) @binding(0) var<uniform> water: Water;\n@group(0) @binding(1) var<storage, read_write> answers: array<vec4<f32>>;\n@compute @workgroup_size(1) fn ask() {{\n{body}\n}}\n",
        WATER
    );
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("water test"), source: wgpu::ShaderSource::Wgsl(source.into()) });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: None, layout: None, module: &module, entry_point: Some("ask"), compilation_options: Default::default(), cache: None });
    // The block's first rows are where it stands and how things fall there; the rest is not asked for.
    let mut block = vec![[0.0f32; 4]; size_of::<WaterRow>() / 16];
    block[..4].copy_from_slice(&Mat4::IDENTITY.to_cols_array_2d());
    block[4] = fall.turn.extend(fall.pull).to_array();
    let block = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(&block), usage: wgpu::BufferUsages::UNIFORM });
    let size = (answers * 16) as u64;
    let out = device.create_buffer(&wgpu::BufferDescriptor { label: None, size, usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false });
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[wgpu::BindGroupEntry { binding: 0, resource: block.as_entire_binding() }, wgpu::BindGroupEntry { binding: 1, resource: out.as_entire_binding() }],
    });
    let mut enc = device.create_command_encoder(&Default::default());
    {
        let mut pass = enc.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(1, 1, 1);
    }
    gpu.queue.submit([enc.finish()]);
    bytemuck::cast_slice(&read(gpu, &out)).to_vec()
}

pub(super) fn read(gpu: &Gpu, from: &wgpu::Buffer) -> Vec<u8> {
    let to = gpu.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: from.size(), usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
    let mut enc = gpu.device.create_command_encoder(&Default::default());
    enc.copy_buffer_to_buffer(from, 0, &to, 0, from.size());
    gpu.queue.submit([enc.finish()]);
    to.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("it is read back"));
    gpu.device.poll(wgpu::PollType::wait_indefinitely()).expect("the card answers");
    let out = to.slice(..).get_mapped_range().expect("mapped").to_vec();
    out
}

#[test]
fn a_drop_flies_on_the_card_as_it_does_here() {
    let Some(gpu) = test_gpu::open(Ask::new("a drop's flight")) else { return };
    let (from, speed) = (Vec3::new(0.3, 0.42, -0.2), Vec3::new(0.8, 9.92, -0.5));
    let body: String = (0..12)
        .map(|i| {
            let t = i as f32 * 0.25;
            format!("{{ let f = flies(vec3<f32>({:?}, {:?}, {:?}), vec3<f32>({:?}, {:?}, {:?}), {t:?}); answers[{}] = vec4<f32>(f.at, 0.0); answers[{}] = vec4<f32>(f.goes, 0.0); }}\n", from.x, from.y, from.z, speed.x, speed.y, speed.z, 2 * i, 2 * i + 1)
        })
        .collect();
    for fall in [ring(), Fall::plain(1.62), Fall::plain(0.0)] {
        let got = ask(&gpu, fall, &body, 24);
        for i in 0..12 {
            let t = i as f32 * 0.25;
            let (at, goes) = fall.flies(from, speed, t);
            let [a, b] = [got[2 * i], got[2 * i + 1]].map(|v| Vec3::new(v[0], v[1], v[2]));
            assert!(a.distance(at) < 2.0e-4 && b.distance(goes) < 2.0e-4, "after {t} s they are {} m apart, {} m/s", a.distance(at), b.distance(goes));
        }
    }
}

// ── A FOUNTAIN IN A PICTURE ──

/// Of the surface shader what the look calls: the sea's functions as they are, and plain ones for the rest.
fn surface() -> String {
    let sea = SEA.replace('\r', "");
    let cut = |start: &str, end: &str| {
        let at = sea.find(start).unwrap_or_else(|| panic!("the sea has {start}"));
        sea[at..at + sea[at..].find(end).expect("it ends")].to_owned()
    };
    format!(
        "struct Seen {{ view_proj: mat4x4<f32>, prev_view_proj: mat4x4<f32>, view_pos: vec4<f32>, taa: vec4<f32>, taa_hash: vec4<f32>, sea: vec4<f32>, sea_more: vec4<f32>, key: vec4<f32>, key_way: vec4<f32>, over: vec4<f32>, under: vec4<f32> }}\n\
         @group(0) @binding(0) var<uniform> camera: Seen;\n@group(3) @binding(0) var albedo_texture: texture_2d<f32>;\n@group(3) @binding(1) var albedo_sampler: sampler;\n\
         const PI: f32 = 3.14159265;\nconst WATER_F0: f32 = 0.0203;\nconst SEA_BEND_MAX_M: f32 = 30.0;\nconst SEA_SKY: f32 = 6.0e4;\n\
         fn light_seen(c: vec3<f32>) -> vec3<f32> {{ return c; }}\nfn taa_jitter(c: vec4<f32>) -> vec4<f32> {{ return c; }}\nfn taa_motion(a: vec3<f32>, b: vec3<f32>) -> vec2<f32> {{ return a.xy - b.xy; }}\n{}\n{}\n",
        cut("fn sea_on_screen(", "// How deep a place is under the calm sea") + &cut("fn sea_kept(", "// The light deep water sends back up"),
        cut("fn sea_grain(", "// The parts are"),
    )
}

/// A square under an open sky, in 41-place.wgsl's place: paving below, a hedge round the horizon, the sky over it.
const PLAIN_PLACE: &str = "
fn water_round(p: vec3<f32>, way: vec3<f32>, place: WaterPlace) -> vec3<f32> {
    let sky = mix(camera.over.rgb * 1.5, camera.over.rgb, sqrt(clamp(way.y, 0.0, 1.0)));
    let hedge = camera.under.rgb * vec3<f32>(0.25, 0.4, 0.2);
    return mix(mix(camera.under.rgb, hedge, smoothstep(-0.12, 0.0, way.y)), sky, smoothstep(0.10, 0.22, way.y));
}
fn water_place(p: vec3<f32>) -> WaterPlace {
    return WaterPlace(vec3<f32>(0.0, 1.0, 0.0), camera.key_way.xyz, camera.key.rgb, camera.over.rgb, camera.under.rgb);
}
";

/// The light a picture is taken in.
#[derive(Clone, Copy)]
pub(super) struct Day {
    key: Vec3,
    key_way: Vec3,
    over: Vec3,
    lamps: [Option<(Vec3, Vec3)>; 2],
}

/// A box of one colour, from corner to corner.
pub(super) type Block = (Vec3, Vec3, Vec3);

/// Everything round the water: the rim and the floor of the basin, the nozzle, a post, hedges, two houses.
fn blocks() -> Vec<Block> {
    let v = Vec3::new;
    let stone = v(0.46, 0.42, 0.36);
    let green = v(0.05, 0.09, 0.03);
    vec![
        (v(-2.5, 0.0, -2.5), v(2.5, 0.45, -2.05), stone),
        (v(-2.5, 0.0, 2.95), v(2.5, 0.45, 3.4), stone),
        (v(-2.5, 0.0, -2.05), v(-2.05, 0.45, 2.95), stone),
        (v(2.05, 0.0, -2.05), v(2.5, 0.45, 2.95), stone),
        (v(-2.05, 0.0, -2.05), v(2.05, 0.06, 2.95), v(0.40, 0.46, 0.46)),
        (v(-0.035, 0.06, -0.035), v(0.035, 0.42, 0.035), v(0.16, 0.13, 0.10)),
        (v(0.58, 0.0, -0.02), v(0.62, 5.5, 0.02), v(0.6, 0.6, 0.55)),
        (v(8.0, 0.0, -12.0), v(9.0, 2.4, 14.0), green),
        (v(-14.0, 0.0, -10.0), v(9.0, 2.4, -9.0), green),
        (v(15.0, 0.0, -10.0), v(24.0, 7.0, 0.0), v(0.55, 0.40, 0.30)),
        (v(15.0, 0.0, 3.0), v(24.0, 5.5, 12.0), v(0.50, 0.48, 0.44)),
        (v(-6.0, 0.0, -24.0), v(5.0, 7.5, -15.0), v(0.52, 0.44, 0.34)),
    ]
}

/// What the ray from `from` along `way` meets first: how far, which way it faces, its colour.
fn meets(blocks: &[Block], from: Vec3, way: Vec3) -> Option<(f32, Vec3, Vec3)> {
    let mut best: Option<(f32, Vec3, Vec3)> = None;
    if way.y < -1e-5 {
        let t = -from.y / way.y;
        let p = from + way * t;
        let (a, b) = (p.x.rem_euclid(0.6), p.z.rem_euclid(0.6));
        let joint = a.min(b) < 0.012;
        let slab = ((p.x / 0.6).floor() * 12.9 + (p.z / 0.6).floor() * 78.2).sin().abs() * 0.05;
        best = Some((t, Vec3::Y, if joint { Vec3::splat(0.12) } else { Vec3::new(0.30, 0.29, 0.27) + slab }));
    }
    for (lo, hi, colour) in blocks {
        let (a, b) = ((*lo - from) / way, (*hi - from) / way);
        let (near, far) = (a.min(b), a.max(b));
        let t = near.max_element();
        if t > 1e-4 && t <= far.min_element() && best.is_none_or(|b| t < b.0) {
            let n = if near.x == t { Vec3::X } else if near.y == t { Vec3::Y } else { Vec3::Z };
            let p = from + way * t;
            // The basin's floor is laid in small tiles.
            let tiled = hi.y < 0.1 && n == Vec3::Y;
            let tile = |v: f32| v.rem_euclid(0.15) < 0.008;
            let c = if tiled && (tile(p.x) || tile(p.z)) { *colour * 0.45 } else { *colour };
            best = Some((t, -n * way.dot(n).signum(), c));
        }
    }
    best
}

/// The light along a ray, and how far it goes.
fn light_along(blocks: &[Block], day: &Day, from: Vec3, way: Vec3) -> (Vec3, f32) {
    let Some((t, n, colour)) = meets(blocks, from, way) else {
        return (day.over.lerp(day.over * 1.5, 1.0 - way.y.clamp(0.0, 1.0).sqrt()), 6.5e4);
    };
    let p = from + way * t + n * 1e-3;
    let sun = n.dot(day.key_way).max(0.0);
    let lit = if sun > 0.0 && meets(blocks, p, day.key_way).is_none() { day.key * sun / std::f32::consts::PI } else { Vec3::ZERO };
    let round = day.over * (0.5 + 0.5 * n.y) * 0.8 + day.over * 0.12;
    let lamps: Vec3 = day.lamps.iter().flatten().map(|(at, light)| {
        let to = *at - p;
        *light * (n.dot(to.normalize()).max(0.0) / (1.0 + to.length_squared()) / std::f32::consts::PI)
    }).sum();
    (colour * (lit + round + lamps), t)
}

pub(super) struct Studio {
    pub gpu: Gpu,
    pub kit: Kit,
    bits: Bits,
    pieces: pieces::Pieces,
    camera_layout: wgpu::BindGroupLayout,
    texture_layout: wgpu::BindGroupLayout,
    depth_fill: wgpu::RenderPipeline,
}

const DEPTH_FILL: &str = "
@group(0) @binding(0) var far: texture_2d<f32>;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> { return vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0); }
@fragment fn fs(@builtin(position) p: vec4<f32>) -> @builtin(frag_depth) f32 { return 0.05 / textureLoad(far, vec2<i32>(p.xy), 0).r; }
";

impl Studio {
    /// What a room's water needs besides.
    pub fn room_kit(&self) -> draw::RoomKit {
        let into = Into { scene_format: scene_target::SCENE_FORMAT, depth_format: wgpu::TextureFormat::Depth32Float, camera: &self.camera_layout, textures: &self.texture_layout };
        draw::RoomKit::new(&self.gpu.device, &look_source(&surface(), Some(PLAIN_PLACE)), &into, &self.kit.shared())
    }

    pub fn open(name: &'static str) -> Option<Self> {
        let gpu = test_gpu::open(Ask::new(name))?;
        let device = &gpu.device;
        let camera_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &[buffer_entry(0, wgpu::ShaderStages::VERTEX_FRAGMENT, wgpu::BufferBindingType::Uniform)] });
        let picture = |binding, filterable| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false },
            count: None,
        };
        let texture_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[picture(0, true), wgpu::BindGroupLayoutEntry { binding: 1, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None }],
        });
        let into = Into { scene_format: scene_target::SCENE_FORMAT, depth_format: wgpu::TextureFormat::Depth32Float, camera: &camera_layout, textures: &texture_layout };
        let kit = Kit::new(device, look_source(&surface(), Some(PLAIN_PLACE)), &into);
        let pieces = all();
        let bits = Bits::new(device, &gpu.queue, &pieces.bits);
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(DEPTH_FILL.into()) });
        let far_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &[picture(0, false)] });
        let depth_fill = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&far_layout)], immediate_size: 0 })),
            vertex: wgpu::VertexState { module: &module, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
            fragment: Some(wgpu::FragmentState { module: &module, entry_point: Some("fs"), compilation_options: Default::default(), targets: &[] }),
            primitive: Default::default(),
            depth_stencil: Some(wgpu::DepthStencilState { format: wgpu::TextureFormat::Depth32Float, depth_write_enabled: Some(true), depth_compare: Some(wgpu::CompareFunction::Always), stencil: Default::default(), bias: Default::default() }),
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        Some(Self { kit, bits, pieces, camera_layout, texture_layout, depth_fill, gpu })
    }

    fn standing(&self, f: &Fountain, setup: &Setup, look: &fountain::Look) -> Standing {
        let mut playback = Playback::new(7);
        for _ in 0..160 {
            playback.step(0.05, f.runs, setup, look, &f.fall, &self.pieces);
        }
        let (lo, hi) = reaches(setup, &f.fall);
        let grid = setup.pool.as_ref().and_then(|p| pool::Grid::of(p, 0.025));
        let pool = grid.map(|g| pool::Pool::new(&self.gpu.device, &self.gpu.queue, &self.kit.steps, g));
        Standing { id: f.id, source: f.source.clone(), size: 1.0, setup: setup.clone(), cell_m: 0.025, playback, pool, blocks: Blocks::new(&self.gpu.device), lo, hi }
    }

    fn step(&self, s: &mut Standing, f: &Fountain, look: &fountain::Look, dt: f32) {
        let presses = s.playback.step(dt, f.runs, &s.setup, look, &f.fall, &self.pieces);
        let mut enc = self.gpu.device.create_command_encoder(&Default::default());
        if let Some(p) = &mut s.pool {
            let ways = pool::Ways { pull: f.fall.pull, ripples_last_s: look.ripples_last_s, drag: look.drag, foam_lasts_s: look.foam_lasts_s };
            p.step(&self.gpu.queue, &mut enc, &self.kit.steps, dt, &presses, ways, None);
        }
        self.gpu.queue.submit([enc.finish()]);
    }

    /// The fountain from `at`, looking at `to`, `high` degrees from top to bottom, as light, dot by dot.
    fn paint(&self, s: &Standing, f: &Fountain, look: &fountain::Look, day: &Day, view: (Vec3, Vec3, f32), size: (u32, u32)) -> Vec<Vec3> {
        let shot = Shot {
            blocks: &s.blocks,
            into: f.into,
            fall: f.fall,
            pool: s.pool.as_ref(),
            rim_m: s.setup.rim_m(),
            playing: &s.playback.playing,
            room: None,
            clock: s.playback.clock,
            share: 1.0,
            lamps: Vec::new(),
            look,
            dt: 1.0 / 60.0,
            part: [0; 4],
        };
        self.paint_shot(shot, (s.lo, s.hi), &blocks(), day, view, size)
    }

    /// The same of any water that is all between `lo` and `hi`, among `blocks`. Its lamps and its part of the picture are filled in
    /// here.
    pub fn paint_shot(&self, mut shot: Shot<'_>, (lo, hi): (Vec3, Vec3), blocks: &[Block], day: &Day, (at, to, high): (Vec3, Vec3, f32), size: (u32, u32)) -> Vec<Vec3> {
        let (device, queue) = (&self.gpu.device, &self.gpu.queue);
        let view = glam::camera::rh::view::look_at_mat4(at, to, Vec3::Y);
        // Far and near changed over, the far plane so far off that depth is 0.05 / metres.
        let proj = glam::camera::rh::proj::directx::perspective(high.to_radians(), size.0 as f32 / size.1 as f32, 1.0e6, 0.05);
        let eye = Eye::new(at, view, proj, [0.0; 2], size);
        let rows: Vec<Vec<([f32; 4], f32)>> = std::thread::scope(|scope| {
            let eye = &eye;
            let workers: Vec<_> = (0..8)
                .map(|w| {
                    scope.spawn(move || {
                        let (from, to) = (size.1 * w / 8, size.1 * (w + 1) / 8);
                        (from..to)
                            .flat_map(|y| (0..size.0).map(move |x| (x, y)))
                            .map(|(x, y)| {
                                let ndc = ((x as f32 + 0.5) / size.0 as f32 * 2.0 - 1.0, 1.0 - (y as f32 + 0.5) / size.1 as f32 * 2.0);
                                let ray = eye.ahead + eye.right * ndc.0 + eye.up * ndc.1;
                                let long = ray.length();
                                let (c, t) = light_along(blocks, day, at, ray / long);
                                (c.extend(1.0).to_array(), (t / long).min(6.5e4))
                            })
                            .collect()
                    })
                })
                .collect();
            workers.into_iter().map(|w| w.join().expect("a painter")).collect()
        });
        let dots: Vec<([f32; 4], f32)> = rows.concat();
        let halves: Vec<u16> = dots.iter().flat_map(|d| d.0.map(crate::renderer::atmo_luts::f32_to_f16_bits)).collect();
        let fars: Vec<f32> = dots.iter().map(|d| d.1).collect();
        let target = |format, usage| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: usage | wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
        };
        use wgpu::TextureUsages as U;
        let scene = target(scene_target::SCENE_FORMAT, U::COPY_SRC | U::COPY_DST);
        let far = target(wgpu::TextureFormat::R32Float, U::COPY_DST);
        let depth = target(wgpu::TextureFormat::Depth32Float, U::empty()).create_view(&Default::default());
        let [motion, marks, surf] = [taa::MOTION_FORMAT, near_shade::SHARE_FORMAT, crate::renderer::reflect::SURF_FORMAT].map(|f| target(f, U::empty()).create_view(&Default::default()));
        let lines = |bytes: u32| wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(size.0 * bytes), rows_per_image: Some(size.1) };
        queue.write_texture(scene.as_image_copy(), bytemuck::cast_slice(&halves), lines(8), scene.size());
        queue.write_texture(far.as_image_copy(), bytemuck::cast_slice(&fars), lines(4), far.size());
        let (scene_view, far_view) = (scene.create_view(&Default::default()), far.create_view(&Default::default()));

        let vp = (proj * view).to_cols_array_2d();
        let row = |v: Vec3| v.extend(0.0).to_array();
        let under = Vec3::new(0.30, 0.29, 0.27) * (day.key * day.key_way.y.max(0.0) / std::f32::consts::PI + day.over * 0.9);
        let mut block: Vec<[f32; 4]> = [vp, vp].concat();
        block.extend([row(at), [0.0; 4], [0.0; 4], [0.0, 1.0, 0.0, 1.0e6], [0.0, shot.look.mirror_steps as f32, 0.0, 0.0], row(day.key), row(day.key_way), row(day.over), row(under)]);
        let block = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(&block), usage: wgpu::BufferUsages::UNIFORM });
        let camera = device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &self.camera_layout, entries: &[wgpu::BindGroupEntry { binding: 0, resource: block.as_entire_binding() }] });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor { mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default() });
        let mut enc = device.create_command_encoder(&Default::default());
        {
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &self.depth_fill.get_bind_group_layout(0), entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&far_view) }] });
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: &depth, depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Store }), stencil_ops: None }),
                ..Default::default()
            });
            pass.set_pipeline(&self.depth_fill);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..3, 0..1);
        }
        let mut copy = SceneCopy::default();
        copy.fit(device, size);
        let pictures = Pictures::new(device, size);
        shot.part = eye.sees(shot.into, lo, hi).expect("it is in sight");
        shot.lamps = day.lamps.iter().flatten().map(|(at, light)| Lamp { at: *at, reach_m: 40.0, light: light.to_array() }).collect();
        let onto = Onto {
            eye,
            scene: &scene_view,
            beside: [&motion, &marks, &surf],
            depth: &depth,
            far: &far_view,
            camera: &camera,
            textures: &|v| {
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: None,
                    layout: &self.texture_layout,
                    entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(v) }, wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&sampler) }],
                })
            },
            timer: &|_| None,
            fly_timer: None,
        };
        draw(device, queue, &mut enc, &self.kit, &self.bits, &pictures, &copy, &shot, onto);
        let back = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: u64::from(size.0 * size.1 * 8), usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false });
        enc.copy_texture_to_buffer(scene.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &back, layout: lines(8) }, scene.size());
        queue.submit([enc.finish()]);
        let half = |b: &[u8]| {
            let h = u16::from_le_bytes([b[0], b[1]]);
            let (e, m) = (i32::from(h >> 10 & 31), f32::from(h & 1023));
            (if h & 0x8000 == 0 { 1.0 } else { -1.0 }) * if e == 0 { m * 2f32.powi(-24) } else { (1.0 + m / 1024.0) * 2f32.powi(e - 15) }
        };
        read(&self.gpu, &back).chunks_exact(8).map(|d| Vec3::new(half(&d[0..2]), half(&d[2..4]), half(&d[4..6]))).collect()
    }
}

fn a_fountain(runs: bool) -> Fountain {
    Fountain { id: 1, source: Source::Named("town".into()), size: 1.0, runs, into: Mat4::from_rotation_translation(Quat::IDENTITY, Vec3::ZERO), fall: ring() }
}

pub(super) const NOON: Day = Day { key: Vec3::new(3.4, 3.2, 2.9), key_way: Vec3::new(0.55, 0.62, -0.56), over: Vec3::new(0.30, 0.40, 0.55), lamps: [None, None] };

#[test]
fn thrown_water_makes_a_skin_and_drops_and_changes_only_the_picture_it_is_in() {
    let Some(studio) = Studio::open("a fountain") else { return };
    let (setup, look) = town();
    let f = a_fountain(true);
    let s = studio.standing(&f, &setup, &look);
    let size = (320, 192);
    let view = (Vec3::new(-6.7, 1.65, 5.3), Vec3::new(0.0, 2.2, 0.4), 50.0);
    let with = studio.paint(&s, &f, &look, &NOON, view, size);
    let told: Vec<u32> = bytemuck::cast_slice(&read(&studio.gpu, studio.bits.told())).to_vec();
    assert!((20_000..150_000).contains(&told[1]), "{} bits of skin are in the air", told[1]);
    assert!((1_000..90_000).contains(&told[5]), "{} drops are in the air", told[5]);
    assert!(with.iter().all(|c| c.is_finite() && c.min_element() >= 0.0), "a dot of it is no light");
    let still = Fountain { runs: false, ..f.clone() };
    let quiet = studio.standing(&still, &setup, &look);
    let without = studio.paint(&quiet, &still, &look, &NOON, view, size);
    let apart = |x0: u32, x1: u32, y0: u32, y1: u32| {
        let n = (x1 - x0) * (y1 - y0);
        (y0..y1).flat_map(|y| (x0..x1).map(move |x| (y * size.0 + x) as usize)).map(|i| (with[i] - without[i]).abs().element_sum()).sum::<f32>() / n as f32
    };
    // The jet goes up in the middle; the corners of the picture have none of it.
    assert!(apart(140, 180, 30, 120) > 0.02, "the jet is not to be seen: {}", apart(140, 180, 30, 120));
    assert_eq!(apart(0, 40, 0, 40), 0.0, "it reached into the corner");
}

/// Write a picture into tests/snapshots. Four dots to one, as the anti-aliasing would.
pub(super) fn save(big: &[Vec3], (w, h): (u32, u32), gain: f32, name: &str) {
    let out = image::RgbImage::from_fn(w, h, |x, y| {
        let c: Vec3 = [(0, 0), (1, 0), (0, 1), (1, 1)].iter().map(|(a, b)| big[((y * 2 + b) * w * 2 + x * 2 + a) as usize].min(Vec3::splat(20.0))).sum::<Vec3>() * 0.25 * gain;
        image::Rgb(c.to_array().map(|v| {
            let v = tone_curve(v);
            ((if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }) * 255.0).round() as u8
        }))
    });
    std::fs::create_dir_all("tests/snapshots").expect("the folder");
    out.save(format!("tests/snapshots/{name}.png")).expect("the picture is written");
}

/// The town square's fountain at noon against the light, close by where it lands, and at night under two lamps.
#[test]
#[ignore]
fn snapshot_fountain() {
    let Some(studio) = Studio::open("pictures of a fountain") else { return };
    println!("fountain: drawn by {}", studio.gpu.describe());
    let (setup, look) = town();
    let f = a_fountain(true);
    let mut s = studio.standing(&f, &setup, &look);
    for _ in 0..180 {
        studio.step(&mut s, &f, &look, 1.0 / 60.0);
    }
    let night = Day {
        key: Vec3::ZERO,
        key_way: Vec3::Y,
        over: Vec3::new(0.010, 0.014, 0.024),
        lamps: [Some((Vec3::new(4.5, 4.2, -3.5), Vec3::new(60.0, 45.0, 28.0))), Some((Vec3::new(-4.0, 4.2, -4.5), Vec3::new(60.0, 45.0, 28.0)))],
    };
    // And by the pool's own two lamps (data/effects/fountain.ron).
    let pool_lit = Day {
        lamps: [Some((Vec3::new(-0.55, 0.3, -0.35), Vec3::new(5.0, 17.0, 20.0))), Some((Vec3::new(0.55, 0.3, 1.45), Vec3::new(16.0, 11.5, 5.0)))],
        ..night
    };
    let behind = Day { key_way: Vec3::new(-0.6, 0.62, 0.5), ..NOON };
    let far = (Vec3::new(-6.7, 1.65, 5.3), Vec3::new(0.0, 2.3, 0.5), 52.0);
    let near = (Vec3::new(-1.9, 1.15, 2.9), Vec3::new(0.05, 0.62, 0.85), 40.0);
    let over = (Vec3::new(-2.2, 2.6, 3.2), Vec3::new(0.0, 0.3, 0.6), 48.0);
    let mut shots = vec![("against_the_light", far, NOON), ("close", near, NOON), ("over", over, NOON), ("light_behind", near, behind), ("night", far, night), ("night_close", near, night), ("night_pool", far, pool_lit), ("night_pool_close", near, pool_lit)];
    let (w, h) = (960u32, 640u32);
    for (n, (name, view, day)) in shots.drain(..).enumerate() {
        let big = studio.paint(&s, &f, &look, &day, view, (w * 2, h * 2));
        let gain = if day.key == Vec3::ZERO { 1.6 } else { 0.62 };
        save(&big, (w, h), gain, &format!("fountain_{}_{name}", n + 1));
        for _ in 0..7 {
            studio.step(&mut s, &f, &look, 1.0 / 60.0);
        }
    }
    // And with the other set of numbers: as it would be.
    let real = fountain::Look { uses: humanity_core::uses::Uses::Real, ..look };
    for _ in 0..180 {
        studio.step(&mut s, &f, &real, 1.0 / 60.0);
    }
    for (name, view) in [("9_real", far), ("9_real_close", near)] {
        let big = studio.paint(&s, &f, &real, &NOON, view, (w * 2, h * 2));
        save(&big, (w, h), 0.62, &format!("fountain_{name}"));
    }
}
