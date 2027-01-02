//! The carts of the lowest floor: that a round fits in its half hour, passes every shelf, and runs into nothing.

use super::*;
use crate::ring_plots::world_ship;
use crate::ways::halls::Halls;
use crate::ways::lowest::Side;

fn data_dir() -> std::path::PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn shipped() -> (std::sync::Arc<Lowest>, Carts) {
    let ship = world_ship(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    (ship.lowest.clone().expect("the world ship has a lowest floor"), Carts::load(&data_dir()).unwrap_or_else(|e| panic!("{e}")))
}

/// Every round of the ring.
fn rounds(low: &Lowest, carts: &Carts) -> Vec<Round> {
    let j = low.floor.plates() / low.floor.per() / carts.blocks;
    (0..low.strips.len() / 2).flat_map(|pair| (0..j).map(move |j| (pair, j))).filter_map(|w| Round::of(carts, low, w, None)).collect()
}

/// YOU NEVER WAIT MORE THAN HALF AN HOUR: every home of the ring has its shelf on exactly one round, and every round is done, all
/// its stops with it, before the cart sets off again.
#[test]
fn carts_every_home_is_on_one_round_and_every_round_fits() {
    let (low, carts) = shipped();
    let all = rounds(&low, &carts);
    let mut seen = std::collections::BTreeSet::new();
    for r in &all {
        assert!(r.busy_s() < carts.every_s - 20.0, "round {:?} takes {:.0} s with its {} stops", r.which, r.busy_s(), r.stops.len());
        for s in &r.stops {
            assert!(seen.insert((s.row, s.plate)), "two carts stop at row {} plate {}", s.row, s.plate);
        }
    }
    let homes = (0..low.floor.plates()).filter_map(|n| match low.under(n) {
        Under::Cell(col) => Some(col),
        _ => None,
    });
    let homes: usize = homes.map(|col| (0..low.strips.len() * 2).filter(|row| low.is_home(*row, col)).count()).sum();
    let longest = all.iter().map(Round::busy_s).fold(0.0, f64::max);
    println!("CARTS: {} rounds, {} homes, the longest {longest:.0} s and {:.0} m", all.len(), seen.len(), all[0].long_m);
    assert_eq!(seen.len(), homes, "homes no cart comes to");
}

/// A CART RUNS INTO NOTHING: the corners of everything that rolls stay clear of the pods, the shelves, the fire walls and the stations all
/// the way round, and beside each shelf the first trolley stands close enough to hand a crate across.
#[test]
fn carts_keep_clear_all_the_way_round() {
    let (low, carts) = shipped();
    let halls = Halls::load(&data_dir()).expect("halls.ron");
    let ship = world_ship(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    let feet: Vec<(Vec3, Vec3)> = ship.zones.iter().filter(|z| (f64::from(z.origin.1) - low.y).abs() < 0.1 && crate::tram::is_foot(&z.id)).map(|z| {
        let o = z.origin_vec();
        (o, o + Vec3::new(z.body.width, 3.0, z.body.depth))
    }).collect();
    assert!(!feet.is_empty(), "the ship has tram stops");
    // Home 1's round, its neighbour over the lane, and one at each end of the ring.
    let last = low.strips.len() / 2 - 1;
    let cargo = crate::ways::cargo::Cargo::load(&data_dir(), &halls, &crate::ways::things::Things::load(&data_dir()).expect("things.ron")).expect("cargo.ron");
    let things = crate::ways::things::Things::load(&data_dir()).expect("things.ron");
    let sets = crate::ways::sets::Sets::load(&data_dir(), &things).expect("sets.ron");
    let (at, corner) = (Some(cargo.dock_at(&low)), cargo.corner(&low));
    let hall: Vec<(Vec3, Vec3)> = cargo.stores.iter().flat_map(|s| s.solids()).chain(cargo.stops.iter().map(|(a, b)| (Vec3::from(*a), Vec3::from(*b)))).map(|(a, b)| (corner + a, corner + b)).collect();
    for (which, dock) in [((8usize, 0i64), None), ((8, 0), at), ((8, 1), at), ((0, 0), None), ((last, 3), None)] {
        let r = Round::of(&carts, &low, which, dock).expect("a round");
        let steps = (r.long_m / 0.25) as i32;
        for k in 0..steps {
            let s = f64::from(k) * 0.25;
            let parts = carts.parts().map(|(back, r)| (back, r.long_m, r.wide_m));
            for (back, long, wide) in parts {
                let (p, yaw) = r.place(s - f64::from(back));
                let (on, across) = (Vec3::new(yaw.sin(), 0.0, yaw.cos()), Vec3::new(yaw.cos(), 0.0, -yaw.sin()));
                let corners = [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)].map(|(a, b)| p + on * (a * long * 0.5) + across * (b * wide * 0.5));
                let set_out = sets.near(&low, p, 3.0).flat_map(|h| h.set.solids(&things).into_iter().map(move |b| h.of(b)));
                let boxes = feet.iter().copied().chain(set_out).chain(hall.iter().copied()).chain(carts.shelves_near(&low, p, 12.0).into_iter().map(|q| q.2)).chain(low.pods_near(p, 60.0).into_iter().flat_map(|(row, _, c)| {
                    let turned = row % 2 == 1;
                    let (along, round) = low.cell_m();
                    [low.pod.room, low.pod.refuge].map(|b| if turned { low.pod.turned((along as f32, round as f32), b) } else { b }).map(|(a, b)| (c + a, c + b))
                }));
                for (a, b) in boxes {
                    for c in corners {
                        assert!(c.x < a.x || c.x > b.x || c.z < a.z || c.z > b.z, "round {which:?}, {s:.1} m along: a corner at {c:?} is inside {a:?}..{b:?}");
                    }
                }
                for w in halls.walls_near(&low, p + Vec3::Y, 3.0, |_, _| false).into_iter().filter(|w| f64::from(w.y0) < low.y + 1.5) {
                    let (a, b) = (glam::Vec2::new(w.a.0, w.a.1), glam::Vec2::new(w.b.0, w.b.1));
                    let d = (b - a).normalize_or_zero();
                    for c in corners {
                        let q = glam::Vec2::new(c.x, c.z);
                        let t = (q - a).dot(d).clamp(0.0, (b - a).length());
                        assert!(q.distance(a + d * t) > w.half_thickness, "round {which:?}, {s:.1} m along: a corner at {c:?} is in a wall {:?} to {:?}", w.a, w.b);
                    }
                }
            }
        }
        // At the shelf.
        for stop in &r.stops {
            let first = f64::from(carts.hands_over_m());
            let (p, yaw) = r.place(stop.at_m - first);
            assert!(yaw.sin().abs() < 1e-3, "it stands askew at {stop:?}");
            let near = carts.shelves_near(&low, p, 8.0).into_iter().filter(|q| q.0 == stop.row).map(|q| ((q.2.0 + q.2.1) * 0.5).with_y(p.y)).min_by(|a, b| a.distance(p).total_cmp(&b.distance(p))).expect("its shelf");
            assert!((near.z - p.z).abs() < 0.05, "the trolley stands {:.2} m past the shelf of row {}", near.z - p.z, stop.row);
            let gap = (near.x - p.x).abs() - carts.shelf.deep_m * 0.5 - carts.train[1].wide_m * 0.5;
            assert!((0.1..0.4).contains(&gap), "the trolley is {gap:.2} m off the shelf of row {}", stop.row);
        }
        // Where a yard's door and a pod's roller door are, nothing of it stands while it is at a shelf: they step out freely.
        for stop in &r.stops {
            let parts = carts.parts().map(|(back, r)| (back, r.long_m));
            for (back, long) in parts {
                let (p, _) = r.place(stop.at_m - f64::from(back));
                for q in low.pods_near(p, 30.0).into_iter().filter(|q| q.0 == stop.row) {
                    let door = Vec3::new((low.pod.door.0 + low.pod.door.1) * 0.5, 0.0, low.pod.door_z);
                    let (along, round) = low.cell_m();
                    let door = if q.0 % 2 == 1 { low.pod.turned((along as f32, round as f32), (door, door)).0 } else { door } + q.2;
                    let clear = (p.x - door.x).abs() > carts.train[1].wide_m * 0.5 + 0.6 || (p.z - door.z).abs() > long * 0.5 + 0.6;
                    assert!(clear, "a part of the cart stands in front of the roller door of row {} at {p:?}", q.0);
                }
            }
        }
    }
    // (The fire walls are where the lanes go through them, so the test above would see a lane too low or too far over.)
    assert!(!low.openings(16, Side::Fore, low.floor.per()).is_empty());
}

/// The clock: it sets off on the whole half hour, stands at every stop as long as it says, comes when `until` says, and a turn of the
/// clock later it is where it was. Its bends are no tighter than it can steer.
#[test]
fn carts_run_by_the_clock() {
    let (low, carts) = shipped();
    let r = Round::of(&carts, &low, (8, 0), None).expect("home 1's round");
    let home = low.floor.plate_at(20.0);
    let k = r.stops.iter().position(|s| s.row == 32 && s.plate == home).expect("home 1 is on it");
    let start = carts.every_s * 41.0;
    assert_eq!(r.at(start).along_m, 0.0);
    let wait = r.until(k, start);
    let there = r.at(start + wait + 1.0);
    assert_eq!(there.stands, Some(k), "{wait} s after it set off it is {there:?}");
    assert_eq!(r.until(k, start + wait + 1.0), 0.0);
    assert!((r.until(k, start + wait + carts.running.stand_s + 1.0) - (carts.every_s - carts.running.stand_s - 1.0)).abs() < 1e-6);
    // No jump, and never faster than it may be.
    let (mut last, mut fastest) = (r.at(start), 0.0_f64);
    for t in 1..(carts.every_s * 10.0) as i32 {
        let now = r.at(start + f64::from(t) * 0.1);
        let d = now.along_m - last.along_m;
        assert!((-1e-9..carts.running.speed_m_s * 0.1 + 1e-6).contains(&d), "{t}: from {last:?} to {now:?}");
        fastest = fastest.max(now.speed_m_s);
        last = now;
    }
    assert!((last.along_m - r.long_m).abs() < 1e-6 && (fastest - carts.running.speed_m_s).abs() < 1e-6, "{last:?} of {} m, {fastest} m/s", r.long_m);
    // The bends: the way turns no faster than the circle it is given, over a metre.
    for k in 0..(r.long_m as i32) {
        let (a, b) = (r.place(f64::from(k)).1, r.place(f64::from(k) + 1.0).1);
        let turn = (b - a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        assert!(turn.abs() < 1.35 / carts.turn_m, "{k} m along it turns {:.0} degrees in a metre", turn.to_degrees());
    }
    assert!(Round::near(&carts, &low, Vec3::new(20.0, low.y as f32, 20.0), (30.0, 30.0)).contains(&(8, 0)));
}

/// TWO CARTS NEVER MEET: home 1's round, the one over each lane and the ones beside it along the ring, all half an hour long.
#[test]
fn carts_never_meet_one_another() {
    let (low, carts) = shipped();
    let halls = Halls::load(&data_dir()).expect("halls.ron");
    let dock = Some(Moving::load(&data_dir(), &halls).unwrap_or_else(|e| panic!("{e}")).cargo.dock_at(&low));
    let all: Vec<Round> = [(8usize, 0i64), (8, 1), (8, -1), (7, 0), (9, 0)].into_iter().filter_map(|w| Round::of(&carts, &low, w, dock)).collect();
    assert_eq!(all.len(), 5);
    for t in 0..(carts.every_s as i32) {
        let places: Vec<Vec<Vec3>> = all.iter().map(|r| {
            let s = r.at(f64::from(t)).along_m;
            carts.parts().map(|(back, _)| r.place(s - f64::from(back)).0).collect()
        }).collect();
        for (k, a) in places.iter().enumerate() {
            for (m, b) in places.iter().enumerate().skip(k + 1) {
                for (p, q) in a.iter().flat_map(|p| b.iter().map(move |q| (p, q))) {
                    assert!(p.distance(*q) > 1.3, "{t} s: the carts of {:?} and {:?} are at {p:?} and {q:?}", all[k].which, all[m].which);
                }
            }
        }
    }
}
