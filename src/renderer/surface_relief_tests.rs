//! Raised surfaces: the file, what goes to the shader, and the shader itself on a graphics card, followed into
//! joints and steps whose answers are worked out by hand (docs/design/surface-relief.md, "Checks").
//!
//! Seen red (2026-12-23), one fault at a time: the line of sight sent the wrong way ("40 mm down at 45 degrees is
//! 40 mm further off: 0.0396875, not -0.04"), the walls' lean turned round ("the far wall faces the eye: its normal
//! leans -0.9994449 its way"), the light's way out turned round ("5 mm from the wall the bottom is in its shade: 1 of
//! the light"), a plate that looks for shade only where the eye's line meets a seam ("behind the seam the sheet is in
//! its shade: 1"), and a picture's ways twice as long ("a metre along is half the picture: 1, not 0.5").

use super::*;

const LIVED: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/91-lived-in.wgsl"));
/// The mean colour and gloss of 32 by 32 spots on a grey board, over 2 m along it and 6 cm down it, `below` metres under its upper edge (a wall) or
/// from its edge (a top), its lower edge an inner one where `inner` says how far off it is.
const AGED: &str = "
fn aged(top: bool, below: f32, inner: f32, over: f32, sky: f32, most: vec4<f32>, rest: vec2<f32>) -> vec4<f32> {
    var sum = vec4<f32>(0.0);
    let up = vec3<f32>(0.0, 1.0, 0.0);
    let n = select(vec3<f32>(0.0, 0.0, 1.0), up, top);
    // Down the wall, or in from the top's edge.
    let down = select(vec3<f32>(0.0, -1.0, 0.0), vec3<f32>(0.0, 0.0, -1.0), top);
    let step = 0.002;
    // How often is asked of the camera (1): the Windows compiler works a loop through whose length it knows, for minutes.
    let often = i32(1024.0 * camera.view_pos.y);
    for (var i = 0; i < often; i = i + 1) {
        // Two metres along it, since moss and lichen come in patches.
        let x = f32(i % 32) * 0.0613;
        let y = f32(i / 32) * step;
        let own = vec3<f32>(x + 0.37, 0.0, 0.0) + down * (y + below);
        let told = vec4<f32>(2.0 * (below + y + 0.0005), -2.0 * (inner + y), 1.0e3, 1.0e3);
        let at = Near(told, vec4<f32>(0.0), vec4<f32>(2.0 * step, -2.0 * step, 0.0, 0.0), own, vec3<f32>(step, 0.0, 0.0), down * step, vec3<f32>(step, 0.0, 0.0), down * step, false);
        let look = lived_in(at, n, up, max(over - y, 0.0), sky, most, vec3<f32>(rest, 0.0), vec3<f32>(0.0, 0.0, 1.0), NearLook(n, vec3<f32>(0.5), 0.5, 0.0, vec2<f32>(NOT_TOLD)));
        sum = sum + vec4<f32>(look.albedo, look.roughness);
    }
    return sum / 1024.0;
}";
const SHADER: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/89-surface-relief.wgsl"));

#[test]
fn the_shipped_file_reads_and_names_every_ground_and_kind() {
    let r = Relief::parse(humanity_core::embedded_data::MATERIALS_SURFACE_RELIEF_RON).expect("the shipped file reads");
    assert_eq!(r.levels.iter().map(|l| l.id.as_str()).collect::<Vec<_>>(), ["off", "simplified", "full"]);
    let grounds: Vec<String> = crate::renderer::ground_textures::material_table().materials.into_iter().map(|m| m.id).collect();
    assert!(grounds.len() <= GROUND_ROOM, "the camera's block has room for {GROUND_ROOM} ground materials, and there are {}", grounds.len());
    for id in &grounds {
        assert!(r.ground_mm.contains_key(id), "ground_mm has nothing for {id}");
    }
    for (id, _) in KINDS {
        assert!(r.kinds.contains_key(id), "kinds has nothing for {id}");
    }
    let full = r.rows(r.level("full"), &grounds);
    assert_eq!(full[0], [32.0, 8.0, 15.0, 8.0]);
    let dirt = grounds.iter().position(|g| g == "dirt").expect("there is dirt");
    assert!((full[1 + dirt / 4][dirt % 4] - 0.022).abs() < 1e-6, "dirt goes 22 mm down: {full:?}");
    assert_eq!(full[2][2..], [1.0, 8.0], "soft edges, what time leaves not yet, and eight sizes");
    let pinned = |lived, no_edges| {
        let mut now = SurfaceRelief { lived, no_edges, ..Default::default() };
        now.level = "full".to_string();
        now.camera_rows()[2][2]
    };
    assert_eq!([pinned(None, false), pinned(Some(true), false), pinned(Some(false), false), pinned(Some(true), true)], [1.0, 2.0, 1.0, 0.0], "a look at it");
    for id in ["off", "simplified"] {
        assert_eq!(r.rows(r.level(id), &grounds)[2][2..], [0.0; 2], "{id} has neither");
    }
    assert_eq!(r.rows(r.level("off"), &grounds), [[0.0; 4]; 3], "off sends nothing");
}

#[test]
fn a_file_that_cannot_be_drawn_is_refused_with_the_reason() {
    let shipped = humanity_core::embedded_data::MATERIALS_SURFACE_RELIEF_RON;
    let with = |a: &str, b: &str| {
        assert!(shipped.contains(a), "the shipped file has {a}");
        Relief::parse(&shipped.replacen(a, b, 1)).unwrap_err()
    };
    assert!(with("reach_m: 15.0", "reach_m: 0.0").contains("reach_m"));
    assert!(with("id: \"full\"", "id: \"finest\"").contains("full"));
    assert!(with("most: 32, least: 8", "most: 32, least: 40").contains("least"));
    assert!(with("\"grass\": 18.0", "\"grass\": -1.0").contains("grass"));
    assert!(with("\"leather\":", "\"lether\":").contains("lether"));
    assert!(with("grain_mm: 0.2", "grain_mm: -0.2").contains("leather"));
    assert!(with("sizes: 8", "sizes: 80").contains("full"));
    assert!(with("    edge_mm: 1.5,", "    edge_mm: -1.5,").contains("edge_mm"));
}

/// The shader's own functions with only what they ask of the rest of the surface shader, and `body` run once:
/// it writes `answers`. The ground's one picture is 1 m across, low for its first half and high for the second.
fn ask(body: &str, answers: usize) -> Option<Vec<[f32; 4]>> {
    use crate::renderer::test_gpu;
    use wgpu::util::DeviceExt;
    let gpu = test_gpu::open(test_gpu::Ask::new("surface relief test"))?;
    let (device, queue) = (&gpu.device, &gpu.queue);
    let patterns = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/10-lighting-patterns.wgsl")).replace('\r', "");
    let vertex = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/00-bindings-vertex.wgsl")).replace('\r', "");
    let from = |start: &str, end: &str| {
        let at = patterns.find(start).unwrap_or_else(|| panic!("10-lighting-patterns.wgsl has {start}"));
        patterns[at..at + patterns[at..].find(end).expect("it ends") + end.len()].to_owned()
    };
    let constants: String = patterns.lines().filter(|l| l.starts_with("const LATTICE_HASH_")).map(|l| format!("{l}\n")).collect();
    let source = format!(
        "struct Eye {{ view_pos: vec4<f32>, relief: array<vec4<f32>, 3> }}\n@group(0) @binding(0) var<uniform> camera: Eye;\n\
         @group(0) @binding(1) var<storage, read_write> answers: array<vec4<f32>>;\n\
         @group(0) @binding(2) var ground_tex: texture_2d_array<f32>;\n@group(0) @binding(3) var ground_samp: sampler;\n\
         @group(0) @binding(4) var albedo_texture: texture_2d<f32>;\n@group(0) @binding(5) var albedo_sampler: sampler;\n\
         var<private> GROUND_TILE_M: array<f32, 2> = array<f32, 2>(1.0, 1.0);\nvar<private> GROUND_COLOR_LAYER: array<i32, 2> = array<i32, 2>(0, 0);\n\
         fn taa_hashed() -> bool {{ return false; }}\nfn taa_hash_threshold(p: vec2<f32>) -> f32 {{ return 0.5; }}\n\
         fn body_sun_dir() -> vec3<f32> {{ return vec3<f32>(0.0, 1.0, 0.0); }}\nfn true_sun() -> vec3<f32> {{ return vec3<f32>(0.0, 1.0, 0.0); }}\n\
         fn is_sky_body() -> bool {{ return false; }}\nstruct Stuff {{ relief: array<vec4<f32>, 5> }}\nvar<private> material: Stuff;\n{constants}\n{}\n{}\n{}\n{}\n{SHADER}\n{AGED}\n\
         // An eye 1 m off, `slant` metres sideways for every metre up; the light the same way round.\n\
         fn from_side(slant: f32, light: f32) -> Sight {{\n\
             return Sight(vec3<f32>(0.0, 1.0, 0.0), normalize(vec3<f32>(slant, 1.0, 0.0)), normalize(vec3<f32>(light, 1.0, 0.0)), 1.0, 0.0001, 0.5);\n}}\n\
         fn level_ways() -> Ways {{ return Ways(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(0.0, 0.0, 1.0)); }}\n\
         // Every binding is named, so that the layout made from this module holds them all whatever `body` asks.
         @compute @workgroup_size(1) fn ask() {{\n_ = camera.view_pos;\n_ = ground_tex;\n_ = ground_samp;\n_ = albedo_texture;\n_ = albedo_sampler;\n{body}\n}}\n",
        from("fn lattice_hash(", "\n}\n"),
        from("fn value_noise(", "\n}\n"),
        &LIVED.replace('\r', "")[..].split_once("// How far beside a wall its ground").map(|(on, rest)| on.to_owned() + &rest[rest.find("// Colonies of lichen").expect("the rules")..]).expect("91-lived-in.wgsl's parts"),
        &vertex[vertex.find("struct Corner {").expect("00-bindings-vertex.wgsl has it")..vertex.find("// The jitter (renderer/taa.rs)").expect("and what follows it")],
    );
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("surface relief test"), source: wgpu::ShaderSource::Wgsl(source.into()) });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("surface relief test"),
        layout: None,
        module: &module,
        entry_point: Some("ask"),
        compilation_options: Default::default(),
        cache: None,
    });
    // 64 steps down and 32 out, so the answer is the shape's and not the steps'; a 40 mm deep ground.
    let eye: [[f32; 4]; 4] = [[0.0, 1.0, 0.0, 0.0], [64.0, 64.0, 15.0, 32.0], [0.04, 0.04, 0.0, 0.0], [0.0; 4]];
    let camera = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::bytes_of(&eye), usage: wgpu::BufferUsages::UNIFORM });
    let bytes = (answers * 16) as u64;
    let out = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: bytes, usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false });
    let read = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: bytes, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
    let size = 256u32;
    let texels: Vec<u8> = (0..size * size).flat_map(|i| [128, 128, 128, if i % size < size / 2 { 0 } else { 255 }]).collect();
    let picture = device.create_texture_with_data(
        queue,
        &wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: size, height: size, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        },
        wgpu::util::TextureDataOrder::LayerMajor,
        &texels,
    );
    let ground = picture.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() });
    let bark = picture.create_view(&Default::default());
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        address_mode_u: wgpu::AddressMode::Repeat,
        address_mode_v: wgpu::AddressMode::Repeat,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
    });
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: camera.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: out.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&ground) },
            wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::Sampler(&sampler) },
            wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::TextureView(&bark) },
            wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::Sampler(&sampler) },
        ],
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(1, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&out, 0, &read, 0, bytes);
    queue.submit([encoder.finish()]);
    read.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("the answers map"));
    device.poll(wgpu::PollType::wait_indefinitely()).expect("the card finishes");
    let got = bytemuck::cast_slice(&read.slice(..).get_mapped_range().expect("mapped")).to_vec();
    Some(got)
}

/// A joint 40 mm wide and 10 mm deep, its edges sharp, crossing at u = 0; the next is a metre off.
const JOINT: &str = "let joint = Plates(vec2<f32>(1.0), vec2<f32>(0.04, 0.0), 0.0, 0.0005);\nlet deep = vec4<f32>(0.01, 0.0005, 0.0, 0.0);\nlet up = vec3<f32>(0.0, 1.0, 0.0);\n";

#[test]
fn a_joint_is_seen_where_it_really_is_and_shades_itself() {
    let body = format!(
        "{JOINT}\
         let straight = plates_relief(vec2<f32>(0.0, 0.3), level_ways(), joint, deep, from_side(0.0, 0.0), up);\n\
         answers[0] = vec4<f32>(straight.uv, straight.sky, straight.lit);\n\
         let slant = plates_relief(vec2<f32>(0.01, 0.3), level_ways(), joint, deep, from_side(1.0, 0.0), up);\n\
         answers[1] = vec4<f32>(slant.uv, slant.sky, slant.lit);\n\
         let wall = plates_relief(vec2<f32>(-0.015, 0.3), level_ways(), joint, deep, from_side(1.0, 0.0), up);\n\
         answers[2] = vec4<f32>(wall.uv, wall.normal.x, wall.lit);\n\
         let plate = plates_relief(vec2<f32>(0.4, 0.3), level_ways(), joint, deep, from_side(1.0, 1.0), up);\n\
         answers[3] = vec4<f32>(plate.uv, plate.normal.y, plate.lit);\n\
         let dark = plates_relief(vec2<f32>(0.015, 0.3), level_ways(), joint, deep, from_side(0.0, 1.0), up);\n\
         answers[4] = vec4<f32>(dark.uv, dark.sky, dark.lit);\n\
         let bright = plates_relief(vec2<f32>(-0.01, 0.3), level_ways(), joint, deep, from_side(0.0, 1.0), up);\n\
         answers[5] = vec4<f32>(bright.uv, bright.sky, bright.lit);\n"
    );
    let Some(a) = ask(&body, 6) else { return println!("no graphics card: not checked") };
    let near = |got: f32, want: f32, by: f32, what: &str| assert!((got - want).abs() <= by, "{what}: {got}, not {want}");
    near(a[0][0], 0.0, 1e-4, "straight down into the joint is straight down");
    near(a[0][2], 0.04 / 0.06, 0.02, "the bottom of a slot sees its share of the sky");
    near(a[1][0], 0.0, 0.0004, "at 45 degrees the bottom, 10 mm down, is seen 10 mm further off");
    near(a[2][0], -0.02, 0.0006, "5 mm before the far wall the line meets the wall, not the bottom");
    assert!(a[2][2] > 0.3, "the far wall faces the eye: its normal leans {} its way", a[2][2]);
    assert_eq!((a[3][0], a[3][2], a[3][3]), (0.4, 1.0, 1.0), "far from every joint the plate is flat and in the light");
    // The light stands over +u at 45 degrees, so the wall at +0.02 shades the 10 mm of the bottom beside it.
    assert!(a[4][3] < 0.1, "5 mm from the wall the bottom is in its shade: {} of the light", a[4][3]);
    assert!(a[5][3] > 0.95, "30 mm from it the light gets in: {}", a[5][3]);
}

#[test]
fn a_line_that_stands_out_hides_what_is_behind_it() {
    // A seam 25 mm wide standing 25 mm out of its sheet, seen at 45 degrees from +u.
    let body = "let seam = Plates(vec2<f32>(0.5, 3.0), vec2<f32>(0.025, 0.0), 0.0, 0.0005);\nlet proud = vec4<f32>(-0.025, 0.0005, 0.0, 0.0);\n\
         let up = vec3<f32>(0.0, 1.0, 0.0);\n\
         let top = plates_relief(vec2<f32>(0.0, 0.3), level_ways(), seam, proud, from_side(1.0, 0.0), up);\nanswers[0] = vec4<f32>(top.uv, top.sky, top.lit);\n\
         let open = plates_relief(vec2<f32>(0.2, 0.3), level_ways(), seam, proud, from_side(1.0, 0.0), up);\nanswers[1] = vec4<f32>(open.uv, open.sky, open.lit);\n\
         let side = plates_relief(vec2<f32>(0.022, 0.3), level_ways(), seam, proud, from_side(1.0, 0.0), up);\nanswers[2] = vec4<f32>(side.uv, side.normal.x, side.lit);\n\
         let shaded = plates_relief(vec2<f32>(-0.02, 0.3), level_ways(), seam, proud, from_side(0.0, 1.0), up);\nanswers[3] = vec4<f32>(shaded.uv, shaded.sky, shaded.lit);\n";
    let Some(a) = ask(body, 4) else { return println!("no graphics card: not checked") };
    let near = |got: f32, want: f32, by: f32, what: &str| assert!((got - want).abs() <= by, "{what}: {got}, not {want}");
    near(a[0][0], 0.0, 0.0005, "the seam's top is the surface itself");
    near(a[1][0], 0.175, 1e-4, "the sheet lies 25 mm lower, seen 25 mm further off");
    near(a[2][0], 0.0125, 0.0008, "beside the seam its near side is met before the sheet");
    assert!(a[2][2] > 0.3, "and that side faces the eye: {}", a[2][2]);
    assert!(a[3][3] < 0.1, "behind the seam the sheet is in its shade: {}", a[3][3]);
}

#[test]
fn the_ground_and_bark_are_met_at_their_own_heights() {
    // The picture is low (40 mm down) from u = 0 to 0.5 and high from there to 1.
    let body = "let gx = vec3<f32>(0.0001, 0.0, 0.0);\nlet gz = vec3<f32>(0.0, 0.0, 0.0001);\nlet none = vec3<f32>(0.0);\n\
         let low = ground_relief(vec3<f32>(0.25, 0.0, 0.3), from_side(1.0, 0.0), 1, 0, 1, 0.0, gx, gz);\nanswers[0] = vec4<f32>(low.shift.x, low.low, low.lit, low.shows);\n\
         let high = ground_relief(vec3<f32>(0.75, 0.0, 0.3), from_side(1.0, 0.0), 1, 0, 1, 0.0, gx, gz);\nanswers[1] = vec4<f32>(high.shift.x, high.low, high.lit, high.shows);\n\
         let wall = ground_relief(vec3<f32>(0.01, 0.0, 0.3), from_side(1.0, 0.0), 1, 0, 1, 0.0, gx, gz);\nanswers[2] = vec4<f32>(wall.shift.x, wall.low, wall.lit, wall.shows);\n\
         let shade = ground_relief(vec3<f32>(0.48, 0.0, 0.3), from_side(0.0, 1.0), 1, 0, 1, 0.0, gx, gz);\nanswers[3] = vec4<f32>(shade.shift.x, shade.low, shade.lit, shade.shows);\n\
         let sun = ground_relief(vec3<f32>(0.40, 0.0, 0.3), from_side(0.0, 1.0), 1, 0, 1, 0.0, gx, gz);\nanswers[4] = vec4<f32>(sun.shift.x, sun.low, sun.lit, sun.shows);\n\
         var far = from_side(1.0, 0.0);\nfar.far = 16.0;\nlet gone = ground_relief(vec3<f32>(0.25, 0.0, 0.3), far, 1, 0, 1, 0.0, gx, gz);\nanswers[5] = vec4<f32>(gone.shift.x, gone.low, gone.lit, gone.shows);\n\
         // Bark: a picture 2 m round, so that a metre is half of it; its ways come from a pixel's own steps.\n\
         let n = vec3<f32>(0.0, 1.0, 0.0);\nlet ways = picture_ways(n, vec3<f32>(0.001, 0.0, 0.0), vec3<f32>(0.0, 0.0, -0.002), vec2<f32>(0.0005, 0.0), vec2<f32>(0.0, -0.001));\n\
         answers[6] = vec4<f32>(ways.u.x, ways.v.z, ways.u.z, ways.v.x);\n\
         let bark = picture_relief(vec2<f32>(0.25, 0.3), vec2<f32>(0.0005, 0.0), vec2<f32>(0.0, -0.001), ways, from_side(1.0, 0.0), 0.04);\nanswers[7] = vec4<f32>(bark.uv, bark.low, bark.lit);\n";
    let Some(a) = ask(body, 8) else { return println!("no graphics card: not checked") };
    let near = |got: f32, want: f32, by: f32, what: &str| assert!((got - want).abs() <= by, "{what}: {got}, not {want}");
    near(a[0][0], -0.04, 0.0015, "40 mm down at 45 degrees is 40 mm further off");
    near(a[0][1], 1.0, 0.03, "at the bottom");
    near(a[1][0], 0.0, 0.0015, "the top is where the mesh is");
    near(a[2][0], -0.01, 0.004, "10 mm from the step the line meets its side");
    assert!(a[3][2] < 0.1, "20 mm from a step 40 mm high, under a light at 45 degrees: {} of the light", a[3][2]);
    assert!(a[4][2] > 0.95, "100 mm from it: {}", a[4][2]);
    assert_eq!((a[5][0], a[5][2], a[5][3]), (0.0, 1.0, 0.0), "past the reach the ground is flat");
    near(a[6][0], 0.5, 1e-3, "a metre along is half the picture");
    near(a[6][1], 0.5, 1e-3, "and so is one the other way");
    assert!(a[6][2].abs() < 1e-4 && a[6][3].abs() < 1e-4, "and neither moves the other: {:?}", a[6]);
    near(a[7][0], 0.23, 0.001, "bark 40 mm down is seen 40 mm on, 0.02 of a picture 2 m round");
}

/// A metre of a flat face seen straight down, each pixel 0.1 mm wide, at 0, a half and one radius from its hard edge: the
/// surface leans as a rounded edge of that radius does, by half the two faces' angle at the edge and not at all at
/// the radius. An inner edge stays as it is, and one narrower than a pixel keeps its share.
#[test]
fn an_edge_is_round_where_the_light_meets_it() {
    let Some(got) = ask(
        "let up = vec3<f32>(0.0, 1.0, 0.0);
         let dx = vec3<f32>(0.0001, 0.0, 0.0);
         let dy = vec3<f32>(0.0, 0.0, 0.0001);
         let far = vec3<f32>(1000.0);
         // The edge of a box runs along z: a distance grows by 2 for each metre along x.
         let grow = vec4<f32>(0.0002, 0.0, 0.0, 0.0);
         let still = vec4<f32>(0.0);
         answers[0] = vec4<f32>(edge_lean(vec4<f32>(0.0000001, far), grow, still, up, dx, dy, 0.01, false), 0.0);
         answers[1] = vec4<f32>(edge_lean(vec4<f32>(0.01, far), grow, still, up, dx, dy, 0.01, false), 0.0);
         answers[2] = vec4<f32>(edge_lean(vec4<f32>(0.0201, far), grow, still, up, dx, dy, 0.01, false), 0.0);
         answers[3] = vec4<f32>(edge_lean(vec4<f32>(-0.0000001, far), -grow, still, up, dx, dy, 0.01, false), 0.0);
         answers[4] = vec4<f32>(edge_lean(vec4<f32>(0.0000001, far), grow * 400.0, still, up, dx * 400.0, dy * 400.0, 0.01, false), 0.0);
         // A box of a metre stretched to two: a distance grows by 1 a metre, and 5 mm in it says 5 mm.
         answers[5] = vec4<f32>(edge_lean(vec4<f32>(0.005, far), grow * 0.5, still, up, dx, dy, 0.01, true), 0.0);",
        6,
    ) else { return };
    let near = |a: [f32; 4], b: [f32; 3]| (0..3).all(|k| (a[k] - b[k]).abs() < 0.002);
    assert!(near(got[0], [-1.0, 0.0, 0.0]), "at the edge of a box it looks 45 degrees out: {:?}", got[0]);
    assert!(near(got[1], [-0.5, 0.0, 0.0]), "half a radius in, half as far: {:?}", got[1]);
    assert!(near(got[2], [0.0; 3]), "a radius in, flat: {:?}", got[2]);
    assert!(near(got[3], [0.0; 3]), "an inner edge is as it was: {:?}", got[3]);
    assert!(near(got[4], [-0.25, 0.0, 0.0]), "a 10 mm edge in a pixel of 40 is a quarter of it: {:?}", got[4]);
    assert!(near(got[5], [-0.5, 0.0, 0.0]), "a stretched box's edge is as wide as any: {:?}", got[5]);
}

/// The bumps' slope is their height's, a size narrower than a pixel is gone, and the finest that is seen is worked out.
#[test]
fn detail_fades_before_it_is_smaller_than_a_pixel() {
    let Some(got) = ask(
        "// The slope against the height a hair to each side, over 64 places: the worst of them.
         var worst = 0.0;
         var most = 0.0;
         for (var i = 0; i < 64; i = i + 1) {
             let p = vec3<f32>(f32(i) * 0.737, f32(i) * 0.311 - 9.0, 4.0 - f32(i) * 0.171);
             let here = simplex_slope(p);
             let e = 0.01;
             let by = vec3<f32>(
                 simplex_slope(p + vec3<f32>(e, 0.0, 0.0)).w - simplex_slope(p - vec3<f32>(e, 0.0, 0.0)).w,
                 simplex_slope(p + vec3<f32>(0.0, e, 0.0)).w - simplex_slope(p - vec3<f32>(0.0, e, 0.0)).w,
                 simplex_slope(p + vec3<f32>(0.0, 0.0, e)).w - simplex_slope(p - vec3<f32>(0.0, 0.0, e)).w) / (2.0 * e);
             worst = max(worst, length(by - here.xyz));
             most = max(most, abs(here.w));
         }
         answers[0] = vec4<f32>(worst, most, 0.0, 0.0);
         let p = vec3<f32>(0.31, 1.27, -0.4);
         let near = detail_at(p, 0.012, 0.16, 0.5, 0.0, 8, 0.0001);
         let one = detail_at(p, 0.012, 0.16, 0.5, 0.0, 1, 0.0001);
         let off = detail_at(p, 0.012, 0.16, 0.5, 0.0, 8, 0.1);
         let few = detail_at(p, 0.012, 0.16, 0.5, 0.0, 8, 0.05);
         let wide = detail_at(p, 0.012, 0.16, 0.5, 0.0, 1, 0.05);
         answers[1] = vec4<f32>(near.lean, near.high);
         answers[2] = vec4<f32>(one.lean, one.high);
         answers[3] = vec4<f32>(off.lean, off.high);
         answers[4] = vec4<f32>(few.lean, few.high);
         answers[5] = vec4<f32>(wide.lean, wide.high);",
        6,
    ) else { return };
    assert!(got[0][0] < 0.05 && got[0][1] > 0.4 && got[0][1] <= 1.01, "slope and height go together: {:?}", got[0]);
    assert!(got[1][..3] != got[2][..3], "eight sizes are more than one: {:?}", got[1]);
    assert_eq!(got[3], [0.0; 4], "from where a pixel is 10 cm wide, nothing");
    assert!(got[4] == got[5] && got[4] != [0.0; 4], "from where a pixel is 5 cm, the widest alone: {:?}, {:?}", got[4], got[5]);
}

/// The vertex step reads a corner back as renderer/soft_edges.rs packed it, and one that was told nothing as it is.
#[test]
fn the_card_reads_a_corner_as_it_was_told() {
    use crate::renderer::soft_edges::pack_two;
    use humanity_core::vertex::pack_direction;
    let way = glam::Vec3::new(-0.36, -0.48, -0.8);
    let told = [pack_direction(way), pack_two(0.0123, -2.5), pack_two(1000.0, 0.0001)].map(f32::to_bits);
    let body = format!(
        "let c = corner_of(vec3<f32>(bitcast<f32>({}u), bitcast<f32>({}u), bitcast<f32>({}u)));
         answers[0] = vec4<f32>(c.way, 0.0);
         answers[1] = c.edges;
         let plain = corner_of(vec3<f32>(1.0, 0.0, 0.0));
         answers[2] = vec4<f32>(plain.way, plain.edges.x);",
        told[0], told[1], told[2]
    );
    let Some(got) = ask(&body, 3) else { return };
    assert!((0..3).all(|k| (got[0][k] - way[k]).abs() < 0.0005), "its direction: {:?}, not {way}", got[0]);
    for (g, w) in got[1].iter().zip([0.0123, -2.5, 1000.0, 0.0001f32]) {
        assert!((g - w).abs() <= w.abs() * 0.001, "{g}, not {w}");
    }
    assert_eq!(got[2], [1.0, 0.0, 0.0, 0.0], "a plain direction is a plain direction");
}

#[test]
fn time_leaves_each_thing_where_it_belongs() {
    // How much moss, lichen, splashed soil, streaks, worn paint, dust.
    let none = [0.0_f32; 6];
    let moss = [0.5, 0.0, 0.0, 0.0, 0.0, 0.0];
    let lichen = [0.0, 1.0, 0.0, 0.0, 0.0, 0.0];
    let splash = [0.0, 0.0, 1.0, 0.0, 0.0, 0.0];
    let streaks = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    let worn = [0.0, 0.0, 0.0, 0.0, 1.0, 0.0];
    let dust = [0.0, 0.0, 0.0, 0.0, 0.0, 1.0];
    // A top or a wall, metres under the upper edge, from an inner edge, over the ground, the sky it sees, how much of what.
    let at = |top: bool, below: f32, inner: f32, over: f32, sky: f32, w: [f32; 6]| [[f32::from(u8::from(top)), below, inner, over], [sky, w[4], w[5], 0.0], [w[0], w[1], w[2], w[3]]];
    let places = [
        at(false, 0.3, 9.0, 1.0, 0.6, none),
        // 1 to 3: moss on a top, in the middle of a wall, and on a top indoors.
        at(true, 0.2, 9.0, 1.0, 1.0, moss),
        at(false, 0.5, 9.0, 1.0, 0.55, moss),
        at(true, 0.2, 9.0, 1.0, 0.0, moss),
        // 4 and 5: lichen in the open, and indoors.
        at(true, 0.2, 9.0, 1.0, 1.0, lichen),
        at(true, 0.2, 9.0, 1.0, 0.0, lichen),
        // 6 to 8: soil at the foot of a wall, a metre up, and on a step's top.
        at(false, 1.0, 9.0, 0.08, 0.6, splash),
        at(false, 0.5, 9.0, 1.0, 0.6, splash),
        at(true, 0.2, 9.0, 0.0, 1.0, splash),
        // 9 and 10: rain runs down from the upper edge, and has dried 3 m further down.
        at(false, 0.05, 9.0, 1.0, 0.6, streaks),
        at(false, 3.0, 9.0, 1.0, 0.6, streaks),
        // 11 and 12: paint at an edge, and a hand's width in.
        at(false, 0.0, 9.0, 1.0, 0.0, worn),
        at(false, 0.1, 9.0, 1.0, 0.0, worn),
        // 13 to 16: dust on a shelf, on a wall, in the corner of a wall and a floor, and on a table in the garden.
        at(true, 0.2, 9.0, 1.0, 0.0, dust),
        at(false, 0.5, 9.0, 1.0, 0.0, dust),
        at(false, 0.5, 0.0, 1.0, 0.0, dust),
        at(true, 0.2, 9.0, 1.0, 1.0, dust),
        // 17: a square people walk on, with the little moss of the streets' slabs. As the foot of a wall it was half green.
        at(true, 0.5, 9.0, 0.0, 1.0, [0.1, 0.0, 0.0, 0.0, 0.0, 0.0]),
    ];
    // The rules stand in the program once, in a loop: written out for every place it takes minutes to compile.
    let rows: Vec<String> = places.iter().flatten().map(|r| format!("vec4<f32>({:?}, {:?}, {:?}, {:?})", r[0], r[1], r[2], r[3])).collect();
    let n = places.len();
    let body = format!(
        "var places = array<vec4<f32>, {}>({});\nfor (var i = 0; i < i32({n}.0 * camera.view_pos.y); i = i + 1) {{\n    let a = places[3 * i];\n    let b = places[3 * i + 1];\n    \
         answers[i] = aged(a.x > 0.5, a.y, a.z, a.w, b.x, places[3 * i + 2], b.yz);\n}}",
        3 * n,
        rows.join(", ")
    );
    let Some(a) = ask(&body, n) else { return };
    let changed = |i: usize| (0..3).map(|c| (a[i][c] - 0.5).abs()).fold(0.0, f32::max);
    for (i, p) in places.iter().enumerate() {
        println!("{i}: {p:?}: {:?}", a[i]);
    }
    // The mean over two metres: patches of moss on a broad top move it by a fiftieth, a splashed foot by a quarter, and
    // lichen, a fifth of a top in colours near its own, by a hundredth.
    let wrong: Vec<String> = (0..n)
        .filter_map(|i| {
            let there = [1, 4, 6, 9, 11, 13, 15].contains(&i);
            let right = if there { changed(i) > if i == 4 { 0.008 } else { 0.015 } } else { changed(i) < 0.001 };
            (!right).then(|| format!("{i}: {} belongs here, and it moved by {:.4}", if there { "something" } else { "nothing" }, changed(i)))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert!(a[1][1] > a[1][0] && a[1][1] > a[1][2], "moss is green: {:?}", a[1]);
    // The paint's under is told as pure blue.
    assert!(a[11][2] > a[11][0] + 0.1, "what is under the paint shows at its edge: {:?}", a[11]);
}
