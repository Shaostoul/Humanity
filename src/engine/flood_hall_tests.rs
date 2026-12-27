//! The flood hall's own parts: how it gets up to speed, what a look at it meets, and what it is built of.

use super::*;

fn shipped() -> Def {
    Def::parse(humanity_core::embedded_data::WATER_FLOOD_RON).expect("the shipped file reads")
}

/// It takes as long as its file says to turn as fast as the ring, never overshoots, and says how fast that grew.
#[test]
fn it_gets_up_to_speed_as_its_file_says() {
    let d = shipped();
    let full = Now::turning_for(G, 2286.0);
    let dt = 1.0 / 60.0;
    let (mut turns, mut s) = (0.0, 0.0);
    while turns < full && s < 100.0 {
        let step;
        (turns, step) = toward(turns, full, full / d.spin_up_s * dt);
        assert!(step >= 0.0 && turns <= full);
        s += dt;
    }
    assert!((s - d.spin_up_s).abs() < 0.1, "{s} s");
    assert_eq!(toward(full, full, 1.0), (full, 0.0));
    assert!(toward(full, 0.0, 0.001).1 < 0.0);
}

#[test]
fn a_look_meets_the_room_or_goes_by_it() {
    let (lo, hi) = (Vec3::ZERO, Vec3::new(2.7, 2.4, 5.0));
    let from = Vec3::new(4.7, 1.6, 2.0);
    assert!(meets(from, Vec3::NEG_X, lo, hi).is_some_and(|m| (m - 2.0).abs() < 1.0e-5));
    assert_eq!(meets(from, Vec3::X, lo, hi), None);
    assert_eq!(meets(from, Vec3::new(-0.1, 0.0, 1.0).normalize(), lo, hi), None);
    assert_eq!(meets(Vec3::new(1.0, 1.0, 1.0), Vec3::Z, lo, hi), Some(0.0), "from inside");
}

/// Every pane stands outside the water, every bar where it should: the pipe reaches its own end, and all faces look
/// outward.
/// Seen red 2026-12-24 with each block placed by its middle, while its mesh stands on its foot: "assertion failed:
/// floor.0.iter().all(|v| v.position[1] < -half.y + 1.0e-4)".
#[test]
fn the_glass_is_round_the_water_and_the_pipe_ends_where_it_pours() {
    let d = shipped();
    let half = d.size() * 0.5;
    let [dark, floor, glass] = shapes(&d);
    for (name, (v, i)) in [("dark", &dark), ("floor", &floor), ("glass", &glass)] {
        for t in i.chunks_exact(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|k| Vec3::from(v[k as usize].position));
            let n = (b - a).cross(c - a);
            assert!(n.length() < 1.0e-9 || n.normalize().dot(Vec3::from(v[t[0] as usize].normal)) > 0.7, "a face of the {name} looks inward");
        }
    }
    let inside = |p: Vec3| (p.abs() - half).max_element() < -1.0e-4;
    assert!(!glass.0.iter().any(|v| inside(v.position.into())), "a pane is in the water");
    assert!(floor.0.iter().all(|v| v.position[1] < -half.y + 1.0e-4));
    let end = Vec3::from(d.pipe.at) - half;
    let near = dark.0.iter().map(|v| Vec3::from(v.position).distance(end)).fold(f32::MAX, f32::min);
    assert!(near < 1.0e-3, "the pipe ends {near} m from where it pours");
}
