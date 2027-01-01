//! Walks over the lowest floor: that they go through no wall, and not far round.

use glam::Vec2;

use super::*;
use crate::ring_plots::world_ship;
use crate::ways::halls::Halls;

/// WHO IS ON THE WAY IS NEVER SENT BACK: asked for again from any place on it, or a step to either side, the way is no longer than what was left and the
/// step back onto it. Along home 1's line: from its yard to the cargo hall and to the town's tram stop, and home.
///
/// Seen red 2027-01-01 with a walker that asks again every quarter metre: back to the step before a door from between it and the wall,
/// for ever, and a metre aside on the slant past a pod.
#[test]
fn ways_a_walk_is_never_sent_back() {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let ship = world_ship(&data).unwrap_or_else(|e| panic!("{e}"));
    let low = ship.lowest.clone().expect("a lowest floor");
    let m = low.middle_hall;
    let yard = |strip: usize, z: f64| Vec3::new(((low.strips[strip][0] + low.strips[strip][1]) * 0.5 - BESIDE_MIDDLE_M) as f32, low.y as f32, z as f32);
    let cargo = crate::ways::cargo::entrance(&data, &low).expect("the cargo hall's way in");
    let length = |way: &[Vec3]| way.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>();
    let mut worst = Vec::new();
    // In the town stop's doorway, between its own wall and the fire wall.
    let stop = low.through.iter().find(|t| t.strip == m - 1 && t.side == Side::Aft).expect("the town's stop");
    let door = Vec3::new((low.wall_x(stop.strip, stop.side) - 0.25) as f32, low.y as f32, ((stop.opening.z[0] + stop.opening.z[1]) * 0.5) as f32);
    for (a, b) in [(door, cargo), (door, yard(m - 2, 50.5)), (cargo, door), (yard(m - 2, 50.5), door), (yard(m - 2, 50.5), cargo), (cargo, yard(m - 2, 50.5)), (cargo, yard(m - 1, 26.0)), (yard(m - 1, 26.0), yard(m - 2, 50.5))] {
        let way = low.walk(a, b).expect("a way");
        let mut left = length(&way);
        for w in way.windows(2) {
            let (long, on) = (w[0].distance(w[1]), (w[1] - w[0]).normalize_or_zero());
            for k in 0..(long / 0.25).ceil() as i32 {
                let gone = k as f32 * 0.25;
                for aside in [0.0, -0.4, 0.4] {
                    let p = w[0] + on * gone + Vec3::new(-on.z, 0.0, on.x) * aside;
                    let more = length(&low.walk(p, b).expect("a way")) - (left - gone) - aside.abs();
                    // (From beside the slant past a pod the step back goes straight across the yard, half a metre more.)
                    if more > if aside == 0.0 { 0.1 } else { 0.5 } {
                        worst.push((more, p, aside));
                    }
                }
            }
            left -= long;
        }
    }
    worst.sort_by(|p, q| q.0.total_cmp(&p.0));
    assert!(worst.is_empty(), "{} places are sent back; by how much, from where and how far aside of the way: {:?}", worst.len(), &worst[..worst.len().min(8)]);
}

/// A STRAIGHT WAY THROUGH A YARD goes round no pod it does not meet, and is refused where it meets one.
#[test]
fn ways_a_line_meets_a_box() {
    let (lo, hi) = ((1.0, 1.0), (3.0, 2.0));
    for (a, b, meets) in [((0.0, 0.0), (4.0, 3.0), true), ((0.0, 1.5), (4.0, 1.5), true), ((0.0, 0.0), (4.0, 0.0), false), ((0.0, 1.5), (0.5, 1.5), false), ((2.0, 1.5), (2.0, 1.6), true), ((0.0, 2.5), (4.0, 2.2), false)] {
        assert_eq!(crosses(a, b, lo, hi), meets, "{a:?} to {b:?}");
    }
}

/// Between places all over the ship: a walk touches no fire wall, pod, post or kerb, and is no more than three homes longer than straight along and across; over many
/// halls no more than to the next lane and back, which runs straight through them where parks have no doors.
///
/// Seen red 2027-01-01 with the door of a tram stop's foot counted as one into the yard behind it: "at Vec3(117.17, -18.0, 6.0) the way goes
/// through a tram stop's foot".
#[test]
fn ways_a_walk_goes_through_no_wall() {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let ship = world_ship(&data).unwrap_or_else(|e| panic!("{e}"));
    let low = ship.lowest.clone().expect("a lowest floor");
    let halls = Halls::load(&data).expect("halls.ron");
    let y = low.y as f32;
    let spot = |hall: usize, z: f64| Vec3::new((low.halls[hall][1] - BESIDE_ROAD_M) as f32, y, z as f32);
    let yard = |strip: usize, z: f64| Vec3::new(((low.strips[strip][0] + low.strips[strip][1]) * 0.5 - BESIDE_MIDDLE_M) as f32, y, z as f32);
    let (m, last) = (low.middle_hall, low.halls.len() - 1);
    let stop = low.through.iter().find(|t| t.strip == m - 1 && t.side == Side::Aft).expect("the town's stop");
    let door = Vec3::new((low.wall_x(stop.strip, stop.side) + STEP_M) as f32, y, ((stop.opening.z[0] + stop.opening.z[1]) * 0.5) as f32);
    // What of the ship's own places stands on this floor, but the homes' pods: the tram stops' feet.
    let feet: Vec<(Vec3, Vec3)> = ship.zones.iter().filter(|z| (z.origin.1 - y).abs() < 0.1 && !z.id.starts_with("pod-")).map(|z| (z.origin_vec(), z.origin_vec() + Vec3::new(z.body.width, 1.0, z.body.depth))).collect();
    assert!(feet.iter().any(|(lo, hi)| (lo.x..hi.x + 1.5).contains(&door.x) && (lo.z..hi.z).contains(&door.z)), "the town's stop stands behind its door: {feet:?}");
    let places = [door, spot(m, 20.0), spot(m, 214.0), yard(m - 1, 30.0), yard(m - 2, 28.0), yard(m - 2, -130.0), spot(m + 3, 120.0), spot(0, 30.0), spot(last, -200.0), yard(0, 400.0)];
    for (i, a) in places.iter().enumerate() {
        for b in &places[i + 1..] {
            let way = low.walk(*a, *b).unwrap_or_else(|| panic!("no way from {a:?} to {b:?}"));
            let length: f32 = way.windows(2).map(|w| w[0].distance(w[1])).sum();
            let least = (a.x - b.x).abs() + (a.z - b.z).abs();
            assert!(length < least + if (a.x - b.x).abs() < 6.0 * 74.0 { 154.0 } else { 410.0 }, "{length} m from {a:?} to {b:?}, {least} along and across: {way:?}");
            for w in way.windows(2) {
                let steps = (w[0].distance(w[1]) / 0.4).ceil().max(1.0);
                for k in 0..=steps as i32 {
                    let p = w[0].lerp(w[1], k as f32 / steps);
                    assert!(!feet.iter().any(|(lo, hi)| p.clamp(*lo, *hi).distance(p) < 0.2), "at {p:?} the way from {a:?} to {b:?} goes through a tram stop's foot");
                    let solid = low.walls_near(p, 2.0).into_iter().chain(halls.walls_near(&low, p + Vec3::Y, 2.0, |_, _| false)).filter(|s| s.y0 < y + 1.5 && s.y1 > y + 0.3);
                    for s in solid {
                        let (a, b, q) = (Vec2::new(s.a.0, s.a.1), Vec2::new(s.b.0, s.b.1), Vec2::new(p.x, p.z));
                        let on = a + (b - a) * ((q - a).dot(b - a) / (b - a).length_squared().max(1e-6)).clamp(0.0, 1.0);
                        assert!(q.distance(on) > s.half_thickness + 0.2, "at {p:?} the way runs into a wall {:?} to {:?}", s.a, s.b);
                    }
                }
            }
        }
    }
    // From a tram stop's yard you come straight into the halls on both sides.
    for t in &low.through {
        let (strip, z) = (t.strip, t.opening.z[0] + 20.0);
        for hall in [strip, strip + 1] {
            let way = low.walk(yard(strip, z), spot(hall, z)).expect("a way");
            let length: f32 = way.windows(2).map(|w| w[0].distance(w[1])).sum();
            assert!(length < 130.0, "{length} m from the stop's yard {strip} into hall {hall}: {way:?}");
        }
    }
    // The cargo hall has its own door beside where you watch it from: from home 1 and from the town's tram stop nobody walks round by its road.
    let cargo = crate::ways::cargo::entrance(&data, &low).expect("the cargo hall's way in");
    for (from, most) in [(yard(m - 2, 50.0), 290.0), (yard(m - 1, 24.0), 230.0), (door, 215.0)] {
        let way = low.walk(from, cargo).expect("a way");
        let length: f32 = way.windows(2).map(|w| w[0].distance(w[1])).sum();
        assert!(length < most, "{length} m from {from:?} to the cargo hall: {way:?}");
    }
    // From one yard into the next is a few steps, not round by a lane.
    let next = low.walk(yard(m - 2, 30.0), spot(m - 1, 50.0)).expect("a way");
    assert!(next.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>() < 100.0, "{next:?}");
}
