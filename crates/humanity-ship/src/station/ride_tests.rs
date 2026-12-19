//! Tests of the ride (`station::ride`): leaving the hull, stopping beside the ship, coming back,
//! being teleported, the hour slider and a hitch, and the hand-over at the frame's edge both ways
//! (docs/design/world-frames-and-coordinates.md, section 2.2a).
//!
//! Seen red 2026-12-18 against the ride as it was (extracted unchanged into `step` and
//! `home_landing` first, then the tests written, then the fix): every test below but
//! `world_load_puts_you_aboard` and the hull half of the slider test failed; each test's own
//! comment names its failure.

use super::*;
use glam::Vec3;

/// A synchronous orbit's radius, metres.
const ORBIT_R: f64 = 42_164_000.0;
/// A synchronous ship's speed on the realistic clock, m/s.
const SPEED: f64 = 3_074.7;
/// One synchronous orbit, seconds.
const ORBIT_S: f64 = 86_164.0;
/// A frame at 60 frames a second.
const FRAME: f64 = 1.0 / 60.0;

/// The old small ship's aboard box, ship metres: about 1.2 km long, padded as aboard boxes are.
fn bounds() -> Option<Aabb> {
    Some((Vec3::new(-150.0, -60.0, -650.0), Vec3::new(350.0, 110.0, 650.0)))
}

/// Where a hand-over parks the camera: above the home's hull, as every teleport does (the engine
/// passes the home's top plus 30 m).
const REST: DVec3 = DVec3::new(0.0, 140.0, 0.0);

fn reach() -> Reach {
    LocalFrameDef::default().reach(bounds())
}

/// The ship's pose `t` seconds along its orbit: a circle in the equator, its body turned once per
/// orbit as LVLH turns it, and tilted, so hull axes are never world axes.
fn pose(t: f64) -> (DVec3, DQuat) {
    let th = SPEED * t / ORBIT_R + 0.7;
    let pos = DVec3::new(ORBIT_R * th.cos(), 0.0, -ORBIT_R * th.sin());
    let rot = DQuat::from_rotation_y(th) * DQuat::from_rotation_x(0.4) * DQuat::from_rotation_z(0.2);
    (pos, rot)
}

/// The frame's state between rides, as frame_station.rs keeps it in the engine.
struct Sim {
    riding: bool,
    aboard: bool,
    origin: DVec3,
    camera: DVec3,
    look: DVec3,
    t: f64,
    station: DVec3,
    rot: DQuat,
}

impl Sim {
    /// Aboard, riding, the camera at `camera` in ship metres.
    fn aboard_at(camera: DVec3) -> Sim {
        let (station, rot) = pose(0.0);
        Sim { riding: true, aboard: true, origin: station, camera, look: DVec3::new(0.0, 0.0, -1.0), t: 0.0, station, rot }
    }

    /// Free in the outer frame, the camera's world position `world`.
    fn outside_at(world: DVec3) -> Sim {
        let (station, rot) = pose(0.0);
        Sim { riding: false, aboard: false, origin: world, camera: DVec3::ZERO, look: DVec3::X, t: 0.0, station, rot }
    }

    /// One frame `dt` seconds on, `surface` answering every surface-band question.
    fn frame_with(&mut self, dt: f64, surface: bool) -> RideOut {
        self.t += dt;
        let (station, rot) = pose(self.t);
        let i = RideIn {
            riding: self.riding,
            aboard: self.aboard,
            spawn_snap: false,
            origin: self.origin,
            station_then: self.station,
            rot_then: self.rot,
            station,
            rot,
            camera: self.camera,
            look: self.look,
            rest: REST,
            bounds: bounds(),
            reach: reach(),
        };
        let out = step(&i, &|_| surface);
        self.riding = out.riding;
        self.aboard = out.aboard;
        self.origin = out.origin;
        self.camera = out.camera;
        if let Some(l) = out.look {
            self.look = l;
        }
        self.station = station;
        self.rot = rot;
        out
    }

    fn frame(&mut self, dt: f64) -> RideOut {
        self.frame_with(dt, false)
    }

    /// Where the camera is drawn, world metres: render space turned back out of the hull frame.
    fn camera_world(&self) -> DVec3 {
        self.origin + if self.riding { self.rot * self.camera } else { self.camera }
    }

    /// The camera's look, world axes.
    fn look_world(&self) -> DVec3 {
        if self.riding { self.rot * self.look } else { self.look }
    }

    /// The camera's place in the ship's own axes, ship metres.
    fn camera_on_ship(&self) -> DVec3 {
        self.rot.inverse() * (self.camera_world() - self.station)
    }

    /// Where the camera and its look would be drawn next frame if nothing let go: riding by the
    /// next pose. What a hand-over must keep.
    fn seen_next(&self, dt: f64) -> (DVec3, DVec3) {
        let (station, rot) = pose(self.t + dt);
        if self.riding {
            (station + rot * self.camera, rot * self.look)
        } else {
            (self.origin + self.camera, self.look)
        }
    }
}

fn near(a: DVec3, b: DVec3, tol: f64) -> bool {
    (a - b).length() <= tol
}

/// STEPPING OUT OF THE HULL keeps you in the ship's frame: aboard ends, riding does not.
///
/// Red 2026-12-18 against the old ride: "out of the hull, still riding" failed: the old ride let
/// go the moment the camera left the box.
#[test]
fn stepping_out_of_the_hull_keeps_you_riding() {
    let mut s = Sim::aboard_at(DVec3::new(100.0, 20.0, 0.0));
    assert_eq!(s.frame(FRAME).change, Change::None);
    s.camera = DVec3::new(100.0, 20.0, 900.0);
    let out = s.frame(FRAME);
    assert!(out.riding, "out of the hull, still riding");
    assert!(!out.aboard, "out of the hull, not aboard: no walls, floors or gravity from it");
    assert_eq!(out.change, Change::LeftHull);
    assert_eq!(out.origin, s.station, "riding, the origin is on the station");
    assert_eq!(out.look, None, "the same frame: the look stays as it was");
}

/// STOPPED BESIDE THE SHIP, IT HANGS WHERE YOU LEFT IT (the operator's report): ten seconds
/// stopped 3 km off the hull while the ship flies 30 km along its orbit, and the camera's place in
/// the ship's axes does not move by a millimetre.
///
/// Red 2026-12-18 against the old ride: "after 1 frames the ship is 2287 m from where you left it":
/// the let-go read the camera's hull-axis numbers as world axes, and the ship flew on from there.
#[test]
fn stopped_beside_the_ship_it_hangs_where_you_left_it() {
    let mut s = Sim::aboard_at(DVec3::new(100.0, 20.0, 0.0));
    s.frame(FRAME);
    let left_at = DVec3::new(100.0, 20.0, 3_000.0);
    s.camera = left_at;
    s.frame(FRAME);
    for n in 0..600 {
        s.frame(FRAME);
        let drift = (s.camera_on_ship() - left_at).length();
        assert!(drift < 1.0e-3, "after {} frames the ship is {drift:.0} m from where you left it", n + 1);
    }
    assert!((s.camera_world() - pose(0.0).0).length() > 25_000.0, "the ship did fly on: it is the frame that came with it");
}

/// FLYING BACK IN boards the hull, with nothing moved: the same frame all along.
///
/// Red 2026-12-18 against the old ride: "back in the hull, aboard" failed: it had let go on the
/// way out, and the box it needed the camera in had flown on.
#[test]
fn flying_back_in_boards_the_hull_with_nothing_moved() {
    let mut s = Sim::aboard_at(DVec3::new(100.0, 20.0, 0.0));
    s.frame(FRAME);
    s.camera = DVec3::new(100.0, 20.0, 3_000.0);
    s.frame(FRAME);
    for _ in 0..120 {
        s.frame(FRAME);
    }
    let home = DVec3::new(100.0, 20.0, 0.0);
    s.camera = home;
    let out = s.frame(FRAME);
    assert!(out.aboard, "back in the hull, aboard");
    assert!(out.riding);
    assert_eq!(out.change, Change::EnteredHull);
    assert_eq!(out.camera, home, "nothing dropped or flung: the camera is where it flew to");
    assert_eq!(out.look, None);
}

/// A TELEPORT lets go of the ship and keeps the pose it wrote, in world axes, untouched.
///
/// Red 2026-12-18 against the old ride: the change was `Released`, an ordinary let-go, and an
/// ordinary let-go turned the look by the hull's attitude, so a teleport's aim was not its own.
#[test]
fn a_teleport_lets_go_and_keeps_the_pose_it_wrote() {
    let mut s = Sim::aboard_at(DVec3::new(100.0, 20.0, 0.0));
    s.frame(FRAME);
    // Dev travel to Mars: the origin moved, the camera parked over it, aimed in world axes.
    let vantage = DVec3::new(7.8e10, 1.0e9, -3.0e10);
    s.origin = vantage;
    s.camera = DVec3::new(0.0, 50.0, 0.0);
    s.look = DVec3::new(0.6, 0.0, -0.8);
    let out = s.frame(FRAME);
    assert!(!out.riding, "a teleport lets go of the ship");
    assert!(!out.aboard);
    assert_eq!(out.change, Change::Relocated);
    assert_eq!(out.origin, vantage, "the teleport's origin is kept");
    assert_eq!(out.camera, DVec3::new(0.0, 50.0, 0.0), "the teleport's camera is kept");
    assert_eq!(out.look, None, "a teleport's aim is the teleport's");
}

/// THE HOUR SLIDER AND A HITCH never make anyone leave: the station moves a quarter orbit, or half
/// a second, in one frame, and the camera keeps its place on the ship, aboard or out beside it.
///
/// Red 2026-12-18 against the old ride: the hull half passed (the old prev_pos test protected it),
/// and "a quarter orbit in one frame, 3 km out: still riding" failed.
#[test]
fn the_hour_slider_and_a_hitch_never_make_anyone_leave() {
    let inside = DVec3::new(100.0, 20.0, 0.0);
    let mut s = Sim::aboard_at(inside);
    s.frame(FRAME);
    for dt in [ORBIT_S / 4.0, 0.5, 5.0, ORBIT_S] {
        let out = s.frame(dt);
        assert!(out.riding && out.aboard, "{dt} s in one frame, aboard: still aboard");
        assert_eq!(out.camera, inside, "{dt} s in one frame, aboard: not moved");
        assert_eq!(out.origin, s.station);
    }
    let out_at = DVec3::new(100.0, 20.0, 3_000.0);
    s.camera = out_at;
    s.frame(FRAME);
    for dt in [ORBIT_S / 4.0, 0.5, 5.0, ORBIT_S] {
        let out = s.frame(dt);
        assert!(out.riding, "a quarter orbit in one frame, 3 km out: still riding ({dt} s)");
        assert_eq!(out.camera, out_at, "{dt} s in one frame, 3 km out: not moved");
        assert!(near(s.camera_on_ship(), out_at, 1.0e-3));
    }
}

/// FLYING PAST THE REACH hands over to the outer frame with nothing seen to move: the camera's
/// world position and its look are exactly those it would have had riding, and the origin is
/// rebased onto the camera so the trip starts in small numbers.
///
/// Red 2026-12-18 against the old ride: "the camera did not move at the hand-over (moved 34467 m)":
/// the old let-go read the hull-axis numbers as world axes, round where the station had been.
#[test]
fn flying_past_the_reach_hands_over_with_nothing_seen_to_move() {
    let mut s = Sim::aboard_at(DVec3::new(100.0, 20.0, 0.0));
    s.frame(FRAME);
    let r = reach();
    s.camera = r.centre + DVec3::new(0.0, 0.0, r.release_m + 1_000.0);
    s.look = DVec3::new(0.0, 0.6, -0.8);
    let (want_at, want_look) = s.seen_next(FRAME);
    let out = s.frame(FRAME);
    assert!(!out.riding, "past the reach, the ship's frame lets go");
    assert_eq!(out.change, Change::Released);
    let moved = (s.camera_world() - want_at).length();
    assert!(moved < 1.0e-3, "the camera did not move at the hand-over (moved {moved:.0} m)");
    assert!(near(s.look_world(), want_look, 1.0e-9), "nor did its look");
    assert_eq!(out.camera, REST, "the origin is rebased so the camera stands above the hull, off the home's rooms");
}

/// COMING BACK WITHIN THE REACH joins the ship's frame with nothing seen to move, outside the hull.
///
/// Red 2026-12-18 against the old ride: "within the reach, riding again" failed: the old ride only
/// took you back inside the box itself.
#[test]
fn coming_back_within_the_reach_joins_with_nothing_seen_to_move() {
    let r = reach();
    let (s0, rot0) = pose(0.0);
    let mut s = Sim::outside_at(s0 + rot0 * (r.centre + DVec3::new(0.0, 0.0, r.release_m * 2.0)));
    assert_eq!(s.frame(FRAME).change, Change::None, "far out, nothing happens");
    // Flown to 20 km off the ship's middle, where the ship is next frame.
    let (s1, rot1) = pose(s.t + FRAME);
    let on_ship = r.centre + DVec3::new(0.0, 0.0, 20_000.0);
    s.camera = s1 + rot1 * on_ship - s.origin;
    let (want_at, want_look) = s.seen_next(FRAME);
    let out = s.frame(FRAME);
    assert!(out.riding, "within the reach, riding again");
    assert!(!out.aboard, "outside the hull still");
    assert_eq!(out.change, Change::Joined);
    assert_eq!(out.origin, s.station);
    assert!(near(out.camera, on_ship, 1.0e-3), "the camera in ship metres: {:?}", out.camera);
    assert!(near(s.camera_world(), want_at, 1.0e-3), "the camera did not move at the join");
    assert!(near(s.look_world(), want_look, 1.0e-9), "nor did its look");
}

/// FLYING STRAIGHT INTO THE HULL from outside boards it in one step, the pose kept.
///
/// Red 2026-12-18 against the old ride: "the camera in ship metres: DVec3(81.8..., 36.3..., -48.8...)"
/// for (100, 20, 0): the old boarding kept the world-axis offset as the camera's hull position.
#[test]
fn flying_straight_into_the_hull_boards_with_the_pose_kept() {
    let (s0, rot0) = pose(0.0);
    let mut s = Sim::outside_at(s0 + rot0 * DVec3::new(0.0, 0.0, 200_000.0));
    s.frame(FRAME);
    let (s1, rot1) = pose(s.t + FRAME);
    let inside = DVec3::new(100.0, 20.0, 0.0);
    s.camera = s1 + rot1 * inside - s.origin;
    let out = s.frame(FRAME);
    assert!(out.riding && out.aboard, "into the hull: riding and aboard");
    assert_eq!(out.change, Change::Joined);
    assert!(near(out.camera, inside, 1.0e-3), "the camera in ship metres: {:?}", out.camera);
}

/// A BODY'S SURFACE BAND takes over from the ship's frame (a low-orbit ship's frame must not keep
/// you from landing), with nothing seen to move; and the ship's frame never takes someone out of
/// one.
///
/// Red 2026-12-18 against the old ride: "3 km out of the hull, still riding" failed before the band
/// was reached.
#[test]
fn a_surface_band_takes_over_from_the_ships_frame() {
    let mut s = Sim::aboard_at(DVec3::new(100.0, 20.0, 0.0));
    s.frame(FRAME);
    s.camera = DVec3::new(100.0, -3_000.0, 0.0);
    assert!(s.frame(FRAME).riding, "3 km out of the hull, still riding");
    let (want_at, _) = s.seen_next(FRAME);
    let out = s.frame_with(FRAME, true);
    assert!(!out.riding, "in a surface band the body's frame takes over");
    assert_eq!(out.change, Change::ToSurface);
    assert!(near(s.camera_world(), want_at, 1.0e-3), "the camera did not move at the hand-over");
    // Within the ship's reach but in the band: no join.
    let (s1, rot1) = pose(s.t + FRAME);
    s.camera = s1 + rot1 * DVec3::new(100.0, -3_000.0, 0.0) - s.origin;
    assert!(!s.frame_with(FRAME, true).riding, "in a surface band the ship's frame does not take you");
    // Inside the hull itself the hull wins, band or no band.
    let mut a = Sim::aboard_at(DVec3::new(100.0, 20.0, 0.0));
    assert!(a.frame_with(FRAME, true).aboard, "aboard, a surface band changes nothing");
}

/// THE FRAME'S REACH: 50 of the ship's bounding radii, never under 2 km nor inside the hull, and it
/// lets go only past 1.25 times that, so hovering at the edge does not flicker.
///
/// Red 2026-12-18 against the old ride: "40 km out, between the join and the release: still riding"
/// failed: the old ride had no reach.
#[test]
fn the_frame_reaches_fifty_ship_radii_with_hysteresis() {
    let r = reach();
    let radius = (Vec3::new(350.0, 110.0, 650.0) - Vec3::new(-150.0, -60.0, -650.0)).as_dvec3().length() * 0.5;
    assert!(near(r.centre, DVec3::new(100.0, 25.0, 0.0), 1.0e-9));
    assert!((r.join_m - 50.0 * radius).abs() < 1.0e-6, "join at 50 radii: {}", r.join_m);
    assert!((r.release_m - 1.25 * r.join_m).abs() < 1.0e-6);
    let tiny = LocalFrameDef::default().reach(Some((Vec3::ZERO, Vec3::splat(10.0))));
    assert_eq!(tiny.join_m, 2_000.0, "a small ship's frame reaches at least 2 km");
    let legacy = LocalFrameDef::default().reach(None);
    assert_eq!(legacy.join_m, 50.0 * LEGACY_ABOARD_RADIUS_M, "no ship yet: the legacy sphere's");
    let odd = LocalFrameDef { reach_radii: 0.0, min_reach_m: 0.0, release_factor: 0.5 }.reach(bounds());
    assert!(odd.join_m >= radius && odd.release_m >= odd.join_m, "never inside the hull, never releasing before joining");

    // Between the join and the release: riding stays riding, and outside stays outside.
    let between = r.centre + DVec3::new(0.0, (r.join_m + r.release_m) * 0.5, 0.0);
    let mut s = Sim::aboard_at(DVec3::new(100.0, 20.0, 0.0));
    s.frame(FRAME);
    s.camera = between;
    assert!(s.frame(FRAME).riding, "40 km out, between the join and the release: still riding");
    let (s0, rot0) = pose(0.0);
    let mut o = Sim::outside_at(s0 + rot0 * between);
    assert!(!o.frame(FRAME).riding, "between the join and the release, coming in: not yet");
}

/// WORLD LOAD puts you aboard: the spawn room is in the hull.
#[test]
fn world_load_puts_you_aboard() {
    let (station, rot) = pose(0.0);
    let i = RideIn {
        riding: false,
        aboard: false,
        spawn_snap: true,
        origin: DVec3::ZERO,
        station_then: DVec3::ZERO,
        rot_then: DQuat::IDENTITY,
        station,
        rot,
        camera: DVec3::new(100.0, 20.0, 0.0),
        look: DVec3::X,
        rest: REST,
        bounds: bounds(),
        reach: reach(),
    };
    let out = step(&i, &|_| false);
    assert!(out.riding && out.aboard);
    assert_eq!(out.origin, station);
    assert_eq!(out.change, Change::Snapped);
}

/// A POSE PUT IN THE SHIP'S FRAME stays riding: an F6 bookmark saved 3 km off the hull, restored
/// with the origin on the station, is beside the ship next frame, not left behind.
///
/// Red 2026-12-18 against the old ride: "a ship bookmark outside the hull stays riding" failed.
#[test]
fn a_pose_restored_in_the_ships_frame_stays_riding() {
    let mut s = Sim::aboard_at(DVec3::new(100.0, 20.0, 3_000.0));
    s.aboard = false;
    let out = s.frame(FRAME);
    assert!(out.riding, "a ship bookmark outside the hull stays riding");
    assert!(!out.aboard);
    assert_eq!(out.origin, s.station);
    assert_eq!(out.camera, DVec3::new(100.0, 20.0, 3_000.0));
}

/// RETURN HOME lands aboard: at the pose saved when you left if it is in the hull, else at the
/// home's arrival point, never floating outside.
///
/// Red 2026-12-18 against the old landing: "a pose saved outside the hull lands at the arrival
/// point" failed: the old Return home put you back wherever the pose said.
#[test]
fn return_home_lands_aboard() {
    let arrival = DVec3::new(10.0, 1.7, 10.0);
    let inside = DVec3::new(100.0, 20.0, 0.0);
    assert_eq!(home_landing(Some(inside), bounds(), arrival), inside, "a pose saved aboard is restored");
    assert_eq!(home_landing(Some(DVec3::new(100.0, 20.0, 3_000.0)), bounds(), arrival), arrival, "a pose saved outside the hull lands at the arrival point");
    assert_eq!(home_landing(None, bounds(), arrival), arrival, "with nothing saved, the arrival point");
}
