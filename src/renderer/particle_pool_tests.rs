//! The particle pool: who has which slots, what light falls on an effect, and, on a real card, that
//! particles are born, fly, land, end and are painted as they should be.

use super::*;

/// NOBODY IS EVER HANDED ANOTHER'S SLOTS: a long run of taking and giving back leaves every slot
/// with at most one owner, room given back is used again, and a pool that is full says so.
/// Seen red 2026-12-23 with the last block of a run not marked: "was handed out twice".
#[test]
fn every_slot_has_one_owner() {
    let mut b = Blocks::default();
    let mut have: Vec<Run> = Vec::new();
    let mut seed = 7_u32;
    for _ in 0..4000 {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        if seed >> 30 == 0 && !have.is_empty() {
            b.give_back(have.swap_remove(seed as usize % have.len()));
        } else if let Some(r) = b.take(seed >> 20 & 0x7ff) {
            assert!(have.iter().all(|h| h.block + h.blocks <= r.block || r.block + r.blocks <= h.block), "{r:?} was handed out twice");
            have.push(r);
        }
        assert!(b.used() <= MOST_BLOCKS && have.iter().all(|h| h.block + h.blocks <= b.used()));
    }
    for r in have.drain(..) {
        b.give_back(r);
    }
    assert_eq!(b.used(), 0, "all of it is free again");
    let (first, second) = (b.take(65).unwrap(), b.take(1).unwrap());
    assert_eq!((first, second), (Run { block: 0, blocks: 2 }, Run { block: 2, blocks: 1 }));
    b.give_back(first);
    assert_eq!(b.take(64), Some(Run { block: 0, blocks: 1 }), "the first room there is");
    assert_eq!(b.take(MOST_BLOCKS * BLOCK), None);
    let most = b.take_up_to(u32::MAX).expect("what one may have");
    assert!(most.blocks > MOST_BLOCKS / 2 && most.block >= 3, "{most:?}");
    assert!(b.take(BLOCK * MOST_BLOCKS / 5).is_some(), "a snowstorm leaves room for the others");
    let mut empty = Blocks::default();
    assert!(empty.take_up_to(u32::MAX).is_some() && empty.take(BLOCK * MOST_BLOCKS / 5).is_some(), "nor does the first one there take it all");
}

/// THE CARD READS EACH FIELD WHERE IT WAS WRITTEN: the shader's `Source` names the same fields in the
/// same order, each as long as here, and a sprite is as many words as the shader writes.
/// Seen red 2026-12-23 with one of the shader's names changed: "gravity" for "gravity_dt".
#[test]
fn the_shader_and_the_app_agree_on_a_source() {
    let shader = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/particle_pool.wgsl"));
    let rust = include_str!("particle_pool.rs");
    let fields = |text: &str, open: &str| -> Vec<(String, usize)> {
        let body = text.split(open).nth(1).unwrap().split("\n}").next().unwrap();
        let lines = body.lines().map(str::trim).filter(|l| !l.starts_with("//") && l.contains(':'));
        lines
            .map(|l| {
                let (name, ty) = l.trim_start_matches("pub ").trim_end_matches(',').split_once(':').unwrap();
                let bytes = match ty.trim() {
                    "vec4<f32>" | "vec4<u32>" | "[f32; 4]" | "[u32; 4]" => 16,
                    "array<vec4<f32>, 8>" | "[[f32; 4]; 8]" => 128,
                    "array<vec4<f32>, 2>" | "[f32; 8]" => 32,
                    other => panic!("{name}: {other} is not a kind this test knows"),
                };
                (name.to_string(), bytes)
            })
            .collect()
    };
    let (theirs, ours) = (fields(shader, "struct Source {"), fields(rust, "pub struct Source {"));
    assert_eq!(theirs, ours);
    assert_eq!(ours.iter().map(|f| f.1).sum::<usize>(), std::mem::size_of::<Source>());
    assert!(shader.contains(&format!("@workgroup_size({BLOCK})")));
    assert!(shader.contains(&format!("const SPRITE_WORDS: u32 = {}u;", SPRITE_BYTES / 4)));
    for i in 0..SPRITE_BYTES / 4 {
        assert!(shader.contains(&format!("sprites[base + {i}u] =")), "word {i} of a sprite is never written");
    }
}

/// A LAMP LIGHTS SMOKE AS IT LIGHTS THE WALL BESIDE IT: brighter near, nothing out of its reach,
/// nothing outside a spot's cone, and a strip from its nearest point.
/// Seen red 2026-12-23 with the distance left out: 2.8 beside the lamp and far from it.
#[test]
fn a_lamp_lights_an_effect_by_how_near_it_is() {
    let lamp = RoomLight::point(Vec3::new(0.0, 3.0, 0.0), [1.0, 0.5, 0.25], 10.0, 8.0);
    let at = |p: Vec3, l: &RoomLight| light_at(p, std::slice::from_ref(l), [0.0; 3]);
    let near = at(Vec3::new(0.0, 2.0, 0.0), &lamp);
    let want = 10.0 * falloff(1.0, 8.0) / std::f32::consts::PI;
    assert!((near[0] - want).abs() < 1e-4 && (near[1] - want * 0.5).abs() < 1e-4, "{near:?}");
    assert!(near[0] > at(Vec3::ZERO, &lamp)[0]);
    assert_eq!(at(Vec3::new(0.0, -5.1, 0.0), &lamp), [0.0; 3]);
    let spot = RoomLight::spot(Vec3::new(0.0, 3.0, 0.0), [1.0; 3], 10.0, 8.0, Vec3::NEG_Y, 20.0, 30.0);
    assert!(at(Vec3::ZERO, &spot)[0] > 0.0);
    assert_eq!(at(Vec3::new(3.0, 1.0, 0.0), &spot), [0.0; 3]);
    let strip = RoomLight::line(Vec3::new(-5.0, 1.0, 0.0), Vec3::new(5.0, 1.0, 0.0), [1.0; 3], 4.0, 6.0);
    let (end, middle) = (at(Vec3::new(4.0, 0.0, 0.0), &strip), at(Vec3::ZERO, &strip));
    assert!((end[0] - middle[0]).abs() < 1e-6, "the same all along it");
    assert_eq!(light_at(Vec3::ZERO, &[], [0.2, 0.3, 0.4]), [0.2, 0.3, 0.4], "the sky's own is always there");
}

/// Two keys, one or five: eight even steps, the first and the last exact.
/// Seen red 2026-12-23 with eight steps cut as nine: the last was 6.125 of 7.
#[test]
fn a_ramp_of_any_length_becomes_eight_steps() {
    let two = eight(&[[0.0], [7.0]]);
    assert!(two.iter().enumerate().all(|(i, v)| (v[0] - i as f32).abs() < 1e-5), "{two:?}");
    assert_eq!(eight(&[[3.0]]), [[3.0]; 8]);
    let peak = eight(&[[0.0], [1.0], [0.0]]);
    assert!(peak[0] == [0.0] && peak[7] == [0.0] && peak[3][0] > 0.8 && peak[4][0] > 0.8);
    assert_eq!(eight::<1>(&[]), [[0.0]; 8]);
}

/// A picture of the sky whose sums of light are all `v`, as the sky's own pass writes them.
pub(in crate::renderer) fn a_sky(device: &wgpu::Device, queue: &wgpu::Queue, v: f32) -> wgpu::TextureView {
    a_sky_of(device, queue, [v; 4])
}

/// The same of any colour.
pub(in crate::renderer) fn a_sky_of(device: &wgpu::Device, queue: &wgpu::Queue, colour: [f32; 4]) -> wgpu::TextureView {
    use wgpu::util::DeviceExt;
    let rows = 2 * super::super::sky_view::MOON_ROW;
    let texel = colour.map(super::super::atmo_luts::f32_to_f16_bits);
    let texture = device.create_texture_with_data(
        queue,
        &wgpu::TextureDescriptor {
            label: Some("a test's sky"),
            size: wgpu::Extent3d { width: 1, height: rows, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        },
        Default::default(),
        bytemuck::cast_slice(&vec![texel; rows as usize]),
    );
    texture.create_view(&Default::default())
}

/// The sky's light is read where the sky's own pass writes it, in its own numbers.
#[test]
fn the_effects_read_the_sky_where_it_is_written() {
    use super::super::{atmo_luts, sky_view};
    let shader = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/particle_pool.wgsl"));
    for says in [
        format!("const SUN_UNITS: f32 = {:?};", atmo_luts::SUN_UNITS),
        format!("const NIGHT_SKY: f32 = {:e};", atmo_luts::NIGHT_SKY),
        format!("const SUN_SUM: i32 = {};", sky_view::SKY_VIEW_H),
        format!("const MOON_SUM: i32 = {};", sky_view::MOON_ROW + sky_view::SKY_VIEW_H),
    ] {
        assert!(shader.contains(&says), "particle_pool.wgsl no longer says {says}");
    }
}

#[cfg(feature = "native")]
fn source(run: Run) -> Source {
    Source {
        dir_spread: [0.0, 1.0, 0.0, 0.0],
        speed_life: [1.0, 1.0, 10.0, 10.0],
        turn: glam::Quat::IDENTITY.to_array(),
        lit: [1.0, 1.0, 1.0, 0.0],
        look: [1.0, 0.0, 0.0, 0.0],
        slots: [0, 1, run.first(), run.slots()],
        colors: [[1.0, 0.5, 0.25, 1.0]; 8],
        sizes: [0.5; 8],
        ..Default::default()
    }
}

/// On a real card (never on GitHub's, which has none).
#[cfg(feature = "native")]
pub(in crate::renderer) mod on_the_card {
    use super::*;
    use crate::renderer::test_gpu::{open, Ask, Gpu};
    use glam::Quat;

    /// A dot of a picture: red, green, blue, and how solid.
    pub(in crate::renderer) type Dot = [f32; 4];

    pub(in crate::renderer) fn read(gpu: &Gpu, from: &wgpu::Buffer) -> Vec<u8> {
        let back = buffer(&gpu.device, "back", from.size(), wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST);
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        enc.copy_buffer_to_buffer(from, 0, &back, 0, from.size());
        gpu.queue.submit(Some(enc.finish()));
        back.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
        let bytes = back.slice(..).get_mapped_range().expect("the readback buffer is mapped").to_vec();
        bytes
    }

    /// The drawn particles of a run: place and size.
    fn drawn(gpu: &Gpu, pool: &ParticlePool, run: Run) -> Vec<(Vec3, f32)> {
        let bytes = read(gpu, &pool.sprites);
        let words: Vec<f32> = bytes.chunks_exact(4).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect();
        let all = words.chunks_exact(12).skip(run.first() as usize).take(run.slots() as usize);
        all.filter(|w| w[3] != 0.0).map(|w| (Vec3::new(w[0], w[1], w[2]), w[3])).collect()
    }

    /// What the game draws its scene in.
    pub(in crate::renderer) fn scene_format() -> wgpu::TextureFormat {
        crate::renderer::scene_target::SCENE_FORMAT
    }

    pub(in crate::renderer) fn camera_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &[entry(0, wgpu::ShaderStages::VERTEX_FRAGMENT, whole(wgpu::BufferBindingType::Uniform))] })
    }

    pub(in crate::renderer) fn pool(gpu: &Gpu) -> ParticlePool {
        let mut pool = ParticlePool::new(&gpu.device, &gpu.queue, scene_format(), &camera_layout(&gpu.device), &a_sky(&gpu.device, &gpu.queue, 0.5));
        pool.show(&gpu.device, &gpu.queue, &Pictures::read(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")));
        pool
    }

    fn step(gpu: &Gpu, pool: &mut ParticlePool, sources: &[Source], used: u32) {
        step_under(gpu, pool, sources, used, [0.0; 4]);
    }

    fn step_under(gpu: &Gpu, pool: &mut ParticlePool, sources: &[Source], used: u32, sky: [f32; 4]) {
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        pool.step(&gpu.device, &gpu.queue, &mut enc, sources, used, sky, None);
        gpu.queue.submit(Some(enc.finish()));
    }

    /// AS MANY AS WERE ASKED FOR ARE BORN, IN THEIR OWN SOURCE'S SLOTS ONLY; they fly the way they are
    /// sent, in the metres of the home turned into the scene's; they land; they end; a pool that
    /// grows keeps those in the air; and a block handed on shows nothing of its last owner.
    #[test]
    #[ignore]
    fn particles_are_born_fly_land_and_end() {
        let Some(gpu) = open(Ask::new("particle pool")) else { return };
        let mut pool = pool(&gpu);
        let mut blocks = Blocks::default();
        let (a, b) = (blocks.take(100).unwrap(), blocks.take(60).unwrap());
        // The second source's home stands on its side: its up is the scene's -x.
        let mut two = [source(a), source(b)];
        two[1].turn = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2).to_array();
        two[1].step_streak = [100.0, 0.0, 0.0, 0.0];
        for s in &mut two {
            s.births = [0, 40, 1, s.slots[2]];
            s.gravity_dt = [0.0, 0.0, 0.0, 0.5];
        }
        step(&gpu, &mut pool, &two, blocks.used());
        assert_eq!((drawn(&gpu, &pool, a).len(), drawn(&gpu, &pool, b).len()), (40, 40));
        for s in &mut two {
            s.births = [40, 5, 0, s.births[3]];
        }
        step(&gpu, &mut pool, &two, blocks.used());
        let up = drawn(&gpu, &pool, a);
        assert_eq!(up.len(), 45, "the first forty and five more");
        assert!(up.iter().all(|(p, s)| p.x.abs() < 1e-4 && p.y > -1e-4 && p.y < 1.01 && *s == 0.5), "straight up at 1 m/s: {up:?}");
        let side = drawn(&gpu, &pool, b);
        assert!(side.iter().all(|(p, _)| p.y.abs() < 1e-3 && p.x < 100.001 && p.x > 98.99), "{side:?}");

        // The pool grows with all of them still in the air.
        let big = blocks.take((FIRST_BLOCKS + 10) * BLOCK).unwrap();
        two[0].births[1] = 0;
        two[1].births[1] = 0;
        let three = [two[0], two[1], source(big)];
        step(&gpu, &mut pool, &three, blocks.used());
        assert_eq!((drawn(&gpu, &pool, a).len(), drawn(&gpu, &pool, big).len()), (45, 0));

        // A floor half a metre up takes everything that is under it, and with a bounce throws it back.
        two[0].floor = [0.0, 1.0, 0.0, 0.5];
        two[0].gravity_dt = [0.0, -40.0, 0.0, 0.1];
        two[0].air = [0.0, 0.0, 0.0, 0.5];
        for _ in 0..4 {
            step(&gpu, &mut pool, &two, blocks.used());
        }
        let bounced = drawn(&gpu, &pool, a);
        assert!(bounced.len() == 45 && bounced.iter().all(|(p, _)| p.y > 0.499), "{bounced:?}");
        two[0].air = [0.0; 4];
        for _ in 0..10 {
            step(&gpu, &mut pool, &two, blocks.used());
        }
        assert_eq!(drawn(&gpu, &pool, a).len(), 0, "with none they end there");

        // Handed on, the block shows only its new owner's.
        blocks.give_back(b);
        let c = blocks.take(60).unwrap();
        assert_eq!(c, b);
        let mut next = source(c);
        next.births = [0, 3, 1, 9];
        step(&gpu, &mut pool, &[next], blocks.used());
        assert_eq!(drawn(&gpu, &pool, c).len(), 3);
        // And each lives as long as it was given.
        next.births = [3, 0, 0, 9];
        next.gravity_dt[3] = 10.1;
        step(&gpu, &mut pool, &[next], blocks.used());
        assert_eq!(drawn(&gpu, &pool, c).len(), 0);
    }

    /// Paint one big particle half a metre in front of a wall that is `gap` metres behind it, seen
    /// straight on, over a grey picture, and read the middle of what comes out.
    fn painted(gpu: &Gpu, covers: f32, soft_m: f32, soft: bool, gap: f32) -> Dot {
        painted_as(gpu, [covers, soft_m], [1.0, 1.0, 1.0, 0.0], [0.0; 4], soft, gap)
    }

    /// The same of one lit so (`Source::lit`), under such a sky (`ParticlePool::step`).
    fn painted_as(gpu: &Gpu, [covers, soft_m]: [f32; 2], lit: [f32; 4], sky: [f32; 4], soft: bool, gap: f32) -> Dot {
        let mut pool = pool(gpu);
        let run = Blocks::default().take(1).unwrap();
        let mut s = source(run);
        s.origin_radius = [0.0, 0.0, -2.0, 0.0];
        s.speed_life[0] = 0.0;
        s.speed_life[1] = 0.0;
        s.births = [0, 1, 1, 1];
        s.look = [covers, soft_m, 0.0, 0.0];
        s.lit = lit;
        s.sizes = [4.0; 8];
        step_under(gpu, &mut pool, &[s], 1, sky);
        paint(gpu, &pool, soft, 2.0 + gap, &|pass, camera, seen| pool.draw(pass, camera, seen, &[Draw { run, away: 2.0, measured: false }]))[16 * 32 + 16]
    }

    /// What `draw` paints over a grey wall `wall` metres away, seen from the middle of the scene along
    /// -z: 32 dots by 32.
    pub(in crate::renderer) fn paint(gpu: &Gpu, pool: &ParticlePool, soft: bool, wall: f32, draw: &dyn Fn(&mut wgpu::RenderPass<'_>, &wgpu::BindGroup, &wgpu::BindGroup)) -> Vec<Dot> {
        paint_over(gpu, pool, soft, wall, |_| 0.25, &mut |enc, scene| {
            let view = scene.color.create_view(&Default::default());
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store } })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: &scene.depth, depth_ops: None, stencil_ops: None }),
                ..Default::default()
            });
            draw(&mut pass, &scene.camera, &scene.seen);
        })
    }

    /// A wall, and what a pass over it is given.
    pub(in crate::renderer) struct Scene {
        pub color: wgpu::Texture,
        pub depth: wgpu::TextureView,
        pub camera: wgpu::BindGroup,
        pub seen: wgpu::BindGroup,
    }

    /// What `work` makes of a wall `wall` metres away whose columns are as grey as `grey` says, 0, 0.25 or 1.
    pub(in crate::renderer) fn paint_over(gpu: &Gpu, pool: &ParticlePool, soft: bool, wall: f32, grey: fn(u32) -> f32, work: &mut dyn FnMut(&mut wgpu::CommandEncoder, &Scene)) -> Vec<Dot> {
        let near = 0.1;
        let projection = glam::camera::rh::proj::directx::perspective_infinite_reverse(1.0, 1.0, near);
        let mut camera = projection.to_cols_array().to_vec();
        camera.extend([0.0; 4]);
        let camera_buffer = buffer(&gpu.device, "camera", 80, wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST);
        gpu.queue.write_buffer(&camera_buffer, 0, bytemuck::cast_slice(&camera));
        let seen_from = gpu.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &[entry(0, wgpu::ShaderStages::VERTEX_FRAGMENT, whole(wgpu::BufferBindingType::Uniform))] });
        let camera_group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &seen_from, entries: &[wgpu::BindGroupEntry { binding: 0, resource: camera_buffer.as_entire_binding() }] });
        let target = |format, more| {
            gpu.device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d { width: 32, height: 32, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | more,
                view_formats: &[],
            })
        };
        let (color, depth) = (target(wgpu::TextureFormat::Rgba16Float, wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::COPY_DST), target(wgpu::TextureFormat::Depth32Float, wgpu::TextureUsages::TEXTURE_BINDING));
        let depth_view = depth.create_view(&Default::default());
        let seen = pool.view_group(&gpu.device, &gpu.queue, Vec3::X, Vec3::Y, &projection, soft, &depth_view);
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        // The wall: its colours, as half-precision numbers, and its depth.
        let bits = |v: f32| if v == 0.0 { 0u16 } else if v == 1.0 { 0x3c00 } else { 0x3400 };
        let dots: Vec<u8> = (0..32 * 32).flat_map(|i| [bits(grey(i % 32)); 3].into_iter().chain([0x3c00]).flat_map(u16::to_le_bytes)).collect();
        gpu.queue.write_texture(color.as_image_copy(), &dots, wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(256), rows_per_image: None }, color.size());
        enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &depth_view,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(near / wall), store: wgpu::StoreOp::Store }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        let scene = Scene { color, depth: depth_view, camera: camera_group, seen };
        work(&mut enc, &scene);
        let color = &scene.color;
        let back = buffer(&gpu.device, "picture", 256 * 32, wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC);
        enc.copy_texture_to_buffer(
            color.as_image_copy(),
            wgpu::TexelCopyBufferInfo { buffer: &back, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(256), rows_per_image: Some(32) } },
            color.size(),
        );
        gpu.queue.submit(Some(enc.finish()));
        let bytes = read(gpu, &back);
        let dot = |i: usize| {
            let texel = &bytes[i / 32 * 256 + i % 32 * 8..][..8];
            std::array::from_fn(|k| half(u16::from_le_bytes([texel[k * 2], texel[k * 2 + 1]])))
        };
        (0..32 * 32).map(dot).collect()
    }

    /// A half-precision number that is not below nothing, and neither tiny nor endless.
    pub(in crate::renderer) fn half(bits: u16) -> f32 {
        if bits == 0 { 0.0 } else { (1.0 + f32::from(bits & 0x3ff) / 1024.0) * (f32::from(bits >> 10 & 0x1f) - 15.0).exp2() }
    }

    /// SMOKE HIDES WHAT IS BEHIND IT AND A SPARK ADDS TO IT, and an effect that nears a wall fades
    /// there instead of being cut: all of it in the open, half of it half its fading distance away,
    /// and nothing of the fade with soft edges off.
    #[test]
    #[ignore]
    fn smoke_covers_sparks_add_and_edges_are_soft() {
        let Some(gpu) = open(Ask::new("particle pool draw")) else { return };
        use crate::renderer::tone_curve::{tone_curve, tone_curve_inverse};
        // What is shown of a part of the particle's light, in front of that much of the grey wall's.
        let shows = |a: Dot, light: [f32; 3], wall: f32, what: &str| {
            let (got, want) = ([a[0], a[1], a[2]].map(tone_curve), light.map(|c| tone_curve(c + 0.25 * wall)));
            assert!((0..3).all(|k| (got[k] - want[k]).abs() < 0.02), "{what}: {got:?}, wanted {want:?}");
        };
        let near = |a: Dot, (part, wall): (f32, f32), what: &str| shows(a, [1.0, 0.5, 0.25].map(|c| c * part), wall, what);
        near(painted(&gpu, 1.0, 0.0, true, 5.0), (1.0, 0.0), "smoke hides the grey");
        near(painted(&gpu, 0.0, 0.0, true, 5.0), (1.0, 1.0), "a spark adds to it");
        near(painted(&gpu, 1.0, 1.0, true, 5.0), (1.0, 0.0), "far from the wall, whole");
        near(painted(&gpu, 1.0, 1.0, true, 0.5), (0.5, 0.5), "half a metre from it, half");
        near(painted(&gpu, 1.0, 1.0, false, 0.5), (1.0, 0.0), "the simple version is cut at the wall");
        near(painted(&gpu, 1.0, 1.0, true, -0.5), (0.0, 1.0), "behind the wall, unseen");
        // What shines by itself is the colour it was given on the screen, twice as strong at a glow of one, whatever
        // light falls on it.
        let glow = painted_as(&gpu, [0.0, 0.0], [9.0, 9.0, 9.0, 1.0], [5.0; 4], true, 5.0);
        shows(glow, [2.0, 1.0, 0.5].map(|c: f32| tone_curve_inverse(c / 2.0) * 2.0), 1.0, "a spark's own light");
        // What does not takes the light of the sky too, as this frame shows it: half to the fourth of the Sun's
        // two and a half, the Moon's own on top, at an exposure of three.
        let puff = painted_as(&gpu, [1.0, 0.0], [0.0; 4], [3.0, 0.8, 0.8, 0.8], true, 5.0);
        shows(puff, [1.0, 0.5, 0.25].map(|c| c * 3.0 * (2.5 + 0.8) / 16.0), 0.0, "a puff under the open sky");
        shows(painted_as(&gpu, [1.0, 0.0], [0.0; 4], [0.0, 0.8, 0.8, 0.8], true, 5.0), [0.0; 3], 0.0, "the same where there is no sky");
    }
}
