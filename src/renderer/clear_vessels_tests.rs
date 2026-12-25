//! The liquids in clear tanks (renderer/clear_vessels.rs): the shader reads, a tank off the screen costs nothing, and
//! on a graphics card light goes through a round tank of water as Snell's law says, worked out here by hand.

use super::*;

#[test]
fn the_shader_reads() {
    let module = wgpu::naga::front::wgsl::parse_str(&source()).unwrap_or_else(|e| panic!("{}", e.emit_to_string(&source())));
    let mut v = wgpu::naga::valid::Validator::new(wgpu::naga::valid::ValidationFlags::all(), wgpu::naga::valid::Capabilities::all());
    v.validate(&module).unwrap_or_else(|e| panic!("{e:?}"));
    assert!(BODY.contains(&format!("const SIDES: u32 = {}u;", CORNERS / 6)), "as many sides as are drawn");
}

fn tank() -> Tube {
    Tube { foot: Vec3::ZERO, turn: Quat::IDENTITY, radius: 0.85, long: 1.762, level: 0.9, lean: [0.0; 2], takes: [0.3, 0.1, 0.0], bubble_every: 0.0, gone: 0.0, seed: 0.0 }
}

#[test]
fn a_tank_out_of_view_or_empty_is_left_out() {
    let mut camera = Camera::new();
    camera.position = Vec3::new(0.0, 1.0, 5.0);
    (camera.yaw, camera.pitch) = (0.0, 0.0); // along -z
    let drawn = |t: Tube| {
        let mut v = ClearVessels::default();
        v.set(&camera, &[t]);
        v.tubes.len()
    };
    let at = |x: f32, z: f32| Tube { foot: Vec3::new(x, 0.0, z), ..tank() };
    assert_eq!(drawn(at(0.0, 0.0)), 1, "in front");
    assert_eq!(drawn(at(0.0, 12.0)), 0, "behind the eye");
    assert_eq!(drawn(at(-60.0, 0.0)), 0, "far to the left");
    assert_eq!(drawn(Tube { level: 0.0, ..at(0.0, 0.0) }), 0, "empty");
}

/// Where light that enters the tank at `enter` along `sight` leaves it: the place, 1 when that is its foot or lid, the
/// way it goes on and how much red is left. None without a graphics card.
fn followed(rays: &[(Tube, Vec3, Vec3)]) -> Option<Vec<[f32; 8]>> {
    use crate::renderer::test_gpu;
    let gpu = test_gpu::open(test_gpu::Ask::new("clear tank test"))?;
    let device = &gpu.device;
    let v = |p: Vec3| format!("vec3<f32>({:?}, {:?}, {:?})", p.x, p.y, p.z);
    let body: String = rays
        .iter()
        .enumerate()
        .map(|(i, (t, enter, sight))| {
            let [.., long, level, lx, lz, r, g, b, every, gone, seed, _, _] = t.packed();
            format!(
                "s.fill = vec4<f32>({long:?}, {level:?}, {lx:?}, {lz:?});\ns.takes = vec4<f32>({r:?}, {g:?}, {b:?}, {every:?});\ns.moves = vec4<f32>({gone:?}, {seed:?}, 0.0, 0.0);\n\
                 p = follow({}, {}, {:?}, s);\nanswers[{}] = vec4<f32>(p.at, select(0.0, 1.0, p.ends));\nanswers[{}] = vec4<f32>(p.way, p.left.x);\n",
                v(*enter),
                v(sight.normalize()),
                t.radius,
                i * 2,
                i * 2 + 1
            )
        })
        .collect();
    let text = format!(
        "{}\n@group(0) @binding(1) var<storage, read_write> answers: array<vec4<f32>>;\n@compute @workgroup_size(1) fn ask() {{\nvar s: Seen;\nvar p: Path;\n{body}}}\n",
        source()
    );
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("clear tank test"), source: wgpu::ShaderSource::Wgsl(text.into()) });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("clear tank test"),
        layout: None,
        module: &module,
        entry_point: Some("ask"),
        compilation_options: Default::default(),
        cache: None,
    });
    let bytes = (rays.len() * 32) as u64;
    let buffer = |usage| device.create_buffer(&wgpu::BufferDescriptor { label: None, size: bytes, usage, mapped_at_creation: false });
    let out = buffer(wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC);
    let read = buffer(wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ);
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[wgpu::BindGroupEntry { binding: 1, resource: out.as_entire_binding() }],
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(1, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&out, 0, &read, 0, bytes);
    gpu.queue.submit([encoder.finish()]);
    read.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("the answers map"));
    device.poll(wgpu::PollType::wait_indefinitely()).expect("the card finishes");
    let got: Vec<[f32; 8]> = bytemuck::cast_slice(&read.slice(..).get_mapped_range().expect("mapped")).to_vec();
    Some(got)
}

#[test]
fn light_goes_through_a_tank_of_water_as_snells_law_says() {
    const N: f32 = 1.333;
    let r = 0.85;
    let half = tank();
    let full = Tube { level: half.long, ..half };
    // Straight across a full tank, 0.4 m beside its middle; down through the air onto the water; and up from under the
    // surface, too flat for any light to get out by it.
    let aside = 0.4f32;
    let down = Vec3::new(0.5, -(0.75f32.sqrt()), 0.0);
    let Some(got) = followed(&[
        (full, Vec3::new(-(r * r - aside * aside).sqrt(), 0.9, aside), Vec3::X),
        (half, Vec3::new(-r, 1.5, 0.0), down),
        (half, Vec3::new(-r, 0.3, 0.0), Vec3::new(0.5, 0.75f32.sqrt(), 0.0)),
    ]) else {
        return println!("no graphics card: not checked");
    };
    let near = |got: &[f32; 8], at: Vec3, ends: f32, way: Vec3, red: f32, what: &str| {
        let (g_at, g_way) = (Vec3::new(got[0], got[1], got[2]), Vec3::new(got[4], got[5], got[6]));
        assert!(g_at.distance(at) < 2.0e-3 && got[3] == ends && g_way.distance(way) < 2.0e-3 && (got[7] - red).abs() < 1.0e-3, "{what}: {got:?}, not at {at}, way {way}, {red} of the red");
    };
    // A round of water turns light by twice (in less out), toward its middle.
    let (into, within) = ((aside / r).asin(), (aside / r / N).asin());
    let turn = into - within;
    let across = 2.0 * r * within.cos();
    let enter = Vec3::new(-(r * r - aside * aside).sqrt(), 0.9, aside);
    near(&got[0], enter + Vec3::new(turn.cos(), 0.0, -turn.sin()) * across, 0.0, Vec3::new((2.0 * turn).cos(), 0.0, -(2.0 * turn).sin()), (-0.3 * across).exp(), "across");
    // 30 degrees from straight down in the air, less in the water, to the foot.
    let bent = (0.5f32 / N).asin();
    let lands = -r + 0.6 * 0.5 / 0.75f32.sqrt() + 0.9 * bent.tan();
    near(&got[1], Vec3::new(lands, 0.0, 0.0), 1.0, Vec3::new(bent.sin(), -bent.cos(), 0.0), (-0.3 * 0.9 / bent.cos()).exp(), "down");
    // The surface turns it all back: it leaves by the far side, going down as steeply as it came up.
    let up = (0.75f32.sqrt() / N).asin();
    let leaves = 0.9 - (2.0 * r - 0.6 / up.tan()) * up.tan();
    near(&got[2], Vec3::new(r, leaves, 0.0), 0.0, down, (-0.3 * 2.0 * r / up.cos()).exp(), "up");
}
