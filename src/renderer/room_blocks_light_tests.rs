//! What stands in a room keeps the light off what is behind it and throws its colour on what is beside it, asked of the
//! probes' own update on a graphics card (room_blocks.wgsl, room_probes_update.wgsl).

use super::super::room_blocks::{shape_of, tests::boxed};
use super::super::room_probes::{pack_room, ray_rotation, Placement, IRR_N};
use super::*;

const ROOM: Vec3 = Vec3::new(8.0, 3.0, 5.0);

/// The room's probes after 60 updates with these things in it (corners and colour), None: with the blocks off. For
/// each probe the light it takes from six sides: -x, +x, below, above, -z, +z.
fn lit(gpu: &crate::renderer::test_gpu::Gpu, lamps: &[RoomLight], things: Option<&[(Vec3, Vec3, [f32; 3])]>) -> Vec<[Vec3; 6]> {
    probes(gpu, lamps, things).into_iter().map(|p| p.0).collect()
}

/// The same with how shut in each probe is, 0 to 1.
fn probes(gpu: &crate::renderer::test_gpu::Gpu, lamps: &[RoomLight], things: Option<&[(Vec3, Vec3, [f32; 3])]>) -> Vec<([Vec3; 6], f32)> {
    let (device, queue) = (&gpu.device, &gpu.queue);
    let mut gi = RoomGi::new(device);
    gi.set_budget(device, ProbeBudget::default());
    let room = RoomBox { min: Vec3::ZERO, max: ROOM, refl: [[0.5; 3]; 6], lid_transmittance: 0.0, open: false };
    gi.set_rooms(device, vec![room.clone()]);
    let n = gi.probes[0];
    let header = GiHeaderGpu {
        gmin: [0.0, 0.0, 0.0, 1.0],
        gmax: ROOM.extend(1.0).to_array(),
        info: [1, n, gi.layout.irr_per_row, gi.layout.depth_per_row],
        atlas: [gi.layout.width, gi.layout.height, gi.layout.depth_y0, 0],
        to_rooms: Stands::ABOARD.rows(),
    };
    gi.blocks.on = things.is_some();
    let table = [pack_room(&room, 0, gi.counts[0], Placement { first_probe: 0, weight: 1.0 }, 0, lamps.len() as u32, things.is_some())];
    queue.write_buffer(&gi.rooms_buf, 0, bytemuck::bytes_of(&header));
    queue.write_buffer(&gi.rooms_buf, ROOMS_AT, bytemuck::cast_slice(&table));
    let packed: Vec<_> = lamps.iter().map(gpu_packed).collect();
    queue.write_buffer(&gi.lights_buf, 0, bytemuck::cast_slice(&packed));
    gi.write_openings(device, queue, &|_| Vec3::ZERO);
    let list: Vec<[u32; 2]> = (0..n).map(|p| [p, 0]).collect();
    queue.write_buffer(&gi.updates_buf, 0, bytemuck::cast_slice(&list));
    let sky = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("no sky"),
        size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: ATLAS_FORMAT,
        usage: wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let sky = sky.create_view(&Default::default());
    for frame in 0..60 {
        let eye = ROOM * 0.5;
        gi.blocks.begin(eye, Vec3::ZERO, true);
        for (k, (lo, hi, colour)) in things.unwrap_or(&[]).iter().enumerate() {
            let (v, i) = boxed(*lo, *hi);
            let shape = shape_of(&v, &i, crate::renderer::mesh::bounding_sphere(&v));
            gi.blocks.put(k, 1, &shape, (Vec3::ZERO, glam::Quat::IDENTITY, Vec3::ONE), *colour);
        }
        let rot = ray_rotation(frame);
        let [blocks, tuning] = gi.blocks.params(frame);
        let params = GiParamsGpu {
            rot: [rot.row(0).extend(0.0).to_array(), rot.row(1).extend(0.0).to_array(), rot.row(2).extend(0.0).to_array()],
            sky_up: [0.0, 1.0, 0.0, 0.0],
            misc: [0.97, 0.0, NORMAL_BIAS_M, 0.0],
            counts: [n, gi.scratch_layout.irr_per_row, gi.scratch_layout.depth_per_row, gi.scratch_layout.depth_y0],
            blocks,
            things: tuning,
            ..Default::default()
        };
        queue.write_buffer(&gi.params_buf, 0, bytemuck::bytes_of(&params));
        gi.blocks.upload(device, queue, &gi.params_buf);
        let bgs = gi.make_bind_groups(device, &sky);
        let mut enc = device.create_command_encoder(&Default::default());
        gi.encode(&mut enc, &bgs, PassWork { rooms: 1, traced: n, seeded: 0 }, None);
        queue.submit(std::iter::once(enc.finish()));
    }
    let w = gi.layout.width as usize;
    let all = tests::read_rows(device, queue, &gi._atlas, 0, gi.layout.faces_y0);
    // The texels of a tile that look each way: the octahedral map's corners, edges and middle.
    let m = IRR_N / 2;
    let looks = [(0, m), (IRR_N - 1, m), (m, 0), (m, IRR_N - 1), (0, 0), (m, m)];
    (0..n)
        .map(|p| {
            let o = gi.layout.irr_origin(p);
            let at = |(x, y): (u32, u32)| {
                let t = all[(o.1 + 1 + y) as usize * w + (o.0 + 1 + x) as usize];
                Vec3::new(t[0], t[1], t[2])
            };
            let d = gi.layout.depth_origin(p);
            let shut = all[(d.1 + 5) as usize * w + (d.0 + 5) as usize][2];
            ([at(looks[0]), at(looks[1]), at(looks[2]), at(looks[3]), at(looks[4]), at(looks[5])], shut)
        })
        .collect()
}

/// The probe of the room's lattice whose cell holds a place: 9 by 4 by 6 of them, each in the middle of its cell.
fn probe(at: Vec3) -> usize {
    let [x, y, z] = super::super::room_probes::probe_counts(ROOM, ProbeBudget::default().spacing_m);
    let cell = (at / ROOM * Vec3::new(x as f32, y as f32, z as f32)).as_uvec3();
    (cell.x + x * (cell.y + y * cell.z)) as usize
}

fn mean(p: &[Vec3; 6]) -> Vec3 {
    p.iter().sum::<Vec3>() / 6.0
}

/// A wall across the room keeps the lamp's light on its own side; a red cupboard throws red beside it and nothing else
/// does; it is darker under a table than over it; and a room with nothing in it is as bright as with the blocks off,
/// though each ray then asks one lamp and not all.
#[test]
#[ignore = "needs a GPU adapter; run explicitly: node scripts/lib-tests.js room_blocks_light_tests:: --ignored"]
fn things_block_and_colour_the_bounced_light() {
    let Some(gpu) = crate::renderer::test_gpu::open(crate::renderer::test_gpu::Ask::new("room blocks light test")) else {
        println!("no graphics card here: skipped");
        return;
    };
    let lamp = |x: f32, i: f32| RoomLight::point(Vec3::new(x, 2.6, 2.5), [1.0, 0.95, 0.9], i, 20.0);
    let lamps = [lamp(1.5, 10.0), lamp(3.0, 4.0)];
    let grey = [0.5; 3];
    let bare = lit(&gpu, &lamps, None);
    let empty = lit(&gpu, &lamps, Some(&[]));
    let (a, b) = [&bare, &empty].map(|l| l.iter().map(|p| mean(p).y).sum::<f32>() / l.len() as f32).into();
    println!("a bare room {a:.5}, the same with nothing in its blocks {b:.5}");
    assert!((b / a - 1.0).abs() < 0.03, "{a} and {b}");

    // A wall from floor to ceiling at x = 5.
    let walled = lit(&gpu, &lamps, Some(&[(Vec3::new(5.0, 0.0, 0.0), Vec3::new(5.12, 3.0, 5.0), grey)]));
    let behind = Vec3::new(6.5, 1.5, 2.5);
    let (was, is) = (mean(&bare[probe(behind)]).y, mean(&walled[probe(behind)]).y);
    println!("behind a wall: {is:.5} where {was:.5} was");
    assert!(is < 0.03 * was, "light through a wall: {is} of {was}");
    let before = Vec3::new(1.5, 1.5, 2.5);
    assert!(mean(&walled[probe(before)]).y > 0.9 * mean(&bare[probe(before)]).y, "the lamp's own side stays lit");

    // A red cupboard by the wall at x = 8, asked from half a metre before it.
    let red = lit(&gpu, &lamps, Some(&[(Vec3::new(6.2, 0.0, 0.5), Vec3::new(7.2, 2.2, 4.5), [0.6, 0.05, 0.05])]));
    let near = probe(Vec3::new(5.5, 1.5, 2.5));
    let hue = |l: &[[Vec3; 6]], side: usize| l[near][side].x / l[near][side].y;
    println!("beside a red cupboard: red over green {:.2} toward it, {:.2} away; {:.2} without", hue(&red, 1), hue(&red, 0), hue(&bare, 1));
    assert!(hue(&red, 1) > 1.6 * hue(&bare, 1) && hue(&red, 0) < 1.2 * hue(&bare, 0));

    // A table 2 m by 2 m, its top at 1 m, under the lamps.
    let table = lit(&gpu, &lamps, Some(&[(Vec3::new(1.0, 0.95, 1.5), Vec3::new(4.0, 1.0, 3.5), grey)]));
    let (under, over) = (probe(Vec3::new(2.5, 0.5, 2.5)), probe(Vec3::new(2.5, 1.5, 2.5)));
    println!("under a table, from above: {:.5} where {:.5} was; over it {:.5}", table[under][3].y, bare[under][3].y, table[over][3].y);
    assert!(table[under][3].y < 0.5 * bare[under][3].y && table[over][3].y > 0.8 * bare[over][3].y);
}

/// A probe inside a closed cupboard knows it is shut in, and every other knows it is not: before the cupboard, over it,
/// under a table. So the wall over a freezer is lit as the
/// room is.
#[test]
#[ignore = "needs a GPU adapter; run explicitly: node scripts/lib-tests.js room_blocks_light_tests:: --ignored"]
fn a_probe_inside_a_cupboard_knows_it() {
    let Some(gpu) = crate::renderer::test_gpu::open(crate::renderer::test_gpu::Ask::new("shut in probe test")) else {
        println!("no graphics card here: skipped");
        return;
    };
    let lamps = [RoomLight::point(Vec3::new(4.0, 2.6, 2.5), [1.0; 3], 10.0, 20.0)];
    // A freezer against the wall z = 0 round the two lower probes at x = 2.2, z = 0.4, and a table.
    let things = [
        (Vec3::new(1.8, 0.02, 0.02), Vec3::new(2.65, 1.65, 0.8), [0.7; 3]),
        (Vec3::new(5.0, 0.72, 1.5), Vec3::new(7.0, 0.76, 3.5), [0.5; 3]),
    ];
    let all = probes(&gpu, &lamps, Some(&things));
    let inside = [0.4, 1.1].map(|y| probe(Vec3::new(2.2, y, 0.4)));
    let shut = |x: f32, y: f32, z: f32| all[probe(Vec3::new(x, y, z))].1;
    println!("in the freezer {:.2} and {:.2}; over it {:.2}, before it {:.2}, beside it {:.2}, under the table {:.2}", all[inside[0]].1, all[inside[1]].1, shut(2.2, 1.9, 0.4), shut(2.2, 1.1, 1.2), shut(3.1, 0.4, 0.4), shut(6.0, 0.4, 2.5));
    assert!(inside.iter().all(|&k| all[k].1 > 0.8), "inside");
    let most = all.iter().enumerate().filter(|(k, _)| !inside.contains(k)).map(|(_, p)| p.1).fold(0.0, f32::max);
    assert!(most < 0.05, "a probe in the open thinks it is {most} shut in");
    // With nothing in the rooms' blocks no probe is.
    assert!(probes(&gpu, &lamps, None).iter().all(|p| p.1 == 0.0));
}
