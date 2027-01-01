//! Walks over the lowest floor: that they go through no wall, and not far round.

use glam::Vec2;

use super::*;
use crate::ring_plots::world_ship;
use crate::ways::halls::Halls;

/// Between places all over the ship: a walk touches no fire wall, pod, post or kerb, and is no more than three homes longer than straight along and across; over many
/// halls no more than to the next lane and back, which runs straight through them where parks have no doors.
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
    let places = [spot(m, 20.0), spot(m, 214.0), yard(m - 1, 30.0), yard(m - 2, 28.0), yard(m - 2, -130.0), spot(m + 3, 120.0), spot(0, 30.0), spot(last, -200.0), yard(0, 400.0)];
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
    for (from, most) in [(yard(m - 2, 50.0), 290.0), (yard(m - 1, 24.0), 230.0)] {
        let way = low.walk(from, cargo).expect("a way");
        let length: f32 = way.windows(2).map(|w| w[0].distance(w[1])).sum();
        assert!(length < most, "{length} m from {from:?} to the cargo hall: {way:?}");
    }
    // From one yard into the next is a few steps, not round by a lane.
    let next = low.walk(yard(m - 2, 30.0), spot(m - 1, 50.0)).expect("a way");
    assert!(next.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>() < 100.0, "{next:?}");
}
