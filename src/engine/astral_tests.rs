//! Out of one's body and home again, in the whole game without a window (engine/sim_verbs.rs): the body stays, the ghost flies, and
//! whatever happens to the body brings it back.

use super::*;
use crate::engine::sim_verbs::Session;

const SHIPPED: &str = humanity_core::embedded_data::GUI_ASTRAL_PROJECTION_RON;

fn tuning() -> Tuning {
    Tuning::parse(SHIPPED).expect("the shipped file reads")
}

/// Somebody at home, in a world of their own.
fn at_home() -> Session {
    let mut s = Session::boot(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the homestead entered");
    s.step_for(0.1);
    s
}

/// The same, out of their body.
fn out_of_it() -> Session {
    let mut s = at_home();
    assert!(leave(&mut s.state), "nothing keeps them in their body");
    s
}

/// One frame of `dt` seconds: the world's step, then the ghost.
fn frame(s: &mut Session, dt: f64) {
    s.step_for(dt);
    s.state.clock.raw_dt = dt as f32;
    run(&mut s.state);
}

/// Seen red (2026-12-26) with a leash of a million kilometres let through: "called `Result::unwrap_err()` on an `Ok` value"
#[test]
fn the_shipped_file_reads_and_a_leash_too_long_is_refused() {
    let t = tuning();
    assert!(t.leash_m >= 1000.0, "a ghost that gets nowhere");
    assert!(Tuning::parse(&SHIPPED.replacen("leash_m: 10000.0", "leash_m: 9000000.0", 1)).unwrap_err().contains("leash_m"));
    assert!(Tuning::parse(&SHIPPED.replacen("dims_s: 0.7", "dims_s: 0.1", 1)).unwrap_err().contains("dims_s"), "quicker is a flicker");
}

/// THE BODY STAYS AND THE GHOST FLIES: with a key held for two seconds the ghost is metres off, and what the game reads as the
/// player, their eye and the way they face, has not moved.
///
/// Seen red (2026-12-26) with the body moved along: "the body went from [31.675, 1.7, 35.3] to [29.693249, 1.6900042, 35.05]"
#[test]
fn the_ghost_flies_and_the_body_stays() {
    let mut s = out_of_it();
    let (body, looks) = (s.state.eye_home(), s.state.camera.forward());
    s.state.controller.apply_action(GA::MoveForward, true);
    for _ in 0..40 {
        frame(&mut s, 0.05);
    }
    let state = &s.state;
    assert!(state.eye_home().distance(body) < 0.02, "the body went from {body} to {}", state.eye_home());
    assert!(state.camera.forward().dot(looks) > 0.9999, "and turned");
    let off = state.camera.seen_from().distance(state.camera.position);
    assert!((3.0..12.0).contains(&off), "the ghost is {off} m away after two seconds");
    let told = state.ghost.told.as_ref().expect("the ghost is there to be drawn");
    assert!(told.pace > 0.1 && told.there > 0.9 && told.sleeper.is_none(), "{told:?}");
    assert!((state.gui_state.world.astral.off_m - off).abs() < 0.01);
}

/// ITS KEY ASKS, and the answers do what they say: Escape keeps flying, Now is back at once, and it does not walk on by itself.
///
/// Seen red (2026-12-26) with a key that never asks: "and then asks"
#[test]
fn the_key_asks_how_to_go_back() {
    let mut s = at_home();
    assert!(key(&mut s.state, &[GA::LeaveBody], true, false) && s.state.astral.is_some(), "the key leaves the body");
    frame(&mut s, 0.05);
    assert!(key(&mut s.state, &[GA::LeaveBody], true, false) && s.state.gui_state.world.astral.asks, "and then asks");
    assert!(key(&mut s.state, &[GA::MenuBack], true, false) && !s.state.gui_state.world.astral.asks && s.state.astral.is_some(), "Escape flies on");
    assert!(key(&mut s.state, &[GA::Interact], true, false), "a ghost's hands take hold of nothing");
    assert!(!key(&mut s.state, &[GA::MenuBack], true, false), "the menu opens as ever");
    s.state.gui_state.world.astral.answer = Some(Answer::Now);
    frame(&mut s, 0.05);
    assert!(s.state.astral.is_none() && s.state.camera.photo.is_none() && s.state.controller.photo.is_none(), "back at once");
    assert!(!s.state.gui_state.world.astral.out);
}

/// PULLED BACK, IT GLIDES: from where it is to its body with no jump on the way and no whirl, first looking at its body and in the end
/// the way its body looks.
///
/// Seen red (2026-12-26) with the first turn away from the body: "half way it looks at its body"
#[test]
fn the_way_home_is_one_smooth_glide() {
    let (from, look, body) = (Vec3::new(30.0, 12.0, -40.0), Vec3::X, Vec3::NEG_Z);
    let whole = tuning().back_s;
    let at = |i: u32| on_the_way(from, look, body, whole * i as f32 / 200.0, whole);
    assert!(at(0).0.distance(from) < 1e-3 && at(0).1.dot(look) > 0.999);
    assert!(at(200).0.length() < 1e-3 && at(200).1.dot(body) > 0.999, "{:?}", at(200));
    assert!(at(90).1.dot(-from.normalize()) > 0.99, "half way it looks at its body");
    for i in 0..200 {
        let ((a, la), (b, lb)) = (at(i), at(i + 1));
        assert!(b.length() <= a.length() + 1e-4 && a.distance(b) < 0.02 * from.length(), "a jump at {i}: {a} to {b}");
        assert!(la.dot(lb) > 5.0_f32.to_radians().cos(), "a whirl at {i}: {la} to {lb}");
    }
}

/// WHAT HAPPENS TO THE BODY BRINGS IT BACK: a hurt, bad air, being moved; and nothing does while it is well.
///
/// Seen red (2026-12-26) with a hurt a hundred times as deep asked for: "assertion `left == right` failed"
#[test]
fn a_hurt_body_pulls_its_ghost_back() {
    let t = tuning();
    assert_eq!(t.pulls(0.0, 1.0, 0.02), None);
    assert_eq!(t.pulls(t.hurt, 1.0, 0.0), Some(Why::Hurt));
    assert_eq!(t.pulls(0.0, t.air_left * 0.9, 0.0), Some(Why::Air));
    assert_eq!(t.pulls(0.0, 1.0, t.moved_m), Some(Why::Moved));
    let mut s = out_of_it();
    for _ in 0..10 {
        frame(&mut s, 0.05);
    }
    assert!(s.state.astral.as_ref().is_some_and(|o| o.home.is_none()), "a body at home is well");
    for (h, _) in s.state.game_world.world.query_mut::<(&mut Health, &Controllable)>() {
        h.current -= 0.3 * h.max;
    }
    frame(&mut s, 0.05);
    assert!(s.state.astral.as_ref().is_some_and(|o| o.home.is_some()), "it is on its way home");
    for _ in 0..((t.back_s / 0.05) as u32 + 2) {
        frame(&mut s, 0.05);
    }
    assert!(s.state.astral.is_none(), "and there");
}

/// THE BODY BROUGHT stands where the ghost was, looking as it did; and its ghost stays where it is when the body rides on.
///
/// Seen red (2026-12-26) with the body left where it was: "at [32.675, 1.7, 35.3], not [35.675, 2.2, 32.3]"
#[test]
fn the_body_is_brought_to_the_ghost() {
    let mut s = out_of_it();
    let there = {
        let state = &mut s.state;
        let view = state.camera.photo.as_mut().expect("out");
        (view.offset, view.yaw) = (Vec3::new(4.0, 0.5, -3.0), 1.0);
        let was = state.camera.seen_from();
        left_behind(&mut state.camera, Vec3::X);
        state.camera.position += Vec3::X;
        assert!(state.camera.seen_from().distance(was) < 1e-4, "the tram took the ghost along");
        state.seen_from_home()
    };
    let look = s.state.camera.view_dir();
    bring_body(&mut s.state);
    assert!(s.state.astral.is_none() && s.state.eye_home().distance(there) < 0.01, "at {}, not {there}", s.state.eye_home());
    assert!(s.state.camera.forward().dot(look) > 0.999, "it looks {} and the ghost looked {look}", s.state.camera.forward());
}
