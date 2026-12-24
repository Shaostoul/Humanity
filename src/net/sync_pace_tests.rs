//! PEOPLE ARE DRAWN AS THEY WALK HOWEVER SELDOM THEIR UPDATES COME (2026-12-23, docs/design/flood-defense.md section 16).
//! Somebody walks about, runs, turns corners and stops, sending as the app sends; the server passes their moves on at a
//! pace (humanity_core::move_row, the bytes themselves); they cross the internet; and the app draws them, frame by
//! frame. What is measured: how far the drawn figure is from the way they really went, and how evenly it moves.

use super::*;
use humanity_core::move_row::MoveRow;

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
        if let Some(u) = sender.frame(FRAME as f32, FRAME as f32, true, *at, 0.0, &mut timer) {
            let row = MoveRow { player_id: 7, position: u.position.to_array(), rotation: [0.0, 0.0, 0.0, 1.0], velocity: u.velocity.to_array(), timestamp: u.timestamp, stance: Default::default(), doing: Default::default() };
            sends.push(((n + 1) as f64 * FRAME + 0.02 + 0.03 * chance.next(), row));
        }
    }
    // The relay (handlers/game_moves.rs): on each beat the newest move, once the pace allows it.
    let wait = (pace / BEAT).round() as i64;
    let (mut newest, mut sent_beat, mut said) = (None::<MoveRow>, i64::MIN / 2, None::<MoveRow>);
    let mut next = 0;
    let mut arrivals: Vec<(f64, MoveRow)> = Vec::new();
    for beat in 0..(way.len() as f64 * FRAME / BEAT) as i64 {
        let now = beat as f64 * BEAT;
        while next < sends.len() && sends[next].0 <= now {
            if newest.as_ref().is_none_or(|n| !sends[next].1.as_still_as(n)) {
                newest = Some(sends[next].1.clone());
            }
            next += 1;
        }
        let Some(row) = newest.as_ref().filter(|n| said.as_ref() != Some(*n) && beat - sent_beat >= wait) else { continue };
        (sent_beat, said) = (beat, Some(row.clone()));
        // One connection: nothing overtakes what was sent before it.
        let arrives = (now + 0.02 + 0.03 * chance.next()).max(arrivals.last().map_or(0.0, |(at, _)| *at));
        arrivals.push((arrives, MoveRow::from_json(&serde_json::from_str(&row.to_json()).unwrap()).unwrap()));
    }
    // The other app.
    let (mut sys, mut world, data) = (NetSyncSystem::new(), hecs::World::new(), DataStore::new());
    let (mut next, mut shown, mut dry) = (0, Vec::new(), 0);
    for n in 1..way.len() {
        let t = n as f64 * FRAME;
        while next < arrivals.len() && arrivals[next].0 <= t {
            let rows = [arrivals[next].1.clone()].into_iter().map(|r| NetMessage::PositionUpdate {
                player_id: 7, position: r.position, rotation: r.rotation, velocity: r.velocity, timestamp: r.timestamp, stance: r.stance, doing: r.doing,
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

#[test]
fn as_it_was_before() {
    panic!("BEFORE {:?}", [0.0, 0.133, 0.25, 0.6].map(|pace| (pace, worst(pace))));
}
