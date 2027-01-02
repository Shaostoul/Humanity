//! The signs of a tram stop: that they hang in its rooms and over nobody's head, and that the map is true.

use super::*;
use crate::ring_plots::world_ship;
use crate::ship_structure::ShipStructure;
use crate::tram::{foot_id, platform_id, station_id};

fn aboard() -> (ShipStructure, Halls, Signs) {
    let data = Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let halls = Halls::load(&data).unwrap_or_else(|e| panic!("{e}"));
    let signs = Signs::load(&data, &halls).unwrap_or_else(|e| panic!("{e}"));
    (world_ship(&data).unwrap_or_else(|e| panic!("{e}")), halls, signs)
}

/// The rooms of stop `stop`, hall first, from corner to corner.
fn rooms(ship: &ShipStructure, stop: &str) -> [(Vec3, Vec3); 3] {
    [station_id(stop), platform_id(stop), foot_id(stop)].map(|id| {
        let z = ship.zones.iter().find(|z| z.id == id).unwrap_or_else(|| panic!("no {id}"));
        (z.origin_vec(), z.origin_vec() + Vec3::new(z.body.width, z.body.height, z.body.depth))
    })
}

/// EVERY SIGN HANGS IN ITS ROOM, before the wall it is on and under the ceiling, and what hangs free hangs over everybody's head.
#[test]
fn signs_of_a_stop_hang_in_its_rooms_and_over_nobody_s_head() {
    let (ship, halls, signs) = aboard();
    let low = ship.lowest.as_ref().expect("a lowest floor");
    let tracks = ship.tram_tracks();
    for track in &tracks {
        for (n, stop) in track.line.calls_at.iter().enumerate() {
            let [hall, platform, foot] = rooms(&ship, stop);
            let c = Corners { hall: hall.0, platform: platform.0, foot: foot.0 };
            let shapes = signs.of_stop(&halls, low, track, n, &c, Some(18));
            assert!(shapes.values().map(|s| s.1.len()).sum::<usize>() > 300, "{stop}: hardly a sign");
            for v in shapes.values().flat_map(|s| &s.0) {
                let at = c.hall + Vec3::from(v.position);
                // (Their walls are 20 cm thick.)
                let inside = |(lo, hi): (Vec3, Vec3)| at.cmpge(lo + Vec3::new(0.19, 1.0, 0.19)).all() && at.cmple(hi - Vec3::new(0.19, 0.2, 0.19)).all();
                assert!([hall, platform, foot].into_iter().any(inside), "{stop}: a sign at {at} is in no room of it");
            }
        }
    }
    for s in signs.stops.signs.iter().filter(|s| s.hung_to.is_some()) {
        assert!(s.at.1 > 2.3, "{s:?} hangs in somebody's way");
    }
}

/// THE MAP IS TRUE: the stops lie on it as they lie along the line, the trams go along between them, and on the platform aft is where it is
/// for who stands there and looks at the wall.
#[test]
fn signs_a_stop_s_map_shows_the_line_as_it_lies() {
    let (ship, _, signs) = aboard();
    let tracks = ship.tram_tracks();
    for track in &tracks {
        let [hall, platform, foot] = rooms(&ship, &track.line.calls_at[0]);
        let c = Corners { hall: hall.0, platform: platform.0, foot: foot.0 };
        let of = |room: Room| signs.stops.signs.iter().find(|s| s.room == room && matches!(s.is, What::Map(_))).expect("a map");
        for room in [Room::Hall, Room::Platform, Room::Foot] {
            let (s, What::Map(long)) = (of(room), &of(room).is) else { unreachable!() };
            let on = s.on_map(track, &c).expect("it is a map");
            let back = s.back(&c);
            let half = Vec3::Y.cross(s.normal()).abs() * (long * 0.5);
            for now in [0.0, 41.0, 333.0, 2_000.5] {
                for (at, _) in track.cars(now) {
                    let p = on.first + on.per_m * (at.x - track.from.x);
                    assert!((p - back).dot(s.normal()) > 0.0 && ((p - back).abs() * Vec3::new(1.0, 0.0, 1.0)).cmple(half + THICK_M + 1e-3).all(), "{room:?}: a tram beside the map at {p}");
                }
            }
        }
        assert!(of(Room::Platform).on_map(track, &c).is_some_and(|m| m.per_m.x > 0.0), "aft is aft");
    }
}
