//! Tests of the rooms' pictures (renderer/room_capture.rs).

use super::*;

fn room(min: [f32; 3], max: [f32; 3]) -> RoomBox {
    RoomBox { min: min.into(), max: max.into(), refl: [[0.5; 3]; 6], lid_transmittance: 0.0, open: false }
}

/// The direction the reader looks along for a direction of the world: z turned round (96-reflect.wgsl).
fn turned(d: Vec3) -> Vec3 {
    Vec3::new(d.x, d.y, -d.z)
}

/// room_capture.wgsl's `face_dir`, WebGPU's order and turn of a cube texture's six layers.
fn face_dir(face: u32, u: f32, v: f32) -> Vec3 {
    let (x, y) = (u * 2.0 - 1.0, v * 2.0 - 1.0);
    match face {
        0 => Vec3::new(1.0, -y, -x),
        1 => Vec3::new(-1.0, -y, x),
        2 => Vec3::new(x, 1.0, y),
        3 => Vec3::new(x, -1.0, -y),
        4 => Vec3::new(x, -y, 1.0),
        _ => Vec3::new(-x, -y, -1.0),
    }
    .normalize()
}

/// EVERY THING IS WHERE THE READER LOOKS FOR IT. A point of the world drawn by a face's view lands on the
/// texel whose direction, z turned round, leads back to the point. A face turned or mirrored would hang the
/// room's furniture on the wrong wall.
#[test]
fn a_face_draws_what_its_texels_look_at() {
    let eye = Vec3::new(4.0, 1.5, -7.0);
    for f in 0..6 {
        let o = face_view(f, eye);
        for (u, v) in [(0.5, 0.5), (0.1, 0.2), (0.85, 0.3), (0.3, 0.9)] {
            let world = turned(face_dir(f, u, v));
            let clip = o.proj * o.view * (eye + world * 3.0).extend(1.0);
            assert!(clip.w > 0.0, "face {f}: in front of it");
            let (px, py) = (clip.x / clip.w * 0.5 + 0.5, 0.5 - clip.y / clip.w * 0.5);
            assert!((px - u).abs() < 1.0e-4 && (py - v).abs() < 1.0e-4, "face {f} texel {u}, {v} is drawn at {px}, {py}");
        }
        assert!(o.view.determinant() > 0.0, "face {f} is a turn and no mirror image: triangles keep their winding");
    }
}

/// The near closed rooms have a picture, the one you stand in first; a street, a garden under the open air and
/// a far room have none.
#[test]
fn the_rooms_with_a_picture_are_the_near_closed_ones() {
    let mut garden = room([0.0; 3], [6.0, 3.0, 6.0]);
    garden.open = true;
    let rooms = [
        room([0.0; 3], [20.0, 4.0, 20.0]),   // the hall the eye is in
        room([1.0, 0.0, 1.0], [4.0, 3.0, 4.0]), // the small room in it
        garden,
        room([0.0; 3], [600.0, 8.0, 10.0]),  // the street
        room([24.0, 0.0, 0.0], [28.0, 3.0, 4.0]),
        room([90.0, 0.0, 0.0], [94.0, 3.0, 4.0]),
    ];
    let eye = Vec3::new(2.0, 1.6, 2.0);
    assert_eq!(wanted(&rooms, eye, 8), [1, 0, 4]);
    assert_eq!(wanted(&rooms, eye, 1), [1]);
    assert_eq!(stand(&rooms[0]), Vec3::new(10.0, EYE_M, 10.0));
    assert_eq!(stand(&room([0.0; 3], [2.0, 2.0, 2.0])).y, 1.0, "a low room from its middle");
}

/// EVERY ROOM COMES ROUND, the one you stand in every other time, and a new one first. A room that left or was
/// rebuilt gives its place up, so nobody mirrors another room's picture.
#[test]
fn every_room_comes_round() {
    let mut rooms = vec![room([0.0; 3], [4.0, 3.0, 4.0]), room([4.0, 0.0, 0.0], [8.0, 3.0, 4.0]), room([8.0, 0.0, 0.0], [12.0, 3.0, 4.0])];
    let mut slots = vec![None; 4];
    let order = [1, 0, 2];
    seat(&mut slots, &rooms, &order);
    let of = |slots: &[Option<Slot>], p: usize| slots[p].as_ref().map(|s| s.room);
    for want in order {
        let p = next(&slots, &order, 7).expect("a room without a picture");
        assert_eq!(of(&slots, p), Some(want), "the nearest first");
        slots[p].as_mut().expect("seated").ready = true;
    }
    let turns: Vec<_> = (0..6).map(|t| of(&slots, next(&slots, &order, t).expect("a turn")).expect("seated")).collect();
    assert_eq!(turns, [1, 0, 1, 2, 1, 0]);
    // The last room is rebuilt a metre longer, and the first is out of reach.
    rooms[2].max.x += 1.0;
    seat(&mut slots, &rooms, &[1, 2]);
    assert!(slots.iter().flatten().all(|s| s.room != 0));
    let p = next(&slots, &[1, 2], 0).expect("the rebuilt room");
    assert_eq!(of(&slots, p), Some(2));
    assert_eq!(slots[p].as_ref().map(|s| s.shown), Some(0.0), "it comes in again from nothing");
}

/// A lamp turned down is a change; the same lamps listed the other way round, as they are when you walk past
/// them, is none.
#[test]
fn only_a_lamp_that_changes_is_a_change() {
    use crate::renderer::light::RoomLight;
    let lamp = |x: f32, w: f32| RoomLight::point(Vec3::new(x, 2.4, 0.0), [1.0, 0.9, 0.8], w, 6.0);
    let on = lamps_now(&[lamp(0.0, 8.0), lamp(4.0, 8.0)]);
    assert_eq!(on, lamps_now(&[lamp(4.0, 8.0), lamp(0.0, 8.0)]), "the other way round");
    assert_ne!(on, lamps_now(&[lamp(0.0, 8.0), lamp(4.0, 7.0)]), "turned down");
    assert_ne!(on, lamps_now(&[lamp(0.0, 8.0)]), "switched off");
}

/// The Rust and the WGSL say the same of what they share, the shipped levels fit it, and a level's memory
/// is what its textures take.
#[test]
fn the_shader_the_levels_and_the_rust_agree() {
    let src = crate::renderer::shader_loader::assembled_pbr_source();
    assert!(src.contains(&format!("const ROOM_PICTURE_EYE: f32 = {EYE_M:?};")));
    assert!(src.contains(&format!("const GI_FACE_ROOMS: u32 = {}u;", crate::renderer::room_probes::FACE_ROOMS)));
    let module = wgpu::naga::front::wgsl::parse_str(SHADER).unwrap_or_else(|e| panic!("room_capture.wgsl parses: {}", e.emit_to_string(SHADER)));
    let mut v = wgpu::naga::valid::Validator::new(wgpu::naga::valid::ValidationFlags::all(), wgpu::naga::valid::Capabilities::all());
    v.validate(&module).unwrap_or_else(|e| panic!("room_capture.wgsl validates: {e:?}"));
    let text = std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/data/gui/reflection_levels.json")).expect("the levels file");
    let levels = crate::renderer::reflect::parse_levels(Some(&text));
    let ids: Vec<&str> = levels.iter().map(|l| l.id.as_str()).collect();
    assert_eq!(ids, ["off", "low", "medium", "high"]);
    assert!(ids.contains(&crate::renderer::reflect::DEFAULT_LEVEL));
    assert_eq!(levels.iter().map(|l| (l.on, l.rooms, l.side)).collect::<Vec<_>>(), [(false, 0, 128), (true, 0, 128), (true, 8, 128), (true, 16, 256)]);
    assert!(levels.iter().all(|l| mips(l.side) <= MAX_MIPS));
    assert_eq!((mips(128), mips(256)), (6, 7));
    let high = bytes(256, 16) as f64 / 1.0e6;
    assert!((65.0..75.0).contains(&high), "High takes {high} MB");
    assert_eq!(crate::renderer::reflect::parse_levels(Some("{ not json")).len(), 1);
}

// ── On the GPU ───────────────────────────────────────────────────────────────────────────────────

/// A PICTURE KEEPS ITS LIGHT AT EVERY ROUGHNESS, AND ITS WALLS WHERE THEY ARE, on the graphics card. A cube of
/// one grey, but for a red wall toward +x with nothing drawn over half of it, is finished into the second room's
/// place: read as the reflections pass reads it, the grey stays that grey at every mip, the red is toward +x
/// and spreads as the surface gets duller, the undrawn half says so in its alpha, and the first room's
/// place keeps nothing of it.
#[cfg(feature = "native")]
#[test]
fn a_picture_keeps_its_light_at_every_roughness() {
    let Some(gpu) = crate::renderer::test_gpu::open(crate::renderer::test_gpu::Ask::new("room picture test")) else { return };
    let (device, queue) = (&gpu.device, &gpu.queue);
    let mut r = RoomCaptures::new(device);
    r.fit(device, 32, 2);
    let t = r.textures.as_ref().expect("made");
    let mut encoder = device.create_command_encoder(&Default::default());
    for (f, view) in t.faces.iter().enumerate() {
        let c = if f == 0 { wgpu::Color { r: 2.0, g: 0.0, b: 0.0, a: 0.5 } } else { wgpu::Color { r: 0.5, g: 0.5, b: 0.5, a: 1.0 } };
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(c), store: wgpu::StoreOp::Store } })],
            ..Default::default()
        });
    }
    r.finish(device, queue, &mut encoder, 1, None);
    queue.submit([encoder.finish()]);
    let n = mips(32);
    let code = format!(
        "@group(0) @binding(0) var<storage, read_write> out: array<vec4<f32>>;
@group(0) @binding(1) var cubes: texture_cube_array<f32>;
@group(0) @binding(2) var samp: sampler;
@compute @workgroup_size(1) fn cs() {{
    for (var m = 0u; m < {n}u; m = m + 1u) {{
        out[m * 3u] = textureSampleLevel(cubes, samp, vec3<f32>(-1.0, 0.0, 0.0), 1, f32(m));
        out[m * 3u + 1u] = textureSampleLevel(cubes, samp, vec3<f32>(1.0, 0.0, 0.0), 1, f32(m));
        out[m * 3u + 2u] = textureSampleLevel(cubes, samp, vec3<f32>(-1.0, 0.0, 0.0), 0, f32(m));
    }}
}}"
    );
    let got = crate::renderer::reflect::tests::run(
        &gpu,
        &code,
        3 * n as usize,
        &[
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&r.view) },
            wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&r.sampler) },
        ],
    );
    let mut red_before = f32::MAX;
    for m in 0..n as usize {
        let [away, toward, other] = [got[m * 3], got[m * 3 + 1], got[m * 3 + 2]];
        // At the dullest a lobe reaches round to the red wall; until then the far side is the plain grey.
        if m + 1 < n as usize {
            assert!((away[1] - 0.5).abs() < 0.02 && away[3] > 0.97, "mip {m}: the grey is {away:?}");
        }
        assert!(toward[0] - toward[1] > 0.3, "mip {m}: the red wall is toward +x: {toward:?}");
        assert!(toward[0] <= red_before + 0.01, "mip {m}: duller spreads it: {toward:?}");
        assert!(toward[3] < 0.9, "mip {m}: half of it was never drawn: {toward:?}");
        assert_eq!(other[0], 0.0, "the other room's place is untouched");
        red_before = toward[0];
    }
    assert!((got[1][0] - 2.0).abs() < 0.01, "a mirror sees the wall as it was drawn");
}
