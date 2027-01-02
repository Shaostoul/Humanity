//! PEOPLE ARE DRAWN AS THEY WALK HOWEVER SELDOM THEIR UPDATES COME (2026-12-23, docs/design/flood-defense.md section 16).
//! Somebody walks about, runs, turns corners and stops, sending as the app sends; the server passes their moves on at a
//! pace (humanity_core::move_row, the bytes themselves); they cross the internet; and the app draws them, frame by
//! frame. What is measured: how far the drawn figure is from the way they really went, and how evenly it moves.

use super::*;
use humanity_core::move_row::{message, same_but_time, MoveRow, Reader};

const FRAME: f64 = 1.0 / 60.0;
/// The relay's beat, seconds (data/ship/shared_world.ron `batch_every_s`).
const BEAT: f64 = 0.033;

/// A steady stream of numbers from 0 to 1, the same in every run.
struct Chance(u64);
impl Chance {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as f64 / (1u64 << 31) as f64
    }
}

/// Somebody's way: where they are on every frame of theirs. A stretch at one speed and one way (or along a curve), then
/// another, some of them standing; what changes, changes as fast as the app's own walk lets it (within a few frames).
fn way(seconds: f64, seed: u64) -> Vec<Vec3> {
    let mut chance = Chance(seed);
    let (mut pos, mut vel) = (Vec3::new(120.0, 1.7, -30.0), Vec3::ZERO);
    let (mut heading, mut bend, mut speed, mut left) = (0.0_f64, 0.0, 0.0, 0.0);
    let mut out = Vec::new();
    for _ in 0..(seconds / FRAME) as usize {
        left -= FRAME;
        if left <= 0.0 {
            left = 0.4 + 3.0 * chance.next();
            speed = [0.0, 1.4, 1.4, 5.0, 5.0, 9.5][(chance.next() * 6.0) as usize % 6];
            heading += (chance.next() - 0.5) * std::f64::consts::TAU;
            bend = (chance.next() - 0.5) * 2.0;
        }
        heading += bend * FRAME;
        let want = Vec3::new(heading.sin() as f32, 0.0, heading.cos() as f32) * speed as f32;
        vel += (want - vel).clamp_length_max(60.0 * FRAME as f32);
        pos += vel * FRAME as f32;
        out.push(pos);
    }
    out
}

/// How a figure was drawn: the farthest it was from the way the person really went, metres (the nearest place of the
/// way, whenever they were there), and the largest change of its step from one frame to the next, metres a second.
#[derive(Debug, Clone, Copy)]
struct Drawn {
    off_m: f32,
    jerk_mps: f32,
    /// Frames it stood still for want of news of somebody who was moving.
    dry: usize,
}

/// `way` as somebody else's app draws it, sent on at a `pace` (seconds between two rows; 0: every move).
fn drawn(way: &[Vec3], pace: f64, seed: u64) -> Drawn {
    let mut chance = Chance(seed);
    // The walker's app: 60 frames a second, a send about 15 times a second.
    let mut sender = PositionSender::default();
    let mut timer = 0.0;
    let mut sends = Vec::new();
    for (n, at) in way.iter().enumerate() {
        if let Some(u) = sender.frame(FRAME as f32, true, *at, 0.0, &mut timer) {
            let row = MoveRow { player_id: 7, position: u.position.to_array(), rotation: [0.0, 0.0, 0.0, 1.0], velocity: u.velocity.to_array(), timestamp: u.timestamp, stance: Default::default(), doing: Default::default() };
            sends.push(((n + 1) as f64 * FRAME + 0.02 + 0.03 * chance.next(), row.pack(None)));
        }
    }
    // The relay (src/relay/crowd/beat.rs): on each beat the newest move, once the pace allows it.
    let wait = (pace / BEAT).round() as i64;
    let (mut newest, mut sent_beat, mut said) = (None::<Vec<u8>>, i64::MIN / 2, Vec::new());
    let mut next = 0;
    let mut arrivals: Vec<(f64, Vec<u8>)> = Vec::new();
    for beat in 0..(way.len() as f64 * FRAME / BEAT) as i64 {
        let now = beat as f64 * BEAT;
        while next < sends.len() && sends[next].0 <= now {
            if newest.as_ref().is_none_or(|n| !same_but_time(n, &sends[next].1)) {
                newest = Some(sends[next].1.clone());
            }
            next += 1;
        }
        let Some(row) = newest.as_ref().filter(|n| **n != said && beat - sent_beat >= wait) else { continue };
        (sent_beat, said) = (beat, row.clone());
        // One connection: nothing overtakes what was sent before it.
        let arrives = (now + 0.02 + 0.03 * chance.next()).max(arrivals.last().map_or(0.0, |(at, _)| *at));
        arrivals.push((arrives, message(None, &[(pace as f32, row.clone())]).unwrap()));
    }
    // The other app.
    let (mut sys, mut world, data, mut reader) = (NetSyncSystem::new(), hecs::World::new(), DataStore::new(), Reader::default());
    let (mut next, mut shown, mut dry) = (0, Vec::new(), 0);
    for n in 1..way.len() {
        let t = n as f64 * FRAME;
        while next < arrivals.len() && arrivals[next].0 <= t {
            let rows = reader.read(&arrivals[next].1, [0.0, 0.0, 0.0]).into_iter().map(|(r, next_in_s)| NetMessage::PositionUpdate {
                player_id: 7, position: r.position, rotation: r.rotation, velocity: r.velocity, timestamp: r.timestamp, stance: r.stance, doing: r.doing, next_in_s,
            });
            sys.queue_messages(rows.collect());
            next += 1;
        }
        sys.tick(&mut world, FRAME as f32, &data);
        for (at, buffer) in world.query_mut::<(&Transform, &SnapshotBuffer)>() {
            shown.push(at.position);
            dry += usize::from(buffer.phase == MotionPhase::Holding && buffer.snaps.back().is_some_and(|s| s.vel != Vec3::ZERO));
        }
    }
    // The way in steps of a millimetre or so between frames: the nearest place of each stretch.
    let off = |p: Vec3, near: usize| {
        let from = near.saturating_sub(120);
        way[from..(near + 1).min(way.len())].windows(2).map(|w| {
            let along = w[1] - w[0];
            let f = if along == Vec3::ZERO { 0.0 } else { ((p - w[0]).dot(along) / along.length_squared()).clamp(0.0, 1.0) };
            p.distance(w[0] + along * f)
        }).fold(f32::INFINITY, f32::min)
    };
    let first = way.len() - shown.len();
    let settled = 90; // the clocks have met
    let off_m = shown.iter().enumerate().skip(settled).map(|(n, p)| off(*p, n + first)).fold(0.0, f32::max);
    let steps: Vec<Vec3> = shown.windows(2).skip(settled).map(|w| (w[1] - w[0]) / FRAME as f32).collect();
    let jerk_mps = steps.windows(2).map(|w| w[0].distance(w[1])).fold(0.0, f32::max);
    Drawn { off_m, jerk_mps, dry }
}

/// The worst of ten people's walks of a minute each.
fn worst(pace: f64) -> Drawn {
    let all = (0..10).map(|n| drawn(&way(60.0, 1 + n), pace, 100 + n));
    let worst = all.reduce(|a, b| Drawn { off_m: a.off_m.max(b.off_m), jerk_mps: a.jerk_mps.max(b.jerk_mps), dry: a.dry + b.dry }).unwrap();
    println!("a row every {pace} s: {worst:?}");
    worst
}

/// What this file asks of data/ship/shared_world.ron; the whole of it is read by `humanity_ship::moves`, which this
/// crate stands under.
#[derive(serde::Deserialize)]
struct World {
    delivery: Delivery,
}
#[derive(serde::Deserialize)]
struct Delivery {
    paces: Vec<Pace>,
    others_every_s: f32,
}
#[derive(serde::Deserialize)]
struct Pace {
    every_s: f32,
}

/// AT EVERY PACE THE SERVER SENDS AT, a figure goes where the person went and as evenly: near people to a few
/// centimetres; those at the second pace to a hand's breadth; the ones far off, who turn on the spot at a run between
/// two updates, to less than a step; and those who have more than 120 people nearer to you, and more than 400, to a few. No figure ever stands still waiting for news of somebody who runs.
///
/// "AS SMOOTH AS NOW": until 2026-12-24 every move of the nearest 30 was sent on, and a row every 0.25 s about the rest.
/// Drawn by the code of then, these same walks were up to 0.033 m off with a step changing by up to 5.4 m/s in a frame,
/// and the rest 0.95 m and 15.3 m/s (run 51536252019). So none of the nearest 120 may move less evenly now than the nearest did then. Those
/// behind hundreds of people are drawn from a row every 1.2 or 2.4 s: whoever turns round at a run is some metres off for a moment there.
#[test]
fn a_figure_goes_where_the_person_went_at_every_pace() {
    let rules = ron::from_str::<World>(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/shared_world.ron"))).unwrap().delivery;
    let paces: Vec<f64> = rules.paces.iter().map(|p| f64::from(p.every_s)).chain([f64::from(rules.others_every_s)]).collect();
    assert_eq!(paces.len(), 5);
    let drawn: Vec<Drawn> = paces.iter().map(|pace| worst(*pace)).collect();
    for ((pace, w), (off_m, jerk_mps)) in paces.iter().zip(drawn).zip([(0.05, 5.4), (0.20, 5.4), (0.90, 5.4), (2.5, 7.5), (10.5, 9.0)]) {
        assert!(w.off_m <= off_m, "a row every {pace} s: {} m from the way they went", w.off_m);
        assert!(w.jerk_mps <= jerk_mps, "a row every {pace} s: the step changed by {} m/s in one frame", w.jerk_mps);
        assert_eq!(w.dry, 0, "a row every {pace} s: stood waiting for news of somebody who walks");
    }
}

/// Somebody who comes near is drawn less far in the past without rushing or jumping, and the other way round.
#[test]
fn coming_near_and_going_far_change_nothing_one_can_see() {
    const WALK: f32 = 1.4;
    let (mut sys, mut world, data) = (NetSyncSystem::new(), hecs::World::new(), DataStore::new());
    let mut last = None;
    let mut speeds = Vec::new();
    let mut next = 0.0;
    for n in 0..(38.0 / FRAME) as usize {
        let t = n as f64 * FRAME;
        let pace: f64 = if (12.0..28.0).contains(&t) { 0.0 } else if (8.0..30.0).contains(&t) { 0.133 } else { 0.6 };
        if t >= next {
            next = t + pace.max(1.0 / 15.0);
            sys.queue_messages(vec![NetMessage::PositionUpdate {
                player_id: 7, position: [WALK * t as f32, 0.0, 0.0], rotation: [0.0, 0.0, 0.0, 1.0], velocity: [WALK, 0.0, 0.0], timestamp: 5.0 + t, stance: Default::default(), doing: Default::default(), next_in_s: pace as f32,
            }]);
        }
        sys.tick(&mut world, FRAME as f32, &data);
        for (at, _) in world.query_mut::<(&Transform, &RemotePlayer)>() {
            if let Some(before) = last.replace(at.position).filter(|_| t > 2.0) {
                speeds.push((t, (at.position - before).x / FRAME as f32));
            }
        }
    }
    for (t, speed) in &speeds {
        assert!((WALK * 0.74..WALK * 1.08).contains(speed), "at {t:.2} s they were drawn at {speed} m/s");
    }
    let behind = |from: f64, to: f64| speeds.iter().filter(|(t, _)| (from..to).contains(t)).map(|(_, s)| f64::from(WALK - s) * FRAME).sum::<f64>() / f64::from(WALK);
    assert!((behind(8.0, 28.0) + 0.6).abs() < 0.03, "near, they are drawn as near to now as anybody: {} s", behind(8.0, 28.0));
    assert!((behind(28.0, 37.0) - 0.6).abs() < 0.03, "and far, that much later again: {} s", behind(28.0, 37.0));
}

/// OUT OF A CROWD OF HUNDREDS TO YOUR SIDE: somebody who was drawn from a row every 2.4 s comes nearer and is sent oftener and oftener. They
/// are drawn walking a quarter faster at the most, never jump, and by the time they are among the nearest few dozen they are drawn no
/// further behind than anybody there.
#[test]
fn somebody_comes_out_of_a_big_crowd_without_a_jump() {
    const WALK: f32 = 1.4;
    let (mut sys, mut world, data) = (NetSyncSystem::new(), hecs::World::new(), DataStore::new());
    let (mut last, mut speeds, mut next, mut behind) = (None, Vec::new(), 0.0, 0.0);
    for n in 0..(40.0 / FRAME) as usize {
        let t = n as f64 * FRAME;
        let pace: f64 = [(12.0, 2.4), (18.0, 1.2), (26.0, 0.6)].iter().find(|(until, _)| t < *until).map_or(0.133, |p| p.1);
        if t >= next {
            next = t + pace;
            sys.queue_messages(vec![NetMessage::PositionUpdate {
                player_id: 7, position: [WALK * t as f32, 0.0, 0.0], rotation: [0.0, 0.0, 0.0, 1.0], velocity: [WALK, 0.0, 0.0], timestamp: 5.0 + t, stance: Default::default(), doing: Default::default(), next_in_s: pace as f32,
            }]);
        }
        sys.tick(&mut world, FRAME as f32, &data);
        for (at, _) in world.query_mut::<(&Transform, &RemotePlayer)>() {
            if let Some(before) = last.replace(at.position).filter(|_| t > 3.0) {
                speeds.push((t, (at.position - before).x / FRAME as f32));
            }
            behind = t - f64::from(at.position.x / WALK);
        }
    }
    for (t, speed) in &speeds {
        assert!((WALK * 0.95..WALK * 1.3).contains(speed), "at {t:.2} s they were drawn at {speed} m/s");
    }
    assert!(behind < 0.4, "near, they are drawn {behind} s behind");
}

/// NOTHING IS SENT ABOUT SOMEBODY WHO STANDS, so the first word after ten quiet seconds is that they walk: they are
/// drawn standing until they set off, and never sliding or jumping to where they are now.
#[test]
fn whoever_stood_still_sets_off_from_where_they_stood() {
    for (pace, first_m) in [(0.0_f32, 0.09_f32), (0.6, 0.09), (0.6, 0.7)] {
        let (mut sys, mut world, data) = (NetSyncSystem::new(), hecs::World::new(), DataStore::new());
        let update = |x: f32, v: f32, at: f64| NetMessage::PositionUpdate {
            player_id: 7, position: [x, 0.0, 0.0], rotation: [0.0, 0.0, 0.0, 1.0], velocity: [v, 0.0, 0.0], timestamp: at, stance: Default::default(), doing: Default::default(), next_in_s: pace,
        };
        sys.queue_messages(vec![update(50.0, 0.0, 20.0)]);
        let mut last = 50.0;
        let mut sent = 0.0;
        for n in 0..(14.0 / FRAME) as usize {
            let t = n as f64 * FRAME;
            if t >= 10.0 && t - sent >= f64::from(pace).max(1.0 / 15.0) {
                sent = t;
                sys.queue_messages(vec![update(50.0 + first_m + 1.4 * (t - 10.0) as f32, 1.4, 20.0 + t)]);
            }
            sys.tick(&mut world, FRAME as f32, &data);
            let x = world.query_mut::<(&Transform, &RemotePlayer)>().into_iter().next().unwrap().0.position.x;
            let speed = (x - last) / FRAME as f32;
            assert!((-0.01..2.0).contains(&speed), "a row every {pace} s, {first_m} m on: {speed} m/s at {t:.2} s");
            assert!(t > 10.0 || x == 50.0);
            last = x;
        }
        assert!(last > 54.0, "they never got going: {last}");
    }
}

/// SOMEBODY FAR OFF CROUCHES WHERE THEY CROUCHED, not half a second before with the news of it: with a row every 0.6 s,
/// within the fifteenth part of a second and the 0.15 s that everybody's stance is ahead of their feet.
#[test]
fn somebody_far_off_crouches_where_they_crouched() {
    let (mut sys, mut world, data) = (NetSyncSystem::new(), hecs::World::new(), DataStore::new());
    let mut crouched_at = None;
    for n in 0..600 {
        let t = n as f64 * FRAME;
        let x = 1.4 * t as f32;
        if n % 36 == 0 {
            let down = Posture::from_json((n >= 288).then(|| serde_json::json!(1)).as_ref());
            sys.queue_messages(vec![NetMessage::PositionUpdate {
                player_id: 7, position: [x, 0.0, 0.0], rotation: [0.0, 0.0, 0.0, 1.0], velocity: [1.4, 0.0, 0.0], timestamp: 5.0 + t, stance: down, doing: Default::default(), next_in_s: 0.6,
            }]);
        }
        sys.tick(&mut world, FRAME as f32, &data);
        for (at, remote) in world.query_mut::<(&Transform, &RemotePlayer)>() {
            if remote.posture != Posture::default() && crouched_at.is_none() {
                crouched_at = Some(at.position.x);
            }
        }
    }
    let (at, theirs) = (crouched_at.expect("they never crouched"), 1.4 * 288.0 * FRAME as f32);
    assert!((theirs - 1.4 * 0.22..=theirs + 0.01).contains(&at), "crouched at {at} m, and not at {theirs}");
}

/// OUR OWN PLACE GOES OUT WHEN IT SAYS SOMETHING NEW, and once a second when it does not.
#[test]
fn our_own_place_is_not_said_fifteen_times_a_second_while_we_stand() {
    let mut sys = NetSyncSystem::new();
    let mut said = Vec::new();
    for n in 0..45 {
        let t = n as f64 * 0.07;
        sys.sender.clock = 1.0 + t;
        let x = if n < 5 { n as f32 } else { 4.0 };
        if sys.worth_saying(&serde_json::json!({ "position": [x, 0.0, 0.0], "correction": u8::from(n >= 30), "timestamp": 1.0 + t })) {
            said.push(n);
        }
    }
    assert_eq!(said, [0, 1, 2, 3, 4, 19, 30], "moving, standing for a second, and a correction taken");
}
