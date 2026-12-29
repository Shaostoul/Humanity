//! Which room a pane of glass stands in: the shader's own walk, run on the graphics card over a home of two
//! rooms and a greenhouse (85-room-gi.wgsl `pane_room`).
//!
//! Seen red 2026-12-23 with `pane_room` giving every pane none, as it was: "a shower's glass in the bathroom".

const WGSL: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/85-room-gi.wgsl"));

use super::super::room_stands::Stands;

/// One room of the table: its box and whether its lid stands open to the ring's deck.
struct Room([f32; 3], [f32; 3], bool);

fn ask(rooms: &[Room], stands: Stands, places: &[[f32; 3]]) -> Option<Vec<f32>> {
    use wgpu::util::DeviceExt;
    let gpu = crate::renderer::test_gpu::open(crate::renderer::test_gpu::Ask::new("pane room test"))?;
    let text = WGSL.replace('\r', "");
    let whole = |head: &str| {
        let at = text.find(head).unwrap_or_else(|| panic!("85-room-gi.wgsl has {head}"));
        let end = text[at..].find("\n}").expect("it ends") + at + 2;
        text[at..end].to_owned() + ";\n"
    };
    let line = |head: &str| text.lines().find(|l| l.starts_with(head)).unwrap_or_else(|| panic!("85-room-gi.wgsl has {head}")).to_owned() + "\n";
    let mut src: String = ["struct GiHeader", "struct GiRoom {", "struct GiRooms"].map(whole).concat();
    src += &["const GI_PICK_OFFSET", "const GI_PICK_MARGIN", "const GI_GRID_REACH", "const GI_ROOM_OPEN", "const PANE_IN_M"].map(line).concat();
    src += "@group(0) @binding(0) var<storage, read> room_gi: GiRooms;
@group(0) @binding(1) var<storage, read> asked: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read_write> told: array<f32>;
";
    src += &["fn gi_at(", "fn gi_box_distance(", "fn gi_pick_room(", "fn pane_room("].map(|f| whole(f).replace("};\n", "}\n")).concat();
    src += "@compute @workgroup_size(1)
fn ask(@builtin(global_invocation_id) id: vec3<u32>) { told[id.x] = pane_room(asked[id.x].xyz); }
";
    let open = text.lines().find_map(|l| l.strip_prefix("const GI_ROOM_OPEN: u32 = ")).and_then(|v| v.trim_end_matches(";").trim_end_matches('u').parse::<u32>().ok()).expect("the flag is a plain number");
    let least = |k: usize| rooms.iter().map(|r| r.0[k]).fold(f32::MAX, f32::min);
    let most = |k: usize| rooms.iter().map(|r| r.1[k]).fold(f32::MIN, f32::max);
    let mut table: Vec<[u32; 4]> = vec![
        [least(0), least(1), least(2), 1.0].map(f32::to_bits),
        // One square of ground for the whole home (`RoomGrid`), which lists every room.
        [most(0), most(1), most(2), 1.0].map(f32::to_bits),
        [rooms.len() as u32, 0, 0, 0],
        [0; 4],
    ];
    table.extend(stands.rows().map(|r| r.map(f32::to_bits)));
    let half = |head: &str| -> usize {
        let l = line(head);
        l.split_once("u32, ").and_then(|(_, n)| n.trim_end().trim_end_matches(">,").parse().ok()).unwrap_or_else(|| panic!("how many {l} has"))
    };
    let mut cells = vec![0u32; half("    cells: array<")];
    cells[0] = (rooms.len() as u32) << 16;
    let mut listed = vec![0u32; half("    listed: array<")];
    for i in 0..rooms.len() {
        listed[i / 2] |= (i as u32) << (16 * (i % 2));
    }
    table.extend(cells.chunks_exact(4).chain(listed.chunks_exact(4)).map(|c| [c[0], c[1], c[2], c[3]]));
    for (i, r) in rooms.iter().enumerate() {
        table.push([r.0[0], r.0[1], r.0[2], 0.0].map(f32::to_bits));
        table.push([r.1[0], r.1[1], r.1[2], 0.0].map(f32::to_bits));
        table.push([0; 4]);
        table.push([0, 0, if r.2 { open } else { 0 }, i as u32]);
        table.extend([[0; 4]; 6]);
    }
    // Each place as the picture has it.
    let asked: Vec<[f32; 4]> = places.iter().map(|&p| (stands.turn * glam::Vec3::from(p) + stands.at).extend(1.0).to_array()).collect();
    let (device, queue) = (&gpu.device, &gpu.queue);
    let init = |contents: &[u8]| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("pane room test"), contents, usage: wgpu::BufferUsages::STORAGE });
    let (table, asked) = (init(bytemuck::cast_slice(&table)), init(bytemuck::cast_slice(&asked)));
    let size = (places.len() * 4) as u64;
    let buffer = |usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some("pane room test"), size, usage, mapped_at_creation: false });
    let told = buffer(wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC);
    let read = buffer(wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST);
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("pane room test"), source: wgpu::ShaderSource::Wgsl(src.into()) });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("pane room test"),
        layout: None,
        module: &module,
        entry_point: Some("ask"),
        compilation_options: Default::default(),
        cache: None,
    });
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("pane room test"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: table.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: asked.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 2, resource: told.as_entire_binding() },
        ],
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(places.len() as u32, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&told, 0, &read, 0, size);
    queue.submit([encoder.finish()]);
    read.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("the answers can be read"));
    device.poll(wgpu::PollType::wait_indefinitely()).expect("the card answers");
    let bytes = read.slice(..).get_mapped_range().expect("mapped").to_vec();
    Some(bytemuck::cast_slice(&bytes).to_vec())
}

#[test]
fn glass_inside_a_room_knows_which_and_a_window_does_not() {
    let rooms = [
        Room([0.0, 0.0, 0.0], [4.0, 2.6, 5.0], false),
        Room([4.2, 0.0, 0.0], [7.0, 2.6, 5.0], false),
        Room([0.0, 0.0, 5.2], [7.0, 4.0, 12.0], true),
    ];
    let cases: [([f32; 3], f32, &str); 7] = [
        ([5.6, 1.0, 1.0], 2.0, "a shower's glass in the bathroom"),
        ([7.03, 1.0, 1.0], 2.0, "its edge, let 3 cm into the wall"),
        ([2.0, 1.0, 2.0], 1.0, "a glass door on a cupboard in the kitchen"),
        ([-0.1, 1.5, 2.0], 0.0, "a window, in the middle of its wall"),
        ([4.1, 1.5, 2.0], 0.0, "a pane between two rooms"),
        ([3.0, 2.0, 8.0], 0.0, "glass in a greenhouse, which sees the ring as the open air does"),
        ([20.0, 1.0, 2.0], 0.0, "a street lamp's glass"),
    ];
    // Aboard, and in the same home standing turned on a planet.
    for stands in [Stands::ABOARD, super::super::room_stands::tests::a_hall()] {
        let Some(told) = ask(&rooms, stands, &cases.map(|c| c.0)) else {
            println!("no graphics card here: skipped");
            return;
        };
        for ((_, want, what), told) in cases.iter().zip(told) {
            assert_eq!(told, *want, "{what}, the home standing as {stands:?}");
        }
    }
}
