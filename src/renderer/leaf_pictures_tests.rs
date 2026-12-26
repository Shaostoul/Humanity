//! The leaves' pictures: how they lie in their texture, and what the shader reads off a leaf that is really drawn, against the same leaf
//! worked out by hand.
use glam::{Quat, Vec3};
use humanity_core::vertex::LeafSpot;

use super::*;

const LEAVES_WGSL: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/81-leaves.wgsl"));

/// A leaf that thickens from its stalk to its tip, with two waves from edge to edge that rise toward the tip.
fn thick_at(along: f32) -> f32 {
    0.8 + 1.6 * along
}
const WAVES: f32 = 2.0 * std::f32::consts::TAU;
fn relief_at(along: f32, across: f32) -> f32 {
    0.02 * (0.5 + along) * (across * WAVES).sin()
}
/// How far it is to the nearer of its two long edges, on a leaf 0.4 as wide as it is long.
fn inside_at(across: f32) -> f32 {
    across.min(1.0 - across) * 0.4
}
/// The leaf above, at one dot.
fn wavy(along: f32, across: f32) -> Dot {
    Dot { thick: thick_at(along), high: relief_at(along, across), inside: inside_at(across) }
}
fn made(of: impl Fn(f32, f32) -> Dot) -> Picture {
    (0..PX * PX).map(|i| of(((i / PX) as f32 + 0.5) / PX as f32, ((i % PX) as f32 + 0.5) / PX as f32)).collect()
}

/// EACH KIND HAS ITS OWN SQUARE, in every copy, and the smallest copy is a dot a kind: the mean of its own picture and nothing of
/// its neighbours'. The slopes are the picture's own.
#[test]
fn every_kind_keeps_to_its_square() {
    let kinds: Vec<Picture> = (0..18).map(|k| made(|along, across| if k == 17 { wavy(along, across) } else { Dot { thick: 0.1 * k as f32, high: 0.0, inside: 0.01 * k as f32 } })).collect();
    let s = sheet(&kinds);
    assert_eq!((s.width, s.height, s.levels.len()), (16 * 256, 2 * 256, 9));
    for (level, dots) in s.levels.iter().enumerate() {
        let (px, w) = (PX >> level, s.width as usize >> level);
        assert_eq!(dots.len(), w * (s.height as usize >> level) * 4, "copy {level}");
        let at = |k: usize, along: usize, over: usize| &dots[((k / 16 * px + along) * w + k % 16 * px + over) * 4..][..4];
        for k in 0..17 {
            let own = ((0.1 * k as f32 / MOST_THICK) * 255.0).round() as u8;
            let inside = ((0.01 * k as f32 / MOST_INSIDE) * 255.0).round() as u8;
            for corner in [(0, 0), (px - 1, 0), (0, px - 1), (px - 1, px - 1)] {
                assert_eq!(at(k, corner.0, corner.1), [own, 128, 128, inside], "copy {level}, kind {}, dot {corner:?}", k + 1);
            }
        }
        // A place no kind has is an ordinary flat leaf, far from any edge.
        assert_eq!(at(18, 0, 0), [64, 128, 128, 255], "copy {level}");
    }
    // The leaf's own square in the largest copy: it rises across by the waves' own slope.
    let (along, over) = (200, 40);
    let dot = &s.levels[0][((PX + along) * s.width as usize + PX + over) * 4..][..4];
    let (u, v) = ((along as f32 + 0.5) / 256.0, (over as f32 + 0.5) / 256.0);
    let slope = |b: u8| f32::from(b) / 255.0 * 2.0 - 1.0;
    assert!((f32::from(dot[0]) / 255.0 * MOST_THICK - thick_at(u)).abs() < 0.01, "{dot:?}");
    assert!((f32::from(dot[3]) / 255.0 * MOST_INSIDE - inside_at(v)).abs() < 0.001, "{dot:?}");
    assert!((slope(dot[1]) - 0.02 * (v * WAVES).sin()).abs() < 0.006, "{dot:?}");
    assert!((slope(dot[2]) - 0.02 * (0.5 + u) * WAVES * (v * WAVES).cos()).abs() < 0.006, "{dot:?}");
    // And in the smallest its mean, the waves gone.
    let mean = &s.levels[8][(16 + 1) * 4..][..4];
    assert!((f32::from(mean[0]) / 255.0 * MOST_THICK - 1.6).abs() < 0.02 && mean[1].abs_diff(128) < 2 && mean[2].abs_diff(128) < 2, "{mean:?}");
}

#[test]
fn the_shader_reads_what_is_written() {
    assert!(LEAVES_WGSL.contains(&format!("const LEAF_PX: f32 = {PX}.0;")));
    assert_eq!(LEAVES_WGSL.matches(&format!("c.r * {MOST_THICK:.1}")).count(), 2, "both ways out of leaf_look give the thickness in ordinary leaves");
    assert_eq!(LEAVES_WGSL.matches(&format!("c.a * {MOST_INSIDE}")).count(), 2, "and how far it is to the outline in lengths of the leaf");
}

/// A leaf 10 cm long and 4 cm wide, turned in space, drawn on a graphics card with the shader's own `leaf_look`, `leaf_px` pixels long and seen
/// from its upper side or its under side: for each pixel that is well inside it, where on the leaf it is (along, across), the way the
/// skin looks there, how thick it is and how far from the outline. And the leaf's own ways: along it, across it, up from it.
fn seen(kinds: &[Picture], kind: u8, from_above: bool, leaf_px: f32) -> Option<(Vec<([f32; 2], Vec3, f32, f32)>, [Vec3; 3])> {
    use wgpu::util::DeviceExt;
    let gpu = crate::renderer::test_gpu::open(crate::renderer::test_gpu::Ask::new("leaf pictures test"))?;
    let (device, queue) = (&gpu.device, &gpu.queue);
    let part = |start: &str, end: &str| {
        let text = LEAVES_WGSL.replace('\r', "");
        let at = text.find(start).unwrap_or_else(|| panic!("the shader has {start}"));
        text[at..at + text[at..].find(end).expect("it ends") + end.len()].to_owned()
    };
    let shader = [
        "struct Eye { leaves: array<vec4<f32>, 2>, right: vec4<f32>, up: vec4<f32>, n: vec4<f32> };
@group(0) @binding(0) var<uniform> camera: Eye;
@group(0) @binding(1) var albedo_texture: texture_2d<f32>;
@group(0) @binding(2) var albedo_sampler: sampler;
struct Drawn { @builtin(position) at: vec4<f32>, @location(0) p: vec3<f32>, @location(1) spot: vec3<f32> };
@vertex
fn vs(@location(0) p: vec3<f32>, @location(1) spot: vec3<f32>) -> Drawn {
    return Drawn(vec4<f32>(dot(p, camera.right.xyz), dot(p, camera.up.xyz), 0.5, 1.0), p, spot);
}
struct Told { @location(0) look: vec4<f32>, @location(1) spot: vec4<f32> };
@fragment
fn fs(in: Drawn) -> Told {
    let look = leaf_look(in.spot, in.p, camera.n.xyz);
    return Told(vec4<f32>(look.n, look.thick), vec4<f32>(in.spot.xy, look.inside, select(0.0, 1.0, look.told)));
}
"
        .to_owned(),
        part("const LEAF_VEINS", ";\n"),
        part("fn leaves_have(", "\n}\n"),
        part("const LEAF_PX", ";\n"),
        part("struct LeafLook", "};\n"),
        part("fn leaf_look(", "\n}\n"),
    ]
    .join("\n");
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("leaf pictures test"), source: wgpu::ShaderSource::Wgsl(shader.into()) });

    // Seen from above with its tip up, across it is to the right.
    let turn = Quat::from_rotation_y(0.8) * Quat::from_rotation_x(-0.5);
    let (along, up) = (turn * Vec3::NEG_Z, turn * Vec3::Y);
    let across = along.cross(up);
    let face = if from_above { up } else { -up };
    // The eye looks at it at a slant.
    let to_eye = (face + 0.4 * across - 0.3 * along).normalize();
    let right = Vec3::Y.cross(to_eye).normalize();
    let over = to_eye.cross(right);
    const SIDE: u32 = 256;
    let scale = leaf_px / 0.1 * 2.0 / SIDE as f32;
    let row = |v: Vec3, w: f32| v.extend(w).to_array();
    let light = [[0.0, 0.0, 0.0, 15.0], [0.0; 4], row(right * scale, 0.0), row(over * scale, 0.0), row(face, 0.0)];
    let corner = |u: f32, v: f32| [(along * (u - 0.5) * 0.1 + across * (v - 0.5) * 0.04).to_array(), [u, v, f32::from(kind)]];
    let corners: Vec<[[f32; 3]; 2]> = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 0.0), (1.0, 1.0), (0.0, 1.0)].map(|(u, v)| corner(u, v)).to_vec();

    let s = sheet(kinds);
    let data: Vec<u8> = s.levels.concat();
    let picture = device.create_texture_with_data(
        queue,
        &wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: s.width, height: s.height, depth_or_array_layers: 1 },
            mip_level_count: s.levels.len() as u32,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        },
        wgpu::util::TextureDataOrder::LayerMajor,
        &data,
    );
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        ..Default::default()
    });
    let init = |usage, contents: &[u8]| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents, usage });
    let eye = init(wgpu::BufferUsages::UNIFORM, bytemuck::cast_slice(&light));
    let mesh = init(wgpu::BufferUsages::VERTEX, bytemuck::cast_slice(&corners));
    let target = |_: usize| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: SIDE, height: SIDE, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        })
    };
    let targets = [target(0), target(1)];
    let state = || Some(wgpu::ColorTargetState { format: wgpu::TextureFormat::Rgba32Float, blend: None, write_mask: wgpu::ColorWrites::ALL });
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("leaf pictures test"),
        layout: None,
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout { array_stride: 24, step_mode: wgpu::VertexStepMode::Vertex, attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3] })],
        },
        fragment: Some(wgpu::FragmentState { module: &module, entry_point: Some("fs"), compilation_options: Default::default(), targets: &[state(), state()] }),
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    });
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: eye.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&picture.create_view(&Default::default())) },
            wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&sampler) },
        ],
    });
    let views = targets.each_ref().map(|t| t.create_view(&Default::default()));
    let mut e = device.create_command_encoder(&Default::default());
    {
        let onto = |view| Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store } });
        let mut pass = e.begin_render_pass(&wgpu::RenderPassDescriptor { color_attachments: &[onto(&views[0]), onto(&views[1])], ..Default::default() });
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.set_vertex_buffer(0, mesh.slice(..));
        pass.draw(0..6, 0..1);
    }
    let size = u64::from(SIDE * SIDE * 16);
    let read = targets.each_ref().map(|t| {
        let b = device.create_buffer(&wgpu::BufferDescriptor { label: None, size, usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let layout = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(SIDE * 16), rows_per_image: Some(SIDE) };
        e.copy_texture_to_buffer(t.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &b, layout }, wgpu::Extent3d { width: SIDE, height: SIDE, depth_or_array_layers: 1 });
        b
    });
    queue.submit([e.finish()]);
    let [look, spot] = read.map(|b| {
        b.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("the picture can be read"));
        device.poll(wgpu::PollType::wait_indefinitely()).expect("the card answers");
        let bytes = b.slice(..).get_mapped_range().expect("mapped").to_vec();
        bytemuck::cast_slice::<u8, [f32; 4]>(&bytes).to_vec()
    });
    let inside = spot.iter().zip(&look).filter(|(s, _)| s[3] > 0.5 && s[..2].iter().all(|v| (0.06..0.94).contains(v)));
    Some((inside.map(|(s, l)| ([s[0], s[1]], Vec3::from_slice(l), l[3], s[2])).collect(), [along, across, up]))
}

/// THE RIBS STAND OUT THE RIGHT WAY ROUND on a leaf that is really drawn: from above and from below every dot's skin looks the way the
/// leaf's own waves turn it there, for a leaf of 10 by 4 cm, and it is as thick as its picture says. A leaf so far off that it is a few pixels
/// long is as thick as its own kind, whatever thick kinds lie beside it in the texture.
#[test]
fn a_leaf_is_drawn_as_its_picture_says() {
    let kinds: Vec<Picture> = (0..18).map(|k| if k == 17 { made(wavy) } else { vec![Dot { thick: MOST_THICK, high: 0.0, inside: MOST_INSIDE }; PX * PX] }).collect();
    for from_above in [true, false] {
        let Some((dots, [along, across, up])) = seen(&kinds, 18, from_above, 220.0) else { return };
        assert!(dots.len() > 5_000, "{} dots of the leaf", dots.len());
        for ([u, v], n, thick, inside) in dots {
            assert!((thick - thick_at(u)).abs() < 0.03, "{thick} thick at {u}, not {}", thick_at(u));
            assert!((inside - inside_at(v)).abs() < 0.006, "{inside} from the outline at {v} across it, not {}", inside_at(v));
            // It rises a tenth of a metre times this over its length, and over its width of 4 cm.
            let rises = along * (0.02 * (v * WAVES).sin()) + across * (0.02 * (0.5 + u) * WAVES * (v * WAVES).cos() * 0.1 / 0.04);
            let looks = if from_above { up - rises } else { -up + rises }.normalize();
            assert!((n - looks).length() < 0.04, "above {from_above}, at {u} along and {v} across it looks {n}, not {looks}");
        }
        let (far, _) = seen(&kinds, 18, from_above, 7.0).expect("the same card");
        assert!(!far.is_empty());
        for ([u, _], _, thick, _) in far {
            assert!((0.8..=2.45).contains(&thick), "far off and {u} along it is {thick} thick: not its own kind's");
        }
    }
    // Without a kind, or with a material that has no pictures, it is an ordinary leaf, and flat.
    let (none, _) = seen(&kinds, 0, true, 220.0).expect("the same card");
    assert!(none.is_empty(), "a leaf of no kind has no picture");
    assert_eq!(LeafSpot::default().kind, 0);
}
