//! Shadows that soften with distance (`shadow_soft` in 00-bindings-vertex.wgsl, `local_shadows::spread`), asked on a
//! graphics card and held to what a round lamp really does.

use super::*;
use crate::renderer::test_gpu;
use wgpu::util::DeviceExt;

const SHADER: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/00-bindings-vertex.wgsl"));
const ATLAS: u32 = 1536;
const RES: u32 = 512;
/// The lamp hangs this high over the floor, metres.
const HIGH: f32 = 2.5;
/// How far the lamp's shadows go, metres.
const REACH: f32 = 9.0;

/// One lamp over a floor: its radius, how the floor leans (metres up for each metre along x), and the height of a
/// sheet that covers everything on the side x < 0 (None: no sheet), with an edge that goes that much further along x for each metre of z.
struct Room(f32, f32, Option<f32>, f32);

/// A place asked about: which room, where, and the way the surface there faces.
type Place = (usize, Vec3, Vec3);

/// What the shader answers for each place: with a filter that turns from frame to frame (the mean of 16 turns, as
/// temporal anti-aliasing puts them together), and with one that never turns. None without a graphics card.
fn ask(rooms: &[Room], places: &[Place]) -> Option<Vec<[f32; 2]>> {
    ask_with(rooms, places, SHADER)
}

/// The same of a shader that is not the shipped one.
fn ask_with(rooms: &[Room], places: &[Place], shader: &str) -> Option<Vec<[f32; 2]>> {
    let gpu = test_gpu::open(test_gpu::Ask::new("soft shadows test"))?;
    let (device, queue) = (&gpu.device, &gpu.queue);
    let lamp = Vec3::new(0.0, HIGH, 0.0);
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl("@group(0) @binding(0) var<uniform> view: mat4x4<f32>;\n@vertex fn vs(@location(0) p: vec4<f32>) -> @builtin(position) vec4<f32> { return view * p; }\n".into()),
    });
    let draw = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: None,
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout { array_stride: 16, step_mode: wgpu::VertexStepMode::Vertex, attributes: &wgpu::vertex_attr_array![0 => Float32x4] })],
        },
        primitive: Default::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth32Float,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Less),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: Default::default(),
        fragment: None,
        multiview_mask: None,
        cache: None,
    });
    let atlas = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d { width: ATLAS, height: ATLAS, depth_or_array_layers: 2 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    // Each lamp's face that looks down has a tile; the other five have nothing in them.
    let margin = soft_margin(RES);
    let texel_m = 2.0 * face_tan_half(RES, margin) / RES as f32;
    let (mut views, mut lookups) = (Vec::new(), Vec::new());
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let layer = atlas.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2), array_layer_count: Some(1), ..Default::default() });
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &layer,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        pass.set_pipeline(&draw);
        for (i, &Room(light, lean, sheet, slant)) in rooms.iter().enumerate() {
            lookups.push((i, KIND_CUBE * KIND_STRIDE + views.len() as u32 + 1));
            let (x, y) = (i as u32 % 3 * RES, i as u32 / 3 * RES);
            for face in 0..6 {
                let tile = if face == 3 { (x, y, RES) } else { (0, 0, 0) };
                views.push(AtlasView { view_proj: cube_face_view(lamp, face, REACH, RES, margin), tile, origin: lamp, ortho: false, texel_m, range: REACH, partial: false, beyond: None, deep_m: 0.0, light });
            }
            let mut corners: Vec<[f32; 4]> = Vec::new();
            let mut quad = |x0: f32, x1: f32, up: &dyn Fn(f32) -> f32| {
                for (x, z) in [(x0, -6.0), (x1, -6.0), (x1, 6.0), (x0, -6.0), (x1, 6.0), (x0, 6.0)] {
                    corners.push([x, up(x), z, 1.0]);
                }
            };
            quad(-6.0, 6.0, &|x| x * lean);
            if let Some(h) = sheet {
                for (x, z) in [(-6.0, -6.0), (-6.0 * slant, -6.0), (6.0 * slant, 6.0), (-6.0, -6.0), (6.0 * slant, 6.0), (-6.0, 6.0)] {
                    corners.push([x, h, z, 1.0]);
                }
            }
            let bytes = |b: &[u8], usage| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: b, usage });
            let view = bytes(bytemuck::cast_slice(&views[views.len() - 3].view_proj.to_cols_array()), wgpu::BufferUsages::UNIFORM);
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &draw.get_bind_group_layout(0), entries: &[wgpu::BindGroupEntry { binding: 0, resource: view.as_entire_binding() }] });
            pass.set_viewport(x as f32, y as f32, RES as f32, RES as f32, 0.0, 1.0);
            pass.set_scissor_rect(x, y, RES, RES);
            pass.set_bind_group(0, &group, &[]);
            pass.set_vertex_buffer(0, bytes(bytemuck::cast_slice(&corners), wgpu::BufferUsages::VERTEX).slice(..));
            pass.draw(0..corners.len() as u32, 0..1);
        }
    }
    let table = pack_table(&lookups, &[], &views, None, Default::default(), ATLAS, 1.75, 16);
    let words: Vec<[f32; 4]> = places.iter().flat_map(|&(room, p, n)| [p.extend(room as f32).to_array(), n.extend(n.dot((lamp - p).normalize())).to_array()]).collect();
    let text = [shader, include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/82-from-above.wgsl"))].concat().replace('\r', "");
    let part = |start: &str| {
        let i = text.find(start).unwrap_or_else(|| panic!("the shader has {start}"));
        text[i..i + text[i..].find("\n}\n").expect("it ends") + 3].to_owned()
    };
    let constants: String = text.lines().filter(|l| l.starts_with("const SHADOW_")).map(|l| format!("{l}\n")).collect();
    let source = format!(
        "@group(0) @binding(0) var shadow_atlas: texture_depth_2d_array;\n@group(0) @binding(1) var shadow_atlas_samp: sampler_comparison;\n\
         @group(0) @binding(2) var<storage, read> shadow_table: array<vec4<f32>>;\n@group(0) @binding(3) var<storage, read> asked: array<vec4<f32>>;\n\
         @group(0) @binding(4) var<storage, read_write> answers: array<vec2<f32>>;\nvar<private> g_shadow_tint: vec3<f32>;\nvar<private> g_face_n: vec3<f32>;\n\
         var<private> g_soft_turn: vec2<f32>;\nvar<private> g_shadow_coarse: bool;\n{constants}fn shadow_transmit_at(uv: vec2<f32>, rect: vec4<f32>, metric: f32, bias: f32) -> vec3<f32> {{ return vec3<f32>(1.0); }}\n{}{}{}{}{}\
         @compute @workgroup_size(64) fn cs(@builtin(global_invocation_id) id: vec3<u32>) {{\n    if (id.x * 2u >= arrayLength(&asked)) {{ return; }}\n\
             let p = asked[id.x * 2u];\n    let n = asked[id.x * 2u + 1u];\n    var sum = 0.0;\n    for (var k = 0u; k < 16u; k = k + 1u) {{\n\
                 let a = 6.2831853 * fract(f32(id.x) * 0.7548777 + f32(k) * 0.618034);\n        g_soft_turn = vec2<f32>(cos(a), sin(a));\n\
                 sum = sum + local_light_visibility(u32(p.w), p.xyz, n.xyz, n.w);\n    }}\n    g_soft_turn = vec2<f32>(0.0);\n\
             answers[id.x] = vec2<f32>(sum / 16.0, local_light_visibility(u32(p.w), p.xyz, n.xyz, n.w));\n}}\n",
        part("fn shadow_layer") + &part("fn shadow_atlas_view"),
        part("fn shadow_soft("),
        part("fn shadow_cube_face"),
        part("fn kept_light_visibility"),
        part("fn local_light_visibility"),
    );
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("soft shadows test"), source: wgpu::ShaderSource::Wgsl(source.into()) });
    let pipe = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: None, layout: None, module: &module, entry_point: Some("cs"), compilation_options: Default::default(), cache: None });
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor { mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, compare: Some(wgpu::CompareFunction::LessEqual), ..Default::default() });
    let storage = |bytes: &[u8]| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytes, usage: wgpu::BufferUsages::STORAGE });
    let (table, asked) = (storage(bytemuck::cast_slice(&table)), storage(bytemuck::cast_slice(&words)));
    let size = places.len() as u64 * 8;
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
        pass.dispatch_workgroups((places.len() as u32).div_ceil(64), 1, 1);
    }
    encoder.copy_buffer_to_buffer(&answers, 0, &back, 0, size);
    queue.submit([encoder.finish()]);
    back.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("mapped"));
    device.poll(wgpu::PollType::wait_indefinitely()).expect("the card answers");
    let got = bytemuck::cast_slice(&back.slice(..).get_mapped_range().expect("mapped")).to_vec();
    Some(got)
}

/// How much of a round lamp of radius `light` a place `x` from under the sheet's edge sees past a sheet `h` up.
fn seen(light: f32, h: f32, x: f32) -> f32 {
    seen_from(light, h, x, 0.0)
}

/// The same from a place `y` up.
fn seen_from(light: f32, h: f32, x: f32, y: f32) -> f32 {
    let t = (-x * (HIGH - h) / (h - y) / light).clamp(-1.0, 1.0);
    0.5 - (t * (1.0 - t * t).sqrt() + t.asin()) / std::f32::consts::PI
}

/// A shadow's edge is as wide as the lamp's own edge is seen past the thing: a hand's breadth under a sheet a metre
/// up, a line at the foot of one that all but lies on the floor.
#[test]
fn a_shadow_blurs_as_a_round_lamp_does() {
    // A bulb and a panel, each under a sheet 1 m up and one 3 cm up.
    let rooms = [(0.09, 1.0), (0.2, 1.0), (0.09, 0.03), (0.2, 0.03)].map(|(light, h)| Room(light, 0.0, Some(h), 0.0));
    let mut places: Vec<Place> = Vec::new();
    for room in 0..rooms.len() {
        for i in -60..=60 {
            for z in [-0.7, 0.05, 0.4] {
                places.push((room, Vec3::new(i as f32 * 0.005, 0.0, z), Vec3::Y));
            }
        }
    }
    let Some(got) = ask(&rooms, &places) else {
        println!("no graphics card here: skipped");
        return;
    };
    for (room, &Room(light, _, sheet, _)) in rooms.iter().enumerate() {
        let h = sheet.expect("each has a sheet");
        let of = || places.iter().zip(&got).filter(move |((r, ..), _)| *r == room);
        let off: f32 = of().map(|((_, p, _), g)| (g[0] - seen(light, h, p.x)).abs()).sum::<f32>() / of().count() as f32;
        // The edge, where the light is neither all there nor all gone, as wide as it should be.
        let edge = |f: &dyn Fn(&Place, &[f32; 2]) -> f32| of().filter(|(p, g)| (0.1..0.9).contains(&f(p, g))).count() as f32 * 0.5 / 3.0;
        let (is, should) = (edge(&|_, g| g[0]), edge(&|(_, p, _), _| seen(light, h, p.x)));
        println!("a lamp of {light} m, a sheet {h} m up: edge {is:.1} cm, a round lamp's {should:.1} cm; {off:.4} off on average");
        if h > 0.5 {
            assert!(off < 0.02 && (is / should - 1.0).abs() < 0.25, "the edge is {is} cm, not {should} cm ({off} off)");
        } else {
            assert!(off < 0.02 && is < 3.0, "a sheet on the floor has an edge of {is} cm ({off} off)");
        }
        // Without frames to put together the filter stays narrower, and no place is far out.
        assert!(of().all(|((_, p, _), g)| p.x.abs() < 0.17 || (g[1] - seen(light, h, p.x)).abs() < 0.01));
    }
}

/// A wide filter does not find the surface it is asked about in its own way: a floor that leans, bare, is lit all
/// over; and under a sheet it is as dark as it should be, at the edge of the shadow too.
#[test]
fn a_leaning_floor_does_not_shade_itself() {
    let leans = [0.0, 0.3, 0.8, -0.8, 1.5];
    let mut rooms: Vec<Room> = leans.iter().map(|&l| Room(0.3, l, None, 0.0)).collect();
    rooms.extend([0.3, 0.8].map(|l| Room(0.1, l, Some(1.4), 0.0)));
    let mut places: Vec<Place> = Vec::new();
    for (room, &Room(_, lean, ..)) in rooms.iter().enumerate() {
        for i in -12..=12 {
            for z in -12..=12 {
                let (x, z) = (i as f32 * 0.09, z as f32 * 0.09);
                let (p, n) = (Vec3::new(x, x * lean, z), Vec3::new(-lean, 1.0, 0.0).normalize());
                // Within the face that looks down, and turned toward the lamp.
                let to = Vec3::new(0.0, HIGH, 0.0) - p;
                if x.abs().max(z.abs()) < 0.93 * to.y && n.dot(to.normalize()) > 0.1 {
                    places.push((room, p, n));
                }
            }
        }
    }
    let Some(got) = ask(&rooms, &places) else {
        println!("no graphics card here: skipped");
        return;
    };
    let (mut asked, mut edge) = ([0, 0], Vec::new());
    for ((room, p, _), g) in places.iter().zip(&got) {
        let want = match rooms[*room].2 {
            None => 1.0,
            Some(_) if p.x < -0.6 => 0.0,
            Some(_) if p.x > 0.6 => 1.0,
            Some(h) => {
                edge.push((g[0] - seen_from(0.1, h, p.x, p.y)).abs());
                continue;
            }
        };
        asked[want as usize] += 1;
        assert!(g.iter().all(|g| (g - want).abs() < 0.01), "floor {room} at {p}: {g:?}, not {want}");
    }
    assert!(asked[0] > 50 && asked[1] > 2000, "{asked:?} places asked");
    let off = edge.iter().sum::<f32>() / edge.len() as f32;
    println!("at the edge on a floor that leans: {off:.4} off on average, over {} places", edge.len());
    assert!(edge.len() > 200 && off < 0.012, "{off} off");
}

/// NO TEETH ON A WALL NEARLY ALONG THE LIGHT: there a dot of the map is drawn out long, and a slanted edge showed the map's steps (the
/// chin's shadow on a white coat, 2027-01-01). How far the edge wanders from its straight line is asked of the shader as it is, and of
/// one whose least blur is a dot everywhere, as it was.
#[test]
fn a_slanted_edge_has_no_teeth_on_a_wall_along_the_light() {
    // The wall goes up 6 m for each metre along x, so the lamp's light meets it at about 10 degrees.
    let rooms = [Room(0.02, 6.0, Some(1.0), 0.5)];
    let (rows, across, step) = (60, 101, 0.001);
    let mut places: Vec<Place> = Vec::new();
    for row in 0..rows {
        let y = 0.5 + row as f32 * 0.007;
        // The shadow's edge on the wall, for a lamp of no size, is where z is a third of the height.
        places.extend((0..across).map(|k| (0, Vec3::new(y / 6.0, y, y / 3.0 + (k as f32 - 50.0) * step), Vec3::new(-6.0, 1.0, 0.0).normalize())));
    }
    let wanders = |shader: &str| {
        let got = ask_with(&rooms, &places, shader)?;
        // As much of the row as is lit says where its edge is, metres from where it should be.
        let edges: Vec<f32> = got.chunks(across).map(|row| row.iter().map(|g| g[0]).sum::<f32>() * step - across as f32 * 0.5 * step).collect();
        let mean = edges.iter().sum::<f32>() / edges.len() as f32;
        Some((mean, (edges.iter().map(|e| (e - mean).powi(2)).sum::<f32>() / edges.len() as f32).sqrt()))
    };
    let was = SHADER.replace("const SHADOW_STEEP_DOTS: f32 = 2.5;", "const SHADOW_STEEP_DOTS: f32 = 1.0;");
    assert!(was != SHADER, "the shader has its number of dots");
    let Some((now, was)) = wanders(SHADER).zip(wanders(&was)) else {
        println!("no graphics card here: skipped");
        return;
    };
    println!("the edge lies {:.2} mm off and wanders {:.2} mm; with the least blur of a dot {:.2} and {:.2} mm", now.0 * 1e3, now.1 * 1e3, was.0 * 1e3, was.1 * 1e3);
    assert!(now.1 < was.1 * 0.6, "the edge wanders {} m, and {} m with the least blur of a dot", now.1, was.1);
    // (Neither lies where a perfect shadow would: what keeps a wall from shading itself asks 1.75 dots before it, which draws the shadow
    // about 3 cm larger here. Measured on 2027-01-01: 29 mm with the least blur of a dot, 23 mm now; the edge wandered 1.65 mm, now 0.24.)
    assert!(now.0.abs() < was.0.abs() + 0.001, "the shadow went from {} to {} m, further from its place", was.0, now.0);
}

/// The shader's own numbers are this file's, and every lamp has a size.
#[test]
fn the_shader_agrees_and_every_lamp_has_a_size() {
    for (name, value) in [("SHADOW_SOFT_MOST", SOFT_MOST), ("SHADOW_SOFT_SHARE", SOFT_SHARE)] {
        assert!(SHADER.contains(&format!("const {name}: f32 = {value:.1};")), "{name} is {value}");
    }
    assert!(parse_levels(Some(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/gui/shadow_levels.json")))).iter().any(|l| l.soft && l.id == DEFAULT_LEVEL));
    let white = [1.0; 3];
    let bulb = RoomLight::point(Vec3::ZERO, white, 1.0, 5.0);
    let radius = |l: RoomLight| (l.radius_m() * 1000.0).round() / 1000.0;
    assert_eq!(radius(bulb), 0.09);
    assert_eq!(radius(bulb.panel(0.6)), 0.338);
    assert_eq!(radius(RoomLight::spot(Vec3::ZERO, white, 1.0, 5.0, Vec3::NEG_Y, 10.0, 30.0)), 0.025);
    assert_eq!(radius(RoomLight::line(Vec3::ZERO, Vec3::X, white, 1.0, 5.0)), 0.2);
    let screen = radius(RoomLight::sheet(Vec3::ZERO, white, 1.0, 8.0, Vec3::Z, (0.4, 0.225)));
    assert!((screen - 0.338).abs() < 0.003, "{screen}");
}
