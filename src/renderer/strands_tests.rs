//! The single hairs' tests (renderer/strands.rs, assets/shaders/strands_vs.wgsl). That the whole shader reads and checks
//! is `all_shaders_tests`'; that both pipelines stand in the registry, `pipeline`'s.

use super::*;

fn number(name: &str) -> u32 {
    let at = WGSL.find(&format!("const {name}: u32 = ")).unwrap_or_else(|| panic!("{name} is in the shader"));
    WGSL[at..].split_once("= ").unwrap().1.split_once('u').unwrap().0.parse().unwrap()
}

/// WHAT THE PROCESSOR WRITES IS WHAT THE SHADER READS: a run's corners and triangles, a point's words, where a person's
/// first joint is, and a head's numbers fit the steps they are written at.
#[test]
fn the_numbers_are_the_shaders() {
    let bits = number("STRAND_PIECES") * number("STRAND_BITS");
    assert_eq!((CORNERS, TRIANGLES as u32), (2 * (bits + 1), 2 * bits));
    assert_eq!(number("STRAND_POINT_WORDS") as usize * 4, SkinnedVertex::BYTES);
    let v = SkinnedVertex { position: [1.0; 3], normal: [2.0; 3], uv: [3.0, 4.0], joints: [5, 6, 0, 0], weights: [7, 8, 0, 0] };
    let words: &[u32] = bytemuck::cast_slice(std::slice::from_ref(&v));
    assert_eq!((f32::from_bits(words[0]), f32::from_bits(words[3]), f32::from_bits(words[7])), (1.0, 2.0, 4.0));
    assert_eq!((words[8], words[10]), (5 | 6 << 16, 7 | 8 << 16));
    assert_eq!(WGSL.matches(&format!("strand_draw.at.w + {JOINTS_AT}u")).count(), 1, "where the joints' matrices begin");
    assert!(std::mem::size_of::<ObjectUniforms>() <= 256 && std::mem::size_of::<StrandDraw>() <= 256 && STEP == 512);
}

/// A HAIR HANDS ON EVERYTHING A SURFACE READS: the fragment step is the one all skin and cloth have, and the graphics card
/// refuses a pair where the vertex step leaves one of its values out. (2026-12-25: two were added for soft edges on another
/// branch, the join compiled, every test was green, and in the game there was no single hair on any head.)
#[test]
fn a_hair_hands_on_all_a_surface_reads() {
    let handed = |text: &'static str, name: &str| -> std::collections::BTreeMap<u32, &'static str> {
        let body = text.split_once(&format!("struct {name} {{")).unwrap_or_else(|| panic!("{name} is in the shader")).1.split_once('}').unwrap().0;
        body.lines().filter_map(|l| {
            let (at, rest) = l.trim().strip_prefix("@location(")?.split_once(')')?;
            Some((at.parse().unwrap(), rest.split_once(':')?.1.trim().trim_end_matches(',')))
        }).collect()
    };
    let bindings = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/00-bindings-vertex.wgsl"));
    let (surface, hair) = (handed(bindings, "VertexOutput"), handed(WGSL, "StrandOutput"));
    assert!(surface.len() > 7, "{surface:?}");
    assert_eq!(surface, hair, "what a surface reads (left) and what a hair hands on");
}

/// THE STRIPS THAT GO AND THE HAIRS THAT COME SHARE EACH PIXEL BETWEEN THEM: the depth pass leaves out the same pixels as
/// the colour pass behind it (80-fragment-shared.wgsl), which are those the strips keep.
#[test]
fn hairs_come_in_where_the_strips_go() {
    let shared = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/80-fragment-shared.wgsl"));
    let table = "(bx % 2u) * 8u + (by % 2u) * 4u + ((bx / 2u) % 2u) * 2u + (by / 2u) % 2u";
    for (what, text) in [("the shared part", shared), ("the hairs' depth", WGSL)] {
        assert!(text.contains(table), "{what} has the table");
        assert!(text.contains("(f32(bayer_i) + 0.5) / 16.0"), "{what} reads it alike");
    }
    assert!(shared.contains("if (h >= lod_fade) { discard; }") && shared.contains("if (b >= lod_fade) { discard; }"));
    assert!(WGSL.contains("if (taa_hash_threshold(at.xy) >= share) { discard; }") && WGSL.contains("/ 16.0 >= share) { discard; }"));
}

/// ALL HEADS TOGETHER KEEP TO THE LIMIT, and a head alone within it has all it wants.
#[test]
fn many_heads_share_the_triangles() {
    let head = (1000, 40.0);
    assert_eq!(fit([head].into_iter(), 3000), 1.0);
    let crowd = [head; 16];
    let thicker = fit(crowd.into_iter(), 3000);
    let drawn: f32 = crowd.iter().map(|&(runs, hairs)| runs as f32 * (hairs / thicker) * TRIANGLES).sum();
    assert!((drawn - 3.0e6).abs() < 100.0, "{drawn} triangles");
}

/// A STRIP BECOMES HAIRS: one strip 2 cm wide and 16 cm long, hanging, is drawn by the real vertex step on the graphics
/// card, seen from half a metre. Its hairs lie on it and nowhere else, there are gaps between them, they end one after
/// another, and half as many are some of the same hairs. The red arm is a hair as wide as the strip.
#[test]
#[cfg(feature = "native")]
fn a_strip_becomes_hairs() {
    use wgpu::util::DeviceExt;
    const PX: u32 = 256;
    // What strands_vs.wgsl takes from the main shader, and a picture of its own: a word for each pixel.
    let source = format!(
        "struct Cam {{ view_proj: mat4x4<f32>, view_pos: vec4<f32>, prev_view_proj: mat4x4<f32> }};\n\
         @group(0) @binding(0) var<uniform> camera: Cam;\n\
         @group(0) @binding(1) var<storage, read_write> picture: array<u32>;\n\
         fn taa_jitter(p: vec4<f32>) -> vec4<f32> {{ return p; }}\n\
         fn taa_hashed() -> bool {{ return false; }}\n\
         fn taa_hash_threshold(p: vec2<f32>) -> f32 {{ return 0.0; }}\n\
         fn obj_lod_fade() -> f32 {{ return 0.0; }}\n{WGSL}\n\
         @fragment fn fs_show(in: StrandOutput) {{ picture[u32(in.clip_position.y) * {PX}u + u32(in.clip_position.x)] = 1u; }}\n"
    );
    let Some(gpu) = crate::renderer::test_gpu::open(crate::renderer::test_gpu::Ask::new("single hairs test")) else { return };
    let (device, queue) = (&gpu.device, &gpu.queue);
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("hairs"), source: wgpu::ShaderSource::Wgsl(source.into()) });
    let blank = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("nothing"),
        size: wgpu::Extent3d { width: PX, height: PX, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::R8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let pso = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("hairs"),
        layout: None,
        vertex: wgpu::VertexState { module: &module, entry_point: Some("vs_strand"), buffers: &[], compilation_options: Default::default() },
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs_show"),
            targets: &[Some(wgpu::ColorTargetState { format: wgpu::TextureFormat::R8Unorm, blend: None, write_mask: wgpu::ColorWrites::empty() })],
            compilation_options: Default::default(),
        }),
        primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleStrip, ..Default::default() },
        depth_stencil: None,
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    });
    let make = |bytes: &[u8], usage| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("hairs"), contents: bytes, usage: usage | wgpu::BufferUsages::COPY_SRC });
    let (storage, uniform) = (wgpu::BufferUsages::STORAGE, wgpu::BufferUsages::UNIFORM);
    // Eight pieces, 2 cm each, from the middle of the picture's upper part down.
    let points: Vec<SkinnedVertex> = (0..18)
        .map(|k| SkinnedVertex { position: [if k % 2 == 0 { -0.01 } else { 0.01 }, 0.08 - 0.02 * (k / 2) as f32, 0.0], normal: [0.0, 0.0, 1.0], uv: [(k % 2) as f32, (k / 2) as f32 / 8.0], joints: [0, 1, 0, 0], weights: [40000, 25535, 0, 0] })
        .collect();
    // The same strip twice more, its left side on the head and its right side on another joint: one that goes 2 cm to the right,
    // and one that draws out to three times as wide all but that side itself.
    let sided = |joint: u16| -> Vec<SkinnedVertex> {
        points.iter().enumerate().map(|(k, p)| SkinnedVertex { joints: [joint * (k % 2) as u16, 0, 0, 0], weights: [65535, 0, 0, 0], ..*p }).collect()
    };
    let points = [points.clone(), sided(2), sided(3)].concat();
    let mut palette: Vec<[f32; 4]> = Vec::new();
    for m in 0..5u32 {
        // The person's own matrix, the shapes' two, the head's and the chest's.
        palette.extend(if (1..3).contains(&m) { [[0.0; 4]; 3] } else { [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]] });
    }
    for (wide, goes) in [(1.0, 0.02), (3.0, -0.02)] {
        palette.extend([[wide, 0.0, 0.0, goes], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]]);
    }
    // Two runs of four pieces, a piece being 128 parts; then the same strip as one spring; then the two whose sides go by different joints.
    let half = |point: u32, spring: u32| [[point, 8 << 16, 3, 255 | spring << 12 | 512 << 16], [point, 512 | 8 << 16, 3, 255 | spring << 12 | 512 << 16]];
    let runs = [half(0, 0), half(0, 1), half(18, 0), half(36, 0)].concat();
    let eye = Vec3::new(0.0, 0.0, 0.5);
    let tall = 0.2_f32;
    let vp = glam::camera::rh::proj::directx::perspective(2.0 * (tall * 0.5 / eye.z).atan(), 1.0, 0.01, 10.0) * Mat4::from_translation(-eye);
    let mut cam: Vec<f32> = vp.to_cols_array().to_vec();
    cam.extend([eye.x, eye.y, eye.z, 1.0]);
    cam.extend(vp.to_cols_array());
    let cam = make(bytemuck::cast_slice(&cam), uniform);
    let (points, palette, runs) = (make(bytemuck::cast_slice(&points), storage), make(bytemuck::cast_slice(&palette), storage), make(bytemuck::cast_slice(&runs), storage));
    let single = humanity_core::hair_recipe::HairRecipe::parse(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/characters/hair.ron"))).unwrap().single;
    let (mut look, mut springs) = (single.hair, single.springs);
    look.loose = (0.0, 1.0);
    (springs.turns, springs.round) = (2.0, 0.3);
    let draw_from = |first: u32, hairs: f32, thicker: f32| -> Vec<bool> {
        let picture = make(&vec![0u8; (PX * PX * 4) as usize], storage);
        let numbers = StrandDraw { at: [0, first, 2, 0], hairs: [hairs, look.thick_mm * 0.001, thicker, PX as f32], ..StrandDraw::like(&look, &springs) };
        let numbers = make(bytemuck::bytes_of(&numbers), uniform);
        let g0 = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pso.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: cam.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: picture.as_entire_binding() },
            ],
        });
        let g1 = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pso.get_bind_group_layout(1),
            entries: &[
                wgpu::BindGroupEntry { binding: 1, resource: palette.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 2, resource: palette.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 3, resource: points.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 4, resource: runs.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 5, resource: numbers.as_entire_binding() },
            ],
        });
        let back = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: u64::from(PX * PX * 4), usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let view = blank.create_view(&Default::default());
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store } })],
                ..Default::default()
            });
            pass.set_pipeline(&pso);
            pass.set_bind_group(0, &g0, &[]);
            pass.set_bind_group(1, &g1, &[]);
            pass.draw(0..CORNERS, 0..2 * hairs.ceil() as u32);
        }
        encoder.copy_buffer_to_buffer(&picture, 0, &back, 0, u64::from(PX * PX * 4));
        queue.submit(Some(encoder.finish()));
        back.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        let lit = bytemuck::cast_slice::<u8, u32>(&back.slice(..).get_mapped_range().expect("mapped")).iter().map(|&w| w == 1).collect();
        lit
    };
    let draw = |hairs: f32, thicker: f32| draw_from(0, hairs, thicker);
    // Rows of the picture by how far down the strip they are, and the pixels lit in each.
    let row = |lit: &[bool], down: f32| -> Vec<u32> {
        let y = ((tall * 0.5 - 0.08 + 0.16 * down) / tall * PX as f32) as u32;
        (0..PX).filter(|&x| lit[(y * PX + x) as usize]).collect()
    };
    let eight = draw(8.0, 1.0);
    let half_wide = 0.01 / tall * PX as f32;
    let stray = 3.0 * look.stray_mm * 0.001 / tall * PX as f32 + 1.0;
    for down in [0.05, 0.2, 0.35, 0.5, 0.65] {
        let on = row(&eight, down);
        assert!((3..=16).contains(&on.len()), "{down} of the way down: {on:?}");
        assert!(on.iter().all(|&x| (x as f32 + 0.5 - PX as f32 * 0.5).abs() < half_wide + stray), "{down}: off the strip {on:?}");
    }
    assert!(row(&eight, 0.98).len() < row(&eight, 0.5).len(), "they end one after another");
    assert!(row(&eight, 1.05).is_empty() && row(&eight, -0.05).is_empty());
    let four = draw(4.0, 1.0);
    assert!(four.iter().zip(&eight).all(|(a, b)| !a || *b), "half as many are some of the same");
    assert!(four.iter().filter(|x| **x).count() * 4 < eight.iter().filter(|x| **x).count() * 3);
    // A strip's sides hang on different guides. When one goes and the other stays, the hairs spread over what is between them,
    // each by its place across. (2026-12-28: all of them went by the left side, and a turned head's scalp stood out of its hair.)
    let apart = draw_from(4, 8.0, 1.0);
    for down in [0.2, 0.5, 0.65] {
        let on: Vec<f32> = row(&apart, down).iter().map(|&x| (x as f32 + 0.5 - PX as f32 * 0.5) / half_wide).collect();
        let slack = stray / half_wide;
        assert!(on.iter().all(|&x| (-1.0 - slack..3.0 + slack).contains(&x)), "{down} of the way down: past a side, {on:?}");
        assert!(on.iter().any(|&x| x > 1.5) && on.iter().any(|&x| x < 0.5), "{down} of the way down: not between the sides, {on:?}");
    }
    // And they lie on the strip as it is drawn, whose sides are bent each by itself: where both sides stay, so do the hairs, whatever
    // their joints would do to the rest of it. (By a mix of the two joints they go a third of the strip's width.)
    let (still, drawn_out) = (draw_from(0, 2.0, 3.0), draw_from(6, 2.0, 3.0));
    for down in [0.2, 0.5, 0.65] {
        let middle = |lit: &[bool]| { let on = row(lit, down); on.iter().sum::<u32>() as f32 / on.len().max(1) as f32 };
        assert!((middle(&still) - middle(&drawn_out)).abs() < 3.0, "{down} of the way down: {} and {}", middle(&still), middle(&drawn_out));
    }
    // A tight coil winds from side to side of its middle: two turns cross it four times, and stay within how wide it is.
    let spring = draw_from(2, 1.0, 1.0);
    let sides: Vec<f32> = (0..60).filter_map(|k| {
        let on = row(&spring, 0.02 + 0.014 * k as f32);
        (!on.is_empty()).then(|| on.iter().map(|&x| x as f32 + 0.5 - PX as f32 * 0.5).sum::<f32>() / on.len() as f32)
    }).collect();
    let (least, most) = sides.iter().fold((f32::MAX, f32::MIN), |(a, b), &x| (a.min(x), b.max(x)));
    let middle = (least + most) * 0.5;
    let crossed = sides.windows(2).filter(|w| (w[0] - middle) * (w[1] - middle) < 0.0).count();
    assert!((3..=6).contains(&crossed), "it crosses its middle {crossed} times: {sides:?}");
    assert!((half_wide * 0.4..half_wide * 1.4).contains(&(most - least)), "{least} to {most}");
    // The red arm: one hair as wide as the strip leaves no gap.
    let board = row(&draw(1.0, 0.02 / 0.0008), 0.3);
    assert!(board.windows(2).all(|w| w[1] == w[0] + 1) && board.len() as f32 > half_wide, "{board:?}");
}
