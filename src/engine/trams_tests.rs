use super::*;
use crate::engine::footing::{ElevatorCars, Footing};
use humanity_ship::ways::halls::{Halls, On, Round};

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
    // A late message tells nothing new, however late: no car jumps for it, nor for the next one.
    for late in [0.6, 2.5, 4.0, 40.0, 0.0] {
        t.hear(own + 2.0 - late, own);
        own += 0.02;
        let now = t.advance(own, 0.02);
        assert!((now - own - 2.0).abs() < 0.01, "a message {late} s late moved the cars by {:.2} s", now - own - 2.0);
    }
    // Another relay's clock is taken as it is, once it has let us in.
    t.joined = true;
    t.hear(own - 500.0, own);
    assert_eq!(t.advance(own + 0.02, 0.02), own + 0.02 - 500.0, "far off it is set at once");
}

/// A PERSON'S WALK IS THEIR OWN, IN A CAR AS ON A PLATFORM: stepping in through the door at any stop their
/// speed reads as it did on the platform (never a leap that would stand the figure still for a step); and
/// sitting still at full speed they do not walk at all.
#[test]
fn a_walk_goes_on_through_the_car_s_door() {
    let ship = ship();
    let tracks = ship.tram_tracks();
    let t = &tracks[0];
    let dt = 1.0 / 60.0;
    for stop in 0..t.stops_m.len() {
        let mut now = when(1.0e9, |now| t.car_at(0, now).at == Some(stop) && t.car_at(0, now).lets_out());
        let (mut feet, aboard) = t.boards_at(stop)[1];
        let mut walk = humanity_animation::MotionTracker::default();
        let mut read = |feet: Vec3, was: f64, now: f64| {
            walk.carried(Rides::between(&tracks, was, now).took(feet));
            // Facing the car (-z), no smoothing; a leap over 100 m/s would stand the figure still.
            let input = walk.observe(feet, std::f32::consts::PI, dt as f32, 0.0, 100.0);
            input.speed.hypot(input.side)
        };
        read(feet, now, now);
        while feet.z > aboard.z {
            feet.z -= 1.4 * dt as f32;
            let speed = read(feet, now, now + dt);
            assert!((speed - 1.4).abs() < 0.02, "stop {stop}, {:.2} m from the car's middle: they walk at {speed} m/s", feet.z - aboard.z);
            now += dt;
        }
        let seat = feet - t.car_pos(0, now).0;
        for _ in 0..60 * 60 {
            feet = t.car_pos(0, now + dt).0 + seat;
            let speed = read(feet, now, now + dt);
            assert!(speed < 0.1, "stop {stop}, sitting still they walk at {speed} m/s");
            now += dt;
        }
    }
}

/// A WAY ASKED FOR IN A CAR is the ride and what comes after it: at a stop with the doors open out there,
/// when what you look for is there; to stay aboard when the way goes on by tram; and under way the next
/// stop and on from it.
#[test]
fn a_way_asked_for_in_a_car() {
    use crate::gui::pages::maps::directions::way_from;
    use crate::gui::MapDirections;
    let ship = ship();
    let tracks = ship.tram_tracks();
    let t = &tracks[0];
    let stop = |id: &str| t.line.calls_at.iter().position(|s| s == id).unwrap();
    let (mut ways, _) = humanity_ship::route::Ways::build(&ship, &[], &[]);
    let mut way = |feet: Vec3, now: f64, to: &str| {
        let zone = ship.zones.iter().find(|z| z.id == to).unwrap();
        let tram = in_tram(&tracks, feet, now).expect("they are in the car");
        way_from(&ship, &mut ways, feet, Some(tram), Some(format!("zone:{to}")), zone.origin_vec() + Vec3::new(38.0, 0.0, 5.0), true)
    };
    let town = when(1.0e9, |now| t.car_at(0, now).at == Some(stop("town")) && t.car_at(0, now).lets_out() && t.car_at(0, now).next == stop("hub"));
    for seat in [Vec3::new(-6.0, 0.0, -1.0), Vec3::new(3.0, 0.0, 0.5)] {
        let feet = t.car_pos(0, town).0 + seat;
        let MapDirections::Walk { line, rides, .. } = way(feet, town, "town-centre") else { panic!("no way out at the town") };
        assert!(!rides.tram && line[0].0.distance(feet) < 6.0, "out by the near door: from {:?}", line[0]);
        let MapDirections::Walk { line, legs, .. } = way(feet, town, "hub-green") else { panic!("no way on to the hub") };
        assert!(line[0].0.x - feet.x > 1000.0 && legs[0].contains("hub end"), "stay aboard: {legs:?} from {:?}", line[0]);
        // Under way, 30 s after it left.
        let later = when(town, |now| t.car_at(0, now).at.is_none()) + 30.0;
        let feet = t.car_pos(0, later).0 + seat;
        let MapDirections::Walk { legs, .. } = way(feet, later, "town-centre") else { panic!("no way back") };
        assert!(legs[0].contains("hub end") && legs.len() > 2, "on to the hub's stop and back: {legs:?}");
        assert_eq!(way(feet, later, "hub-platform"), MapDirections::Not("maps.find.tram_stay"));
    }
}

/// A RIDE ON THE SHIP'S OWN LINE, a frame at a time, by the rules the walk asks: a person on the town's
/// platform walks into the car when its doors open, stands on its floor the whole way (never on the street
/// 18 m over the tunnel), and is at the next stop when the doors open there.
#[test]
fn a_ride_from_the_town_to_the_next_stop() {
    let ship = ship();
    let tracks = ship.tram_tracks();
    let t = &tracks[0];
    let l = t.line;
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
        let floor = Footing { rooms: &rooms, ship: Some((&ship).into()), cars: &cars, built: &built }.floor_under(feet + Vec3::Y * 1.7, feet.y);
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

/// A CAR SWAYS A LITTLE under way, never more than the gap at a platform's edge, and hangs still where it stands.
#[test]
fn a_tram_sways_softly_and_hangs_still_at_a_stop() {
    let mut most = 0.0f32;
    for k in 0..4000 {
        let now = 1.8e9 + f64::from(k) * 0.05;
        let (turn, by) = sway(now, 20.0, 20.0, 2.8);
        // Its floor's edge, and its roof by the slot.
        let moved = |p: Vec3| (turn * p + by - p).length();
        most = most.max(moved(Vec3::new(9.0, 0.0, 1.3)));
        assert!(moved(Vec3::Y * 2.8) < 1e-5, "it turns about the slot");
        assert_eq!(sway(now, 0.0, 20.0, 2.8), (Quat::IDENTITY, Vec3::ZERO));
    }
    assert!((0.008..0.02).contains(&most), "its floor moves {most} m at the most");
}

/// WHAT IS DRAWN IS WHAT IS THERE. The car's sides, but not its doorways, stand where the walk stops at
/// them; nothing of the car reaches past a platform's edge, the tunnel's walls or its roof.
#[test]
fn the_car_fits_its_way_and_its_doorways_are_clear() {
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
    let platforms = tracks[0].platforms(&ship);
    assert_eq!(platforms.len(), 3, "{platforms:?}");
    // Every place the car can be, as a box in the way's own metres (from the platform's edge).
    let (lo, hi) = (Vec3::new(-c.length_m * 0.5, -0.17, -edge - c.width_m * 0.5), Vec3::new(last + c.length_m * 0.5, c.height_m + 0.12, -GAP_M));
    for (of, a, b) in tram_look::way((-OVERRUN_M, last + OVERRUN_M), c, GAP_M) {
        assert!(a.cmplt(b).all(), "{of:?}: {a:?} to {b:?}");
        assert!(a.cmpge(hi).any() || b.cmple(lo).any(), "{of:?} from {a:?} to {b:?} stands in the car's way");
        // Nothing stands under it: it hangs free, and all there is of its way is over its roof.
        assert!(a.y > hi.y, "{of:?} from {a:?} to {b:?} is not over the car's roof");
        for &(from, to) in &platforms {
            assert!(b.y <= 0.0 || a.y >= 2.7 || b.z <= -2.8 || b.x <= from + 1e-3 || a.x >= to - 1e-3, "{of:?} from {a:?} to {b:?} walls off a platform");
        }
    }
    // It goes through whole halls and strips by turns, a platform in every strip it stops in, and nothing that repeats there
    // is in a car's way or a platform's.
    let low = ship.lowest.as_ref().expect("the lowest floor");
    let mut spans = spans(low, &tracks[0]);
    spans.sort_by(|a, b| a.1.total_cmp(&b.1));
    assert!(spans.windows(2).all(|w| w[0].0 != w[1].0 && (w[0].2 - w[1].1).abs() < 0.01), "{spans:?}");
    assert!(spans.first().is_some_and(|s| s.0 == 1) && spans.last().is_some_and(|s| s.0 == 1), "{spans:?}");
    for (from, to) in platforms.iter().map(|(a, b)| (a + tracks[0].from.x, b + tracks[0].from.x)) {
        // (Its aft end goes 10 cm into the fire wall, which is thicker than that.)
        assert!(spans.iter().any(|s| s.0 == 1 && s.1 <= from + 0.11 && s.2 >= to), "the platform from {from} to {to} m stands in no strip");
    }
    for (what, parts, on_platform) in [("hall", tram_look::over_hall(55.0, c, GAP_M), false), ("strip", tram_look::over_strip(19.0, c, GAP_M), true)] {
        for (of, (v, _)) in &parts.0 {
            for p in v.iter().map(|v| v.position) {
                assert!(p[1] > hi.y, "a {what}'s {of:?} hangs lower than the car's roof: {p:?}");
                assert!(!(on_platform && p[1] > -0.04 && p[2] > -0.05), "a strip's {of:?} stands on the platform: {p:?}");
            }
        }
    }
    // What the car hangs by goes through the slot, and runs in the beam between its plates, its coils over it.
    let mid = tram_look::mid_m(c, GAP_M);
    let beam: Vec<_> = tram_look::way((-OVERRUN_M, last + OVERRUN_M), c, GAP_M).into_iter().filter(|(_, a, b)| b.x - a.x > 1.0).collect();
    for p in body.0[&Stuff::Dark].0.iter().map(|v| Vec3::from(v.position)).filter(|p| p.y > hi.y + 0.01) {
        let p = p + Vec3::Z * mid;
        for (of, a, b) in &beam {
            let inside = p.y > a.y && p.y < b.y && p.z > a.z && p.z < b.z;
            assert!(!inside, "the car's sled at {p:?} is in the beam's {of:?} from {a:?} to {b:?}");
        }
    }
    let top = body.0[&Stuff::Dark].0.iter().map(|v| v.position[1]).fold(0.0, f32::max);
    let coils = beam.iter().find(|(of, _, _)| *of == Stuff::Copper).expect("a motor");
    assert!(top < coils.1.y && top > tram_look::beam_m(c), "the sled ends {top} m up, under the coils at {} and in the beam from {}", coils.1.y, tram_look::beam_m(c));
    // THE PIPES STEP OVER IT: data/ways/halls.ron says where the beam hangs, and what runs round the ring under the ceiling goes high enough.
    let halls = Halls::load(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("halls.ron");
    let o = halls.over_trams;
    let plate = low.floor.plate(low.floor.plate_at(f64::from(tracks[0].from.z))).z;
    assert!((plate[1] - f64::from(tracks[0].from.z) - f64::from(o.line_m)).abs() < 1e-3, "over_trams.line_m: the tram's middle is at z {} in the plate to {}", tracks[0].from.z, plate[1]);
    let (under, over) = beam.iter().fold((f32::MAX, 0.0f32), |(u, t), (_, a, b)| (u.min(a.y), t.max(b.y)));
    let floor = (low.hung_y - low.y) as f32;
    assert!(o.under_m > floor + over, "what steps over the beam lies {} m up, and the beam's top is {}", o.under_m, floor + over);
    for part in halls.parts.iter().filter(|p| p.z == Round::Whole && p.y.1 > floor + under && p.y.0 < floor + over && p.y.0 > 1.0) {
        let crosses = part.on.iter().any(|on| matches!(on, On::HallTram | On::StripTram));
        assert!(!crosses || part.steps_over, "{} from {} to {} m goes through the tram's beam", part.of, part.y.0, part.y.1);
    }
    // As high over the lowest floor as the plan hangs it.
    assert!((f64::from(tracks[0].from.y) - low.hung_y).abs() < 1e-3, "data/ship/tram_stop.ron and data/ways/ring.ron do not agree how far down the trams run");
}

/// A RIDE IS COUNTED WHEN THE TRAM SETS OFF WITH YOU IN IT (2026-12-27, a guest's first steps): not on stepping in, not again on
/// the way, and never for the person who stepped out before the doors shut.
#[test]
fn a_ride_counts_when_the_tram_sets_off_with_you_in_it() {
    let ship = ship();
    let tracks = ship.tram_tracks();
    let t = &tracks[0];
    let town = t.stands_open("town").expect("the line calls at the town");
    let seat = Vec3::new(3.0, 0.0, 0.5);
    let (mut was, mut rides) = (None, 0);
    for k in 0..1200 {
        let now = town + f64::from(k) * 0.1;
        let aboard = in_tram(&tracks, t.car_pos(0, now).0 + seat, now);
        rides += u32::from(sets_off(was, aboard));
        if k == 0 {
            assert!(aboard.is_some_and(|a| a.here.is_some()) && rides == 0, "stepped in while it stands: {aboard:?}");
        }
        was = aboard;
        if rides > 0 && t.car_at(0, now).at.is_none() {
            break;
        }
    }
    assert_eq!(rides, 1, "once, as it set off");
    let standing = in_tram(&tracks, t.car_pos(0, town).0 + seat, town);
    assert!(!sets_off(standing, None) && !sets_off(None, None) && !sets_off(was, was), "out again, elsewhere, or already on the way");
}
