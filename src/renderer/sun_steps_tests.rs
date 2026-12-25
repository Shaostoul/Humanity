//! The Sun's further shadow views (sun_steps.rs): what each holds, and that a place asks the right one.

use super::super::*;
use super::{steps, LEAST_TEXELS};
use crate::renderer::test_gpu;
use wgpu::util::DeviceExt;

fn full() -> ShadowLevel {
    let text = std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/data/gui/shadow_levels.json")).expect("the shipped levels");
    parse_levels(Some(&text)).into_iter().find(|l| l.id == DEFAULT_LEVEL).expect("the design's level")
}

/// On a planet a person stands in the middle step at 50 m and in the far one at 200 m, and is large enough to be
/// drawn there; each step is wider than the last. On a ring only the middle one is drawn, and holds its deck.
#[test]
fn the_steps_reach_from_the_near_view_to_240_m() {
    let level = full();
    let (eye, sun) = (Vec3::new(4.0, 1.7, -3.0), Vec3::new(0.4, 0.7, 0.2).normalize());
    let on_a_planet = steps(&level, eye, sun, None);
    assert_eq!(on_a_planet.len(), 2);
    assert!(on_a_planet[0].view.texel_m <= 0.125 && on_a_planet[1].view.texel_m <= 0.5, "{} and {} m a texel", on_a_planet[0].view.texel_m, on_a_planet[1].view.texel_m);
    let a_person = |away: f32| eye + sun.cross(Vec3::Y).normalize() * away - Vec3::Y * 0.8;
    for (step, away) in on_a_planet.iter().zip([50.0, 200.0]) {
        assert!(sun_keeps(&step.planes, step.least_m(), a_person(away), BODY_RADIUS_M), "a person {away} m away");
        assert!(!sun_keeps(&step.planes, step.least_m(), a_person(away), step.view.texel_m * LEAST_TEXELS * 0.4), "and not a pebble");
    }
    assert!(!sun_keeps(&on_a_planet[0].planes, 0.0, a_person(100.0), BODY_RADIUS_M), "100 m is past the middle one");

    let deck = super::super::super::ring_shade::RingShade { from_above: [0.0; 3], from_below: [0.0; 3], floor_radius_m: 2286.0, ends_m: [-100.0, 2500.0], along: 1.0, strip_half_m: 300.0, disc_radius_m: 0.0, eye_m: 1.7, roof_m: 30.0 };
    let on_a_ring = steps(&level, eye, Vec3::Y, Some(&deck));
    assert_eq!(on_a_ring.len(), 1);
    assert!(sun_keeps(&on_a_ring[0].planes, on_a_ring[0].least_m(), eye + Vec3::new(50.0, -0.8, 0.0), BODY_RADIUS_M));
    assert!(steps(&ShadowLevel { mid_tile: 0, far_tile: 0, ..level }, eye, sun, None).is_empty(), "a level without them has none");
}

/// THE CHAIN ON A CARD: three views of the Sun, straight overhead, each with one sheet over its own stretch of ground. A
/// place under a sheet is dark in whichever view it falls to, a place between them is lit, and past them all it is lit.
/// The near view's glass still tints, and nothing further out does.
#[test]
fn a_place_asks_the_view_it_falls_to() {
    let Some(gpu) = test_gpu::open(test_gpu::Ask::new("sun steps test")) else {
        println!("no graphics card here: skipped");
        return;
    };
    let (device, queue) = (&gpu.device, &gpu.queue);
    const RES: u32 = 256;
    let half = [16.0f32, 64.0, 240.0];
    let views: Vec<AtlasView> = half
        .iter()
        .enumerate()
        .map(|(k, &h)| AtlasView {
            view_proj: view_from_above(Vec3::ZERO, Vec3::Y, h, RES, 40.0, 10.0),
            tile: (k as u32 % 2 * RES, k as u32 / 2 * RES, RES),
            origin: Vec3::Y,
            ortho: true,
            texel_m: h * 2.0 / RES as f32,
            range: f32::INFINITY,
            partial: k == 0,
            beyond: (k < 2).then_some(k + 1),
            deep_m: 50.0,
            light: 0.0,
        })
        .collect();
    // Dark where the sheet of the view that a place falls to is: x from and to, metres.
    let sheets = [(4.0f32, 8.0f32), (30.0, 40.0), (120.0, 160.0)];
    // What each view holds: every sheet but the one that only a finer view could tell it of.
    let depth = 0.5f32;
    let mut texels = vec![1.0f32; (RES * 2 * RES * 2) as usize];
    for (k, v) in views.iter().enumerate() {
        for y in 0..RES {
            for x in 0..RES {
                let across = (x as f32 + 0.5) / RES as f32 * 2.0 - 1.0;
                // The view's own axes: which way along x a texel lies is the matrix's to say.
                let right = Vec3::new(v.view_proj.row(0).x, v.view_proj.row(0).y, v.view_proj.row(0).z).normalize();
                let at = right.x * across * half[k];
                if sheets.iter().any(|&(a, b)| at.abs() > a && at.abs() < b) {
                    texels[((v.tile.1 + y) * RES * 2 + v.tile.0 + x) as usize] = depth;
                }
            }
        }
    }
    let atlas = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d { width: RES * 2, height: RES * 2, depth_or_array_layers: 2 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    // A depth texture takes no upload: draw it.
    let from = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(&texels), usage: wgpu::BufferUsages::STORAGE });
    let fill = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(
            format!("@group(0) @binding(0) var<storage, read> d: array<f32>;\n@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {{ return vec4<f32>(f32(i32(i & 1u) * 4 - 1), f32(i32(i >> 1u) * 4 - 1), 0.0, 1.0); }}\n@fragment fn fs(@builtin(position) at: vec4<f32>) -> @builtin(frag_depth) f32 {{ return d[u32(at.y) * {}u + u32(at.x)]; }}\n", RES * 2).into(),
        ),
    });
    let draw = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: None,
        vertex: wgpu::VertexState { module: &fill, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
        primitive: Default::default(),
        depth_stencil: Some(wgpu::DepthStencilState { format: wgpu::TextureFormat::Depth32Float, depth_write_enabled: Some(true), depth_compare: Some(wgpu::CompareFunction::Always), stencil: Default::default(), bias: Default::default() }),
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState { module: &fill, entry_point: Some("fs"), compilation_options: Default::default(), targets: &[] }),
        multiview_mask: None,
        cache: None,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let layer = atlas.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2), array_layer_count: Some(1), ..Default::default() });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &draw.get_bind_group_layout(0), entries: &[wgpu::BindGroupEntry { binding: 0, resource: from.as_entire_binding() }] });
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: &layer, depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }), stencil_ops: None }),
            ..Default::default()
        });
        pass.set_pipeline(&draw);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..3, 0..1);
    }
    let table = pack_table(&[], &[], &views, Some(0), Default::default(), RES * 2, 1.0, 4);
    // Under each sheet and beside it, on the ground and out of every sheet's edge.
    let places = [(1.0f32, 1.0f32), (6.0, 0.0), (10.0, 1.0), (25.0, 1.0), (35.0, 0.0), (50.0, 1.0), (90.0, 1.0), (140.0, 0.0), (190.0, 1.0), (400.0, 1.0)];
    let asked: Vec<[f32; 4]> = places.iter().map(|&(x, _)| [x, 0.0, 0.3, 0.0]).collect();
    let text = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/00-bindings-vertex.wgsl")).replace('\r', "");
    let part = |start: &str| {
        let i = text.find(start).unwrap_or_else(|| panic!("the shader has {start}"));
        text[i..i + text[i..].find("\n}\n").expect("it ends") + 3].to_owned()
    };
    let constants: String = text.lines().filter(|l| l.starts_with("const SHADOW_")).map(|l| format!("{l}\n")).collect();
    // The near view's glass is red wherever it is asked.
    let source = format!(
        "struct Far {{ params: vec4<f32> }};\n@group(0) @binding(0) var shadow_atlas: texture_depth_2d_array;\n@group(0) @binding(1) var shadow_atlas_samp: sampler_comparison;\n\
         @group(0) @binding(2) var<storage, read> shadow_table: array<vec4<f32>>;\n@group(0) @binding(3) var<storage, read> asked: array<vec4<f32>>;\n\
         @group(0) @binding(4) var<storage, read_write> answers: array<vec4<f32>>;\nconst shadow_u: Far = Far(vec4<f32>(1.0));\nvar<private> g_shadow_tint: vec3<f32>;\nvar<private> g_face_n: vec3<f32>;\n\
         var<private> g_soft_turn: vec2<f32>;\nvar<private> g_shadow_coarse: bool;\n{constants}fn shadow_transmit_at(uv: vec2<f32>, rect: vec4<f32>, metric: f32, bias: f32) -> vec3<f32> {{ return vec3<f32>(1.0, 0.5, 0.5); }}\n{}{}{}\
         @compute @workgroup_size(16) fn cs(@builtin(global_invocation_id) id: vec3<u32>) {{\n    if (id.x >= arrayLength(&asked)) {{ return; }}\n\
             g_shadow_tint = vec3<f32>(1.0);\n    let lit = near_sun_visibility(asked[id.x].xyz, 1.0, vec3<f32>(0.0, 1.0, 0.0));\n    answers[id.x] = vec4<f32>(lit, g_shadow_tint);\n}}\n",
        part("fn shadow_atlas_view"),
        part("fn shadow_soft("),
        part("fn near_sun_visibility"),
    );
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("sun steps test"), source: wgpu::ShaderSource::Wgsl(source.into()) });
    let pipe = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: None, layout: None, module: &module, entry_point: Some("cs"), compilation_options: Default::default(), cache: None });
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor { mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, compare: Some(wgpu::CompareFunction::LessEqual), ..Default::default() });
    let storage = |bytes: &[u8]| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytes, usage: wgpu::BufferUsages::STORAGE });
    let (table, asked) = (storage(bytemuck::cast_slice(&table)), storage(bytemuck::cast_slice(&asked)));
    let size = places.len() as u64 * 16;
    let buffer = |usage| device.create_buffer(&wgpu::BufferDescriptor { label: None, size, usage, mapped_at_creation: false });
    let answers = buffer(wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC);
    let back = buffer(wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST);
    let whole = atlas.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() });
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipe.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&whole) },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&sampler) },
            wgpu::BindGroupEntry { binding: 2, resource: table.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 3, resource: asked.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 4, resource: answers.as_entire_binding() },
        ],
    });
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipe);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(1, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&answers, 0, &back, 0, size);
    queue.submit([encoder.finish()]);
    back.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("mapped"));
    device.poll(wgpu::PollType::wait_indefinitely()).expect("the card answers");
    let got: Vec<[f32; 4]> = bytemuck::cast_slice(&back.slice(..).get_mapped_range().expect("mapped")).to_vec();
    for (&(x, want), g) in places.iter().zip(&got) {
        assert!((g[0] - want).abs() < 0.02, "{x} m away: {} lit, not {want}", g[0]);
        // Past the near view no glass is known.
        if x > 16.0 {
            assert!(g[2] > 0.999, "{x} m away is tinted {:?}", &g[1..]);
        }
    }
    assert!(got[0][2] < 0.6, "the near view's glass tints: {:?}", got[0]);
}
