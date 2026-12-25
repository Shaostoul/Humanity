//! RENDER SCALE on the graphics card: the real blend and stretch over a world worked out here point by point, against
//! the picture a window of that size should show.

use super::*;
use crate::renderer::atmo_luts::f32_to_f16_bits as half;
use crate::renderer::test_gpu;

const WINDOW: (u32, u32) = (96, 64);

/// What a frame's world is at a place in the window's pixels: its light, how near it is (the depth buffer's way: more
/// is nearer), and how far it moved since the last frame, in the window's pixels.
type World<'a> = &'a dyn Fn(u32, f32, f32) -> (f32, f32, [f32; 2]);

struct Bench {
    gpu: test_gpu::Gpu,
    steps: Steps,
    sampler: wgpu::Sampler,
    params: wgpu::Buffer,
}

impl Bench {
    fn open() -> Option<Self> {
        let gpu = test_gpu::open(test_gpu::Ask::new("render scale test"))?;
        let steps = Steps::new(&gpu.device);
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor { mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default() });
        let params = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: std::mem::size_of::<TaaParams>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Some(Self { gpu, steps, sampler, params })
    }

    fn texture(&self, size: (u32, u32), format: wgpu::TextureFormat, usage: wgpu::TextureUsages) -> (wgpu::Texture, wgpu::TextureView) {
        let t = self.gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: usage | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let v = t.create_view(&Default::default());
        (t, v)
    }

    fn fill(&self, to: &wgpu::Texture, bytes: &[u8]) {
        let row = bytes.len() as u32 / to.height();
        self.gpu.queue.write_texture(to.as_image_copy(), bytes, wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None }, to.size());
    }

    fn read(&self, from: &wgpu::Texture, texel: u32) -> Vec<u8> {
        let (w, h) = (from.width(), from.height());
        let row = (w * texel).next_multiple_of(256);
        let to = self.gpu.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: u64::from(row * h), usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
        let mut e = self.gpu.device.create_command_encoder(&Default::default());
        e.copy_texture_to_buffer(from.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &to, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } }, from.size());
        self.gpu.queue.submit([e.finish()]);
        to.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("the picture maps"));
        self.gpu.device.poll(wgpu::PollType::wait_indefinitely()).expect("the card finishes");
        let got = to.slice(..).get_mapped_range().expect("mapped");
        got.chunks_exact(row as usize).flat_map(|r| r[..(w * texel) as usize].to_vec()).collect()
    }

    /// `frames` of `world` drawn at `share` and built up; each frame's picture from `keep` on, as light, and the last
    /// frame's window depth, motion and scene alpha.
    fn build_up(&self, share: f32, frames: u32, keep: u32, world: World) -> Built {
        use wgpu::TextureUsages as U;
        let device = &self.gpu.device;
        let small = size_at(WINDOW, share);
        let (sw, sh) = (small.0 as f32, small.1 as f32);
        let (scene, scene_v) = self.texture(small, wgpu::TextureFormat::Rgba16Float, U::COPY_DST);
        let (motion, motion_v) = self.texture(small, MOTION_FORMAT, U::COPY_DST);
        // A depth texture cannot be written from here, so a small pass draws it.
        let near = NearDrawer::new(device);
        let (near_t, near_v) = self.texture(small, wgpu::TextureFormat::R32Float, U::COPY_DST);
        let (_depth, depth_v) = self.texture(small, wgpu::TextureFormat::Depth32Float, U::RENDER_ATTACHMENT);
        let history = [0, 1].map(|_| self.texture(WINDOW, crate::renderer::taa::HISTORY_FORMAT, U::STORAGE_BINDING | U::COPY_SRC));
        let out_scene = self.texture(WINDOW, crate::renderer::scene_target::SCENE_FORMAT, U::RENDER_ATTACHMENT | U::COPY_SRC);
        let out_motion = self.texture(WINDOW, MOTION_FORMAT, U::RENDER_ATTACHMENT | U::COPY_SRC);
        let out_near = self.texture(WINDOW, crate::renderer::near_shade::SHARE_FORMAT, U::RENDER_ATTACHMENT);
        let out_far = self.texture(WINDOW, FAR_FORMAT, U::RENDER_ATTACHMENT | U::COPY_SRC);
        let out_depth = self.texture(WINDOW, wgpu::TextureFormat::Depth32Float, U::RENDER_ATTACHMENT | U::COPY_SRC);
        let (w, h) = (WINDOW.0 as f32, WINDOW.1 as f32);
        let mut shown = Vec::new();
        for frame in 0..frames {
            let shift = super::super::jitter_of(frame, phases(share));
            let at = |i: u32| {
                let (x, y) = ((i % small.0) as f32 + 0.5 - shift.x, (i / small.0) as f32 + 0.5 - shift.y);
                world(frame, x / sw * w, y / sh * h)
            };
            let all: Vec<_> = (0..small.0 * small.1).map(at).collect();
            let light: Vec<u16> = all.iter().flat_map(|&(l, d, _)| [l, l, l, if d > 0.0 { 1.0 } else { 0.25 }].map(half)).collect();
            let moved: Vec<u16> = all.iter().flat_map(|&(_, _, m)| [m[0] / w, m[1] / h, 0.0, 1.0].map(half)).collect();
            let nears: Vec<f32> = all.iter().map(|&(_, d, _)| d).collect();
            self.fill(&scene, bytemuck::cast_slice(&light));
            self.fill(&motion, bytemuck::cast_slice(&moved));
            self.fill(&near_t, bytemuck::cast_slice(&nears));
            let block = TaaParams {
                size: [w, h, 1.0 / w, 1.0 / h],
                ctl: [if frame == 0 { 1.0 } else { 0.0 }, 0.0, 0.0, FLOOR],
                sky_reproj: glam::Mat4::IDENTITY.to_cols_array_2d(),
                light: [1.0, 0.0, 0.0, 0.0],
            };
            self.gpu.queue.write_buffer(&self.params, 0, bytemuck::bytes_of(&block));
            self.gpu.queue.write_buffer(&self.steps.up, 0, bytemuck::bytes_of(&Up::new(small, WINDOW, shift)));
            let (from, to) = ((frame % 2) as usize, (1 - frame % 2) as usize);
            let mut e = device.create_command_encoder(&Default::default());
            near.draw(device, &mut e, &near_v, &depth_v);
            let pictures = Pictures {
                scene: &scene_v,
                motion: &motion_v,
                depth: &depth_v,
                far: Some(&near_v),
                history: [&history[from].1, &history[to].1],
                sampler: &self.sampler,
                params: &self.params,
                out: [&out_motion.1, &out_near.1, &out_far.1, &out_scene.1, &out_depth.1],
            };
            self.steps.encode(device, &mut e, &pictures, WINDOW, (None, None));
            self.gpu.queue.submit([e.finish()]);
            if frame >= keep {
                let squeezed = floats(&self.read(&history[to].0, 8));
                shown.push(squeezed.chunks_exact(4).map(|p| p[0].min(0.9995)).map(|s| s * 0.25 / (1.0 - s)).collect());
            }
        }
        Built {
            shown,
            depth: bytemuck::cast_slice(&self.read(&out_depth.0, 4)).to_vec(),
            far: bytemuck::cast_slice(&self.read(&out_far.0, 4)).to_vec(),
            motion: floats(&self.read(&out_motion.0, 8)),
            alpha: floats(&self.read(&out_scene.0, 8)).chunks_exact(4).map(|p| p[3]).collect(),
        }
    }
}

struct Built {
    shown: Vec<Vec<f32>>,
    depth: Vec<f32>,
    far: Vec<f32>,
    motion: Vec<f32>,
    alpha: Vec<f32>,
}

fn floats(bytes: &[u8]) -> Vec<f32> {
    let one = |b: &[u8]| {
        let u = u16::from_le_bytes([b[0], b[1]]);
        let (sign, e, m) = (if u >> 15 == 1 { -1.0 } else { 1.0 }, i32::from((u >> 10) & 31), f32::from(u & 1023) / 1024.0);
        sign * if e == 0 { m * 2f32.powi(-14) } else { (1.0 + m) * 2f32.powi(e - 15) }
    };
    bytes.chunks_exact(2).map(one).collect()
}

/// Draws a picture of depths into a depth buffer of its size.
struct NearDrawer(wgpu::RenderPipeline);

impl NearDrawer {
    fn new(device: &wgpu::Device) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(
                "@group(0) @binding(0) var near: texture_2d<f32>;
                @vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
                    return vec4<f32>(f32((i << 1u) & 2u) * 2.0 - 1.0, f32(i & 2u) * 2.0 - 1.0, 0.0, 1.0);
                }
                @fragment fn fs(@builtin(position) p: vec4<f32>) -> @builtin(frag_depth) f32 { return textureLoad(near, vec2<i32>(p.xy), 0).x; }"
                    .into(),
            ),
        });
        Self(device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: wgpu::VertexState { module: &module, entry_point: Some("vs"), buffers: &[], compilation_options: Default::default() },
            fragment: Some(wgpu::FragmentState { module: &module, entry_point: Some("fs"), targets: &[], compilation_options: Default::default() }),
            primitive: Default::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Always),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        }))
    }

    fn draw(&self, device: &wgpu::Device, e: &mut wgpu::CommandEncoder, near: &wgpu::TextureView, depth: &wgpu::TextureView) {
        let pipeline = &self.0;
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(near) }],
        });
        let mut pass = e.begin_render_pass(&wgpu::RenderPassDescriptor {
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: depth,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Store }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..3, 0..1);
    }
}

/// Things to look at, in the window's pixels: a slanted edge, a picture finer than a world's pixel, a wire one pixel wide.
fn things(x: f32, y: f32) -> f32 {
    if x < 40.0 {
        // The edge, and beyond it stripes three pixels apart.
        if x + 0.37 * y < 24.0 { 0.6 } else { 0.08 }
    } else if x < 72.0 {
        0.2 + 0.12 * ((x * 1.9).sin() * (y * 1.7).sin())
    } else if (x - 0.21 * y - 72.0).abs() < 0.5 {
        0.6
    } else {
        0.05
    }
}

/// How `m / (K + m)` squeezes light, as the shader does: the blend's own measure, near the eye's.
fn squeezed(l: f32) -> f32 {
    l / (0.25 + l)
}

/// The window's picture as it should be: each pixel the mean over itself.
fn should(world: &dyn Fn(f32, f32) -> f32) -> Vec<f32> {
    let n = 8;
    (0..WINDOW.0 * WINDOW.1)
        .map(|i| {
            let (x, y) = ((i % WINDOW.0) as f32, (i / WINDOW.0) as f32);
            let part = |k: u32| squeezed(world(x + ((k % n) as f32 + 0.5) / n as f32, y + ((k / n) as f32 + 0.5) / n as f32));
            (0..n * n).map(part).sum::<f32>() / (n * n) as f32
        })
        .collect()
}

/// One frame stretched over the window, each pixel between the four samples round it: what there is without a past.
fn stretched(share: f32, world: &dyn Fn(f32, f32) -> f32) -> Vec<f32> {
    let small = size_at(WINDOW, share);
    let (kx, ky) = (WINDOW.0 as f32 / small.0 as f32, WINDOW.1 as f32 / small.1 as f32);
    let sample = |x: i32, y: i32| {
        let (x, y) = (x.clamp(0, small.0 as i32 - 1) as f32, y.clamp(0, small.1 as i32 - 1) as f32);
        squeezed(world((x + 0.5) * kx, (y + 0.5) * ky))
    };
    (0..WINDOW.0 * WINDOW.1)
        .map(|i| {
            let (x, y) = (((i % WINDOW.0) as f32 + 0.5) / kx - 0.5, ((i / WINDOW.0) as f32 + 0.5) / ky - 0.5);
            let (x0, y0) = (x.floor(), y.floor());
            let (fx, fy) = (x - x0, y - y0);
            let (x0, y0) = (x0 as i32, y0 as i32);
            let row = |y: i32| sample(x0, y) * (1.0 - fx) + sample(x0 + 1, y) * fx;
            row(y0) * (1.0 - fy) + row(y0 + 1) * fy
        })
        .collect()
}

/// The root mean square of how far two pictures are apart, a border of the window left out.
fn apart(a: &[f32], b: &[f32]) -> f32 {
    let inside = |i: &usize| {
        let (x, y) = (*i as u32 % WINDOW.0, *i as u32 / WINDOW.0);
        (6..WINDOW.0 - 6).contains(&x) && (6..WINDOW.1 - 6).contains(&y)
    };
    let all: Vec<f32> = (0..a.len()).filter(inside).map(|i| (a[i] - b[i]).powi(2)).collect();
    (all.iter().sum::<f32>() / all.len() as f32).sqrt()
}

fn eyes(light: &[f32]) -> Vec<f32> {
    light.iter().map(|l| squeezed(*l)).collect()
}

#[test]
fn a_smaller_world_builds_up_to_the_windows_picture() {
    let Some(bench) = Bench::open() else { return println!("no graphics card: skipped") };
    let truth = should(&things);
    for l in levels().iter().filter(|l| l.share < 1.0) {
        let turns = phases(l.share);
        let built = bench.build_up(l.share, turns * 3, turns * 2, &|_, x, y| (things(x, y), 0.1, [0.0; 2]));
        let (ours, plain) = (apart(&eyes(built.shown.last().expect("a frame")), &truth), apart(&stretched(l.share, &things), &truth));
        println!("{}: {ours:.4} from the picture, {plain:.4} for one frame stretched", l.id);
        assert!(ours < plain * 0.45, "{}: {ours} against {plain}", l.id);
        // And it stands still: no pixel swings by more than an eighth of the brightest over a whole cycle.
        let swing = (0..truth.len())
            .map(|i| built.shown.iter().map(|f| squeezed(f[i])).fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(v), hi.max(v))))
            .map(|(lo, hi)| hi - lo)
            .fold(0.0, f32::max);
        println!("{}: the most any pixel swings is {swing:.3}", l.id);
        assert!(swing < 0.125, "{}: a pixel swings by {swing}", l.id);
    }
}

#[test]
fn a_moving_world_stays_sharper_than_one_frame() {
    let Some(bench) = Bench::open() else { return println!("no graphics card: skipped") };
    let step = [1.3f32, 0.6];
    let world = |f: u32, x: f32, y: f32| things(x - step[0] * f as f32 + 40.0, y - step[1] * f as f32 + 20.0);
    let last = 47;
    let built = bench.build_up(0.5, last + 1, last, &|f, x, y| (world(f, x, y), 0.1, step));
    let now = |x: f32, y: f32| world(last, x, y);
    let (ours, plain) = (apart(&eyes(&built.shown[0]), &should(&now)), apart(&stretched(0.5, &now), &should(&now)));
    println!("panning: {ours:.4} from the picture, {plain:.4} for one frame stretched");
    assert!(ours < plain * 0.9, "{ours} against {plain}");
}

#[test]
fn what_moved_away_leaves_nothing() {
    let Some(bench) = Bench::open() else { return println!("no graphics card: skipped") };
    // A bright thing stands before a grey wall and is gone at frame 40.
    let thing = |f: u32, x: f32, y: f32| f < 40 && (x - 48.0).abs() < 14.0 && (y - 32.0).abs() < 14.0;
    let world = |f: u32, x: f32, y: f32| if thing(f, x, y) { (0.8, 0.5, [0.0; 2]) } else { (0.1, 0.1, [0.0; 2]) };
    let built = bench.build_up(0.5, 100, 39, &world);
    let middle = (32 * WINDOW.0 + 48) as usize;
    assert!((built.shown[0][middle] - 0.8).abs() < 0.02, "it was there: {}", built.shown[0][middle]);
    let worst = |f: &Vec<f32>, rim: bool| {
        let on_rim = |i: &usize| {
            let (x, y) = ((i % WINDOW.0 as usize) as f32 + 0.5, (i / WINDOW.0 as usize) as f32 + 0.5);
            ((x - 48.0).abs().max((y - 32.0).abs()) - 14.0).abs() < 2.0
        };
        (0..f.len()).filter(|i| on_rim(i) == rim).fold(0f32, |a, i| a.max((f[i] - 0.1).abs()))
    };
    for (i, f) in built.shown.iter().enumerate().skip(1) {
        assert!(worst(f, false) < 0.02, "{i} frames after it left, {} of it is still seen", worst(f, false));
    }
    let rim = [1, 15, 30, 60].map(|i| worst(&built.shown[i], true));
    println!("its rim 1, 15, 30 and 60 frames on: {rim:?}");
    assert!(rim[3] < 0.1, "a rim of it stays: {rim:?}");
}

#[test]
fn what_moves_trails_nothing() {
    let Some(bench) = Bench::open() else { return println!("no graphics card: skipped") };
    // A bright thing crosses in front of a grey wall, a pixel and a half a frame.
    let left = |f: u32| f as f32 * 1.5 - 6.0;
    let world = |f: u32, x: f32, y: f32| {
        if (0.0..14.0).contains(&(x - left(f))) && (y - 32.0).abs() < 14.0 { (0.8, 0.5, [1.5, 0.0]) } else { (0.1, 0.1, [0.0; 2]) }
    };
    let built = bench.build_up(0.5, 52, 30, &world);
    for (i, f) in built.shown.iter().enumerate() {
        let edge = left(30 + i as u32);
        // Behind it, from two of the world's pixels on.
        let trail = (0..f.len()).filter(|i| ((i % WINDOW.0 as usize) as f32) + 1.0 < edge - 4.0).fold(0f32, |a, i| a.max((f[i] - 0.1).abs()));
        assert!(trail < 0.02, "{i}: {trail} of it is seen behind it");
        let middle = (32 * WINDOW.0 + (edge + 7.0) as u32) as usize;
        assert!((f[middle] - 0.8).abs() < 0.05, "{i}: and it is there: {}", f[middle]);
    }
}

#[test]
fn a_wire_before_a_far_wall_stays() {
    let Some(bench) = Bench::open() else { return println!("no graphics card: skipped") };
    // One of the window's pixels wide, half of the world's, so half of the frames miss it.
    let world = |_: u32, x: f32, _: f32| if (x - 48.5).abs() < 0.5 { (0.8, 0.5, [0.0; 2]) } else { (0.1, 0.1, [0.0; 2]) };
    let built = bench.build_up(0.5, 128, 96, &world);
    let seen = |f: &Vec<f32>| f[(32 * WINDOW.0 + 48) as usize];
    let (least, most) = built.shown.iter().map(seen).fold((f32::MAX, 0f32), |(a, b), v| (a.min(v), b.max(v)));
    println!("a wire of 0.8 before a wall of 0.1: {least:.3} to {most:.3}");
    assert!(least > 0.35 && most - least < 0.15, "{least} to {most}");
}

#[test]
fn a_light_that_changes_is_seen_at_once() {
    let Some(bench) = Bench::open() else { return println!("no graphics card: skipped") };
    let world = |f: u32, x: f32, y: f32| (things(x, y) * if f < 40 { 1.0 } else { 0.25 }, 0.1, [0.0; 2]);
    let built = bench.build_up(0.5, 52, 39, &world);
    let truth = should(&|x, y| things(x, y) * 0.25);
    let (before, soon) = (apart(&eyes(&built.shown[0]), &truth), apart(&eyes(built.shown.last().expect("a frame")), &truth));
    println!("a light goes down: {before:.4} away before, {soon:.4} twelve frames on");
    // What is left is the detail, which a new light has to tell again: a quarter of the window's pixels a frame.
    assert!(soon < before * 0.3, "{soon} against {before}");
    let mean = |v: &[f32]| v.iter().sum::<f32>() / v.len() as f32;
    let (next, last, right) = (mean(&eyes(&built.shown[2])), mean(&eyes(built.shown.last().expect("a frame"))), mean(&truth));
    println!("as bright as {next:.3} two frames on and {last:.3} at the end, which should be {right:.3}");
    assert!(next < right * 1.4 && last < right * 1.15, "{next}, then {last}, not {right}");
}

#[test]
fn the_window_gets_what_goes_beside_the_picture() {
    let Some(bench) = Bench::open() else { return println!("no graphics card: skipped") };
    let world = |_: u32, x: f32, _: f32| if x < 48.0 { (0.2, 0.0, [0.0; 2]) } else { (0.5, 0.25, [3.0, -2.0]) };
    let built = bench.build_up(0.5, 1, 1, &world);
    for (x, depth, moved, alpha) in [(20, 0.0, [0.0, 0.0], 0.25), (70, 0.25, [3.0, -2.0], 1.0)] {
        let i = (30 * WINDOW.0 + x) as usize;
        assert_eq!((built.depth[i], built.far[i], built.alpha[i]), (depth, depth, alpha), "at {x}");
        let m = [built.motion[4 * i] * WINDOW.0 as f32, built.motion[4 * i + 1] * WINDOW.1 as f32, built.motion[4 * i + 3]];
        assert!((m[0] - moved[0]).abs() < 0.01 && (m[1] - moved[1]).abs() < 0.01 && m[2] == 1.0, "at {x}: {m:?}");
    }
}

#[test]
fn the_levels_file_reads_and_native_is_whole() {
    let l = parse(humanity_core::embedded_data::LIGHTING_RENDER_SCALE_RON).expect("the shipped file reads");
    assert_eq!(l[0], Level { id: NATIVE.into(), share: 1.0 });
    assert!(l.windows(2).all(|w| w[0].share > w[1].share), "from the finest down");
    assert_eq!(size_at((2560, 1440), l.last().expect("a level").share), (1280, 720));
    assert_eq!(size_at((2560, 1440), 1.0), (2560, 1440));
    assert_eq!((phases(1.0), phases(0.5)), (8, 32));
    assert!(parse("[(id: \"half\", share: 0.5)]").is_err(), "native is missing");
    assert!(parse("[(id: \"native\", share: 1.0), (id: \"tiny\", share: 0.1)]").is_err(), "too small");
}
