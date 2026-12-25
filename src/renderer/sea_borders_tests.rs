//! The vertex step reads what a draw of the sea tells it as `Borders::code` writes it: the shader's own function,
//! run on the graphics card. Seen red 2026-12-23 with a corner's levels read as an edge's: "corner 1 of
//! Borders { edges: [1, 2, 4], corners: [3, 9, 0] }", 2.5 for 320.

use humanity_terrain::sea_borders::Borders;
use wgpu::util::DeviceExt;

#[test]
fn a_border_point_asks_for_the_coarsest_patchs_waves() {
    let Some(gpu) = crate::renderer::test_gpu::open(crate::renderer::test_gpu::Ask::new("sea border test")) else {
        println!("no graphics card: skipped");
        return;
    };
    let text = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/00-bindings-vertex.wgsl")).replace('\r', "");
    let at = text.find("fn sea_cell_m(").expect("00-bindings-vertex.wgsl has sea_cell_m");
    let real = &text[at..at + text[at..].find("\n}\n").expect("it ends") + 3];
    let patches = [Borders::default(), Borders { edges: [1, 2, 4], corners: [3, 9, 0] }, Borders { edges: [4; 3], corners: [15; 3] }];
    // Each question: the draw's number, the point's mark, its patch's own spacing.
    let asked: Vec<[f32; 4]> = patches.iter().flat_map(|b| (0..7).map(|mark| [b.code(), mark as f32, 0.625, 0.0])).collect();
    let src = format!(
        "@group(0) @binding(0) var<storage, read> asked: array<vec4<f32>>;
@group(0) @binding(1) var<storage, read_write> told: array<f32>;
var<private> g_told: f32;
fn obj_told() -> f32 {{ return g_told; }}
{real}
@compute @workgroup_size(1)
fn ask(@builtin(global_invocation_id) id: vec3<u32>) {{
    let q = asked[id.x];
    g_told = q.x;
    told[id.x] = sea_cell_m(q.z, q.y);
}}
"
    );
    let (device, queue) = (&gpu.device, &gpu.queue);
    let size = (asked.len() * 4) as u64;
    let questions = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("sea border test"), contents: bytemuck::cast_slice(&asked), usage: wgpu::BufferUsages::STORAGE });
    let buffer = |usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some("sea border test"), size, usage, mapped_at_creation: false });
    let told = buffer(wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC);
    let read = buffer(wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST);
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("sea border test"), source: wgpu::ShaderSource::Wgsl(src.into()) });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("sea border test"),
        layout: None,
        module: &module,
        entry_point: Some("ask"),
        compilation_options: Default::default(),
        cache: None,
    });
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("sea border test"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: questions.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: told.as_entire_binding() },
        ],
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(asked.len() as u32, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&told, 0, &read, 0, size);
    queue.submit([encoder.finish()]);
    read.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("the answers can be read"));
    device.poll(wgpu::PollType::wait_indefinitely()).expect("the card answers");
    let bytes = read.slice(..).get_mapped_range().expect("mapped").to_vec();
    let told: &[f32] = bytemuck::cast_slice(&bytes);
    for (b, told) in patches.iter().zip(told.chunks(7)) {
        // Exactly, or two patches would put one point at two heights.
        let cell = |levels: u8| 0.625 * f32::from(1u16 << levels);
        assert_eq!(told[0], 0.625, "inside {b:?}");
        for k in 0..3 {
            assert_eq!(told[1 + k], cell(b.edges[k]), "edge {k} of {b:?}");
            assert_eq!(told[4 + k], cell(b.corners[k]), "corner {k} of {b:?}");
        }
    }
}
