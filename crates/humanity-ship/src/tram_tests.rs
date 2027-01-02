use super::*;

fn main_street(cars: u32) -> TramLine {
    // The first line's three stops: the glass front, the town, the hub end.
    let running = Running { speed_m_s: 20.0, push_m_s2: 1.2, stand_s: 25.0, doors_s: 2.0, shut_s: 1.0 };
    running.validate().unwrap();
    let car = Car { length_m: 18.0, width_m: 2.65, height_m: 2.4, doors_at_m: vec![-4.5, 4.5], door_width_m: 1.6, side_m: 0.08 };
    TramLine { id: "main-street".into(), calls_at: vec!["front".into(), "town".into(), "hub".into()], cars, running, car }
}

fn track(line: &TramLine) -> Track<'_> {
    Track { line, from: Vec3::new(100.0, -18.0, -2.0), stops_m: vec![0.0, 1258.0, 2590.0] }
}

/// A RIDE A PERSON CAN STAND THROUGH: the car never jumps, never goes over its speed, and never pushes
/// harder than its own rule, stepped at a 60 Hz frame through a whole round.
#[test]
fn the_car_moves_as_a_car_does() {
    let line = main_street(1);
    let l = track(&line);
    let dt = 1.0 / 60.0;
    let mut a = l.car_at(0, 0.0);
    let mut hardest = 0.0f64;
    let mut t = dt;
    while t < l.round_s() + 60.0 {
        let b = l.car_at(0, t);
        let (moved, pushed) = ((b.along_m - a.along_m) / dt, (b.speed_m_s - a.speed_m_s) / dt);
        assert!(moved.abs() <= 20.0 + 1e-6, "at {t:.2} s the car went {moved:.2} m/s");
        assert!((moved - 0.5 * (a.speed_m_s + b.speed_m_s)).abs() < 0.02, "at {t:.2} s it moved at {moved:.3} and said {:.3} m/s", b.speed_m_s);
        assert!(b.doors == 0.0 || b.speed_m_s == 0.0, "at {t:.2} s the doors are open under way");
        hardest = hardest.max(pushed.abs());
        a = b;
        t += dt;
    }
    assert!((1.1..=1.2 + 1e-3).contains(&hardest), "the hardest push is {hardest:.3} m/s2, the rule 1.2");
}

/// THE RIDE COMES FROM THE MOTOR AND THE WEIGHT: a full car of people starts as hard as comfort allows, with reserve; goods start more gently,
/// less so with the boost; and a motor made weaker makes the ride longer, the boost never on for longer than its coils stand.
#[test]
fn a_tram_starts_as_hard_as_its_motor_and_weight_allow() {
    let motor = Motor { thrust_kn: 35.0, power_kw: 800.0, boost: 1.8, boost_s: 20.0 };
    motor.validate().unwrap();
    let plain = Motor { boost: 1.0, boost_s: 0.0, ..motor };
    assert_eq!(motor.push(24.0, 20.0, 1.2), 1.2);
    assert_eq!(plain.push(24.0, 20.0, 1.2), 1.2, "people need no boost on the level");
    // A goods car of 40 t: 35 kN give 0.875, and the boost brings it to as much as people stand.
    assert!((plain.push(40.0, 20.0, 1.2) - 0.875).abs() < 1e-9);
    assert!((motor.push(40.0, 20.0, 1.2) - 1.2).abs() < 1e-9);
    // Heavier and heavier, never harder; and the boost never for longer than it lasts.
    let mut before = f64::MAX;
    for t in 10..200 {
        let (a, without) = (motor.push(f64::from(t), 20.0, 1.2), plain.push(f64::from(t), 20.0, 1.2));
        assert!(a <= before + 1e-9 && a >= without && a > 0.0, "{t} t: {a} after {before}");
        assert!(motor.boosted_s(a, without, 20.0) <= motor.boost_s + 1e-9, "{t} t");
        before = a;
    }
    // Power counts at speed: half of it, and the full car of people takes longer.
    let weak = Motor { power_kw: 200.0, ..plain };
    let running = main_street(1).running;
    let (now, then) = (running.clone().moved_by(&motor, 24.0), running.moved_by(&weak, 24.0));
    assert!(then.push_m_s2 < 0.7 && then.hop_s(1258.0) > now.hop_s(1258.0) + 10.0, "{} s and {} s", now.hop_s(1258.0), then.hop_s(1258.0));
    assert!(Motor { thrust_kn: 0.0, ..motor }.validate().is_err() && Motor { boost: 0.5, ..motor }.validate().is_err());
}

/// ROOM AT THE GLASS: a car's benches stand clear of its doors and of one another, with room to stand between them.
#[test]
fn a_tram_s_benches_leave_room_at_the_glass() {
    let car = main_street(1).car;
    let benches = car.benches();
    assert_eq!(benches.len(), 10, "{benches:?}");
    for (i, b) in benches.iter().enumerate() {
        assert!((b.hi.x - b.lo.x - BENCH_LONG_M).abs() < 1e-4 && b.lo.x > -9.0 && b.hi.x < 9.0, "{b:?}");
        let near = b.hi.y > 0.0;
        assert!(!near || car.doors_at_m.iter().all(|d| b.hi.x < d - 0.8 || b.lo.x > d + 0.8), "{b:?} stands in a doorway");
        for o in benches.iter().skip(i + 1).filter(|o| (o.hi.y > 0.0) == near) {
            assert!(o.lo.x - b.hi.x >= AT_THE_GLASS_M - 1e-3 || b.lo.x - o.hi.x >= AT_THE_GLASS_M - 1e-3, "{b:?} and {o:?}");
        }
    }
}

/// It calls at every stop each way, stands its time with the doors open, and the clock's size does not
/// matter: ten years on, the car is where the round says.
#[test]
fn it_calls_at_every_stop_there_and_back() {
    let line = main_street(1);
    let l = track(&line);
    let mut calls = Vec::new();
    let mut t = 0.0;
    while t < l.round_s() {
        let c = l.car_at(0, t);
        if let Some(s) = c.at {
            if calls.last() != Some(&(s, c.next)) {
                calls.push((s, c.next));
            }
            assert_eq!(c.along_m, l.stops_m[s]);
        }
        t += 0.5;
    }
    assert_eq!(calls, vec![(0, 1), (1, 2), (2, 1), (1, 0)]);
    let years = 40_000.0 * l.round_s();
    for t in [3.0, 40.0, 111.0, 300.0] {
        let (a, b) = (l.car_at(0, t), l.car_at(0, years + t));
        assert!((a.along_m - b.along_m).abs() < 1e-3, "{a:?} against {b:?}");
    }
}

/// The board tells the truth: the car it promises opens its doors there when it says.
#[test]
fn the_board_says_when_the_next_car_comes() {
    for cars in [1, 3] {
        let line = main_street(cars);
        let l = track(&line);
        for stop in 0..3 {
            for now in [0.0, 12.0, 24.5, 90.0, 200.0, 333.0] {
                let (wait, car) = l.next_at(stop, None, now).unwrap();
                assert!(wait <= l.round_s() / f64::from(cars) + 1e-6, "stop {stop} waits {wait:.0} s with {cars} cars");
                let c = l.car_at(car, now + wait + 1e-6);
                assert_eq!(c.at, Some(stop), "at {now} s the board said {wait:.1} s for stop {stop}: {c:?}");
                // And a rider's card: what it says is left, over, the car has moved off or come in.
                let left = l.left_s(0, now);
                let (was, is) = (l.car_at(0, now), l.car_at(0, now + left + 1e-6));
                assert_ne!(was.at.is_some(), is.at.is_some(), "{left:.1} s after {was:?} the car is {is:?}");
            }
        }
    }
}

/// A moment when the car stands at stop `stop` with its doors as far open as `doors` says.
fn when(l: &Track<'_>, stop: usize, doors: impl Fn(f32) -> bool) -> f64 {
    let mut t = l.next_at(stop, None, 0.0).unwrap().0;
    while !(l.car_at(0, t).at == Some(stop) && doors(l.car_at(0, t).doors)) {
        t += 0.05;
        assert!(t < 2000.0, "no such moment at stop {stop}");
    }
    t
}

/// A PERSON GETS ON, RIDES AND GETS OFF. With the doors open the way from the platform through a doorway
/// into the car is clear and its floor is one with the platform's; shut, the car is closed all round; a
/// body in the car is under it the whole ride.
#[test]
fn a_person_gets_on_rides_and_gets_off() {
    use crate::wall_collision::{resolve, PLAYER_RADIUS};
    let line = main_street(1);
    let l = track(&line);
    let eye = Vec3::Y * 1.7;
    let open = when(&l, 1, |d| d >= 1.0);
    let (car, _) = l.car_pos(0, open);
    let platform = car + Vec3::new(4.5, 0.0, 2.6);
    let aboard = car + Vec3::new(4.5, 0.0, 0.0);
    let went = |from: Vec3, to: Vec3, now: f64| resolve(from + eye, to + eye, PLAYER_RADIUS, &l.walls(now), &[]) - eye;
    assert!((went(platform, aboard, open) - aboard).length() < 1e-3, "the open doorway stops them at {:?}", went(platform, aboard, open));
    let beside = Vec3::X * 3.0;
    assert!(went(platform + beside, aboard + beside, open).z > car.z + 1.3, "they walk in through the car's side");
    let floor = l.floors(open)[0];
    assert!((floor.1.y - l.from.y).abs() < 1e-6 && floor.1.z >= l.from.z + 1.325 + GAP_M - 1e-6, "the car's floor is not the platform's: {floor:?}");
    // The whole way to the hub end, a frame at a time, carried by what the car moved.
    let mut feet = aboard;
    let (mut t, end) = (open, when(&l, 2, |d| d >= 1.0));
    while t < end {
        let (_, was) = l.car_under(feet, t).unwrap_or_else(|| panic!("at {t:.2} s the car left them at {feet:?}"));
        let next = t + 1.0 / 60.0;
        feet += l.car_pos(0, next).0 - was;
        if l.car_at(0, next).at.is_none() {
            let out = resolve(feet + eye, feet + eye + Vec3::Z * 3.0, PLAYER_RADIUS, &l.walls(next), &[]) - eye;
            assert!(out.z < l.from.z + 1.325, "under way they walk out of the car to {out:?}");
        }
        t = next;
    }
    let off = feet + Vec3::Z * 2.6;
    assert!((went(feet, off, t) - off).length() < 1e-2, "they cannot get off at the hub end: {:?}", went(feet, off, t));
    assert!((feet.x - l.from.x - 2590.0 - 4.5).abs() < 0.05, "they rode to {:?}", feet);
}

/// Shutting doors shut on nobody: a body in the doorway is stood in the car or on the platform, whichever
/// it is more in, and a body on the bare track (a game saved in a car that has gone on) on the platform.
#[test]
fn nobody_is_left_in_a_doorway_or_on_the_track() {
    let line = main_street(1);
    let l = track(&line);
    let shutting = when(&l, 0, |d| d > 0.1 && d < 0.5) + l.line.running.stand_s - 2.0 * l.line.running.doors_s;
    let shutting = (0..200).map(|k| shutting + f64::from(k) * 0.02).find(|t| l.car_at(0, *t).at == Some(0) && l.car_at(0, *t).doors < 0.5).expect("the doors shut");
    let (car, _) = l.car_pos(0, shutting);
    let edge = 1.325 + GAP_M;
    let z = |dz: f32| l.clear_of_doors(car + Vec3::new(-4.5, 0.0, edge + dz), 0.3, shutting).map(|z| z - car.z - edge);
    assert!(z(-0.1).is_some_and(|z| z < -0.4), "just inside: {:?}", z(-0.1));
    assert!(z(0.1).is_some_and(|z| z > 0.4), "just outside: {:?}", z(0.1));
    assert_eq!((z(-1.0), z(1.0)), (None, None), "nobody else is moved");
    let open = when(&l, 0, |d| d >= 1.0);
    assert_eq!(l.clear_of_doors(car + Vec3::new(-4.5, 0.0, edge), 0.3, open), None, "the doors stand open");
    // On the track with the car elsewhere: to the platform of the nearest stop.
    let gone = when(&l, 2, |d| d >= 1.0);
    let spot = l.off_the_track(l.from + Vec3::new(1000.0, 0.0, 0.3), gone).expect("they are on the track");
    assert!((spot - l.from - Vec3::new(1258.0, 0.0, edge + 1.5)).length() < 1e-3, "{spot:?}");
    assert_eq!(l.off_the_track(l.car_pos(0, gone).0, gone), None, "a rider stays aboard");
    assert_eq!(l.off_the_track(spot, gone), None, "and so does a person on the platform");
    // The game stood still for seconds and the car went on with a body in its doorway: into the car, all
    // the way across, or out onto the platform.
    let far = l.car_pos(0, shutting + 20.0).0;
    assert!(l.car_at(0, shutting + 20.0).at.is_none(), "it is under way");
    let z = |at: Vec3, dz: f32| l.clear_of_doors(at + Vec3::new(-4.5, 0.0, edge + dz), 0.3, shutting + 20.0).map(|z| z - car.z - edge);
    for dz in [-0.38, -0.2, -0.05, -0.001] {
        assert!(z(far, dz).is_some_and(|z| z < -0.4), "carried off {dz} m from the edge: {:?}", z(far, dz));
    }
    for dz in [0.01, 0.05, 0.2] {
        assert!(z(car, dz).is_some_and(|z| z > 0.4), "left behind {dz} m from the edge: {:?}", z(car, dz));
    }
}

/// A RIDE THE RELAY HEARS OF LATE is still one by the timetable: a rider last heard of as the car left is
/// where it is now, however long they were silent; and nowhere a car has not been, nor from off the track.
#[test]
fn a_late_word_of_a_ride_is_known_by_the_timetable() {
    let line = main_street(1);
    let kept = track(&line).kept();
    let l = kept.track();
    assert_eq!(l, track(&line));
    let left = when(&l, 1, |d| d >= 1.0) + line.running.stand_s;
    let seat = Vec3::new(-6.0, 0.0, -1.0);
    let was = l.car_pos(0, left).0 + seat;
    for silent in [1.0, 5.0, 30.0, 60.0, 400.0] {
        let now = left + silent;
        let is = l.car_pos(0, now).0 + seat;
        assert!(l.rode(was, is, now, 30.0), "{silent} s on, at {is:?}");
        // The word itself was long on its way: they are where the car was.
        assert!(l.rode(was, l.car_pos(0, now - 20.0).0 + seat, now, 30.0), "{silent} s on, 20 s late");
        assert!(!l.rode(was + Vec3::Y * 18.0, is, now, 30.0) && !l.rode(was, is + Vec3::Z * 3.0, now, 30.0), "from the street, or to a platform");
    }
    let now = left + 40.0;
    let ahead = l.car_pos(0, now + 10.0).0;
    assert!(!l.rode(was, ahead, now, 30.0), "where the car is not yet: {ahead:?}");
}

/// THE SHIP'S OWN LINE (data/ship/shared_places.ron, tram_stop.ron): it is checked as the ship is made, it
/// calls at three platforms level with each other, every platform door is a car door's own (opposite it,
/// wide enough, and answering to it), a person walks aboard by each of them, and each stop's lifts come up
/// through its own place's floor.
///
/// Seen red 2026-12-23 with the platform's edge kept shut to the walk, as a zone's is where no zone lies beyond:
/// "fore: from Vec3(-1080.7, -18.0, 0.0) to Vec3(-1080.7, -18.0, -2.385) they come to Vec3(-1080.7, -18.0,
/// -0.66989994)".
#[test]
fn the_ship_s_line_calls_at_its_platforms() {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let ship = crate::ring_plots::world_ship(&data).expect("the world ship");
    ship.check_trams().expect("the line runs");
    let tracks = ship.tram_tracks();
    // Main Street's, then one for each further town centre whose column is open.
    let [t, ..] = tracks.as_slice() else { panic!("no line") };
    assert_eq!(tracks.len(), ship.trams.len());
    assert_eq!(t.line.calls_at, ["fore", "town", "hub"]);
    let panels = crate::door_panels::ship_panel_placements(&ship);
    let doors: Vec<_> = panels.iter().filter(|p| !p.is_window && t.stop_at_edge(p.center, 0.2).is_some()).collect();
    assert_eq!(doors.len(), 3 * t.line.car.doors_at_m.len(), "a platform door for every door of a standing car");
    for p in &doors {
        let stop = t.stop_at_edge(p.center, 0.2).unwrap();
        let open = when(t, stop, |d| d >= 1.0);
        assert_eq!(t.door(p.center, open), Some(1.0));
        assert_eq!(t.door(p.center, open + t.line.running.stand_s), Some(0.0), "the car has gone and its door stands open");
    }
    for (k, stop) in t.line.calls_at.iter().enumerate() {
        let open = t.stands_open(stop).expect("the car stands at every stop");
        assert_eq!((t.car_at(0, open).at, t.car_at(0, open).doors), (Some(k), 1.0), "{stop}");
        assert!(t.car_at(0, open - 0.5).doors < 1.0, "{stop}: they were opening just before");
    }
    // A car with its doors anywhere else is refused, by name.
    let mut moved = ship.clone();
    moved.trams[0].car.doors_at_m[0] += 0.4;
    let why = moved.check_trams().expect_err("doors 0.4 m out of line");
    assert!(why.contains("opposite fore's platform doors"), "{why}");
    // And a person walks from every platform into the car by every door, past the ship's own walls, and
    // through the glass beside a door they do not.
    let own = crate::wall_collision::ship_wall_segments(&ship);
    let eye = Vec3::Y * crate::wall_collision::EYE_HEIGHT_M;
    for stop in 0..t.stops_m.len() {
        let open = when(t, stop, |d| d >= 1.0);
        let walls: Vec<WallSegment> = own.iter().copied().chain(t.walls(open)).collect();
        let went = |from: Vec3, to: Vec3| crate::wall_collision::resolve(from + eye, to + eye, crate::wall_collision::PLAYER_RADIUS, &walls, &[]) - eye;
        for (on, aboard) in t.boards_at(stop) {
            assert!(went(on, aboard).distance(aboard) < 1e-3, "{}: from {on:?} to {aboard:?} they come to {:?}", t.line.calls_at[stop], went(on, aboard));
            assert!(went(aboard, on).distance(on) < 1e-3, "{}: they cannot get off at {on:?}", t.line.calls_at[stop]);
            let beside = Vec3::X * 2.2;
            assert!(went(on + beside, aboard + beside).z > aboard.z + 1.0, "{}: they walk through the glass beside the door at {on:?}", t.line.calls_at[stop]);
        }
    }
    // Two lifts a stop, each from the lowest floor to its hall, 9 m up, and the place over it, 18 m up.
    for stop in &t.line.calls_at {
        let up: Vec<_> = crate::lifts::lifts(&ship).into_iter().filter(|l| l.key.0 == foot_id(stop)).map(|l| l.stops).collect();
        assert_eq!(up.len(), 2, "{stop} has its two lifts");
        assert!(up.iter().all(|s| s.len() == 3 && (s[1] - 9.0).abs() < 0.01 && (s[2] - 18.0).abs() < 0.01), "{stop}: {up:?}");
    }
}
