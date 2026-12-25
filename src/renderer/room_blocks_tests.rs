//! What stands in a room, as blocks: how a mesh becomes spots, and what is kept of them. The light itself is asked for on
//! a graphics card in room_blocks_light_tests.rs.

use super::*;

const FILE_TEXT: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/lighting/room_things.ron"));
const WGSL: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/room_blocks.wgsl"));

/// A box between two corners, as a mesh's vertices and indices.
pub(crate) fn boxed(lo: Vec3, hi: Vec3) -> (Vec<Vertex>, Vec<u32>) {
    let (mut v, mut i) = (Vec::new(), Vec::new());
    for axis in 0..3 {
        for end in [lo, hi] {
            let base = v.len() as u32;
            for (a, b) in [(0, 0), (1, 0), (1, 1), (0, 1)] {
                let mut p = end;
                p[(axis + 1) % 3] = if a == 0 { lo } else { hi }[(axis + 1) % 3];
                p[(axis + 2) % 3] = if b == 0 { lo } else { hi }[(axis + 2) % 3];
                v.push(Vertex { position: p.to_array(), normal: [0.0; 3], uv: [0.0; 2] });
            }
            i.extend([0, 1, 2, 0, 2, 3].map(|k| base + k));
        }
    }
    (v, i)
}

fn shape(lo: Vec3, hi: Vec3) -> Shape {
    let (v, i) = boxed(lo, hi);
    shape_of(&v, &i, crate::renderer::mesh::bounding_sphere(&v))
}

fn area(s: &[Spot]) -> f32 {
    s.iter().map(|s| Vec3::from(s.face).length()).sum()
}

/// A box of any size has all its surface in its spots, none of it off the box, and no gap wider than a block.
#[test]
fn a_box_is_all_there_at_any_size() {
    let Shape::Faces(faces) = shape(Vec3::splat(-0.5), Vec3::splat(0.5)) else { panic!("a cube keeps its 12 triangles") };
    for size in [Vec3::ONE, Vec3::new(2.0, 0.8, 0.05), Vec3::new(5.0, 2.4, 0.6)] {
        let got = spots(faces.iter().map(|f| (f.map(|p| p * size), 0)), CELL_M);
        let whole = 2.0 * (size.x * size.y + size.y * size.z + size.z * size.x);
        assert!((area(&got) / whole - 1.0).abs() < 1.0e-3, "{size}: {} of {whole} square metres", area(&got));
        for s in &got {
            let out = (Vec3::from(s.at).abs() - size * 0.5).max_element();
            assert!(out.abs() < 1.0e-4, "{size}: a spot {out} m off the surface");
        }
        // Along the top's middle line every block has one.
        for k in 0..(size.x / BLOCK_M) as i32 {
            let x = -size.x * 0.5 + (k as f32 + 0.5) * BLOCK_M;
            let near = got.iter().filter(|s| s.face[1].abs() > 0.0 && (s.at[0] - x).abs() <= BLOCK_M * 0.5 && s.at[1] > 0.0).count();
            assert!(near > 0, "{size}: nothing on top at {x}");
        }
    }
}

/// A mesh of many triangles is spots at once, few of them and with all its surface; a building is none.
#[test]
fn a_ball_is_a_few_spots_and_a_building_is_none() {
    let (n, r) = (60u32, 0.4f32);
    let at = |i: u32, j: u32| {
        let (a, b) = (i as f32 / n as f32 * std::f32::consts::PI, j as f32 / n as f32 * std::f32::consts::TAU);
        Vertex { position: [r * a.sin() * b.cos(), r * a.cos(), r * a.sin() * b.sin()], normal: [0.0; 3], uv: [0.0; 2] }
    };
    let v: Vec<Vertex> = (0..=n).flat_map(|i| (0..=n).map(move |j| (i, j))).map(|(i, j)| at(i, j)).collect();
    let i: Vec<u32> = (0..n).flat_map(|i| (0..n).map(move |j| i * (n + 1) + j)).flat_map(|k| [k, k + 1, k + n + 1, k + 1, k + n + 2, k + n + 1]).collect();
    let Shape::Spots(s) = shape_of(&v, &i, crate::renderer::mesh::bounding_sphere(&v)) else { panic!("7,200 triangles are spots") };
    let whole = 4.0 * std::f32::consts::PI * r * r;
    assert!(s.len() < 700 && (area(&s) / whole - 1.0).abs() < 0.05, "{} spots, {} of {whole} square metres", s.len(), area(&s));
    // Looked at more coarsely it is still all there.
    let coarse = some_of(7200, 900, CELL_M, |t| ([0, 1, 2].map(|k| Vec3::from(v[i[t * 3 + k] as usize].position)), 0));
    assert!((area(&coarse) / whole - 1.0).abs() < 0.08, "{} of {whole}", area(&coarse));
    assert!(matches!(shape(Vec3::ZERO, Vec3::new(20.0, 3.0, 20.0)), Shape::None), "a building");
}

/// A person's spots each hang on the joint that moves them most.
#[test]
fn a_persons_spots_follow_their_joints() {
    use humanity_core::skin_data::{SkinnedModelData, SkinnedPrimitiveData};
    let (v, i) = boxed(Vec3::new(-0.2, 0.0, -0.1), Vec3::new(0.2, 1.7, 0.1));
    let vertices = v
        .iter()
        .map(|v| {
            let high = v.position[1] > 1.0;
            humanity_core::vertex::SkinnedVertex { position: v.position, normal: v.normal, uv: v.uv, joints: [3, 7, 0, 0], weights: if high { [10_000, 55_535, 0, 0] } else { [65_535, 0, 0, 0] } }
        })
        .collect();
    let model = SkinnedModelData { primitives: vec![SkinnedPrimitiveData { material: String::new(), vertices, indices: i, morphs: Vec::new() }], ..Default::default() };
    let s = person_shape(&model);
    assert!(s.len() > 20 && s.len() < 200, "{} spots", s.len());
    assert!(s.iter().all(|s| s.joint == 3 || s.joint == 7) && s.iter().any(|s| s.joint == 7));
    assert!((area(&s) - 2.0 * (0.4 * 1.7 + 1.7 * 0.2 + 0.2 * 0.4)).abs() < 0.02, "{} square metres", area(&s));
}

/// The shader's numbers are this file's, the shipped file reads and a bad one is refused.
#[test]
fn the_shader_and_the_file_agree_with_this() {
    assert!(WGSL.contains(&format!("const GI_BLOCK_M: f32 = {BLOCK_M};")));
    assert!(WGSL.contains(&format!("const GI_BLOCKS: vec3<u32> = vec3<u32>({}u, {}u, {}u);", BLOCKS[0], BLOCKS[1], BLOCKS[2])));
    // The longest way through the grid is within the loop's steps.
    assert!(BLOCKS.iter().sum::<u32>() <= 224 && WGSL.contains("k < 224u"));
    assert!(COUNT % 64 == 0 && COUNT / 64 <= 65_535 && RUNS <= 65_535 && THINGS < 65_536);
    let t = Tuning::parse(FILE_TEXT).expect("the shipped file");
    assert!(t.wall_m < BLOCK_M && t.lamp_m > 0.0);
    assert!(Tuning::parse(&FILE_TEXT.replace("wall_m: 0.15", "wall_m: 0.0")).is_err());
    assert_eq!(picture_mean(&[255, 0, 0, 255].repeat(5000)), Some([1.0, 0.0, 0.0]));
    assert_eq!(picture_mean(&[255, 0, 0, 255, 0, 255, 0, 0].repeat(40)), Some([1.0, 0.0, 0.0]), "the air between leaves has no colour");
    assert_eq!(picture_mean(&[]), None);
}

/// A mesh is copied to the graphics card once, however often it is drawn; with reuse off every frame, and afresh once
/// there is no room left.
#[cfg(feature = "native")]
#[test]
fn spots_are_copied_once_and_again_when_reuse_is_off() {
    let Some(gpu) = crate::renderer::test_gpu::open(crate::renderer::test_gpu::Ask::new("room blocks test")) else {
        println!("no graphics card here: skipped");
        return;
    };
    let mut b = crate::renderer::room_probes_gpu::RoomGi::new(&gpu.device).blocks;
    b.on = true;
    let chair = shape(Vec3::ZERO, Vec3::splat(0.5));
    let put = |b: &mut RoomBlocks, id: usize, serial: u64, size: f32| b.put(id, serial, &chair, (Vec3::ZERO, glam::Quat::IDENTITY, Vec3::splat(size)), [0.5; 3]);
    b.begin(Vec3::ZERO, Vec3::ZERO, true);
    put(&mut b, 1, 1, 1.0);
    let once = b.new.len();
    put(&mut b, 1, 1, 1.0);
    assert!(once > 0 && b.new.len() == once && b.things.len() == 2, "the same chair twice");
    put(&mut b, 1, 1, 2.0);
    assert!(b.new.len() > once, "a larger one has spots of its own");
    let (used, runs) = (b.used, b.runs.len());
    b.begin(Vec3::ZERO, Vec3::ZERO, true);
    put(&mut b, 1, 1, 1.0);
    assert!(b.new.is_empty() && b.used == used && runs > b.runs.len(), "nothing new the next frame");
    put(&mut b, 1, 2, 1.0);
    assert_eq!(b.new.len(), once, "another mesh in its place");
    b.begin(Vec3::ZERO, Vec3::ZERO, false);
    put(&mut b, 1, 2, 1.0);
    assert!(b.new.len() == once && b.new_at == 0, "with reuse off it is copied again");
    // No room: left out for this frame, and everything afresh the next.
    b.begin(Vec3::ZERO, Vec3::ZERO, true);
    b.used = SPOTS - PEOPLE_SPOTS;
    put(&mut b, 9, 1, 1.0);
    assert!(b.things.is_empty() && b.full);
    b.begin(Vec3::ZERO, Vec3::ZERO, true);
    put(&mut b, 9, 1, 1.0);
    assert!(b.things.len() == 1 && b.new_at == 0);
}

/// The grid's blocks stay where they are in the home while the eye walks, and what it holds is what reaches into it.
#[cfg(feature = "native")]
#[test]
fn the_grid_stays_put_in_the_home() {
    let Some(gpu) = crate::renderer::test_gpu::open(crate::renderer::test_gpu::Ask::new("room blocks grid test")) else {
        println!("no graphics card here: skipped");
        return;
    };
    let mut b = crate::renderer::room_probes_gpu::RoomGi::new(&gpu.device).blocks;
    let off = Vec3::new(3.3, -1.1, 0.7);
    for k in 0..20 {
        let eye = Vec3::new(0.07 * k as f32, 1.6, -0.03 * k as f32);
        b.begin(eye, off, true);
        let c = (b.corner - off) / BLOCK_M;
        assert!((c - c.round()).abs().max_element() < 1.0e-3, "a block's edge at {c}");
        assert!(b.holds(eye, 0.5) && b.holds(b.corner - Vec3::X * 0.4, 0.5));
        assert!(!b.holds(b.corner - Vec3::X * 0.6, 0.5) && !b.holds(eye, 0.01) && !b.holds(eye, 9.0));
    }
}
