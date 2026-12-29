//! A fire with a body (assets/shaders/effect_flames.wgsl), run from the shader's own text, and its numbers.

use super::*;
use crate::renderer::effect_player::Effect;
use crate::renderer::shader_loader::wgsl_eval::{Evaluator, Value};

const SHADER: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/effect_flames.wgsl"));
const CAMPFIRE: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/effects/campfire.ron"));

/// The shipped campfire's flames.
fn shipped() -> Flames {
    let e = Effect::from_text(CAMPFIRE).expect("the file reads");
    e.layers(false).iter().find_map(|l| if let crate::renderer::effect_player::Layer::Flames(f) = l { Some(f.clone()) } else { None }).expect("a campfire has flames")
}

/// The shader's own functions, without what needs the card, and ways in.
fn shader() -> String {
    let body = &SHADER[SHADER.find("const TONGUES").unwrap()..];
    let (rooms, rest) = body.split_once("@vertex").unwrap();
    let rest = &rest[rest.find("// A number between 0 and 1 for each corner").unwrap()..];
    let rest = &rest[..rest.find("@fragment").unwrap()];
    format!(
        "struct Out {{ run: vec4<f32>, hot: vec4<f32>, cool: vec4<f32>, low: vec4<f32>, around: vec4<f32> }};
        {rooms}{rest}
        fn asked(size: vec3<f32>, how: vec3<f32>) -> Fire {{ return Fire(size.x, size.y, size.z, how.x, how.y, how.z); }}
        fn gas_at(p: vec3<f32>, size: vec3<f32>, how: vec3<f32>) -> f32 {{ return fire_gas(p, asked(size, how)); }}
        fn smoke_at(p: vec3<f32>, size: vec3<f32>, how: vec3<f32>) -> f32 {{ return fire_smoke(p, asked(size, how)); }}
        fn coals_at(p: vec3<f32>, size: vec3<f32>, how: vec3<f32>) -> f32 {{ return fire_coals(p, asked(size, how)); }}
        fn room_of(size: vec3<f32>) -> vec2<f32> {{ return fire_room(asked(size, vec3<f32>(0.0))); }}
        fn seen_along(eye: vec3<f32>, way: vec3<f32>, t: vec3<f32>, size: vec3<f32>, how: vec3<f32>, smoke: f32) -> vec4<f32> {{
            let v = Out(vec4<f32>(how.x, how.y, 1.0, 1.0), vec4<f32>(1.0, 0.56, 0.2, smoke), vec4<f32>(1.0, 0.15, 0.012, 1.0), vec4<f32>(0.12, 0.3, 1.0, how.z), vec4<f32>(0.0, 0.0, 0.0, 1.0));
            return fire_along(eye, way, t.x, t.y, t.z, asked(size, how), v);
        }}"
    )
}

/// A number between 0 and 1 that is always the same for `k` and `i`.
fn dice(k: usize, i: usize) -> f32 {
    ((k as f64 * 12.9898 + i as f64 * 78.233).sin() * 43_758.545_3).rem_euclid(1.0) as f32
}

fn v(p: Vec3) -> Value {
    Value::vec(&p.to_array())
}

fn size_of(l: &FireLook) -> Vec3 {
    Vec3::new(l.wide_m, l.tall_m, l.smoke_m)
}

/// THE CARD READS EACH NUMBER WHERE IT WAS WRITTEN: the shader's fire is as many fours as this one, in the same order.
/// Seen red 2026-12-26 with two of the shader's names changed over: `"run", "cool", "hot", "low"`.
#[test]
fn the_shader_and_the_app_agree_on_a_fire() {
    let body = SHADER.split("struct In {").nth(1).unwrap().split("};").next().unwrap();
    let names: Vec<&str> = body.lines().filter_map(|l| l.trim().strip_prefix("@location(")?.split(')').nth(1)?.trim().split(':').next()).collect();
    assert_eq!(names, ["unit", "normal", "foot", "up", "side", "run", "hot", "cool", "low", "around"]);
    assert_eq!(BURNING_BYTES as usize, (names.len() - 2) * 16);
    assert_eq!([std::mem::offset_of!(Burning, run), std::mem::offset_of!(Burning, around)], [3 * 16, 7 * 16]);
}

/// NOTHING OF A FIRE IS CUT OFF: at the sides and the top of the box it is drawn in there is neither flame nor smoke left, at any moment, for both
/// sets of numbers; and in its middle there is.
/// Seen red 2026-12-26 with a narrower box: "smoke at the side, [0.43075454, 2.7799084, -0.16811992] at 68.10018".
#[test]
fn a_fire_fits_the_room_it_is_drawn_in() {
    let module = Evaluator::parse(&shader()).expect("it parses");
    let run = Evaluator::new(&module);
    let f = shipped();
    for l in [f.show, f.real] {
        let size = size_of(&l);
        let one = |name: &str, p: Vec3, rise: f32| run.call(name, vec![v(p), v(size), v(Vec3::new(rise, l.curl, 5.0))]).expect("it runs").floats().unwrap()[0];
        let room = run.call("room_of", vec![v(size)]).unwrap().floats().unwrap();
        assert!(room[1] >= l.smoke_m && room[1] >= 1.6 * l.tall_m, "{room:?}");
        let (mut flames, mut smoke) = (0, 0);
        for k in 0..160 {
            let (rise, turn, high) = (dice(k, 1) * 250.0, dice(k, 2) * std::f32::consts::TAU, dice(k, 3));
            let side = Vec3::new(turn.cos(), 0.0, turn.sin());
            // On the nearest its sides ever come, and no flame past twice its width, where the shader stops looking for one.
            let wall = side * room[0] + Vec3::Y * high * room[1];
            assert!(one("smoke_at", wall, rise) < 0.02, "smoke at the side, {wall} at {rise}");
            let out = side * l.wide_m * 2.0 + Vec3::Y * high * 1.6 * l.tall_m;
            assert!(one("gas_at", out, rise) < -0.35, "a flame {out} from the foot at {rise}: {}", one("gas_at", out, rise));
            let over = side * high * l.wide_m + Vec3::Y * 1.55 * l.tall_m;
            assert!(one("gas_at", over, rise) < 0.0, "a flame's inside at the top, {over} at {rise}");
            assert!(one("smoke_at", side * high * room[0] + Vec3::Y * l.smoke_m, rise) < 1e-4, "smoke at the top");
            flames += usize::from(one("gas_at", side * 0.3 * high * l.wide_m + Vec3::Y * 0.2 * l.tall_m, rise) > 0.0);
            smoke += usize::from(one("smoke_at", Vec3::Y * l.tall_m * 1.3, rise) > 0.05);
        }
        assert!(flames > 120 && smoke > 110, "only {flames} and {smoke} of 160 looks into the middle met flame and smoke");
    }
}

/// THE COALS KEEP TO THE BED: nothing glows outside the stones' ring or as high as a person's knee, and the bed itself does.
/// Seen red 2026-12-26 with a bed that fades out too late: "outside the bed".
#[test]
fn the_coals_keep_to_the_bed() {
    let module = Evaluator::parse(&shader()).expect("it parses");
    let run = Evaluator::new(&module);
    let l = shipped().show;
    let glow = |p: Vec3, rise: f32| run.call("coals_at", vec![v(p), v(size_of(&l)), v(Vec3::new(rise, l.curl, 5.0))]).expect("it runs").floats().unwrap()[0];
    let mut bed = 0.0;
    for k in 0..200 {
        let (turn, rise) = (dice(k, 1) * std::f32::consts::TAU, dice(k, 2) * 200.0);
        let side = Vec3::new(turn.cos(), 0.0, turn.sin());
        assert_eq!(glow(side * (l.wide_m * 1.1 + dice(k, 3)) + Vec3::Y * 0.05, rise), 0.0, "outside the bed");
        assert_eq!(glow(side * dice(k, 4) * l.wide_m + Vec3::Y * 0.5, rise), 0.0, "at a knee's height");
        bed += glow(side * dice(k, 5) * l.wide_m * 0.6 + Vec3::Y * 0.03, rise) / 200.0;
    }
    assert!((0.05..0.8).contains(&bed), "the bed glows {bed}");
}

/// How often it turns from brighter to darker or back, by a tenth of the screen's full light or more, as the rule has it.
fn turns(seen: &[f32]) -> usize {
    let (mut n, mut edge, mut way) = (0, seen[0], 0.0);
    for s in seen {
        if way != 0.0 && (s - edge) * way >= 0.0 {
            edge = *s;
        } else if (s - edge).abs() > 0.1 {
            (n, way, edge) = (n + 1, (s - edge).signum(), *s);
        }
    }
    n
}

/// A FIRE NEVER FLASHES (docs/reference/findings/2026-12-23-flash-and-pattern-limits.md): the light of all of it, close up and as shown on the
/// screen, does not turn from brighter to darker and back by a tenth more than three times in any second; not at the pace the file has, and not when
/// it is played four times as fast, because its gas never rises more than `MOST_RISES` widths a second.
/// Seen red 2026-12-26 with a light that swells and sinks as the gas rises: "7 turns in a second at 1 times its pace".
#[test]
fn a_fire_never_flashes() {
    let module = Evaluator::parse(&shader()).expect("it parses");
    let run = Evaluator::new(&module);
    let f = shipped();
    for (l, speed) in [(f.show, 1.0), (f.show, 4.0), (f.real, 1.0)] {
        let size = size_of(&l);
        let eye = Vec3::new(0.0, 0.7 * l.tall_m, 4.0 * l.wide_m + 0.5);
        // Ten looks a second for three seconds, each of twelve lines of sight over the flames.
        const A_SECOND: usize = 10;
        let seen: Vec<f32> = (0..3 * A_SECOND)
            .map(|i| {
                let mut told = f.clone();
                told.show = l;
                told.uses = Uses::Show;
                let b = Burning::of(&told, Vec3::ZERO, Quat::IDENTITY, 1.0, (1.0, 1.0), 40.0 + i as f32 / A_SECOND as f32, speed, 5);
                let lines = (0..12).map(|k| {
                    let at = Vec3::new(((k % 3) as f32 - 1.0) * 0.45 * l.wide_m, ((k / 3) as f32 + 0.6) / 4.0 * l.tall_m, 0.0);
                    let way = (at - eye).normalize();
                    let ends = Vec3::new(eye.distance(at) - 2.0 * l.wide_m, eye.distance(at) + 2.0 * l.wide_m, 0.03);
                    let c = run.call("seen_along", vec![v(eye), v(way), v(ends), v(size), v(Vec3::new(b.run[0], l.curl, 5.0)), Value::F32(0.0)]).expect("it runs").floats().unwrap();
                    crate::renderer::tone_curve::tone_curve(1.1 * (0.21 * c[0] + 0.72 * c[1] + 0.07 * c[2]))
                });
                lines.sum::<f32>() / 12.0
            })
            .collect();
        assert!(seen.iter().all(|s| *s > 0.02), "it burns all the time: {seen:?}");
        for second in seen.windows(A_SECOND + 1) {
            let turns = turns(second);
            assert!(turns <= 6, "{turns} turns in a second at {speed} times its pace: {second:?}");
        }
        let rate = |age_s: f32| {
            let b = Burning::of(&Flames { show: l, uses: Uses::Show, ..f.clone() }, Vec3::ZERO, Quat::IDENTITY, 1.0, (1.0, 1.0), age_s, speed, 5);
            b.run[0]
        };
        assert!(rate(10.1) - rate(10.0) <= MOST_RISES * 0.1 * 1.01, "its gas rises {} widths in a tenth of a second", rate(10.1) - rate(10.0));
    }
}

/// THE FILE'S NUMBERS: both sets are ones it can draw, the real one is calmer in everything, a panel writes them as the file reads them, and a file
/// whose gas would rise too fast, or that has no width, is refused with the reason.
/// Seen red 2026-12-26 with a real fire of 1.35 m, taller than the show's.
#[test]
fn both_sets_of_a_fire_can_be_drawn() {
    let f = shipped();
    f.check().expect("the shipped fire");
    let (s, r) = (f.show, f.real);
    assert_eq!(f.uses, Uses::Show);
    assert!(r.tall_m < s.tall_m && r.wide_m <= s.wide_m && r.curl < s.curl && r.light < s.light && r.coals < s.coals, "{r:?} beside {s:?}");
    let read: FireLook = ron::from_str(&s.text()).expect("what the panel writes");
    assert_eq!(read, s);
    let wrong = |change: &dyn Fn(&mut FireLook)| {
        let mut f = f.clone();
        change(&mut f.real);
        f.check().expect_err("refused")
    };
    assert!(wrong(&|l| l.pace = 5.0).starts_with("real: its gas rises 5 m in a second"), "{}", wrong(&|l| l.pace = 5.0));
    assert!(wrong(&|l| l.wide_m = 0.0).starts_with("real: a fire is 0.01 to 10 m wide"), "{}", wrong(&|l| l.wide_m = 0.0));
}

/// Pictures, on a real card or on GitHub's machines.
#[cfg(feature = "native")]
mod pictures {
    use super::*;
    use crate::renderer::campfire;
    use crate::renderer::effect_shapes::{Pieces, ShapePass};
    use humanity_core::vertex::Vertex;
    use crate::renderer::particle_pool::tests::on_the_card::{camera_layout, half, pool, read, scene_format};
    use crate::renderer::test_gpu::{open, Ask};
    use crate::renderer::tone_curve::tone_curve;

    const WIDE: u32 = 512;
    const HIGH: u32 = 640;

    /// What stands there, lit by the fire and by the sky; what it is, in its picture's own numbers.
    const THINGS: &str = "
struct Camera { view_proj: mat4x4<f32>, view_pos: vec4<f32> };
@group(0) @binding(0) var<uniform> camera: Camera;
struct Out { @builtin(position) pos: vec4<f32>, @location(0) at: vec3<f32>, @location(1) normal: vec3<f32> };
@vertex fn vs_main(@location(0) at: vec3<f32>, @location(1) normal: vec3<f32>, @location(2) uv: vec2<f32>) -> Out {
    return Out(camera.view_proj * vec4<f32>(at, 1.0), at, normal);
}
@fragment fn fs_main(in: Out) -> @location(0) vec4<f32> {
    let to = vec3<f32>(0.0, 0.55, 0.0) - in.at;
    let n = normalize(in.normal);
    let far = length(to);
    let round_it = max(dot(n, to / far), 0.0) * 0.7 / (far * far + 0.1) * LAMP;
    let light = vec3<f32>(1.0, 0.5, 0.2) * round_it + vec3<f32>(DAY) * (0.35 + 0.65 * max(dot(n, normalize(vec3<f32>(0.5, 0.8, 0.4))), 0.0));
    return vec4<f32>(vec3<f32>(COLOR) * light, 1.0);
}";

    struct Shot {
        flames: Flames,
        eye: Vec3,
        at: Vec3,
        age_s: f32,
        day: f32,
        /// With the stones and the logs of a campfire.
        built: bool,
    }

    /// Four shots side by side, written to `tests/snapshots/<name>.png`.
    fn draw(name: &str, shots: &[Shot]) {
        let Some(gpu) = open(Ask::new("fire")) else { return };
        println!("fire: drawn by {}", gpu.describe());
        let (device, queue) = (&gpu.device, &gpu.queue);
        let layout = camera_layout(device);
        let pool = pool(&gpu);
        let mut shapes = ShapePass::new(device, queue, scene_format(), &layout, pool.seen_layout());
        let ground = {
            let corner = |x: f32, z: f32| Vertex { position: [x, 0.0, z], normal: [0.0, 1.0, 0.0], uv: [0.0; 2] };
            (vec![corner(-30.0, -30.0), corner(30.0, -30.0), corner(-30.0, 30.0), corner(30.0, 30.0)], vec![0u32, 2, 1, 1, 2, 3])
        };
        let things = [(ground, "0.13, 0.11, 0.085"), (campfire::stones(), "0.30, 0.30, 0.31"), (campfire::logs(), "0.075, 0.06, 0.05")];
        let mut out = image::RgbImage::new(WIDE * shots.len() as u32, HIGH);
        for (n, shot) in shots.iter().enumerate() {
            let projection = glam::camera::rh::proj::directx::perspective_infinite_reverse(42f32.to_radians(), WIDE as f32 / HIGH as f32, 0.05);
            let view_proj = projection * glam::camera::rh::view::look_at_mat4(shot.eye, shot.at, Vec3::Y);
            let mut numbers = view_proj.to_cols_array().to_vec();
            numbers.extend(shot.eye.extend(1.0).to_array());
            let filled = |label: &str, bytes: &[u8], usage| {
                let b = device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size: bytes.len() as u64, usage: usage | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
                queue.write_buffer(&b, 0, bytes);
                b
            };
            let told = filled("Fire camera", bytemuck::cast_slice(&numbers), wgpu::BufferUsages::UNIFORM);
            let camera = device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &layout, entries: &[wgpu::BindGroupEntry { binding: 0, resource: told.as_entire_binding() }] });
            let target = |format, more| {
                device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("Fire"),
                    size: wgpu::Extent3d { width: WIDE, height: HIGH, depth_or_array_layers: 1 },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING | more,
                    view_formats: &[],
                })
            };
            let color = target(scene_format(), wgpu::TextureUsages::COPY_SRC);
            let view = color.create_view(&Default::default());
            let depth = target(wgpu::TextureFormat::Depth32Float, wgpu::TextureUsages::empty()).create_view(&Default::default());
            let look = (shot.at - shot.eye).normalize();
            let right = look.cross(Vec3::Y).normalize();
            let seen = pool.view_group(device, queue, right, right.cross(look), &projection, true, &depth);
            let mut pieces = Pieces::default();
            pieces.flames(Burning::of(&shot.flames, Vec3::Y * 0.03, Quat::IDENTITY, 1.0, (1.0, 1.0), shot.age_s, 1.0, 5), 1.0, false);
            shapes.write(device, queue, &pieces, Vec3::splat(0.01 + 0.4 * shot.day), 1.0);
            let mut enc = device.create_command_encoder(&Default::default());
            {
                let sky = f64::from(0.02 + 0.5 * shot.day);
                let clear = wgpu::Color { r: sky * 0.5, g: sky * 0.7, b: sky, a: 1.0 };
                let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(clear), store: wgpu::StoreOp::Store } })],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: &depth,
                        depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Store }),
                        stencil_ops: None,
                    }),
                    ..Default::default()
                });
                pass.set_bind_group(0, &camera, &[]);
                for ((corners, faces), paint) in things.iter().take(if shot.built { 3 } else { 1 }) {
                    let lamp = shot.flames.look().wide_m / 0.34;
                    let text = THINGS.replace("COLOR", paint).replace("DAY", &format!("{:?}", shot.day)).replace("LAMP", &format!("{lamp:?}"));
                    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("Fire's things"), source: wgpu::ShaderSource::Wgsl(text.into()) });
                    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                        label: Some("Fire's things"),
                        layout: Some(&device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&layout)], immediate_size: 0 })),
                        vertex: wgpu::VertexState {
                            module: &module,
                            entry_point: Some("vs_main"),
                            compilation_options: Default::default(),
                            buffers: &[Some(wgpu::VertexBufferLayout {
                                array_stride: std::mem::size_of::<Vertex>() as u64,
                                step_mode: wgpu::VertexStepMode::Vertex,
                                attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2],
                            })],
                        },
                        fragment: Some(wgpu::FragmentState {
                            module: &module,
                            entry_point: Some("fs_main"),
                            compilation_options: Default::default(),
                            targets: &[Some(scene_format().into())],
                        }),
                        primitive: wgpu::PrimitiveState { cull_mode: Some(wgpu::Face::Back), ..Default::default() },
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
                    pass.set_pipeline(&pipeline);
                    pass.set_vertex_buffer(0, filled("corners", bytemuck::cast_slice(corners), wgpu::BufferUsages::VERTEX).slice(..));
                    pass.set_index_buffer(filled("faces", bytemuck::cast_slice(faces), wgpu::BufferUsages::INDEX).slice(..), wgpu::IndexFormat::Uint32);
                    pass.draw_indexed(0..faces.len() as u32, 0, 0..1);
                }
            }
            {
                let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store } })],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: &depth, depth_ops: None, stencil_ops: None }),
                    ..Default::default()
                });
                pieces.sorted().iter().for_each(|p| shapes.draw(&mut pass, &camera, &seen, p));
            }
            let back = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Fire picture"),
                size: u64::from(WIDE * HIGH * 8),
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC,
                mapped_at_creation: false,
            });
            let rows = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(WIDE * 8), rows_per_image: Some(HIGH) };
            enc.copy_texture_to_buffer(color.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &back, layout: rows }, color.size());
            queue.submit(Some(enc.finish()));
            for (k, dot) in read(&gpu, &back).chunks_exact(8).enumerate() {
                let c: [u8; 3] = std::array::from_fn(|c| (tone_curve(half(u16::from_le_bytes([dot[c * 2], dot[c * 2 + 1]]))).powf(1.0 / 2.2) * 255.0).round() as u8);
                out.put_pixel(n as u32 * WIDE + k as u32 % WIDE, k as u32 / WIDE, image::Rgb(c));
            }
        }
        std::fs::create_dir_all("tests/snapshots").unwrap();
        out.save(format!("tests/snapshots/{name}.png")).unwrap();
    }

    /// What a fire looks like, without the game: a campfire at three moments and close up; the same with its real numbers, by day, a small one and
    /// a green one. `just snapshot fire`, or GitHub's pictures.yml.
    #[test]
    #[ignore = "draws pictures: just snapshot fire"]
    fn snapshot_fire() {
        let f = shipped();
        let shot = |age_s: f32| Shot { flames: f.clone(), eye: Vec3::new(0.0, 1.55, 3.6), at: Vec3::new(0.0, 0.95, 0.0), age_s, day: 0.0, built: true };
        draw("fire_1_campfire", &[shot(20.0), shot(20.25), shot(33.0), Shot { eye: Vec3::new(0.5, 0.85, 1.5), at: Vec3::new(0.0, 0.5, 0.0), ..shot(41.0) }]);
        let real = Flames { uses: Uses::Real, ..f.clone() };
        let torch = FireLook { wide_m: 0.06, tall_m: 0.32, pace: 0.15, curl: 0.8, light: 1.0, smoke: 0.3, smoke_m: 1.2, coals: 0.0 };
        let green = Flames { hot: (0.65, 1.0, 0.75), cool: (0.03, 0.8, 0.25), foot: (0.2, 0.5, 1.0), show: FireLook { coals: 0.3, ..f.show }, ..f.clone() };
        draw(
            "fire_2_others",
            &[
                Shot { flames: real, ..shot(20.0) },
                Shot { day: 1.0, ..shot(33.0) },
                Shot { flames: Flames { show: torch, ..f.clone() }, eye: Vec3::new(0.0, 0.4, 0.9), at: Vec3::new(0.0, 0.25, 0.0), built: false, ..shot(12.0) },
                Shot { flames: green, ..shot(50.0) },
            ],
        );
    }
}
