//! The big leaves (renderer/big_leaves.rs): the shader reads and agrees with this file, a leaf out of view is not drawn, and a
//! nearer one is drawn finer.

use super::*;
use glam::Vec3;
use std::path::Path;

fn parts() -> LeavesAndArmor {
    let (it, wrong) = LeavesAndArmor::load(Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data")));
    assert!(wrong.is_empty(), "{wrong:?}");
    it
}

#[test]
fn big_leaves_the_shader_reads_and_counts_as_this_file_does() {
    let module = wgpu::naga::front::wgsl::parse_str(&source()).unwrap_or_else(|e| panic!("{}", e.emit_to_string(&source())));
    let mut v = wgpu::naga::valid::Validator::new(wgpu::naga::valid::ValidationFlags::all(), wgpu::naga::valid::Capabilities::all());
    v.validate(&module).unwrap_or_else(|e| panic!("{e:?}"));
    for line in [
        format!("const PIECES: u32 = {PIECES}u;"),
        format!("const LINES: u32 = {LINES}u;"),
        format!("const ACROSS: u32 = {ACROSS}u;"),
        format!("const CROWNS: u32 = {CROWNS}u;"),
        format!("const ROWS_BUNCH: f32 = {};", humanity_ship::leaves_and_armor::ROWS_BUNCH),
        format!("lines: array<Line, {}>", CROWNS * LINES),
        format!("glass: array<vec4<f32>, {GLASS}>"),
        "0.75 * pow(max(a, 1.0e-6), 1.35) + 0.25 * a * a".into(),
    ] {
        assert!(BODY.contains(&line), "the shader has no {line:?}");
    }
    // What the shader takes for `Leaves` is what is written into it.
    let told = module.types.iter().find(|(_, t)| t.name.as_deref() == Some("Leaves")).expect("its uniform").1;
    let wgpu::naga::TypeInner::Struct { span, .. } = told.inner else { panic!("not a struct") };
    assert_eq!(span as usize, TOLD);
}

/// The leaves of the ship lying along x, looked at from `eye` along -z.
fn seen_from(eye: Vec3, position: f64) -> BigLeaves {
    let mut camera = Camera::new();
    camera.position = eye;
    (camera.yaw, camera.pitch) = (0.0, 0.0);
    let mut b = BigLeaves::default();
    let parts = parts();
    b.set(&camera, 0.5 / 1400.0, &Stand { parts: &parts, ring_x: 0.0, to_render: Pose::NONE, position, lit: 1.0, clock_s: 1.8e9 });
    b
}

#[test]
fn big_leaves_are_drawn_when_seen_and_finer_when_near() {
    let far = seen_from(Vec3::new(0.0, 0.0, 150_000.0), 1.0);
    assert_eq!(far.drawn().0, 39, "all of them");
    assert!(far.levels[2].len() == 39 && far.keels.is_empty(), "as coarse as can be, without keels");
    assert_eq!(seen_from(Vec3::new(0.0, 0.0, -150_000.0), 1.0).drawn(), (0, 0), "behind the eye");
    let near = seen_from(Vec3::new(0.0, 0.0, 17_000.0), 1.0);
    assert!(!near.levels[0].is_empty() && !near.keels.is_empty() && near.drawn().0 <= 39);
    let told = near.told.expect("something to draw");
    assert!(near.lines.len() == CROWNS * LINES && near.lines.iter().all(|l| [l.now, l.before, l.size, l.keel].iter().flatten().all(|v| v.is_finite())), "every number is one");
    assert!((told.waves[3] as f64) < told.waves[0] as f64 * 1000.0, "the waves' clock is wrapped");
    assert!(told.crowns.iter().all(|c| (c.glass[GLASS - 1][3] - 1.0).abs() < 1.0e-5), "the colors' shares are all of it");
}
