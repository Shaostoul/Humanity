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

    let deck = super::super::super::ring_shade::RingShade { from_above: [0.0; 3], from_below: [0.0; 3], panes: [0.0; 3], key: 0.0, floor_radius_m: 2286.0, ends_m: [-100.0, 2500.0], along: 1.0, strip_half_m: 300.0, eye_m: 1.7, roof_m: 30.0, hall: [0.0; 4] };
    let on_a_ring = steps(&level, eye, Vec3::Y, Some(&deck));
    assert_eq!(on_a_ring.len(), 1);
    assert!(sun_keeps(&on_a_ring[0].planes, on_a_ring[0].least_m(), eye + Vec3::new(50.0, -0.8, 0.0), BODY_RADIUS_M));
    assert!(steps(&ShadowLevel { mid_tile: 0, far_tile: 0, ..level }, eye, sun, None).is_empty(), "a level without them has none");
}

/// What `near_sun_visibility` says of `places` on level ground (x, height, z), through `views` of the Sun straight overhead whose depths
/// `depth` gives (the view, metres along x and z), and the tint: the mean of `turns` filters turned as from frame to frame (0: one that is
/// not turned). The near view's glass is red wherever it is asked. None without a graphics card.
fn seen(views: &[AtlasView], near: usize, half: &[f32], depth: &dyn Fn(usize, f32, f32) -> f32, places: &[[f32; 3]], turns: u32) -> Option<Vec<[f32; 4]>> {
    let table = pack_table(&[], &[], views, Some(near), Default::default(), RES * 2, 1.0, 4);
    let pbr = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/00-bindings-vertex.wgsl"));
    let text = [pbr, include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/82-from-above.wgsl"))].concat().replace('\r', "");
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
         var<private> g_soft_turn: vec2<f32>;\nvar<private> g_shadow_coarse: bool;\nconst HAS_FINISHES: bool = true;\nvar<private> g_finish: bool = true;\nvar<private> g_strand_wide: vec2<f32>;\n{constants}fn shadow_transmit_at(uv: vec2<f32>, rect: vec4<f32>, metric: f32, bias: f32) -> vec3<f32> {{ return vec3<f32>(1.0, 0.5, 0.5); }}\n{}{}{}{}\
         @compute @workgroup_size(16) fn cs(@builtin(global_invocation_id) id: vec3<u32>) {{\n    if (id.x >= arrayLength(&asked)) {{ return; }}\n\
             g_shadow_tint = vec3<f32>(1.0);\n    var lit = 0.0;\n    for (var k = 0u; k < {}u; k = k + 1u) {{\n\
                 let a = 6.2831853 * fract(f32(id.x) * 0.7548777 + f32(k) * 0.618034);\n        g_soft_turn = vec2<f32>(cos(a), sin(a)) * {}.0;\n\
                 lit = lit + near_sun_visibility(asked[id.x].xyz, 1.0, vec3<f32>(0.0, 1.0, 0.0));\n    }}\n\
             answers[id.x] = vec4<f32>(lit / {}.0, g_shadow_tint);\n}}\n",
        part("fn shadow_layer") + &part("fn shadow_atlas_view"),
        part("fn shadow_soft("),
        part("fn head_view_at"),
        part("fn near_sun_visibility"),
        turns.max(1),
        turns.min(1),
        turns.max(1),
    );
    ask(views, &table, half, depth, places, source)
}

/// What the compute shader `source` answers for `places`, with the views' depths in the atlas.
fn ask(views: &[AtlasView], table: &[[f32; 4]], half: &[f32], depth: &dyn Fn(usize, f32, f32) -> f32, places: &[[f32; 3]], source: String) -> Option<Vec<[f32; 4]>> {
    let gpu = test_gpu::open(test_gpu::Ask::new("sun steps test"))?;
    let (device, queue) = (&gpu.device, &gpu.queue);
    let mut texels = vec![1.0f32; (RES * 2 * RES * 2) as usize];
    for (k, v) in views.iter().enumerate() {
        // The view's own axes: which way along x and z a texel lies is the matrix's to say.
        let (right, up) = (v.view_proj.row(0).truncate().normalize(), v.view_proj.row(1).truncate().normalize());
        for y in 0..RES {
            for x in 0..RES {
                let (across, down) = ((x as f32 + 0.5) / RES as f32 * 2.0 - 1.0, (y as f32 + 0.5) / RES as f32 * 2.0 - 1.0);
                let at = (right * across - up * down) * half[k];
                texels[((v.tile.1 + y) * RES * 2 + v.tile.0 + x) as usize] = depth(k, at.x, at.z);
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
    let asked: Vec<[f32; 4]> = places.iter().map(|&[x, y, z]| [x, y, z, 0.0]).collect();
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("sun steps test"), source: wgpu::ShaderSource::Wgsl(source.into()) });
    let pipe = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: None, layout: None, module: &module, entry_point: Some("cs"), compilation_options: Default::default(), cache: None });
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor { mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, compare: Some(wgpu::CompareFunction::LessEqual), ..Default::default() });
    let storage = |bytes: &[u8]| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytes, usage: wgpu::BufferUsages::STORAGE });
    let (table, asked) = (storage(bytemuck::cast_slice(table)), storage(bytemuck::cast_slice(&asked)));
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
    let got = bytemuck::cast_slice(&back.slice(..).get_mapped_range().expect("mapped")).to_vec();
    Some(got)
}

const RES: u32 = 256;

/// THE STRIP'S SHADOWS ARE SOFT (2026-12-25): it is 600 m wide and 2,286 m up, so the edge of what stands h metres over the ground blurs
/// h x 0.13 either way: a quarter lit half of that inside, half lit under the edge itself, whole and dark past it. What is as small as a cup and
/// near the ground still has its shadow, though the looks round a place go out over a metre.
/// Seen red 2026-12-25 with the Sun's own slope: a crown's edge was dark 30 cm inside it and lit 30 cm out.
#[test]
fn under_the_strip_a_shadow_softens_with_the_height_of_what_casts_it() {
    let deck = super::super::super::ring_shade::RingShade { from_above: [0.0; 3], from_below: [0.0; 3], panes: [0.0; 3], key: 0.0, floor_radius_m: 2286.0, ends_m: [-100.0, 2500.0], along: 1.0, strip_half_m: 300.0, eye_m: 1.7, roof_m: 30.0, hall: [0.0; 4] };
    let slope = deck.strip_slope();
    // One view 8 m to a side, 3 cm a texel, 40 m over the ground and 10 under it.
    let half = [4.0f32];
    let view = AtlasView {
        view_proj: view_from_above(Vec3::ZERO, Vec3::Y, half[0], RES, 40.0, 10.0),
        tile: (0, 0, RES),
        origin: Vec3::Y,
        ortho: true,
        texel_m: half[0] * 2.0 / RES as f32,
        range: f32::INFINITY,
        partial: false,
        beyond: None,
        deep_m: 50.0,
        light: slope,
    };
    let at = |height: f32| (40.0 - height) / 50.0;
    let ground = at(0.0);
    // A tile's thirty-second is the widest blur there is: here 25 cm, so an awning's edge 1.6 m up blurs 21 cm either way.
    let high = 1.6;
    let awning = move |_: usize, x: f32, _: f32| if x < 0.0 { at(high) } else { ground };
    let blur = slope * high;
    let places = [[-2.0 * blur, 0.0, 0.3], [-0.5 * blur, 0.0, 0.3], [0.0, 0.0, 0.3], [0.5 * blur, 0.0, 0.3], [2.0 * blur, 0.0, 0.3]];
    let Some(got) = seen(&[view], 0, &half, &awning, &places, 32) else {
        println!("no graphics card here: skipped");
        return;
    };
    let lit: Vec<f32> = got.iter().map(|g| g[0]).collect();
    // The share of a round light seen past a straight edge: 0.196 where the edge hides its middle by half its radius.
    for (i, want, off) in [(0, 0.0, 0.02), (1, 0.196, 0.1), (2, 0.5, 0.1), (3, 0.804, 0.1), (4, 1.0, 0.02)] {
        assert!((lit[i] - want).abs() < off, "{} m past the awning's edge {} of the light is there, not {want}: {lit:?}", places[i][0], lit[i]);
    }
    // A cup 9 cm wide that stands 10 cm high: dark beside its foot, lit 30 cm away.
    let cup = move |_: usize, x: f32, z: f32| if x.abs() < 0.045 && z.abs() < 0.045 { at(0.1) } else { ground };
    let got = seen(&[view], 0, &half, &cup, &[[0.0, 0.0, 0.0], [0.3, 0.0, 0.0]], 32).expect("the card was there a moment ago");
    assert!(got[0][0] < 0.35 && got[1][0] > 0.98, "under the cup {} is lit, and 30 cm off {}", got[0][0], got[1][0]);
}

/// UNDER A ROOF WITHOUT WALLS IT IS SHADE, NOT NIGHT (2027-01-01): nothing of the ring's far side is seen there, and what the ground in the
/// light throws against the underside comes down again. A market's roof 10 m wide and 3 m up hides six sevenths of the overhead from the middle
/// under it, and its underside sees a seventh of the ground in the light; a parasol hides a third and sees most of it. Under a roof over
/// everything there is none, and under the open roof nothing is added.
/// Seen red on 2027-01-02: without the light from the ground beside the roof.
#[test]
fn under_a_roof_the_ground_beside_it_gives_light() {
    let half = [40.0f32];
    let (top, deep) = (39.9f32, 49.9f32);
    let view = AtlasView {
        view_proj: view_from_above(Vec3::ZERO, Vec3::Y, half[0], RES, 40.0, 10.0),
        tile: (0, 0, RES),
        origin: Vec3::Y,
        ortho: true,
        texel_m: half[0] * 2.0 / RES as f32,
        range: f32::INFINITY,
        partial: false,
        beyond: None,
        deep_m: deep,
        light: 0.13,
    };
    let table = pack_table(&[], &[], &[view], Some(0), FromAbove { over: Some(0), ..Default::default() }, RES * 2, 1.0, 4);
    let text = [
        include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/00-bindings-vertex.wgsl")),
        include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/80-fragment-shared.wgsl")),
        include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/82-from-above.wgsl")),
    ]
    .concat()
    .replace('\r', "");
    let part = |start: &str| {
        let i = text.find(start).unwrap_or_else(|| panic!("the shader has {start}"));
        text[i..i + text[i..].find("\n}\n").expect("it ends") + 3].to_owned()
    };
    let constants: String = text.lines().filter(|l| l.starts_with("const SHADOW_") || l.starts_with("const RING_")).map(|l| format!("{l}\n")).collect();
    let parts: String = ["fn shadow_layer", "fn behind_what", "fn ring_up", "fn ring_ground_square", "fn ring_ground(", "fn from_what_hangs_over", "fn ring_wide_view", "fn ring_ground_first", "fn ring_visibility"].map(|f| part(f)).concat();
    // The axis of the ring is 2,286 m over the ground, along x; the ground sends up 1. With `turns` the spots are others from frame to frame.
    let source = |turns: u32| {
        format!(
            "struct Cam {{ view_pos: vec4<f32>, sun_direction: vec4<f32>, ring_light: array<vec4<f32>, 2>, ring_key: array<vec4<f32>, 2>, ring_shade: array<vec4<f32>, 4> }};\n\
             const camera: Cam = Cam(vec4<f32>(0.0), vec4<f32>(0.0, 1.0, 0.0, 0.0), array<vec4<f32>, 2>(vec4<f32>(0.0, 2286.0, 0.0, 1.0), vec4<f32>(1.0, 0.0, 0.0, 1.0)),\n\
                 array<vec4<f32>, 2>(vec4<f32>(0.0), vec4<f32>(2286.0, -5000.0, 5000.0, 2290.0)),\n\
                 array<vec4<f32>, 4>(vec4<f32>(0.2, 0.2, 0.2, 2286.0), vec4<f32>(1.0, 1.0, 1.0, 0.0), vec4<f32>(-5000.0, 5000.0, 1.0, 300.0), vec4<f32>(0.0)));\n\
             @group(0) @binding(0) var shadow_atlas: texture_depth_2d_array;\n@group(0) @binding(1) var shadow_atlas_samp: sampler_comparison;\n\
             @group(0) @binding(2) var<storage, read> shadow_table: array<vec4<f32>>;\n@group(0) @binding(3) var<storage, read> asked: array<vec4<f32>>;\n\
             @group(0) @binding(4) var<storage, read_write> answers: array<vec4<f32>>;\nconst HAS_SHADOW_ATLAS: bool = true;\n\
             var<private> g_deck_open: vec2<f32>;\nvar<private> g_under: vec3<f32>;\nvar<private> g_hash: f32;\n\
             fn taa_hashed() -> bool {{ return {}; }}\nfn taa_hash_threshold(xy: vec2<f32>) -> f32 {{ return g_hash; }}\n{constants}{parts}\
             @compute @workgroup_size(16) fn cs(@builtin(global_invocation_id) id: vec3<u32>) {{\n    if (id.x >= arrayLength(&asked)) {{ return; }}\n\
                 let up = vec3<f32>(0.0, 1.0, 0.0);\n    var sum = vec2<f32>(0.0);\n    for (var k = 0u; k < {turns}u; k = k + 1u) {{\n\
                     g_hash = fract(f32(id.x) * 0.7548777 + f32(k) * 0.618034);\n        let over = ring_visibility(asked[id.x].xyz, up, vec2<f32>(0.0), 1u).x;\n\
                     sum = sum + vec2<f32>(over, from_what_hangs_over(asked[id.x].xyz, up).x);\n    }}\n    answers[id.x] = vec4<f32>(sum / {turns}.0, 0.0, 0.0);\n}}\n",
            turns > 1
        )
    };
    let from_top = move |h: f32| (top - h) / deep;
    // A market's roof along z, a parasol at z = 20 of its own stretch, and a roof over everything.
    let market = move |_: usize, x: f32, _: f32| from_top(if x.abs() < 5.0 { 3.0 } else { 0.0 });
    let parasol = move |_: usize, x: f32, z: f32| from_top(if x.hypot(z) < 1.5 { 2.2 } else { 0.0 });
    let all = move |_: usize, _: f32, _: f32| from_top(3.0);
    let places = [[0.0, 0.0, 0.0], [20.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let under = |depth: &dyn Fn(usize, f32, f32) -> f32, turns: u32| ask(&[view], &table, &half, depth, &places, source(turns));
    let Some(got) = under(&market, 32) else {
        println!("no graphics card here: skipped");
        return;
    };
    let given = RING_UNDER_LIGHT;
    println!("market {got:?}");
    assert!((got[0][0] - 0.143).abs() < 0.05 && (got[0][1] / given - 0.857 * 0.143).abs() < 0.04, "in the middle of the market {:?}, of {given}", got[0]);
    assert!(got[1][0] > 0.98 && got[1][1] < 0.01 * given, "under the open roof {:?}", got[1]);
    let got = under(&parasol, 32).expect("the card was there a moment ago");
    println!("parasol {got:?}");
    assert!((got[0][0] - 0.68).abs() < 0.08 && got[0][1] > 0.18 * given && got[0][1] < 0.35 * given, "under a parasol {:?}, of {given}", got[0]);
    let got = under(&all, 32).expect("the card was there a moment ago");
    assert!(got[0][0] < 0.01 && got[0][1] < 0.01 * given, "under a roof over everything {:?}", got[0]);
    // Where no frame is laid over the last the spots are always the same, and some of them still find the ground outside.
    let got = under(&market, 1).expect("the card was there a moment ago");
    assert!(got[0][0] > 0.05 && got[0][1] > 0.05 * given && got[0][1] < 0.25 * given, "in the middle of the market, the same spots every frame: {:?}, of {given}", got[0]);
    assert!(got[2][1] > 0.03 * given, "a metre beside that, the same spots every frame: {:?}, of {given}", got[2]);
}

/// LOCKSTEP with `RING_UNDER` in 80-fragment-shared.wgsl, held by the test above.
const RING_UNDER_LIGHT: f32 = 0.5;

/// A FACE CLOSE BY (head_shade.rs): the brim of a hat over it is in its own small view and in the near view, and an awning in the near view
/// alone. Under either it is dark; on the edge of the brim's shade it is half lit, not a quarter: only one of the two views says so. Beside
/// the small view the near view says all.
#[test]
fn a_face_has_its_brim_from_its_own_view_and_the_awning_from_the_near_one() {
    let (head, near) = (0.4f32, 1.0f32);
    let eyes = 1.6f32;
    let slope = 0.13;
    let view = |at: Vec3, half: f32, above: f32, below: f32, tile: (u32, u32, u32)| AtlasView {
        view_proj: view_from_above(at, Vec3::Y, half, RES, above, below),
        tile,
        origin: Vec3::Y,
        ortho: true,
        texel_m: half * 2.0 / RES as f32,
        range: f32::INFINITY,
        partial: false,
        beyond: None,
        deep_m: above + below - 0.1,
        light: slope,
    };
    let views = [view(Vec3::Y * eyes, head, 0.5, 0.5, (0, 0, RES)), view(Vec3::ZERO, near, 40.0, 10.0, (RES, 0, RES))];
    let half = [head, near];
    // A brim 15 cm over the face from x = 2 cm to 14 cm and one beside the small view, and an awning 5 m up past -20 cm.
    let brim = |x: f32| (x > 0.02 && x < 0.14) || (x > 0.6 && x < 0.8);
    let depth = move |k: usize, x: f32, _: f32| {
        let from_top = |h: f32| if k == 0 { (eyes + 0.4 - h) / 0.9 } else { (39.9 - h) / 49.9 };
        if k == 1 && x < -0.2 {
            from_top(5.0)
        } else if brim(x) {
            from_top(eyes + 0.15)
        } else {
            1.0
        }
    };
    let places = [(-0.05f32, 1.0f32, 0.02f32), (0.02, 0.5, 0.12), (0.08, 0.0, 0.02), (-0.3, 0.0, 0.1), (0.7, 0.0, 0.05), (0.5, 1.0, 0.05)];
    let Some(got) = seen(&views, 1, &half, &depth, &places.map(|(x, ..)| [x, eyes, 0.05]), 32) else {
        println!("no graphics card here: skipped");
        return;
    };
    for ((x, want, off), g) in places.iter().zip(&got) {
        assert!((g[0] - want).abs() < *off, "{x} m from the nose {} is lit, not {want}", g[0]);
    }
}

/// THE CHAIN ON A CARD: three views of the Sun, straight overhead, each with one sheet over its own stretch of ground. A
/// place under a sheet is dark in whichever view it falls to, a place between them is lit, and past them all it is lit.
/// The near view's glass still tints, and nothing further out does.
#[test]
fn a_place_asks_the_view_it_falls_to() {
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
    // What each view holds: every sheet.
    let depth = |_: usize, x: f32, _: f32| if sheets.iter().any(|&(a, b)| x.abs() > a && x.abs() < b) { 0.5f32 } else { 1.0 };
    // Under each sheet and beside it, on the ground and out of every sheet's edge.
    let places = [(1.0f32, 1.0f32), (6.0, 0.0), (10.0, 1.0), (25.0, 1.0), (35.0, 0.0), (50.0, 1.0), (90.0, 1.0), (140.0, 0.0), (190.0, 1.0), (400.0, 1.0)];
    let asked = places.map(|(x, _)| [x, 0.0, 0.3]);
    let Some(got) = seen(&views, 0, &half, &depth, &asked, 0) else {
        println!("no graphics card here: skipped");
        return;
    };
    for (&(x, want), g) in places.iter().zip(&got) {
        assert!((g[0] - want).abs() < 0.02, "{x} m away: {} lit, not {want}", g[0]);
        // Past the near view no glass is known.
        if x > 16.0 {
            assert!(g[2] > 0.999, "{x} m away is tinted {:?}", &g[1..]);
        }
    }
    assert!(got[0][2] < 0.6, "the near view's glass tints: {:?}", got[0]);
}
