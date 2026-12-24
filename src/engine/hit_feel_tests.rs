//! How a hit reaches the person (engine/hit_feel.rs): the mark on the right side of the screen, a body
//! that leans and falls about its feet, and punches of the shipped bodies that land when they are heard.

use super::*;

/// THE MARK IS ON THE SIDE IT CAME FROM, whichever way you look and whichever way the ship is turned:
/// ahead at the top, then round to the right.
/// RED 2026-12-23 with ahead and right changed over: "yaw 0: 90 0 180 -90".
#[test]
fn a_mark_turns_with_the_view() {
    let mut camera = crate::renderer::camera::Camera::new();
    for yaw in [0.0_f32, 1.0, -2.5] {
        camera.yaw = yaw;
        let (ahead, right) = (camera.up.cross(camera.right()), camera.right());
        assert!(ahead.distance(Vec3::new(camera.forward().x, 0.0, camera.forward().z).normalize()) < 1e-4, "ahead is the way you look, along the floor");
        for turn in [Quat::IDENTITY, Quat::from_rotation_y(2.0)] {
            let at = |to: Vec3| mark(&Mark { toward: turn.inverse() * to, strength: 0.5, what: What::Taken }, turn, ahead, right).bearing.to_degrees();
            assert!(at(ahead).abs() < 0.1 && (at(right) - 90.0).abs() < 0.1 && (at(-right) + 90.0).abs() < 0.1 && at(-ahead).abs() > 179.0, "yaw {yaw}: {} {} {} {}", at(ahead), at(right), at(-right), at(-ahead));
        }
    }
}

/// A BODY FALLS OVER, IT DOES NOT SNAP, and lies on the floor: its lowest corner is at its feet's height
/// once it is down. One that is struck leans the way the blow goes and gets lighter, and with Reduce
/// motion it does neither lean nor fall slowly; it still gets lighter.
/// RED 2026-12-23 with the body not raised as it falls: "it lies on the floor: -0.36".
#[test]
fn a_body_leans_and_falls_about_its_feet() {
    let side = 0.8;
    let at = |t: f32| body_now(side, [0.2; 3], Some(t), None, 0.0, false);
    let turned = |b: &BodyNow| b.roll.to_axis_angle().1.to_degrees();
    assert!(turned(&at(0.0)) < 0.1 && (1.0..89.0).contains(&turned(&at(FALL_S * 0.6))) && (turned(&at(FALL_S)) - 90.0).abs() < 0.1 && (turned(&at(9.0)) - 90.0).abs() < 0.1);
    let down = at(FALL_S);
    // The body is drawn 0.9 of its side wide (frame_lists_world.rs), about its feet.
    let lowest = [-0.45, 0.45].map(|x| (down.roll * Vec3::new(x * side, 0.0, 0.0)).y + down.up_m).into_iter().fold(f32::MAX, f32::min);
    assert!(lowest.abs() < 0.01, "it lies on the floor: {lowest}");

    let lean = Some((Vec3::NEG_Z, 0.25));
    let struck = body_now(side, [0.2; 3], None, lean, 0.35, false);
    let top = struck.lean * Vec3::Y;
    assert!((top - Vec3::new(0.0, 0.25_f32.cos(), -0.25_f32.sin())).length() < 1e-4, "it leans the way the blow goes: {top}");
    assert!(struck.tint[0] > 0.2 && struck.tint[0] < 1.0 && struck.up_m == 0.0);
    let still = body_now(side, [0.2; 3], None, lean, 0.35, true);
    assert!(still.lean == Quat::IDENTITY && still.tint == struck.tint);
    assert!((turned(&body_now(side, [0.2; 3], Some(0.0), None, 0.0, true)) - 90.0).abs() < 0.1, "down at once");
}

/// NO MORE THAN THREE FLASHES A SECOND, however fast the blows come: more can give somebody a seizure.
/// Four bodies struck in turn five and a half times a second, with the count the whole screen shares.
/// RED 2026-12-23 with its answer not heeded: six in one second, 54 in ten.
#[test]
fn blows_never_flash_more_than_three_times_a_second() {
    let file = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/combat/hit_feel.ron");
    let data = HitFeel::from_ron(&std::fs::read(file).unwrap()).unwrap();
    let mut world = hecs::World::new();
    let all: Vec<hecs::Entity> = (0..4).map(|_| world.spawn(())).collect();
    let mut guard = crate::renderer::flash_guard::FlashGuard::new();
    let mut feel = humanity_systems::hit_feel::Feel::default();
    let (mut began, mut was) = (Vec::new(), [0.0_f32; 4]);
    for i in 0..600 {
        if i % 11 == 0 {
            feel.take(vec![Hit { from: Some(Vec3::ZERO), share: 0.1, struck: Some(all[(i / 11) % 4]), ..Hit::new(What::Given, Vec3::NEG_Z) }], &data, Vec3::ZERO);
        }
        feel.step(1.0 / 60.0, &data, false, |_| None, || guard.ask(i as f64 / 60.0));
        for (body, was) in all.iter().zip(&mut was) {
            let now = feel.lighter(*body);
            if now > *was {
                began.push(i);
            }
            *was = now;
        }
    }
    let most = began.iter().map(|b| began.iter().filter(|c| (*b..*b + 60).contains(c)).count()).max().unwrap_or(0);
    assert_eq!(most, 2, "in a second; {} in ten", began.len());
}
