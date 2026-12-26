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
    assert_eq!(l.levels.iter().map(|v| (v.id.as_str(), v.parts())).collect::<Vec<_>>(), [("simplified", 0), ("full", 15)]);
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

/// WOOD IS AS LIGHT FROM AFAR AS CLOSE BY. The bark of a garden's tree (81-leaves.wgsl `bark_high`, the same sums here on a hundred
/// thousand places of a trunk) is on the whole as high as the shader's own mean says, which is what a trunk has where a pixel is wider than its
/// furrows; so close by it sends back what it does from afar. And its furrows are a trunk's: across it one meets one every
/// one to three centimetres, along it far fewer.
#[test]
fn bark_is_as_light_close_by_as_from_afar() {
    use crate::renderer::lattice_noise::value_noise;
    let step = |to: f32, v: f32| {
        let t = (v / to).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let field = |x: f32, y: f32| value_noise(x, y) * 0.5 + value_noise(x * 2.3 + 9.0, y * 2.1 + 4.0) * 0.31 + value_noise(x * 5.1 + 2.0, y * 4.3 + 8.0) * 0.19;
    let parts = |u: f32, y: f32| {
        let off = (value_noise(u * 16.0 + 3.0, y * 6.0) - 0.5) * 1.6;
        (step(0.24, (field(u * 70.0 + off, y * 11.0) * 2.0 - 1.0).abs()), step(0.31, (field(u * 147.0 + 40.0, y * 28.6 + off) * 2.0 - 1.0).abs()))
    };
    // The same sums are the shader's.
    for line in [
        "value_noise(p) * 0.5 + value_noise(p * vec2<f32>(2.3, 2.1) + vec2<f32>(9.0, 4.0)) * 0.31",
        "value_noise(p * vec2<f32>(5.1, 4.3) + vec2<f32>(2.0, 8.0)) * 0.19",
        "(value_noise(vec2<f32>(at.x * 16.0 + 3.0, at.y * 6.0)) - 0.5) * 1.6",
        "smoothstep(0.0, 0.24, abs(bark_field(vec2<f32>(at.x * 70.0 + off, at.y * 11.0)) * 2.0 - 1.0))",
        "smoothstep(0.0, 0.31, abs(bark_field(vec2<f32>(at.x * 147.0 + 40.0, at.y * 28.6 + off)) * 2.0 - 1.0))",
        "mix(BARK_WIDE, wide, keeps.x) * (0.55 + 0.45 * mix(BARK_FINE, fine, keeps.y))",
    ] {
        assert!(LEAVES_WGSL.contains(line), "81-leaves.wgsl has another bark than this test: {line}");
    }
    let says = |name: &str| -> f32 {
        let from = LEAVES_WGSL.split_once(&format!("const {name}: f32 = ")).expect(name).1;
        from.split_once(';').expect("its end").0.parse().expect("a number")
    };
    let many = 320;
    let all: Vec<(f32, f32)> = (0..many * many).map(|k| parts((k % many) as f32 * 0.00811, (k / many) as f32 * 0.02997)).collect();
    let mean = |of: &dyn Fn(&(f32, f32)) -> f32| all.iter().map(of).sum::<f32>() / all.len() as f32;
    for (name, is) in [("BARK_WIDE", mean(&|p| p.0)), ("BARK_FINE", mean(&|p| p.1)), ("BARK_HIGH", mean(&|p| p.0 * (0.55 + 0.45 * p.1)))] {
        assert!((is - says(name)).abs() < 0.012, "{name} is {is} on the whole, the shader says {}", says(name));
    }
    // How often a line of two metres crosses the side of a wide furrow, over two.
    let furrows = |at: &dyn Fn(f32) -> (f32, f32)| {
        let high: Vec<bool> = (0..4000).map(|k| parts(at(k as f32 * 0.0005).0, at(k as f32 * 0.0005).1).0 > 0.3).collect();
        high.windows(2).filter(|w| w[0] != w[1]).count() as f32 / 2.0 / 2.0
    };
    let lines = 24;
    let across = (0..lines).map(|k| furrows(&|t| (t, 0.37 * k as f32))).sum::<f32>() / lines as f32;
    let along = (0..lines).map(|k| furrows(&|t| (0.053 * k as f32, t))).sum::<f32>() / lines as f32;
    assert!((33.0..100.0).contains(&across) && along < across * 0.5, "{across} furrows a metre across a trunk, {along} along it");
}

/// Each part has its bit in the shader, a pin asks for the level or the parts it names, and Settings has the say without one.
#[test]
fn a_pin_asks_for_each_part_alone() {
    for (part, bit) in [("THROUGH", 1), ("SHADE", 2), ("SHEEN", 4), ("VEINS", 8)] {
        assert!(LEAVES_WGSL.contains(&format!("const LEAF_{part}: u32 = {bit}u;")), "the shader's {part} is {bit}");
    }
    let mut light = LeafLight { leaves: Leaves::parse(SHIPPED).expect("it reads"), level: "full".into(), pin: None };
    for (pin, parts) in [("auto", 15.0), ("none", 0.0), ("through", 1.0), ("shade", 2.0), ("sheen", 4.0), ("veins", 8.0), ("shade+sheen", 6.0), ("simplified", 0.0), ("full", 15.0)] {
        light.pin = Pin::parse(pin);
        assert_eq!(light.camera_rows()[0][3], parts, "{pin}");
        assert_eq!(light.inside().is_some(), parts as u32 & 2 != 0, "{pin}: the shade inside a plant");
    }
    (light.pin, light.level) = (None, "simplified".into());
    assert_eq!(light.camera_rows()[0][3], 0.0, "Settings says simplified");
}

/// The shader's own functions, asked on a graphics card: for each of `blades`, a place in a patch and the way a face there looks in
/// still air, the way it is lit by, the way it looks in the wind and where the wind puts the place; then what a leaf of
/// each of `leaves`, a colour and how thick it is, sends back and passes on.
fn ask(wind: [f32; 4], t: f32, tall: f32, turn: Mat4, blades: &[(Vec3, Vec3)], leaves: &[(Vec3, f32)]) -> Option<(Vec<[Vec3; 3]>, Vec<[Vec3; 2]>)> {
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
    if (n.y > 1.5) {{
        let shares = leaf_shares(p, n.x);
        told[id.x * 4u] = vec4<f32>(shares.sends, 0.0);
        told[id.x * 4u + 1u] = vec4<f32>(shares.passes, 0.0);
    }}
}}",
        ["fn leaf_green(", "struct LeafShares", "fn leaf_shares("].map(|p| part(LEAVES_WGSL, p)).join("\n"),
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
    let asked: Vec<[f32; 4]> = blades.iter().copied().chain(leaves.iter().map(|(c, thick)| (*c, Vec3::new(*thick, 2.0, 0.0)))).flat_map(|(p, n)| [p.extend(1.0).to_array(), n.extend(0.0).to_array()]).collect();
    let many = blades.len() + leaves.len();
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
    Some((blades, rest.chunks(4).map(|r| [Vec3::from_slice(&r[0]), Vec3::from_slice(&r[1])]).collect()))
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

/// A LEAF'S TEETH ARE CUT WHERE ITS PICTURE SAYS: a dot of the picture on the outline or beyond it goes, one that lies a dot inside stays, and
/// halfway between the two stays as well, so that a tooth is as wide as it was drawn. As the picture keeps it, a byte.
#[test]
fn a_leaf_ends_at_its_teeth() {
    use crate::renderer::leaf_pictures::{MOST_INSIDE, PX};
    let shader = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/81-leaves.wgsl"));
    let (_, rest) = shader.split_once("return look.told && look.inside < ").expect("where a leaf ends");
    let least: f32 = rest.split(';').next().and_then(|n| n.parse().ok()).expect("a number");
    let read = |inside: f32| (inside / MOST_INSIDE * 255.0).round() / 255.0 * MOST_INSIDE;
    let (edge, within) = (read(0.0), read(1.0 / PX as f32));
    assert!(edge < least && within > least && (edge + within) * 0.5 > least, "{edge} on the edge and {within} a dot within it, cut under {least}");
}

/// WHAT A LEAF SENDS BACK AND PASSES ON is what the measured leaf of its colour does, and where it is twice as thick it passes on what a
/// second such leaf lets through of the first one's light: a sixth or less, so its ribs are dark with the light behind them. A
/// petal passes on its share of its own colour; a white one, which could not send back most of the light and pass on most of it
/// too, shares what there is between its sides.
#[test]
fn a_leaf_passes_on_what_the_measured_one_did() {
    let (red, white) = (Vec3::new(0.5, 0.05, 0.05), Vec3::splat(0.8));
    let leaves = [(SENDS_BACK, 1.0), (SENDS_BACK, 2.0), (SENDS_BACK, 0.8), (red, 1.0), (white, 1.0), (white, 0.5)];
    let Some((_, told)) = ask([0.0; 4], 0.0, 1.0, Mat4::IDENTITY, &[], &leaves) else { return };
    let near = |a: Vec3, b: Vec3, by: f32| (a - b).abs().max_element() < by;
    assert!(told[..3].iter().all(|t| near(t[0], SENDS_BACK, 1.0e-4)), "it sends back what its colour says: {told:?}");
    assert!(near(told[0][1], PASSES_ON, 0.003), "{} for {PASSES_ON}", told[0][1]);
    assert!(near(told[1][1], PASSES_ON * PASSES_ON, 0.002), "twice as thick: {}", told[1][1]);
    let thin = told[2][1] / told[0][1];
    assert!(thin.min_element() > 1.4 && thin.max_element() < 2.3, "between the veins it passes on {thin} times as much");
    assert!(near(told[3][0], red, 1.0e-3) && near(told[3][1], red * 0.8, 1.0e-3), "a red petal: {:?}", told[3]);
    assert!(near(told[4][0], white * (0.95 / 1.44), 1.0e-3) && near(told[4][1], white * (0.8 * 0.95 / 1.44), 1.0e-3), "a white petal: {:?}", told[4]);
    assert!((told[5][0] + told[5][1]).max_element() < 0.951, "a thin white petal gives no more light than there is: {:?}", told[5]);
}
