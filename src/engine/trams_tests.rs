use super::*;
use crate::engine::footing::{ElevatorCars, Footing};

fn ship() -> ShipStructure {
    humanity_ship::ring_plots::world_ship(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the world ship")
}

/// The first moment from `from` on when `is` holds.
fn when(from: f64, is: impl Fn(f64) -> bool) -> f64 {
    (0..60_000).map(|k| from + f64::from(k) * 0.05).find(|t| is(*t)).expect("no such moment in 50 minutes")
}

/// The clock: real time by itself; in a shared world the relay's, slid onto and not jumped to when the two
/// are near, and nearest the message that came with the least delay.
#[test]
fn the_cars_run_by_the_relay_s_clock() {
    let mut t = Trams::default();
    assert_eq!(t.advance(1000.0, 0.02), 1000.0);
    t.hear(1002.0, 1000.0);
    let mut own = 1000.0;
    let mut last = 1000.0;
    for _ in 0..60 * 60 {
        own += 1.0 / 60.0;
        let now = t.advance(own, 1.0 / 60.0);
        assert!(now > last && now - last < 1.06 / 60.0, "the clock jumped {:.4} s in a frame", now - last);
        last = now;
    }
    assert!((last - own - 2.0).abs() < 1e-6, "a minute on it is {:.3} s ahead", last - own);
    // A late message tells nothing new; a relay far off is another relay's word.
    t.hear(own + 1.4, own);
    assert!(t.heard_s.is_some_and(|h| (1.99..=2.0).contains(&h)), "{:?}", t.heard_s);
    t.hear(own - 500.0, own);
    assert_eq!(t.advance(own + 0.02, 0.02), own + 0.02 - 500.0, "far off it is set at once");
}

/// A RIDE ON THE SHIP'S OWN LINE, a frame at a time, by the rules the walk asks: a person on the town's
/// platform walks into the car when its doors open, stands on its floor the whole way (never on the street
/// 18 m over the tunnel), and is at the next stop when the doors open there.
#[test]
fn a_ride_from_the_town_to_the_next_stop() {
    let ship = ship();
    let tracks = ship.tram_tracks();
    let t = &tracks[0];
    let (l, _) = (t.line, ());
    let town = l.calls_at.iter().position(|s| s == "town").expect("the line calls at the town");
    let boards = when(1.0e9, |now| t.car_at(0, now).at == Some(town) && t.car_at(0, now).doors >= 1.0);
    let (car, at) = t.car_pos(0, boards);
    let mut feet = car + Vec3::new(l.car.doors_at_m[0], 0.0, 0.0);
    let rooms = Vec::new();
    let cars = ElevatorCars::new();
    let gets_off = when(boards + 30.0, |now| t.car_at(0, now).at == Some(at.next) && t.car_at(0, now).doors >= 1.0);
    let mut now = boards;
    while now < gets_off {
        let next = now + 1.0 / 60.0;
        if let Some(p) = put(&tracks, feet, Some(now), next) {
            assert!(!p.off_the_track, "at {:.1} s the car left them behind", next - boards);
            feet = p.feet;
        }
        let built = t.floors(next);
        let floor = Footing { rooms: &rooms, ship: Some(&ship), cars: &cars, built: &built }.floor_under(feet + Vec3::Y * 1.7, feet.y);
        assert!(floor.is_some_and(|f| (f - t.from.y).abs() < 1e-3), "at {:.1} s the floor under a rider is {floor:?}, the car's {:.2}", next - boards, t.from.y);
        now = next;
    }
    let stop = t.stops_m[at.next] as f32 + t.from.x;
    assert!((feet.x - stop - l.car.doors_at_m[0]).abs() < 0.05, "they are {:.2} m from the door they stood at", feet.x - stop);
    assert!(card(&ship, &tracks, feet, now).is_some_and(|c| c.id == "tram-main-street"), "a rider's card is the tram's");
}

/// The card on a platform says the ways the line goes from it, and there is none in the street.
#[test]
fn the_board_on_each_platform() {
    let ship = ship();
    let tracks = ship.tram_tracks();
    let n = tracks[0].line.calls_at.len();
    for (i, stop) in tracks[0].line.calls_at.iter().enumerate() {
        let z = ship.zones.iter().find(|z| z.id == platform_id(stop)).unwrap();
        let feet = z.origin_vec() + Vec3::new(z.body.width * 0.5, 0.0, 1.5);
        let c = card(&ship, &tracks, feet, 1.0e9).unwrap_or_else(|| panic!("no card on {stop}'s platform"));
        assert_eq!(c.actions.len(), if i == 0 || i + 1 == n { 1 } else { 2 }, "{stop}: {:?}", c.actions);
        assert!(card(&ship, &tracks, feet + Vec3::Y * 18.0, 1.0e9).is_none());
        // The words are there, in both languages' own keys: no key shows on the card.
        for words in c.actions.iter().chain([&c.display_name, &c.purpose]) {
            assert!(!words.contains("tram.") && !words.contains("tram_stops."), "{stop}: {words}");
        }
    }
}

/// WHAT IS DRAWN IS WHAT IS THERE. The car's sides, but not its doorways, stand where the walk stops at
/// them; nothing of the car reaches past a platform's edge, the tunnel's walls or its roof.
#[test]
fn the_car_fits_its_tunnel_and_its_doorways_are_clear() {
    let ship = ship();
    let tracks = ship.tram_tracks();
    let c = &tracks[0].line.car;
    let body = tram_look::car(c);
    let edge = c.width_m * 0.5 + GAP_M;
    for (of, (v, ix)) in &body.0 {
        assert!(!ix.is_empty() && ix.iter().all(|i| (*i as usize) < v.len()));
        for p in v.iter().map(|v| Vec3::from(v.position)) {
            assert!(p.z <= c.width_m * 0.5 + 1e-4 && p.z >= -c.width_m * 0.5 - 1e-4 && p.x.abs() <= c.length_m * 0.5 + 0.03, "{of:?} at {p:?} is outside the car");
        }
        // No solid part stands in a doorway between the floor and a person's head.
        for t in ix.chunks(3) {
            let [a, b, d] = [0, 1, 2].map(|k| Vec3::from(v[t[k] as usize].position));
            let (lo, hi) = (a.min(b).min(d), a.max(b).max(d));
            for door in &c.doors_at_m {
                let half = c.door_width_m * 0.5 - 0.02;
                let hits = lo.x < door + half && hi.x > door - half && lo.z < c.width_m * 0.5 && hi.z > 0.5 && lo.y < 1.9 && hi.y > 0.05;
                assert!(!hits, "{of:?} from {lo:?} to {hi:?} stands in the doorway at {door} m");
            }
        }
    }
    let last = *tracks[0].stops_m.last().unwrap() as f32;
    let platforms = [(-9.4, 9.4), (last - 9.4, last + 9.4)];
    // Every place the car can be, as a box in the tunnel's own metres (from the platform's edge).
    let (lo, hi) = (Vec3::new(-c.length_m * 0.5, -0.34, -edge - c.width_m * 0.5), Vec3::new(last + c.length_m * 0.5, c.height_m + 0.12, -GAP_M));
    for (of, a, b) in tram_look::tunnel((-OVERRUN_M, last + OVERRUN_M), &platforms, c, GAP_M) {
        assert!(a.cmplt(b).all(), "{of:?}: {a:?} to {b:?}");
        assert!(a.cmpge(hi).any() || b.cmple(lo).any(), "{of:?} from {a:?} to {b:?} stands in the car's way");
        for (from, to) in platforms {
            assert!(b.y <= 0.0 || a.y >= 2.9 || b.z <= -5.9 || b.x <= from + 1e-3 || a.x >= to - 1e-3, "{of:?} from {a:?} to {b:?} walls off a platform");
        }
    }
    for (of, (v, _)) in &tram_look::module(c, GAP_M).0 {
        let in_the_way = v.iter().any(|v| v.position[1] > -0.34 && v.position[1] < c.height_m + 0.12 && v.position[2] > lo.z && v.position[2] < hi.z);
        assert!(!in_the_way, "the tunnel's {of:?} stands in the car's way");
    }
}
