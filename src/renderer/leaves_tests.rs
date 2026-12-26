//! Leaves and grass in the light: the file against the leaf it was measured on, the showcase pin, and the shader's own functions
//! on a graphics card: what a leaf passes on, and which way a blade of grass looks when the wind has bent it.

use glam::{Mat4, Vec3};

use super::*;

const SHIPPED: &str = humanity_core::embedded_data::LIGHTING_LEAVES_RON;
const LEAVES_WGSL: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/81-leaves.wgsl"));
const VERTEX_WGSL: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/00-bindings-vertex.wgsl"));

/// A fresh poplar leaf at 610, 550 and 450 nm: what its near side sends back and what it passes on (Jacquemoud and Ustin,
/// "Modeling leaf optical properties", Figure 1, read off the curves).
const SENDS_BACK: Vec3 = Vec3::new(0.065, 0.104, 0.056);
const PASSES_ON: Vec3 = Vec3::new(0.073, 0.145, 0.021);

#[test]
fn the_shipped_file_reads_and_a_broken_one_says_why() {
    let l = Leaves::parse(SHIPPED).expect("the shipped file reads");
    assert_eq!(l.levels.iter().map(|v| (v.id.as_str(), v.parts())).collect::<Vec<_>>(), [("simplified", 0), ("full", 7)]);
    assert_eq!(l.level("no such level").id, DEFAULT_LEVEL);
    let green = Vec3::from(l.green_passes);
    assert!((green - PASSES_ON / SENDS_BACK).abs().max_element() < 0.02, "{green} is not the measured leaf's {}", PASSES_ON / SENDS_BACK);
    let with = |a: &str, b: &str| {
        assert!(SHIPPED.contains(a), "the file has no {a}");
        Leaves::parse(&SHIPPED.replacen(a, b, 1)).unwrap_err()
    };
    assert!(with("id: \"full\"", "id: \"finest\"").contains("full"));
    assert!(with("leaf_rough: 0.55", "leaf_rough: 0.0").contains("leaf_rough"));
    assert!(with("green_passes: (1.12, 1.39", "green_passes: (1.12, 13.9").contains("green_passes"));
    assert!(with("cell_m: 0.06", "cell_m: 0.0").contains("cell_m"));
}

/// Each part has its bit in the shader, a pin asks for the level or the parts it names, and Settings has the say without one.
#[test]
fn a_pin_asks_for_each_part_alone() {
    for (part, bit) in [("THROUGH", 1), ("SHADE", 2), ("SHEEN", 4)] {
        assert!(LEAVES_WGSL.contains(&format!("const LEAF_{part}: u32 = {bit}u;")), "the shader's {part} is {bit}");
    }
    let mut light = LeafLight { leaves: Leaves::parse(SHIPPED).expect("it reads"), level: "full".into(), pin: None };
    for (pin, parts) in [("auto", 7.0), ("none", 0.0), ("through", 1.0), ("shade", 2.0), ("sheen", 4.0), ("shade+sheen", 6.0), ("simplified", 0.0), ("full", 7.0)] {
        light.pin = Pin::parse(pin);
        assert_eq!(light.camera_rows()[0][3], parts, "{pin}");
        assert_eq!(light.inside().is_some(), parts as u32 & 2 != 0, "{pin}: the shade inside a plant");
    }
    (light.pin, light.level) = (None, "simplified".into());
    assert_eq!(light.camera_rows()[0][3], 0.0, "Settings says simplified");
}

/// The shader's own functions, asked on a graphics card: for each of `blades`, a place in a patch and the way a face there looks in
/// still air, the way it is lit by, the way it looks in the wind and where the wind puts the place; then what a leaf of
/// each of `colours` passes on.
fn ask(wind: [f32; 4], t: f32, tall: f32, turn: Mat4, blades: &[(Vec3, Vec3)], colours: &[Vec3]) -> Option<(Vec<[Vec3; 3]>, Vec<Vec3>)> {
    use wgpu::util::DeviceExt;
    let gpu = crate::renderer::test_gpu::open(crate::renderer::test_gpu::Ask::new("leaves test"))?;
    let part = |text: &str, start: &str| {
        let text = text.replace('\r', "");
        let at = text.find(start).unwrap_or_else(|| panic!("the shader has {start}"));
        let end = text[at..].find(if start.starts_with("struct") { "};\n" } else { "\n}\n" }).expect("it ends") + at + 3;
        text[at..end].to_owned()
    };
    let of_vertex = ["struct LawnWind", "fn lawn_wind(", "fn lawn_sway(", "struct BladeWays", "fn blade_ways("].map(|p| part(VERTEX_WGSL, p)).join("\n");
    let src = format!(
        "struct Eye {{ light7_cone_inner: vec4<f32>, leaves: array<vec4<f32>, 2>, model: mat4x4<f32>, rot: mat4x4<f32>, t: vec4<f32> }};
@group(0) @binding(0) var<uniform> camera: Eye;
@group(0) @binding(1) var<storage, read> asked: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read_write> told: array<vec4<f32>>;
fn vs_model() -> mat4x4<f32> {{ return camera.model; }}
fn vs_rot() -> mat4x4<f32> {{ return camera.rot; }}
{of_vertex}
{}
@compute @workgroup_size(1)
fn ask(@builtin(global_invocation_id) id: vec3<u32>) {{
    let p = asked[id.x * 2u].xyz;
    let n = asked[id.x * 2u + 1u].xyz;
    let ways = blade_ways(p, n, camera.t.x);
    told[id.x * 4u] = vec4<f32>(ways.lit, 0.0);
    told[id.x * 4u + 1u] = vec4<f32>(ways.own, 0.0);
    told[id.x * 4u + 2u] = camera.model * vec4<f32>(lawn_sway(p, camera.t.x), 1.0);
    told[id.x * 4u + 3u] = vec4<f32>(leaf_passes(p), 0.0);
}}",
        part(LEAVES_WGSL, "fn leaf_passes("),
    );
    // A patch is one high and stretched to its height; its directions go by the inverse.
    let model = turn * Mat4::from_scale(Vec3::new(1.0, tall, 1.0));
    let rot = turn * Mat4::from_scale(Vec3::new(1.0, 1.0 / tall, 1.0));
    let light = LeafLight { leaves: Leaves::parse(SHIPPED).expect("it reads"), level: "full".into(), pin: None };
    let mut camera: Vec<[f32; 4]> = vec![wind];
    camera.extend(light.camera_rows());
    camera.extend(model.to_cols_array_2d());
    camera.extend(rot.to_cols_array_2d());
    camera.push([t, 0.0, 0.0, 0.0]);
    let asked: Vec<[f32; 4]> = blades.iter().copied().chain(colours.iter().map(|c| (*c, Vec3::Y))).flat_map(|(p, n)| [p.extend(1.0).to_array(), n.extend(0.0).to_array()]).collect();
    let many = blades.len() + colours.len();
    let size = (many * 4 * 16) as u64;
    let (device, queue) = (&gpu.device, &gpu.queue);
    let init = |usage, rows: &[[f32; 4]]| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("leaves test"), contents: bytemuck::cast_slice(rows), usage });
    let camera = init(wgpu::BufferUsages::UNIFORM, &camera);
    let asked = init(wgpu::BufferUsages::STORAGE, &asked);
    let buffer = |usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some("leaves test"), size, usage, mapped_at_creation: false });
    let told = buffer(wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC);
    let read = buffer(wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST);
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("leaves test"), source: wgpu::ShaderSource::Wgsl(src.into()) });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("leaves test"),
        layout: None,
        module: &module,
        entry_point: Some("ask"),
        compilation_options: Default::default(),
        cache: None,
    });
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("leaves test"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: camera.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: asked.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 2, resource: told.as_entire_binding() },
        ],
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(many as u32, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&told, 0, &read, 0, size);
    queue.submit([encoder.finish()]);
    read.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("the answers can be read"));
    device.poll(wgpu::PollType::wait_indefinitely()).expect("the card answers");
    let bytes = read.slice(..).get_mapped_range().expect("mapped").to_vec();
    let rows: Vec<[f32; 4]> = bytemuck::cast_slice(&bytes).to_vec();
    let (first, rest) = rows.split_at(blades.len() * 4);
    let blades = first.chunks(4).map(|r| [0, 1, 2].map(|k| Vec3::from_slice(&r[k]))).collect();
    Some((blades, rest.chunks(4).map(|r| Vec3::from_slice(&r[3])).collect()))
}

/// A BLADE SHINES BY THE WAY THE WIND HAS TURNED IT, and is lit as the ground under it is whatever the wind. Blades leaning every way
/// at three heights of a lawn on a slope, in a breeze, in a wind and in a storm: the way the shader says a blade's face
/// looks is square to the blade where the wind has put it, worked out from the shader's own places a millimetre apart. (Where a
/// storm has bent a tip past level it is the other face that is up.)
#[test]
fn a_blade_turns_as_the_wind_bends_it() {
    let tall = 0.08;
    let turn = Mat4::from_rotation_z(0.4) * Mat4::from_rotation_y(0.7);
    let mut blades = Vec::new();
    for k in 0..8 {
        let a = k as f32 * std::f32::consts::FRAC_PI_4 + 0.2;
        let leans = Vec3::new(a.cos(), 0.0, a.sin());
        // The blade runs half as far over as up, metres.
        let (across, along) = (Vec3::Y.cross(-leans), (Vec3::Y + leans * 0.5).normalize());
        let face = turn.transform_vector3(across.cross(along).normalize());
        for up in [0.2, 0.6, 1.0] {
            let at = Vec3::new(0.1 * k as f32, up, 0.3);
            // The same place, and a millimetre along the blade and across it, in the patch's own measures.
            for off in [Vec3::ZERO, along * 1.0e-3, across * 1.0e-3] {
                blades.push((at + off / Vec3::new(1.0, tall, 1.0), face));
            }
        }
    }
    let up = turn.transform_vector3(Vec3::Y);
    for speed in [0.0, 6.0, 12.0] {
        let Some((told, _)) = ask([0.86, 0.0, 0.32, speed], 3.7, tall, turn, &blades, &[]) else { return };
        for (three, (_, face)) in told.chunks(3).zip(blades.chunks(3).map(|b| b[0])) {
            let [[lit, own, at], [_, _, along], [_, _, across]] = [three[0], three[1], three[2]];
            let square = (across - at).cross(along - at).normalize() * (along - at).dot(up).signum();
            assert!(own.dot(square) > 0.999, "in {speed} m/s its face looks {own}, and square to it is {square}");
            let level = (face - up * face.dot(up)).normalize();
            let says = (up + level * 0.45).normalize();
            assert!((lit - says).length() < 1.0e-3, "lit by {lit}, not {says}");
        }
    }
}

/// WHAT A LEAF PASSES ON is the measured leaf's for one of its colour; a white petal passes on as much as is left of the light and no
/// more; and one that is not green the petal's share of its own colour.
#[test]
fn a_leaf_passes_on_what_the_measured_one_did() {
    let red = Vec3::new(0.5, 0.05, 0.05);
    let Some((_, passes)) = ask([0.0; 4], 0.0, 1.0, Mat4::IDENTITY, &[], &[SENDS_BACK, Vec3::splat(0.8), red]) else { return };
    assert!((passes[0] - PASSES_ON).abs().max_element() < 0.003, "{} for {PASSES_ON}", passes[0]);
    assert!((passes[1] - Vec3::splat(0.15)).abs().max_element() < 1.0e-3, "a white petal sends back 0.8 and passes on {}", passes[1]);
    assert!((passes[2] - red * 0.8).abs().max_element() < 1.0e-3, "a red petal passes on {}", passes[2]);
}
