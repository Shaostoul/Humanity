//! The Maps camera's tests (Maps increment 1, docs/design/maps-zoom-to-anything.md,
//! increment 1's Proof). Each was seen red first; what broke it and what it
//! said is in its comment.

use super::*;
use crate::gui::pages::maps::flight::fly_path;
use crate::gui::state_types::MapHull;
use humanity_ship::station::orbit;

/// A feed for the shipped home station at game second `t` (the default
/// 24-hour day), placed exactly the way the frame loop places it
/// (`orbit::propagate` of `over_its_longitude`, `orbit::attitude_round_earth`), shifted
/// by `origin` (to put the whole thing 1 AU out).
pub(crate) fn feed_at(t: f64, origin: DVec3) -> MapSelf {
    let def = humanity_ship::station::default_home();
    let day = humanity_systems::time::EARTH_DAY_S;
    let (pos, vel) = orbit::propagate(
        &orbit::over_its_longitude(&def.orbit, 1.0),
        orbit::MU_EARTH,
        orbit::REAL_SECONDS_PER_DAY,
        orbit::sim_seconds(t, day),
        day,
    );
    let rot = orbit::attitude_round_earth(&def.attitude, pos, vel, 843_782_400.0);
    MapSelf {
        ship_id: "home".into(),
        ship_name: "UHS Kintsugi".into(),
        parent: "earth".into(),
        parent_mu: orbit::MU_EARTH,
        ship_pos_m: origin + pos,
        ship_vel_mps: vel,
        ship_rot: rot,
        floor: None,
        ship_box_m: Some((DVec3::new(-60.0, -10.0, -40.0), DVec3::new(940.0, 90.0, 560.0))),
        hull: None,
        sun_pos_m: DVec3::new(1.496e11, 0.0, 0.0),
        aboard: true,
        you_ship_m: DVec3::new(10.0, 1.7, 10.0),
        you_world_m: origin + pos + rot * DVec3::new(10.0, 1.7, 10.0),
        game_seconds: t,
        game_day_s: day,
        sky_seconds: 843_782_400.0,
        level: None,
        you_room: None,
        you_facing_ship: DVec3::NEG_Z,
        world_loaded: true,
    }
}

fn canvas() -> egui::Rect {
    egui::Rect::from_min_size(egui::pos2(260.0, 60.0), egui::vec2(1400.0, 900.0))
}

/// How far the ship's centre is from the canvas centre, px; infinite when it
/// is behind the camera (it has left the view as surely as off the edge).
fn ship_offset_px(cam: &MapCamera, me: &MapSelf) -> f32 {
    let scene = MapScene::new(Some(me), me.sky_seconds, true);
    let proj = MapProjector::new(cam.pose(&scene), canvas());
    proj.project(me.ship_centre_m()).map_or(f32::INFINITY, |(p, _)| (p - canvas().center()).length())
}

/// Follow keeps the ship on the canvas centre within half a pixel across a
/// whole day of clock steps, 10 m from it, both at its real orbit and with
/// everything 1 AU out (the f64 stability the anchor exists for).
///
/// Seen red 2026-10-21 with `project` narrowing the point and the eye to f32
/// before subtracting them: "at its orbit, hour 0: the ship is 62.6 px off
/// centre" (f32 fails already 42,000 km out, never mind 1 AU).
#[test]
fn follow_keeps_the_ship_centred_for_a_day_at_10_m_even_1_au_out() {
    for (label, origin) in [("its orbit", DVec3::ZERO), ("1 AU + 10 m", DVec3::new(M_PER_AU, 0.0, 0.0))] {
        let mut cam = MapCamera::default();
        cam.open_on_me(Some(&feed_at(0.0, origin)));
        cam.set_distance(10.0);
        assert!(cam.follows_me(), "opening on you follows you");
        for hour in 0..=24 {
            let me = feed_at(hour as f64 * 3600.0, origin);
            let off = ship_offset_px(&cam, &me);
            assert!(off < 0.5, "at {label}, hour {hour}: the ship is {off:.1} px off centre");
        }
    }
}

/// The zoom reaches exactly 10 m and exactly 1e14 m, and no further.
///
/// Seen red 2026-10-21 with the floor put back to the old page's 0.001 AU
/// (149,600 km): "zoomed all the way in, the camera is 149597870.70000017 m
/// out". (A first version compared against `MIN_DISTANCE_M` and stayed green
/// with the floor moved: it moved with it. Hence the literals.)
#[test]
fn the_zoom_reaches_10_m_and_1e14_m() {
    let me = feed_at(0.0, DVec3::ZERO);
    let scene = MapScene::new(Some(&me), me.sky_seconds, true);
    let mut cam = MapCamera::default();
    cam.open_on_me(Some(&me));
    for _ in 0..200 {
        cam.zoom_by(0.5, &scene);
    }
    let d = cam.distance();
    // The literals, not the constants: a test against MIN_DISTANCE_M moves with it.
    assert!((d - 10.0).abs() < 1e-6, "zoomed all the way in, the camera is {d} m out");
    for _ in 0..400 {
        cam.zoom_by(2.0, &scene);
    }
    let d = cam.distance();
    assert!((d / 1.0e14 - 1.0).abs() < 1e-9, "zoomed all the way out, the camera is {d:e} m out");
    assert!(cam.follows_me(), "zooming never ends following");
}

/// "Stop following" ends it (the ship then leaves the centre as the clock runs),
/// and "Back to me" flies back and follows again (the ship centred however
/// far the clock has run).
///
#[test]
fn stop_following_lets_the_ship_go_and_back_to_me_resumes_it() {
    let me0 = feed_at(0.0, DVec3::ZERO);
    let scene0 = MapScene::new(Some(&me0), me0.sky_seconds, true);
    let mut cam = MapCamera::default();
    cam.open_on_me(Some(&me0));
    cam.rotate_by(0.3, 0.1, &scene0);
    assert!(cam.follows_me(), "turning around the ship keeps following");
    cam.unfollow(&scene0);
    assert!(!cam.follows_me(), "stopped, the camera still follows you");
    // Two game hours on, the ship has gone 30 degrees round its orbit.
    let me2 = feed_at(7200.0, DVec3::ZERO);
    let scene2 = MapScene::new(Some(&me2), me2.sky_seconds, true);
    // In metres, not on the screen: seen from the lit side it goes almost straight away from the camera, so it stays near
    // the middle as a dot.
    let left = (cam.pose(&scene2).look_at - me2.ship_centre_m()).length();
    assert!(left > 1.0e7, "not following, the ship leaves the camera behind as it moves: {left:.0} m");
    cam.back_to_me(&scene2);
    for _ in 0..400 {
        cam.tick(1.0 / 60.0);
    }
    assert!(cam.fly.is_none(), "the flight back lands");
    assert!(cam.follows_me(), "back to me follows you again");
    let off = ship_offset_px(&cam, &me2);
    assert!(off < 0.5, "back to me puts the ship on the centre: {off:.2} px off");
}

/// Stopping following and grabbing a flight both leave the view exactly
/// where it was (nothing on screen jumps when you take hold).
///
/// Seen red 2026-10-21 with `unfollow` resetting the frame to `Auto`: "the
/// ship moved 308.7 px when following stopped" (the view turned from the
/// ship's frame to the stars').
#[test]
fn letting_go_or_grabbing_moves_nothing_on_screen() {
    let me = feed_at(5400.0, DVec3::ZERO);
    let scene = MapScene::new(Some(&me), me.sky_seconds, true);
    let probe = me.ship_to_world(DVec3::new(900.0, 0.0, 500.0));
    let at = |cam: &MapCamera| MapProjector::new(cam.pose(&scene), canvas()).project(probe).unwrap().0;

    let mut cam = MapCamera::default();
    cam.open_on_me(Some(&me));
    let before = at(&cam);
    cam.unfollow(&scene);
    let moved = (at(&cam) - before).length();
    assert!(moved < 0.01, "the ship moved {moved:.1} px when following stopped");

    let mut cam = MapCamera::default();
    cam.open_on_me(Some(&me));
    cam.focus_body("moon", 2.0e7, &scene);
    for _ in 0..30 {
        cam.tick(1.0 / 60.0);
    }
    let mid = cam.pose(&scene);
    cam.grab(&scene);
    let after = cam.pose(&scene);
    let d = (after.eye - mid.eye).length() / mid.distance;
    let turn = after.forward.dot(mid.forward).clamp(-1.0, 1.0).acos();
    assert!(d < 1e-9 && turn < 1e-9, "grabbing a flight moved the eye {d:e} of the distance and turned it {turn:e} rad");
}

/// The fly-to path starts where the camera is and ends where it goes, and a
/// long flight zooms out on the way (the "zoom out, travel, zoom in" shape).
///
/// Seen red 2026-10-21 with the paper's `ln(-b + sqrt(b^2 + 1))` in place of
/// `-asinh(b)`: "starts at (NaN, NaN) not (0, 1000)" (the cancellation the
/// module doc names: for a 1e12 m flight from a 1 km view the logarithm's
/// argument rounds to zero).
#[test]
fn the_flight_path_starts_and_ends_in_the_right_places() {
    for (w0, w1, u1) in [(1_000.0, 1_000.0, 1.0e12), (1.0e6, 2.0e3, 4.2e7), (5.0e3, 5.0e9, 0.0), (2.0e3, 2.0e3, 3.0e4)] {
        let p = fly_path(w0, w1, u1);
        let (u_start, w_start) = p.at(0.0);
        let (u_end, w_end) = p.at(p.length);
        assert!(u_start.abs() < 1e-9 && (w_start / w0 - 1.0).abs() < 1e-9, "starts at ({u_start}, {w_start}) not (0, {w0})");
        assert!((u_end - 1.0).abs() < 1e-6 && (w_end / w1 - 1.0).abs() < 1e-6, "a {u1:e} m flight from a {w0} m view ends {u_end:.3} of the way across, {w_end:e} wide");
        if u1 > 1e3 * w0.max(w1) {
            let widest = (0..=100).map(|i| p.at(p.length * i as f64 / 100.0).1).fold(0.0, f64::max);
            assert!(widest > 10.0 * w0.max(w1), "a long flight zooms out on the way: widest {widest:e}");
        }
    }
}

/// THE MAP OPENS ON THE SIDE THE SUN LIGHTS, at every hour of the ship's day, and frames the whole hull; before anybody
/// has gone into the world it opens on the whole Sun's family (2027-01-01: by the ship's night the page opened on a black
/// hull before a black Earth, from so near that only a piece of it showed, and before entering on a grey nothing).
#[test]
fn the_page_opens_on_the_lit_side_of_the_whole_ship() {
    for hour in 0..24 {
        let mut me = feed_at(f64::from(hour) * 3600.0, DVec3::ZERO);
        me.hull = Some(MapHull { middle_m: me.ship_centre_m(), rot: me.ship_rot, span_m: 6_000.0, out_m: 0.0 });
        let mut cam = MapCamera::default();
        cam.open_on_me(Some(&me));
        let scene = MapScene::new(Some(&me), me.sky_seconds, true);
        let pose = cam.pose(&scene);
        let sun = (me.sun_pos_m - me.ship_centre_m()).normalize();
        let off = (-pose.forward).dot(sun).acos().to_degrees();
        assert!(off < 75.0, "at hour {hour} the camera stands {off:.0} degrees round from the Sun");
        assert!((cam.distance() - 9_000.0).abs() < 1.0, "the whole hull is framed: {} m", cam.distance());
    }
    let mut me = feed_at(0.0, DVec3::ZERO);
    (me.world_loaded, me.aboard) = (false, false);
    let mut cam = MapCamera::default();
    cam.focus_body("moon", 2.0e7, &MapScene::new(Some(&me), me.sky_seconds, true));
    cam.open_on_me(Some(&me));
    assert!(!cam.follows_me() && cam.distance() == MapCamera::default().distance(), "nobody is anywhere yet: the overview");
}

/// At ship scale the camera turns with the ship, so Earth stays below the
/// ship on screen wherever the ship is in its orbit (decision 3) while it
/// stands beyond the ship from the Sun; far out it holds the stars, so its up is the world's.
///
/// Seen red 2026-10-21 with `ship_frame_weight` returning 0 (always the
/// stars' frame): "Earth is in view behind the ship" (the `expect` below:
/// turned to the stars, the opening view looks away from Earth altogether).
///
/// Since 2026-12-25 the ship holds its disc at the Sun, so Earth is no more under it but goes round it, and the
/// opening view looks for it: both ways to fly are asked.
#[test]
fn the_ship_frame_at_ship_scale_the_stars_beyond() {
    let floor_down = orbit::AttitudeMode::default();
    let ours = humanity_ship::station::default_home().attitude;
    for (hour, mode) in [0.0, 6.0, 12.0, 18.0].into_iter().flat_map(|h| [(h, floor_down), (h, ours)]) {
        let mut me = feed_at(hour * 3600.0, DVec3::ZERO);
        me.ship_rot = orbit::attitude_round_earth(&mode, me.ship_pos_m, me.ship_vel_mps, me.sky_seconds);
        let scene = MapScene::new(Some(&me), me.sky_seconds, true);
        let mut cam = MapCamera::default();
        cam.open_on_me(Some(&me));
        let proj = MapProjector::new(cam.pose(&scene), canvas());
        // Earth's centre is behind the ship; project its direction from the eye.
        let earth_dir = (DVec3::ZERO - cam.pose(&scene).eye).normalize() * 1.0e5 + cam.pose(&scene).eye;
        let beyond = (me.sun_pos_m - me.ship_centre_m()).dot(me.ship_pos_m) > 0.0;
        let Some((p, _)) = proj.project(earth_dir).filter(|(p, _)| canvas().contains(*p)) else {
            assert!(!beyond, "at hour {hour}, {mode:?}: Earth is off the map, and it stands beyond the ship from the Sun");
            continue;
        };
        let below = p.y - canvas().center().y;
        assert!(below > 0.0, "at hour {hour} Earth's centre is {:.1} px ABOVE the canvas centre", -below);
        let up = cam.pose(&scene).up;
        assert!(up.dot(me.ship_rot * DVec3::Y) > 0.3, "at ship scale the view's up leans to the ship's");
        let turned = MapProjector::new(cam.pose(&scene), canvas()).project(me.ship_pos_m + me.ship_rot * DVec3::X * 100.0).map(|(p, _)| p);
        // An hour on, the same end of the ship is in the same place.
        let mut later = feed_at((hour + 1.0) * 3600.0, DVec3::ZERO);
        later.ship_rot = orbit::attitude_round_earth(&mode, later.ship_pos_m, later.ship_vel_mps, later.sky_seconds);
        let scene = MapScene::new(Some(&later), later.sky_seconds, true);
        let then = MapProjector::new(cam.pose(&scene), canvas()).project(later.ship_pos_m + later.ship_rot * DVec3::X * 100.0).map(|(p, _)| p);
        let moved = turned.zip(then).map(|(a, b)| (a - b).length());
        assert!(moved.is_some_and(|m| m < 0.5), "{mode:?}: an hour on, the ship has turned on the map by {moved:?} px");
    }
    let me = feed_at(6.0 * 3600.0, DVec3::ZERO);
    let scene = MapScene::new(Some(&me), me.sky_seconds, true);
    let mut cam = MapCamera::default();
    cam.open_on_me(Some(&me));
    cam.set_distance(1.0e9);
    let fwd_world = cam.pose(&scene).forward;
    let expect = yaw_pitch_rot(cam.yaw, cam.pitch) * DVec3::NEG_Z;
    assert!(fwd_world.dot(expect) > 1.0 - 1e-12, "far out the yaw and pitch are the stars' own");
}

/// Your home on a ring that has come `round` radians round the hull's axis, the game's clock at `t`.
fn on_a_ring(t: f64, round: f64) -> MapSelf {
    let mut me = feed_at(t, DVec3::ZERO);
    let (middle_m, rot) = (me.ship_pos_m, me.ship_rot);
    me.hull = Some(MapHull { middle_m, rot, span_m: 6_000.0, out_m: 17_000.0 });
    me.ship_rot = (rot * DQuat::from_rotation_x(round)).normalize();
    me.ship_pos_m = middle_m + me.ship_rot * DVec3::new(0.0, -2_300.0, 0.0);
    me.you_world_m = me.ship_to_world(me.you_ship_m);
    me
}

/// THE PAGE OPENS ON ALL OF THE SHIP, its leaves with it, near enough for the level picker; and the ship is drawn for as long as
/// it is some pixels wide (2027-01-01: it opened inside the leaves, which were not drawn, and 60 km off the ship was gone).
#[test]
fn the_page_opens_on_the_leaves_too() {
    let me = on_a_ring(3600.0, 1.0);
    let mut cam = MapCamera::default();
    cam.open_on_me(Some(&me));
    let out = me.hull.expect("the hull").out_m;
    assert!(cam.distance() * (FOV_Y_RAD * 0.5).sin() > out, "opened {:.0} m off, leaves {out:.0} m long run out of the picture", cam.distance());
    assert!(cam.distance() < me.drawn_within_m(), "the ship is not drawn in the opening view");
    let px = 900.0 * out * 2.0 / (2.0 * me.drawn_within_m() * (FOV_Y_RAD * 0.5).tan());
    assert!((2.0..8.0).contains(&px), "the ship goes while it is {px:.1} px wide");
}

/// How the camera stands to a place, in axes: where its eye is from there, its look and its up.
fn stands(pose: &MapPose, at: DVec3, axes: DQuat) -> [DVec3; 3] {
    [pose.eye - at, pose.forward, pose.up].map(|v| axes.inverse() * v)
}

fn apart(a: [DVec3; 3], b: [DVec3; 3]) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).length()).fold(0.0, f64::max)
}

/// THE SHIP HANGS STILL ON THE MAP WHILE ITS RINGS TURN: seen from outside, the camera stands by the hull, its middle in the
/// middle, wherever the ring has carried your home; in your rooms it goes round with them, and they lie still
/// (2027-01-01: the home stood still instead, and the Sun and the whole ship went round it every 97 seconds).
///
/// Seen red 2027-01-01 with `axes` giving the home's for the ship: "0.7 radians round, the camera has gone 5884.0 m round the hull".
#[test]
fn the_ship_hangs_still_while_its_rings_turn() {
    let first = on_a_ring(3600.0, 0.0);
    let mut cam = MapCamera::default();
    cam.open_on_me(Some(&first));
    let mut home = cam.clone();
    home.fly_to(MapAnchor::You, 90.0, 0.3, -1.0, &MapScene::new(Some(&first), first.sky_seconds, true));
    home.tick(10.0);
    let pose = |cam: &MapCamera, me: &MapSelf| cam.pose(&MapScene::new(Some(me), me.sky_seconds, true));
    let (ship, rooms) = (stands(&pose(&cam, &first), first.ship_centre_m(), first.hull_rot()), stands(&pose(&home, &first), first.you_world_m, first.ship_rot));
    for round in [0.7, 2.2, 3.1, 5.0] {
        let me = on_a_ring(3600.0, round);
        let off = ship_offset_px(&cam, &me);
        assert!(off < 0.5, "{round} radians round, the hull's middle is {off:.0} px off the map's");
        let moved = apart(ship, stands(&pose(&cam, &me), me.ship_centre_m(), me.hull_rot()));
        assert!(moved < 1e-3, "{round} radians round, the camera has gone {moved:.1} m round the hull");
        let moved = apart(rooms, stands(&pose(&home, &me), me.you_world_m, me.ship_rot));
        assert!(moved < 1e-3, "{round} radians round, the camera has gone {moved:.1} m round your home");
    }
}

/// Out of your rooms the view goes over to the hull's axes, and back, smoothly and within two seconds; a level shown cut open
/// stays the one that lies still, from however far.
///
/// Seen red 2027-01-01 with no time taken over it: "the view jumped 109 degrees in a sixtieth of a second".
#[test]
fn zoomed_out_of_your_rooms_the_ring_turns_in_the_view() {
    let me = on_a_ring(3600.0, 2.0);
    let scene = MapScene::new(Some(&me), me.sky_seconds, true);
    let mut cam = MapCamera::default();
    cam.fly_to(MapAnchor::You, 90.0, 0.3, -1.0, &scene);
    cam.tick(10.0);
    let home = cam.pose(&scene).up;
    cam.set_distance(4_000.0);
    cam.level_shown = true;
    cam.tick(10.0);
    assert!(cam.pose(&scene).up.angle_between(home) < 1e-6, "a level shown from 4 km off turns with the ship");
    cam.level_shown = false;
    let (mut was, mut most) = (home, 0.0f64);
    for _ in 0..120 {
        cam.tick(1.0 / 60.0);
        let up = cam.pose(&scene).up;
        most = most.max(up.angle_between(was).to_degrees());
        was = up;
    }
    assert!(most < 6.0, "the view jumped {most:.0} degrees in a sixtieth of a second");
    let still = me.hull_rot() * yaw_pitch_rot(0.3, -1.0) * DVec3::Y;
    assert!(was.angle_between(still) < 1e-6, "4 km off, the view still turns with your home");
}

/// A PAN NEAR THE SHIP STAYS BY THE SHIP, and in your rooms, or on the plan, on the same floor as the ring carries it round;
/// so does a flight that is grabbed (2027-01-01: both were left on a point by Earth, and the ship was gone from the
/// view, and the plan with it, in the next frame). Neither follows you any more.
///
/// Seen red 2027-01-01 with every one left by Earth: "two hours after the pan the ship is 21865632 m from where it was in the view".
#[test]
fn a_pan_or_a_grabbed_flight_stays_by_the_ship() {
    let (me0, me2) = (on_a_ring(0.0, 0.4), on_a_ring(7200.0, 2.9));
    let [scene0, scene2] = [&me0, &me2].map(|me| MapScene::new(Some(me), me.sky_seconds, true));
    let opened = || {
        let mut cam = MapCamera::default();
        cam.open_on_me(Some(&me0));
        cam
    };

    let mut cam = opened();
    cam.pan_by(40.0, 25.0, 900.0, &scene0);
    assert!(!cam.follows_me(), "after a pan the camera still follows you");
    let by = |cam: &MapCamera, me: &MapSelf, scene: &MapScene| me.hull_rot().inverse() * (cam.pose(scene).look_at - me.ship_centre_m());
    let (then, now) = (by(&cam, &me0, &scene0), by(&cam, &me2, &scene2));
    assert!(then.length() > 100.0 && (then - now).length() < 1e-3, "two hours after the pan the ship is {:.0} m from where it was in the view", (then - now).length());

    let mut cam = opened();
    cam.fly_to(MapAnchor::You, 90.0, 0.0, -1.0, &scene0);
    cam.tick(10.0);
    cam.pan_by(40.0, 25.0, 900.0, &scene0);
    let floor = |cam: &MapCamera, me: &MapSelf, scene: &MapScene| me.world_to_place(cam.pose(scene).look_at);
    let (then, now) = (floor(&cam, &me0, &scene0), floor(&cam, &me2, &scene2));
    assert!((then - me0.you_ship_m).length() > 2.0 && (then - now).length() < 1e-3, "in your rooms: panned to {then:?}, two hours later over {now:?}");

    let mut cam = opened();
    cam.set_distance(20_000.0);
    cam.back_to_me(&scene0);
    cam.tick(0.2);
    let before = cam.pose(&scene0);
    cam.grab(&scene0);
    assert!((cam.pose(&scene0).eye - before.eye).length() < 1e-3 * before.distance, "grabbing it moved the eye");
    let left = by(&cam, &me2, &scene2).length();
    assert!(left < 1.0, "grabbed on its way to the ship, the camera is {left:.0} m from it two hours later");
}

/// A FLIGHT TAKES OFF FROM WHERE THE SHIP IS NOW: one frame in, with the ship ten seconds on in its orbit, it is still in the
/// middle (2027-01-01: the flight began at a point of space 30 km behind it).
///
/// Seen red 2027-01-01 with that point: "a moment after take-off the ship is 1087 px from the middle".
#[test]
fn a_flight_leaves_from_the_ship_as_it_moves() {
    let (me0, me1) = (on_a_ring(0.0, 0.4), on_a_ring(10.0, 1.0));
    let mut cam = MapCamera::default();
    cam.open_on_me(Some(&me0));
    cam.focus_body("moon", 2.0e7, &MapScene::new(Some(&me0), me0.sky_seconds, true));
    cam.tick(1.0 / 240.0);
    let off = ship_offset_px(&cam, &me1);
    assert!(off < 40.0, "a moment after take-off the ship is {off:.0} px from the middle");
}
