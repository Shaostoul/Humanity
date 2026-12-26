//! The view from the star over the whole ship (ship_shade.rs): what it holds, how it measures, and that the shader reads it where it is.

use super::*;
use crate::renderer::local_shadows::{self, sphere_in, HEAD_ROWS};

fn full() -> ShadowLevel {
    let text = std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/data/gui/shadow_levels.json")).expect("the shipped levels");
    local_shadows::parse_levels(Some(&text)).into_iter().find(|l| l.id == local_shadows::DEFAULT_LEVEL).expect("the design's level")
}

fn ship() -> ShipShadeAsk {
    ShipShadeAsk { middle: Vec3::new(1_200.0, -5_300.0, 40_000.0), toward_star: Vec3::new(0.3, 0.2, 0.93), half_m: 17_000.0 }
}

/// Everything within half the ship's width of its middle is in it, whichever way it lies, nearer the star at a smaller depth; a pixel is
/// 17 m from outside and twice that from inside a ring.
#[test]
fn the_view_holds_the_whole_ship() {
    let (level, ask) = (full(), ship());
    let star = ask.toward_star.normalize();
    let got = view(&level, &ask, Vec3::ZERO, false).expect("a ship 40 km off");
    assert!((16.0..18.0).contains(&got.view.texel_m), "{} m a pixel", got.view.texel_m);
    assert_eq!(view(&level, &ask, Vec3::ZERO, true).expect("seen from a ring").view.tile * 2, got.view.tile);
    let depth = |p: Vec3| got.view.view_proj.project_point3(p).z;
    for out in [Vec3::X, Vec3::Y, Vec3::Z, star, star.any_orthonormal_vector()] {
        for p in [ask.middle + out * ask.half_m, ask.middle - out * ask.half_m] {
            assert!(sphere_in(&got.planes, p, 0.0), "{out} is in it");
            let at = got.view.view_proj.project_point3(p);
            assert!(at.abs().max_element() < 1.0 && at.z > 0.0, "{out} at {at}");
        }
    }
    // The depth is metres along the light.
    let (near, far) = (ask.middle + star * 10_000.0, ask.middle - star * 3_000.0);
    assert!(((depth(far) - depth(near)) * got.view.deep_m - 13_000.0).abs() < 1.0, "{} m", (depth(far) - depth(near)) * got.view.deep_m);
}

/// No star, no ship, one too far off to see its shade, or a level without the Sun's shadows: no view.
#[test]
fn there_is_no_view_where_there_is_nothing_to_shade() {
    let (level, ask) = (full(), ship());
    let none = |level: &ShadowLevel, ask: ShipShadeAsk, eye: Vec3| assert!(view(level, &ask, eye, false).is_none(), "{ask:?} from {eye}");
    none(&level, ShipShadeAsk { toward_star: Vec3::ZERO, ..ask }, Vec3::ZERO);
    none(&level, ShipShadeAsk { half_m: 0.0, ..ask }, Vec3::ZERO);
    none(&level, ShipShadeAsk { half_m: f32::NAN, ..ask }, Vec3::ZERO);
    none(&level, ask, ask.middle + Vec3::X * 42_000_000.0);
    none(&ShadowLevel { sun_tile: 0, ..level.clone() }, ask, Vec3::ZERO);
}

/// What the leaves write (`ship_metric`) and what a place asks with (the table's third row) are the same measure, and half floats hold it
/// finely enough for `SAME_M` over the whole ship.
#[test]
fn a_leaf_and_a_place_measure_alike() {
    let ask = ship();
    let got = view(&full(), &ask, Vec3::ZERO, false).expect("a view");
    let star = got.view.toward;
    let r = row(47, &got.view, ask.middle);
    assert_eq!((r[0], r[2]), (47.0, SAME_M));
    for (along, across) in [(12_000.0f32, 0.0f32), (-9_000.0, 6_000.0), (0.0, -16_000.0)] {
        let p = ask.middle - star * along + star.any_orthonormal_vector() * across;
        let (written, asked) = ((ask.middle - p).dot(star), r[3] - p.dot(star));
        assert!((written - along).abs() < 0.1 && (asked - along).abs() < 0.1, "{along}: written {written}, asked {asked}");
        // A half float keeps eleven digits of two.
        let step = 2f32.powi(written.abs().max(1.0).log2().floor() as i32 - 10);
        assert!(step <= SAME_M / 2.0, "{written} is held to {step} m");
    }
    assert!(ask.half_m * 1.5 < 65_504.0, "past what a half float holds");
}

/// What the star sees is drawn by the same text as the picture, with three lines said otherwise: each stands there once, and both
/// shaders are right after it. (The server's build has no shader checker.)
#[cfg(feature = "native")]
#[test]
fn the_star_stands_in_the_eyes_place() {
    use crate::renderer::{big_leaves, ship_outside, shader_loader::check_any};
    for (name, text) in [("the leaves", big_leaves::source()), ("the outside", ship_outside::source())] {
        for (eye, _) in big_leaves::EYE_AND_STAR {
            assert_eq!(text.matches(eye).count(), 1, "{name}: {eye}");
        }
    }
    for (name, text, want) in [("the leaves", big_leaves::shade_source(), "fs_through"), ("the outside", ship_outside::shade_source(), "vs_hoop")] {
        let entries = check_any(&text, &[]).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(entries.iter().any(|e| format!("{e:?}").contains(want)), "{name} have no {want}: {entries:?}");
        for eye in ["camera.view_proj * world", "taa_jitter(clip)"] {
            assert!(!text.contains(eye), "{name} still ask for {eye}");
        }
    }
}

/// The numbers the shaders have of their own are these, and the megashader asks for a place outside the rings, both where the eye's
/// views answer and where they do not.
#[test]
fn the_shader_reads_it_where_it_is() {
    let file = |f: &str| std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join(f)).unwrap_or_else(|e| panic!("{f}: {e}")).replace('\r', "");
    let part = file("assets/shaders/pbr/09-ship-shade.wgsl");
    assert!(part.contains(&format!("const SHIP_SHADE_ROW: u32 = {}u;", HEAD_ROWS - 1)), "the row is the head's last");
    assert!(part.contains(&format!("const SHIP_SUN_SLOPE: f32 = {};", local_shadows::SUN_SLOPE)));
    for other in ["camera.", "HAS_", "shadow_u", "g_"] {
        let code: String = part.lines().filter(|l| !l.trim_start().starts_with("//")).collect();
        assert!(!code.contains(other), "the hull's shader has no {other}");
    }
    let bindings = file("assets/shaders/pbr/00-bindings-vertex.wgsl");
    assert_eq!(bindings.matches("return with_ship_shade(").count(), 2);
    assert_eq!(std::mem::size_of::<Told>(), 112, "ship_view.wgsl's ShipView");
}
