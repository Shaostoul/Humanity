//! The order see-through things are drawn in (renderer/see_through.rs).

use super::*;
use glam::Quat;

/// A flat pane from `low` to `high` (one of the three axes the same in both), as its two triangles, facing `toward`.
fn flat(out: &mut (Vec<Vertex>, Vec<u32>), low: Vec3, high: Vec3, toward: Vec3) {
    let thin = if low.x == high.x { 0 } else if low.y == high.y { 1 } else { 2 };
    let (u, v) = ((thin + 1) % 3, (thin + 2) % 3);
    let corner = |a: bool, b: bool| {
        let mut p = low;
        p[u] = if a { high[u] } else { low[u] };
        p[v] = if b { high[v] } else { low[v] };
        p
    };
    let first = out.0.len() as u32;
    for p in [corner(false, false), corner(true, false), corner(true, true), corner(false, true)] {
        out.0.push(Vertex { position: p.to_array(), normal: toward.to_array(), uv: [0.0; 2] });
    }
    let front = [0, 1, 2, 0, 2, 3];
    let along = Vec3::AXES[thin].dot(toward) > 0.0;
    out.1.extend(front.chunks(3).flat_map(|t| if along { [t[0], t[1], t[2]] } else { [t[0], t[2], t[1]] }).map(|i| first + i));
}

/// A mesh with no buffers behind it worth reading: only its size and its panes count here.
fn mesh(gpu: &wgpu::Device, (v, i): &(Vec<Vertex>, Vec<u32>)) -> Mesh {
    Mesh::see_through(gpu, v, i)
}

fn at(mesh: usize, position: Vec3) -> RenderObject {
    RenderObject { fade: 0.0, position, rotation: Quat::IDENTITY, scale: Vec3::ONE, mesh, material: 0 }
}

#[test]
fn a_mesh_is_cut_into_flat_panes_with_every_triangle_once() {
    // A wall of glass 9 m long in three sheets, a slab 2 cm thick, so three faces each way.
    let mut g = (Vec::new(), Vec::new());
    for k in 0..3 {
        let (x, z) = (k as f32 * 3.0, 5.0);
        flat(&mut g, Vec3::new(x, 0.0, z), Vec3::new(x + 3.0, 2.5, z), Vec3::NEG_Z);
        flat(&mut g, Vec3::new(x, 0.0, z + 0.02), Vec3::new(x + 3.0, 2.5, z + 0.02), Vec3::Z);
    }
    let (sorted, cut) = panes(&g.0, &g.1);
    assert_eq!(cut.len(), 6, "{cut:?}");
    assert!(cut.iter().all(|p| p.high.z - p.low.z < 0.001 && p.high.x - p.low.x < 3.01), "each is one flat sheet: {cut:?}");
    let triples = |i: &[u32]| { let mut t: Vec<[u32; 3]> = i.chunks(3).map(|c| [c[0], c[1], c[2]]).collect(); t.sort(); t };
    assert_eq!(triples(&sorted), triples(&g.1), "every triangle, once, turned the way it was");
    let mut next = 0;
    for p in &cut {
        assert_eq!(p.first, next, "the panes follow each other with no gap");
        next += p.count;
    }
    assert_eq!(next as usize, g.1.len());
}

#[test]
fn the_farthest_is_drawn_first_whatever_the_list_says() {
    let Some(gpu) = crate::renderer::test_gpu::open(crate::renderer::test_gpu::Ask::new("see-through order")) else {
        println!("no GPU adapter; skipping the see-through order test");
        return;
    };
    let device = &gpu.device;
    // One home's windows, two of them in line with the eye, 4 m and 9 m ahead: one mesh.
    let mut windows = (Vec::new(), Vec::new());
    flat(&mut windows, Vec3::new(-1.0, 0.0, 4.0), Vec3::new(1.0, 2.0, 4.0), Vec3::NEG_Z);
    flat(&mut windows, Vec3::new(-1.0, 0.0, 9.0), Vec3::new(1.0, 2.0, 9.0), Vec3::NEG_Z);
    // A tent's film between them, and a long glass wall in front of it all whose middle is 14 m to the side.
    let mut film = (Vec::new(), Vec::new());
    flat(&mut film, Vec3::new(-0.5, 0.0, 0.0), Vec3::new(0.5, 2.0, 0.0), Vec3::NEG_Z);
    let mut wall = (Vec::new(), Vec::new());
    flat(&mut wall, Vec3::new(-1.0, 0.0, 2.0), Vec3::new(29.0, 3.0, 2.0), Vec3::NEG_Z);
    let meshes = [mesh(device, &windows), mesh(device, &film), mesh(device, &wall)];
    // Listed the wrong way round: the wall, the windows, the film.
    let list = [at(2, Vec3::ZERO), at(0, Vec3::ZERO), at(1, Vec3::new(0.0, 0.0, 6.0))];
    let get = |o: &RenderObject| meshes.get(o.mesh);
    let eye = Vec3::new(0.0, 1.6, 0.0);
    let drawn = order(&list, eye, false, get);
    let far: Vec<f32> = drawn.iter().map(|p| (p.far * 10.0).round() / 10.0).collect();
    assert_eq!(drawn.iter().map(|p| p.object).collect::<Vec<_>>(), [1, 2, 1, 0], "the far window, the film, the near window, the wall: {drawn:?}");
    assert_eq!(far, [9.0, 6.0, 4.0, 2.0]);
    // From the other side it is the other way round.
    let back = order(&list, Vec3::new(0.0, 1.6, 12.0), false, get);
    assert_eq!(back.iter().map(|p| p.object).collect::<Vec<_>>(), [0, 1, 2, 1], "{back:?}");
    // The same home turned a quarter and set down elsewhere: the same order for an eye that moved with it.
    let (turn, to) = (Quat::from_rotation_y(1.2), Vec3::new(300.0, 40.0, -80.0));
    let moved: Vec<RenderObject> = list.iter().map(|o| RenderObject { fade: 0.0, position: to + turn * o.position, rotation: turn, scale: o.scale, mesh: o.mesh, material: 0 }).collect();
    assert_eq!(order(&moved, to + turn * eye, false, get).iter().map(|p| p.object).collect::<Vec<_>>(), [1, 2, 1, 0]);
    // As listed: each mesh whole, in the list's order.
    let listed = order(&list, eye, true, get);
    assert_eq!(listed.iter().map(|p| (p.object, p.count)).collect::<Vec<_>>(), [(0, 6), (1, 12), (2, 6)]);
    // Every index is drawn once however it is cut, and far off a mesh stays whole.
    let count = |d: &[Piece]| d.iter().map(|p| p.count).sum::<u32>();
    assert_eq!((count(&drawn), count(&back)), (24, 24));
    assert_eq!(order(&list, Vec3::new(0.0, 0.0, -200.0), false, get).len(), 3);
}

#[test]
fn a_dense_mesh_is_left_as_it_was() {
    let mut g = (Vec::new(), Vec::new());
    for k in 0..600 {
        let z = k as f32;
        flat(&mut g, Vec3::new(0.0, 0.0, z), Vec3::new(1.0, 1.0, z), Vec3::Z);
    }
    let (sorted, cut) = panes(&g.0, &g.1);
    assert!(cut.is_empty() && sorted == g.1, "six hundred separate sheets are one draw, not six hundred");
}
