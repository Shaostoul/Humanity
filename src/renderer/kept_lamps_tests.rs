//! The small maps kept for every near lamp: which lamps have one and when it is drawn again, and the maps themselves on
//! a graphics card, drawn with the module's own views and read back with the shader's own function.

use glam::{Quat, Vec3};

use super::*;
use crate::renderer::local_shadows::{self, FACE_DIRS};

const SHADER: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/00-bindings-vertex.wgsl"));

fn level(kept_lights: u32, kept_redraw: u32) -> ShadowLevel {
    ShadowLevel { kept_lights, kept_redraw, ..local_shadows::level(local_shadows::DEFAULT_LEVEL).clone() }
}

/// Lamps along a street, 5 m apart.
fn street(n: usize) -> Vec<RoomLight> {
    (0..n).map(|i| RoomLight::lamp(Vec3::new(i as f32 * 5.0, 3.0, 0.0), [1.0; 3], 800.0, 10.0)).collect()
}

fn at(lights: &[RoomLight], f: &Fresh) -> usize {
    lights.iter().position(|l| l.pos.distance(f.pos) < 0.01).expect("a lamp of the street")
}

/// What stands round the lamps where nothing ever moves.
fn still(asked: &[(Vec3, f32)]) -> Vec<Round> {
    vec![Round::default(); asked.len()]
}

#[test]
fn the_nearest_lamps_have_maps_and_each_is_drawn_again_in_turn() {
    let (lights, level) = (street(12), level(8, 2));
    let mut kept = KeptLamps::default();
    let eye = Vec3::new(1.0, 1.7, 1.0);
    let first: Vec<usize> = kept.choose(&lights, eye, &level, true, still).iter().map(|f| at(&lights, f)).collect();
    assert_eq!(first, [0, 1, 2, 3, 4, 5], "the nearest first, three new ones for each one drawn again");
    assert_eq!(kept.lookups().count(), 6, "a lamp whose map was never drawn has nothing to look up");
    let second: Vec<usize> = kept.choose(&lights, eye, &level, true, still).iter().map(|f| at(&lights, f)).collect();
    assert_eq!(second, [6, 7, 0], "the rest, and the one drawn longest ago");
    let mut last = [0u32; 8];
    for frame in 1..=40u32 {
        for f in kept.choose(&lights, eye, &level, true, still) {
            last[at(&lights, &f)] = frame;
        }
        assert!(frame < 8 || last.iter().all(|&l| frame - l < 8), "frame {frame}: a map older than eight frames: {last:?}");
    }
    let mut have: Vec<usize> = kept.lookups().map(|(i, _)| i).collect();
    have.sort_unstable();
    assert_eq!(have, [0, 1, 2, 3, 4, 5, 6, 7]);
    // Walking to the other end: the near ones there take the places of the far ones here.
    for _ in 0..3 {
        kept.choose(&lights, Vec3::new(55.0, 1.7, 1.0), &level, true, still);
    }
    let mut have: Vec<usize> = kept.lookups().map(|(i, _)| i).collect();
    have.sort_unstable();
    assert_eq!(have, [4, 5, 6, 7, 8, 9, 10, 11]);
}

/// A MAP IS DRAWN AGAIN WHEN SOMETHING ROUND ITS LAMP MOVED, and otherwise only when its turn comes: eight lamps, two maps a
/// frame at the most. A door by the lamp in the middle shuts; then every lamp's surroundings change at once.
#[test]
fn a_map_is_drawn_again_when_something_round_its_lamp_moved() {
    let (lights, level) = (street(8), level(8, 2));
    let mut kept = KeptLamps::default();
    let door = std::cell::Cell::new(0.0f32);
    let look = |asked: &[(Vec3, f32)]| {
        let door = Thing { shape: 7, centre: Vec3::new(21.0, 1.0, 1.0 + door.get()), radius: 1.0, turn: Quat::IDENTITY, scale: Vec3::ONE };
        rounds(&asked.iter().map(|a| (a.0, 3.0)).collect::<Vec<_>>(), [door].into_iter())
    };
    for _ in 0..12 {
        kept.choose(&lights, Vec3::ZERO, &level, true, look);
    }
    let mut run = |frames: usize| -> Vec<Vec<usize>> { (0..frames).map(|_| kept.choose(&lights, Vec3::ZERO, &level, true, look).iter().map(|f| at(&lights, f)).collect()).collect() };
    let quiet = run(16);
    assert!(quiet.iter().all(|f| f.len() == 1), "nothing moves, so one map a frame: {quiet:?}");
    // Its own turn has just been, so what draws it now is the door.
    assert!((0..8).any(|_| run(1) == [[4]]), "its turn comes");
    door.set(0.8);
    let shut = run(2);
    assert!(shut[0].len() == 2 && shut[0][1] == 4 && shut[1].len() == 1, "the lamp by the door, at once and once: {shut:?}");
    assert!(run(8).iter().all(|f| f.len() == 1), "and it is quiet again");
    // The kept maps drawn in turn, as they were.
    kept.in_turn = true;
    assert_eq!(kept.choose(&lights, Vec3::ZERO, &level, true, |_: &[(Vec3, f32)]| Vec::new()).len(), 2);
    kept.in_turn = false;
    // A lamp whose light goes less far has another map; and never more are drawn than may be.
    let shorter: Vec<RoomLight> = lights.iter().map(|l| RoomLight { range: l.range * 0.5, ..*l }).collect();
    let mut seen = std::collections::HashSet::new();
    for _ in 0..4 {
        let now = kept.choose(&shorter, Vec3::ZERO, &level, true, look);
        assert!(now.len() <= 2, "{} drawn", now.len());
        seen.extend(now.iter().map(|f| at(&shorter, f)));
    }
    assert_eq!(seen.len(), 8, "all of them, two a frame");
}

/// WHAT STANDS ROUND A LAMP is the same in any order and with rough numbers, and another when a thing moved, turned about its own
/// middle, got another shape, came or went; and two like doors that slide apart are not the same as before. What is too far
/// or too small to be in the map is not counted.
#[test]
fn a_lamps_surroundings_are_known_again() {
    let lamp = Vec3::new(100.0, 3.0, -40.0);
    let thing = |shape: u64, x: f32, z: f32| Thing { shape, centre: lamp + Vec3::new(x, -1.0, z), radius: 0.8, turn: Quat::IDENTITY, scale: Vec3::ONE };
    let round = |things: Vec<Thing>| rounds(&[(lamp, 9.0)], things.into_iter())[0];
    let room: Vec<Thing> = (0..200).map(|i| thing(1 + i % 9, (i % 14) as f32 * 0.8 - 5.0, (i / 14) as f32 * 0.7 - 5.0)).collect();
    let was = round(room.clone());
    let with = |change: &dyn Fn(&mut Vec<Thing>)| {
        let mut r = room.clone();
        change(&mut r);
        was.same(&round(r))
    };
    assert!(with(&|r| r.reverse()), "in another order");
    assert!(with(&|r| r.iter_mut().enumerate().for_each(|(i, t)| t.centre.x += if i % 2 == 0 { 5.0e-5 } else { -5.0e-5 })), "with rough numbers");
    assert!(with(&|r| r.push(thing(3, 30.0, 0.0))), "with something far off");
    assert!(with(&|r| r.push(Thing { radius: 0.01, ..thing(3, 4.0, 0.0) })), "with something smaller than a texel");
    assert!(!with(&|r| r[60].centre.z += 0.05), "one 5 cm on");
    assert!(!with(&|r| r[60].turn = Quat::from_rotation_y(0.3)), "one turned about its middle");
    assert!(!with(&|r| r[60].shape += 20), "one of another shape");
    assert!(!with(&|r| { r.pop(); }), "one gone");
    assert!(!with(&|r| r.push(thing(3, 1.0, 0.0))), "one more");
    let doors = |open: f32| round(vec![thing(5, -0.5 - open, 2.0), thing(5, 0.5 + open, 2.0)]);
    assert!(doors(0.0).same(&doors(0.0)) && !doors(0.0).same(&doors(0.6)), "two like doors slide apart");
}

#[test]
fn nothing_is_reused_when_reuse_is_off_and_nothing_is_kept_when_it_is_switched_off() {
    let (lights, level) = (street(12), level(8, 2));
    let mut kept = KeptLamps::default();
    for _ in 0..3 {
        assert_eq!(kept.choose(&lights, Vec3::ZERO, &level, false, still).len(), 8, "every map drawn every frame");
    }
    kept.off = true;
    assert!(kept.choose(&lights, Vec3::ZERO, &level, true, still).is_empty() && kept.lookups().next().is_none() && kept.rows(4096).is_empty());
}

#[test]
fn a_home_that_moves_past_keeps_its_maps_and_one_that_turns_does_not() {
    let (lights, level) = (street(6), level(8, 2));
    let mut kept = KeptLamps::default();
    kept.choose(&lights, Vec3::ZERO, &level, true, still);
    let moved = |turn: Quat, by: Vec3| -> Vec<RoomLight> { lights.iter().map(|l| RoomLight { pos: turn * l.pos + by, ..*l }).collect() };
    for step in 1..20 {
        let by = Vec3::new(0.337, -0.021, 1.713) * step as f32;
        kept.home = (Quat::IDENTITY, by);
        let there = moved(Quat::IDENTITY, by);
        assert_eq!(kept.choose(&there, by, &level, true, still).len(), 1, "step {step}: only the one whose turn it is");
        let rows = kept.rows(4096);
        for (lamp, code) in kept.lookups() {
            let slot = (code - KIND_KEPT * KIND_STRIDE - 1) as usize;
            let row = rows[rows.len() - LAMP_ROWS * (slot + 1)];
            assert!(Vec3::new(row[0], row[1], row[2]).distance(there[lamp].pos) < 1.0e-4, "the map is looked up from where the lamp is now");
        }
    }
    let turn = Quat::from_rotation_y(0.02);
    kept.home = (turn, Vec3::ZERO);
    assert_eq!(kept.choose(&moved(turn, Vec3::ZERO), Vec3::ZERO, &level, true, still).len(), 6, "all of them anew");
}

#[test]
fn lamps_in_one_place_share_a_map_and_a_long_strip_has_none() {
    let level = level(8, 2);
    let one = RoomLight::lamp(Vec3::Y, [1.0; 3], 400.0, 4.0);
    let far = RoomLight::lamp(Vec3::Y, [1.0; 3], 4000.0, 12.0);
    let long = RoomLight::line(Vec3::ZERO, Vec3::X * 6.0, [1.0; 3], 0.1, 5.0);
    let short = RoomLight::line(Vec3::new(5.0, 0.0, 4.0), Vec3::new(5.0, 0.0, 5.0), [1.0; 3], 0.1, 5.0);
    let mut kept = KeptLamps::default();
    let fresh = kept.choose(&[one, far, long, short], Vec3::ZERO, &level, true, still);
    assert_eq!(fresh.len(), 2);
    assert!(fresh.iter().any(|f| f.pos == Vec3::new(5.0, 0.0, 4.5)), "a short strip's from its middle");
    let shared = fresh.iter().find(|f| f.pos == Vec3::Y).expect("the two lamps' map");
    assert_eq!(shared.reach, shadow_reach(&far, level.kept_least_lux), "as far as the brighter one's light goes");
    let mut codes: Vec<(usize, u32)> = kept.lookups().collect();
    codes.sort_unstable();
    assert_eq!(codes.iter().map(|c| c.0).collect::<Vec<_>>(), [0, 1, 3]);
    assert_eq!(codes[0].1, codes[1].1);
}

#[test]
fn every_slot_lies_in_the_atlas_and_none_over_another() {
    for atlas in [2048u32, 4096] {
        let n = slots_in(atlas) as usize;
        assert_eq!(n, if atlas == 4096 { 160 } else { 40 });
        let mut seen = std::collections::HashSet::new();
        for slot in 0..n {
            for face in 0..6 {
                let (x, y, s) = Fresh { slot, pos: Vec3::ZERO, reach: 1.0 }.tile(face, atlas);
                assert!(x + s <= atlas && y + s <= atlas && seen.insert((x, y)), "slot {slot} face {face} at {x}, {y}");
            }
        }
    }
}

/// A lamp with a square plate `HALF` metres either way hanging `PLATE` metres off on each of its six sides, drawn into
/// a slot that held something else, and asked by the shader about places before, on and behind each plate.
const PLATE: f32 = 2.0;
const HALF: f32 = 0.9;
const ATLAS: u32 = 1024;

#[test]
fn a_plate_shades_what_is_behind_it_on_all_six_sides() {
    use crate::renderer::test_gpu;
    use wgpu::util::DeviceExt;
    let Some(gpu) = test_gpu::open(test_gpu::Ask::new("kept lamps test")) else {
        println!("no graphics card here: skipped");
        return;
    };
    let (device, queue) = (&gpu.device, &gpu.queue);
    let lamp = Vec3::new(3.0, 1.5, -2.0);
    let fresh = Fresh { slot: 3, pos: lamp, reach: 9.0 };

    // The plates: two triangles each, as world places.
    let sides = |d: Vec3| if d.y.abs() > 0.5 { (Vec3::X, Vec3::Z) } else { (Vec3::Y, d.cross(Vec3::Y)) };
    let mut corners: Vec<[f32; 4]> = Vec::new();
    for d in FACE_DIRS {
        let (u, v) = sides(d);
        for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            corners.push((lamp + d * PLATE + (u * a + v * b) * HALF).extend(1.0).to_array());
        }
    }
    let plates = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(&corners), usage: wgpu::BufferUsages::VERTEX });
    let views: Vec<wgpu::Buffer> = (0..6)
        .map(|f| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(&fresh.view(f).to_cols_array()), usage: wgpu::BufferUsages::UNIFORM }))
        .collect();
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
    let layer = |n: u32| atlas.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2), base_array_layer: n, array_layer_count: Some(1), ..Default::default() });
    let layers = [layer(0), layer(1)];
    let mut kept = KeptLamps::default();
    kept.ready(device);
    let mut encoder = device.create_command_encoder(&Default::default());
    // Both layers hold something right before every lamp: a face not emptied would shade everything.
    for (n, view) in layers.iter().enumerate() {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Store }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        for (face, view) in views.iter().enumerate().filter(|_| n == 1) {
            let (x, y, s) = fresh.tile(face, ATLAS);
            pass.set_viewport(x as f32, y as f32, s as f32, s as f32, 0.0, 1.0);
            pass.set_scissor_rect(x, y, s, s);
            kept.empty_face(&mut pass);
            pass.set_pipeline(&draw);
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &draw.get_bind_group_layout(0), entries: &[wgpu::BindGroupEntry { binding: 0, resource: view.as_entire_binding() }] });
            pass.set_bind_group(0, &group, &[]);
            pass.set_vertex_buffer(0, plates.slice(..));
            pass.draw(0..corners.len() as u32, 0..1);
        }
    }

    // The table as the renderer packs it: the lamp in slot 3, asked for as light 5.
    kept.slots = vec![None; 4];
    kept.slots[3] = Some(Kept { at: lamp, pos: lamp, reach: fresh.reach, drawn: 1, ..Default::default() });
    kept.of_lamp = vec![(5, 3)];
    let lookups: Vec<(usize, u32)> = kept.lookups().collect();
    let table = local_shadows::pack_table(&lookups, &kept.rows(ATLAS), &[], None, Default::default(), ATLAS, 1.75, 16);

    // Each place asked about, the way its surface faces, and whether the lamp's light should get there.
    let mut asked: Vec<([f32; 4], [f32; 4], f32, String)> = Vec::new();
    let mut ask = |p: Vec3, n: Vec3, lit: f32, what: String| asked.push((p.extend(0.0).to_array(), n.extend(if n == Vec3::ZERO { 1.0 } else { n.dot((lamp - p).normalize()).max(0.0) }).to_array(), lit, what));
    for (f, d) in FACE_DIRS.into_iter().enumerate() {
        let (u, v) = sides(d);
        for i in -9..=9 {
            for j in -9..=9 {
                let across = (u * i as f32 + v * j as f32) * 0.1;
                let edge = (i as f32 * 0.1).abs().max((j as f32 * 0.1).abs()) * PLATE;
                if (edge - HALF).abs() < 0.1 {
                    continue; // within the soft edge of the plate's shadow
                }
                let behind = if edge < HALF { 0.0 } else { 1.0 };
                let place = |m: f32| lamp + (d + across) * m;
                ask(place(1.0), Vec3::ZERO, 1.0, format!("side {f}, {i} {j}: before the plate"));
                ask(place(3.0), Vec3::ZERO, behind, format!("side {f}, {i} {j}: behind it"));
                ask(place(3.0), -d, behind, format!("side {f}, {i} {j}: a wall behind it"));
                if edge < HALF {
                    ask(place(PLATE), -d, 1.0, format!("side {f}, {i} {j}: on the plate itself"));
                    ask(place(PLATE + 0.1), -d, 0.0, format!("side {f}, {i} {j}: a wall close behind it"));
                }
            }
        }
    }
    let words: Vec<[f32; 4]> = asked.iter().flat_map(|a| [a.0, a.1]).collect();
    let text = SHADER.replace('\r', "");
    let part = |start: &str| {
        let i = text.find(start).unwrap_or_else(|| panic!("the shader has {start}"));
        text[i..i + text[i..].find("\n}\n").expect("it ends") + 3].to_owned()
    };
    let constants: String = text.lines().filter(|l| l.starts_with("const SHADOW_")).map(|l| format!("{l}\n")).collect();
    // The lookup itself, up to where the kept maps leave it.
    let lookup = part("fn local_light_visibility");
    let lookup = lookup[..lookup.find("kept_light_visibility(v, p, n, ndl);").expect("the kept maps are asked") + 36].to_owned() + "\n    }\n    return -1.0;\n}\n";
    let source = format!(
        "@group(0) @binding(0) var shadow_atlas: texture_depth_2d_array;\n@group(0) @binding(1) var shadow_atlas_samp: sampler_comparison;\n\
         @group(0) @binding(2) var<storage, read> shadow_table: array<vec4<f32>>;\n@group(0) @binding(3) var<storage, read> asked: array<vec4<f32>>;\n\
         @group(0) @binding(4) var<storage, read_write> answers: array<f32>;\nvar<private> g_shadow_tint: vec3<f32>;\n{constants}{}{}{lookup}\
         @compute @workgroup_size(64) fn cs(@builtin(global_invocation_id) id: vec3<u32>) {{\n    if (id.x * 2u >= arrayLength(&asked)) {{ return; }}\n    let n = asked[id.x * 2u + 1u];\n\
             answers[id.x] = local_light_visibility(5u, asked[id.x * 2u].xyz, n.xyz, n.w);\n}}\n",
        part("fn shadow_cube_face"),
        part("fn kept_light_visibility"),
    );
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("kept lamps test"), source: wgpu::ShaderSource::Wgsl(source.into()) });
    let pipe = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: None, layout: None, module: &module, entry_point: Some("cs"), compilation_options: Default::default(), cache: None });
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor { mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, compare: Some(wgpu::CompareFunction::LessEqual), ..Default::default() });
    let storage = |bytes: &[u8]| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytes, usage: wgpu::BufferUsages::STORAGE });
    let (table, places) = (storage(bytemuck::cast_slice(&table)), storage(bytemuck::cast_slice(&words)));
    let size = asked.len() as u64 * 4;
    let answers = device.create_buffer(&wgpu::BufferDescriptor { label: None, size, usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false });
    let back = device.create_buffer(&wgpu::BufferDescriptor { label: None, size, usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
    let whole = atlas.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() });
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipe.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&whole) },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&sampler) },
            wgpu::BindGroupEntry { binding: 2, resource: table.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 3, resource: places.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 4, resource: answers.as_entire_binding() },
        ],
    });
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipe);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups((asked.len() as u32).div_ceil(64), 1, 1);
    }
    encoder.copy_buffer_to_buffer(&answers, 0, &back, 0, size);
    queue.submit([encoder.finish()]);
    back.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("mapped"));
    device.poll(wgpu::PollType::wait_indefinitely()).expect("the card answers");
    let got: Vec<f32> = bytemuck::cast_slice(&back.slice(..).get_mapped_range().expect("mapped")).to_vec();
    let wrong: Vec<String> = asked.iter().zip(&got).filter(|(a, g)| (a.2 - **g).abs() > 0.01).map(|(a, g)| format!("{}: {g}, not {}", a.3, a.2)).collect();
    assert!(asked.len() > 5000, "{} places asked", asked.len());
    assert!(wrong.is_empty(), "{} of {} places, first: {:#?}", wrong.len(), asked.len(), &wrong[..wrong.len().min(6)]);
}
