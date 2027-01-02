//! The ways of the ship (mod.rs).

use super::lowest::{Lowest, Side, Under};
use super::*;
use crate::ring_plots::{world_plan, world_ship};
use crate::ship_gen::{generate, GenData};
use crate::ship_structure::ShipStructure;
use glam::Vec3;

fn data_dir() -> std::path::PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn ways() -> Ways {
    Ways::load(&data_dir()).unwrap_or_else(|e| panic!("{e}"))
}

/// THE SHIPPED FILES FIT TOGETHER, and every kind they have is laid somewhere, with a word for its signs.
#[test]
fn ways_shipped_files_fit_together() {
    let w = ways();
    for k in &w.kinds.kinds {
        assert!(w.laid(&k.id).is_some(), "nothing lays '{}'", k.id);
        #[cfg(feature = "native")]
        assert!(humanity_core::i18n::has(&k.name), "{} is no key of en.json", k.name);
    }
}

/// A FILE THAT DOES NOT FIT SAYS SO IN WORDS: what is wrong, and in which file.
#[test]
fn ways_that_do_not_fit_are_refused_by_name() {
    let good = ways();
    let bad = |change: &dyn Fn(&mut Ways)| {
        let mut w = good.clone();
        change(&mut w);
        w.check().expect_err("this does not fit")
    };
    let kind = |w: &mut Ways, id: &str, f: &dyn Fn(&mut Kind)| f(w.kinds.kinds.iter_mut().find(|k| k.id == id).expect("a kind"));
    let says = |e: String, file: &str, word: &str| assert!(e.contains(file) && e.contains(word), "{e}");
    says(bad(&|w| w.ring.lay[0].kind = "canal".into()), RING_FILE, "canal");
    says(bad(&|w| w.ring.lay.retain(|l| l.kind != STREET)), RING_FILE, "no home is reached");
    says(bad(&|w| kind(w, TRAM, &|k| k.tram = None)), KINDS_FILE, "how its cars run");
    says(bad(&|w| w.meets.meets.clear()), MEETS_FILE, "no row says");
    // The tram back on the floor: it would cross every hall's road on it, which the rule for what hangs does not allow.
    says(bad(&|w| kind(w, TRAM, &|k| k.level = Level::Lowest)), MEETS_FILE, "on two levels");
    says(bad(&|w| kind(w, LANE, &|k| k.goes_first = 40)), KINDS_FILE, "one must go first");
    for (text, word) in [("(kinds: [], roads: 1)", "roads"), ("(kinds: [(id: \"a\")])", "name")] {
        let e = Kinds::from_ron(text).expect_err(text);
        assert!(e.contains(KINDS_FILE) && e.contains(word), "{e}");
    }
}

/// WHAT RUNS ALONG FITS WHERE IT IS LAID on the world ship's rings: a lane and a tram line under an avenue, a hall's road
/// in its hall; and what hangs leaves the room under it that the widest thing on the lowest floor needs.
#[test]
fn ways_fit_where_they_are_laid() {
    let d = GenData::load(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    let w = &d.rules.ways;
    let wide = |id: &str| w.kinds.get(id).expect(id).wide_m();
    let stack = &d.rules.stack;
    let lowest_m = stack.deck_m + stack.underside_m;
    for (id, order) in &d.orders {
        let plan = generate(id, order, &d.rules, &d.bow);
        for ring in plan.rings.iter().filter(|r| w.laid_on(LANE, r.radius_m).is_some()) {
            let g = &ring.grid;
            assert!(wide(LANE) <= g.path_around_m + 1e-6 && wide(TRAM) <= g.path_around_m, "{id}: under a path {} m wide", g.path_around_m);
            assert!(wide(HALL_ROAD) + wide(ROUND_TRAM) < stack.hangar_m, "{id}: in a hall {} m wide", stack.hangar_m);
        }
    }
    for k in w.kinds.kinds.iter().filter(|k| k.level == Level::Lowest) {
        // (Under a tram's floor are only the car's own 0.2 m and a little sway: it hangs from above.)
        assert!(k.clear_m > 0.0 && w.ring.hung_m + 0.3 + k.clear_m <= lowest_m + 1e-6, "{}: {} m clear under what hangs {} m down", k.id, k.clear_m, w.ring.hung_m);
        assert!(w.ring.door_m.1 < lowest_m - stack.deck_m, "a door in the fire wall is lower than the wall");
    }
}

/// The lowest floor of the world ship.
fn lowest() -> (ShipStructure, std::sync::Arc<Lowest>) {
    let ship = world_ship(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    let low = ship.lowest.clone().expect("the world ship has a lowest floor");
    (ship, low)
}

/// NOBODY WALKS OUT OF THE RING (BUG-NEW-2): at both ends of every ring, on the lowest floor and up on the grass, a body that walks or
/// runs at the end stays on the floor, at a walk's steps and at the longest of a slow computer's; and no place stands in the wall.
#[test]
fn ways_the_rings_ends_stop_a_walker() {
    use crate::wall_collision::{resolve, EYE_HEIGHT_M, PLAYER_RADIUS};
    let (ship, low) = lowest();
    let (plan, ..) = world_plan(&data_dir()).expect("the world ship generates");
    assert_eq!(low.ends.len(), plan.rings.len() * 2, "two ends a ring");
    for (ring, ends) in plan.rings.iter().zip(low.ends.chunks(2)) {
        let (x0, x1) = (ring.x0 - low.floor.origin_x, ring.x1 - low.floor.origin_x);
        for (x, aft) in ends.iter().flat_map(|e| [(e.under_m, e.aft), (e.over_m, e.aft)]) {
            assert!(x >= x0 && x <= x1 && if aft { x1 - x } else { x - x0 } < 3.0, "{} ends at {x0} and {x1}, and stops a walker at {x}", ring.id);
        }
        for e in ends {
            let out = if e.aft { 1.0f32 } else { -1.0 };
            for (face, floor_y) in [(e.under_m as f32, low.y as f32), (e.over_m as f32, 0.0)] {
                for (step, z) in [(0.02, 30.0), (0.3, -700.0), (1.5, 2_000.0)] {
                    let mut at = Vec3::new(face - out * 4.0, floor_y + EYE_HEIGHT_M, z);
                    for _ in 0..(8.0 / step) as usize {
                        at = resolve(at, at + Vec3::new(out * step, 0.0, step * 0.25), PLAYER_RADIUS, &[], &low.ends_near(at, 12.0));
                    }
                    assert!((face - at.x) * out >= PLAYER_RADIUS - 0.01, "a walk with steps of {step} m at {} on the floor at {floor_y} ends at {}, past {face}", ring.id, at.x);
                    assert!(at.z > z + 1.0, "it slides along the wall: {} from {z}", at.z);
                }
            }
        }
    }
    // Nothing one may walk into stands in an end or past it.
    for z in ship.zones.iter().filter(|z| (low.y as f32 - 0.1..20.0).contains(&z.origin.1)) {
        for e in &low.ends {
            let x = if z.origin.1 < -2.0 { e.under_m } else { e.over_m } as f32;
            assert!(!(z.origin.0 + 0.01..z.origin.0 + z.body.width - 0.01).contains(&x), "{} stands in the ring's end at {x}", z.id);
        }
    }
    let middle = Vec3::new(0.0, EYE_HEIGHT_M, 0.0);
    assert!(low.ends_near(middle, 12.0).is_empty(), "nothing in the way at home 1");
}

/// THE LOWEST FLOOR IS WHERE THE PLAN HAS IT: 37 halls and 36 strips, a tram under Main Street and every fourth avenue and a
/// lane under each of the others, turn about, as the generator lays them; and home 1's pod where data/ship/home_pod.ron puts it.
#[test]
fn ways_the_lowest_floor_is_the_plans() {
    let (_, low) = lowest();
    let (plan, data, floor) = world_plan(&data_dir()).expect("the world ship generates");
    let g = &plan.rings[0].grid;
    assert_eq!((low.halls.len(), low.strips.len()), (37, 36));
    assert_eq!((low.y, low.ceiling_y, low.hung_y), (-18.0, -5.0, -9.0));
    let lanes: std::collections::BTreeMap<u64, bool> = g.axis_lanes(&data.rules).into_iter().collect();
    for path in 0..g.blocks {
        let n = floor.plate_of(path * 4) - 1;
        let want = lanes.get(&path).map_or(Under::Tram, |aft| Under::Lane { aft: *aft });
        assert_eq!((floor.cross_path(n), low.under(n)), (Some(path), want), "avenue {path}");
        for k in 0..4 {
            assert_eq!(low.under(floor.plate_of(path * 4 + k)), Under::Cell(path * 4 + k));
        }
    }
    // Home 1 stands on row 32, column 0, its corner at the plane's zero.
    assert_eq!((low.row_x(32), low.is_home(32, 0), low.key(32, 1).map(|k| k.to_string())), (0.0, true, Some("r0-32-0".into())));
    let hall = low.halls[16];
    assert!((hall[0] + 30.5).abs() < 1e-6 && (hall[1] - 24.5).abs() < 1e-6 && (low.strips[16][1] - 43.5).abs() < 1e-6, "{hall:?}");
    let near = |a: Vec3, b: Vec3| assert!((a - b).length() < 0.02, "{a} and not {b}");
    near(low.pod.room.0, Vec3::new(26.0, 0.0, 38.0));
    near(low.pod.room.1, Vec3::new(34.0, 3.0, 46.0));
    near(low.pod.refuge.0, Vec3::new(27.25, 0.0, 46.0));
    near(low.pod.refuge.1, Vec3::new(31.15, 3.0, 48.8));
    near(low.pod.shaft.0, Vec3::new(27.925, 0.0, 41.925));
    near(low.pod.shaft.1, Vec3::new(31.175, 18.0, 44.625));
    assert!((low.pod.door.0 - 31.25).abs() < 0.01 && (low.pod.door.1 - 33.75).abs() < 0.01, "{:?}", low.pod.door);
}

/// EVERY HOME'S YARD HAS ITS DOOR, and the way from the home's roller door to it is free: nobody's pod stands in it, and no
/// wall. Walked for every home of the ring, a body's width to each side.
#[test]
fn ways_every_homes_yard_opens_onto_its_hall() {
    let (_, low) = lowest();
    let (along, round) = (low.cell_m().0 as f32, low.cell_m().1 as f32);
    let (mut homes, mut blocked) = (0, Vec::new());
    for row in 0..low.strips.len() * 2 {
        let strip = row / 2;
        let turned = row % 2 == 1;
        for n in 1..low.floor.plates() {
            let Under::Cell(col) = low.under(n) else { continue };
            if !low.is_home(row, col) {
                continue;
            }
            homes += 1;
            let side = if turned { Side::Aft } else { Side::Fore };
            let corner = Vec3::new(low.row_x(row) as f32, 0.0, low.floor.plate(n).z[0] as f32);
            let out = |x: f32, z: f32| corner + if turned { Vec3::new(along - x, 0.0, round - z) } else { Vec3::new(x, 0.0, z) };
            // Out of the roller door, past the refuge, and along the yard to the door in the fire wall.
            let door = out((low.pod.door.0 + low.pod.door.1) * 0.5, low.pod.door_z);
            let on = if turned { -1 } else { 1 };
            let next = if low.floor.cross_path(n + on).is_some() { n + 2 * on } else { n + on };
            let openings = low.openings(strip, side, next);
            let Some(o) = openings.iter().find(|o| (f64::from(door.z) - (o.z[0] + o.z[1]) * 0.5).abs() < 25.0) else {
                blocked.push(format!("row {row}, column {col}: no door"));
                continue;
            };
            let gate = Vec3::new(low.wall_x(strip, side) as f32, 0.0, ((o.z[0] + o.z[1]) * 0.5) as f32);
            let way = [door, Vec3::new(door.x, 0.0, gate.z), gate];
            let pods: Vec<(Vec3, Vec3)> = low.pods_near(Vec3::new(door.x, low.y as f32, door.z), 60.0).into_iter().flat_map(|(r, _, c)| {
                let c = Vec3::new(c.x, 0.0, c.z);
                [low.pod.room, low.pod.refuge].map(|b| if r % 2 == 1 { low.pod.turned((along, round), b) } else { b }).map(|(a, b)| (c + a, c + b))
            }).collect();
            for leg in way.windows(2) {
                let steps = ((leg[1] - leg[0]).length() / 0.2).ceil() as i32;
                // From a step outside the door: the way begins in the wall's own thickness.
                for k in 1..=steps {
                    let p = leg[0].lerp(leg[1], k as f32 / steps as f32);
                    if let Some((a, b)) = pods.iter().find(|(a, b)| p.x > a.x - 0.3 && p.x < b.x + 0.3 && p.z > a.z - 0.15 && p.z < b.z + 0.15 && k > 1) {
                        blocked.push(format!("row {row}, column {col}: a pod {a} to {b} at {p}"));
                        break;
                    }
                }
            }
        }
    }
    assert!(blocked.is_empty(), "{} of {homes} homes: {:?}", blocked.len(), &blocked[..blocked.len().min(4)]);
    assert!(homes > 15_000, "{homes} homes looked at");
}

/// A FIRE WALL STOPS A BODY, AND ITS DOORS LET ONE THROUGH: beside home 1's yard, and where the lane goes through.
#[test]
fn ways_a_fire_wall_is_walked_through_at_its_doors_only() {
    let (_, low) = lowest();
    let x = low.wall_x(16, Side::Fore) as f32;
    let stops = |z: f32| {
        let at = Vec3::new(x, low.y as f32 + 1.7, z);
        low.walls_near(at, 30.0).iter().any(|w| (w.a.0 - x).abs() < 0.01 && w.a.1 <= z && w.b.1 >= z && w.y0 < at.y && w.y1 > at.y)
    };
    for (z, want) in [(20.0, true), (54.9, true), (57.5, false), (55.3, true), (60.0, true), (70.0, true), (223.0, false), (229.9, false), (235.0, true)] {
        assert_eq!(stops(z), want, "the wall at z {z}");
    }
}
