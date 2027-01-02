//! The town's people (docs/design/crowd-simulation.md, "One town's day"), on the ship the game ships,
//! its furniture and data/crowd/town_day.ron. The app's own part has its tests in engine/town_life.rs.
//!
//! Every reader here (`too_near`, `in_a_wall`, `jumps`) is shown something wrong first, so a clean day
//! means a clean day. How the planner itself was seen to fail them is in the design page.

use super::aside::{Aside, Planned};
use super::ground::{sites, Ground, Parts, MORE_M, SHOULDER_HIGH_M, SHOULDER_M};
use super::people::{person, residents, within, Folk};
use super::plan::{block_of, people_at, Block, Here, Rhythm, Town, BLOCK_S};
use super::{seed_of, TownDay, DEFAULT_LEVEL, FILE, FOLK_FILE};
use crate::crowd_nav::path::steps;
use crate::crowd_nav::{Footprint, BODY_RADIUS_M};
use crate::door_panels::{feet_reach_door, ship_panel_placements, PanelPlacement};
use crate::machines::MachineHome;
use crate::ship_structure::{CorridorAxis, ShipStructure};
use crate::wall_collision::{shared_walls, ship_sight_segments, ship_wall_segments, sight_blocked, WallSegment, EYE_HEIGHT_M};
use glam::{Vec2, Vec3};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

#[path = "written_tests.rs"]
mod written_tests;

fn data() -> PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn text(file: &str) -> String {
    let path = data().join(file);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn day() -> Arc<TownDay> {
    static DAY: OnceLock<Arc<TownDay>> = OnceLock::new();
    DAY.get_or_init(|| Arc::new(TownDay::parse(&text(FILE)).unwrap_or_else(|e| panic!("data/{FILE}: {e}")))).clone()
}

/// The ship as one player's computer has it, with its town centre's ground.
struct World {
    ship: ShipStructure,
    corner: Vec3,
    walls: Vec<WallSegment>,
    pieces: Vec<(String, Footprint)>,
    ground: Arc<Ground>,
}

fn ground_of(ship: &ShipStructure, day: &TownDay, pieces: &[(String, Footprint)]) -> Ground {
    let parts = Parts::of(ship, day, &sites(ship, day)[0], pieces.iter().map(|(id, f)| (id.as_str(), *f)));
    parts.and_then(|p| Ground::build(day, &p)).unwrap_or_else(|e| panic!("the ground: {e}"))
}

/// The ship with the player's home on `plot`, standing `by` from where the game puts it.
fn world_on(plot: Option<&str>, by: (f32, f32, f32)) -> World {
    let mut ship = ShipStructure::load_and_assemble_shipped(&data(), plot).expect("the shipped ship assembles");
    // A passage between two rooms lies across the ship at a number of its own.
    let across: Vec<f32> = ship.corridors.iter().map(|c| if ship.corridor_geometry(c).expect("a passage").axis == CorridorAxis::X { by.2 } else { by.0 }).collect();
    ship.corridors.iter_mut().zip(across).for_each(|(c, off)| c.lat += off);
    // So does a plot's way in.
    let ways: Vec<f32> = ship.plots.iter().map(|p| ship.plot_door_tube(p, None).map_or(0.0, |g| if g.axis == CorridorAxis::X { by.2 } else { by.0 })).collect();
    for z in &mut ship.zones {
        z.origin = (z.origin.0 + by.0, z.origin.1 + by.1, z.origin.2 + by.2);
    }
    for (p, off) in ship.plots.iter_mut().zip(ways) {
        p.origin = (p.origin.0 + by.0, p.origin.1 + by.1, p.origin.2 + by.2);
        p.door.lat += off;
    }
    // And the lowest floor: a room that stands on it is open to it where its design leaves it open (`lowest_floor_cuts`).
    if let Some(low) = &mut ship.lowest {
        let low = Arc::make_mut(low);
        [&mut low.y, &mut low.ceiling_y, &mut low.hung_y].into_iter().for_each(|y| *y += f64::from(by.1));
    }
    let walls = ship_wall_segments(&ship);
    let rows = MachineHome::load_file(&data().join("machines").join("ship.ron")).expect("data/machines/ship.ron parses");
    let pieces: Vec<(String, Footprint)> = rows.placements(&HashMap::new(), Some(&ship.zone_rects())).iter().map(|p| (p.id.clone(), Footprint::of_placed(p))).collect();
    let site = sites(&ship, &day()).into_iter().next().expect("the ship has a town centre");
    let ground = ground_of(&ship, &day(), &pieces);
    World { corner: site.corner, ship, walls, pieces, ground: Arc::new(ground) }
}

fn world() -> &'static World {
    static WORLD: OnceLock<World> = OnceLock::new();
    WORLD.get_or_init(|| world_on(None, (0.0, 0.0, 0.0)))
}

/// A game day of 24 hours with the hour `ahead` of nothing: second 0 is midnight.
fn rhythm(rate: f64) -> Rhythm {
    Rhythm { rate, day_s: 86_400.0, ahead_h: 0.0 }
}

fn town_on(ground: &Arc<Ground>, rate: f64) -> Town {
    Town::new(day(), ground.clone(), seed_of("town-centre", day().seed), rhythm(rate))
}

/// Everything asked of the one town at the clock's own speed is worked out once for all the tests.
fn town() -> std::sync::MutexGuard<'static, Town> {
    static TOWN: OnceLock<Mutex<Town>> = OnceLock::new();
    TOWN.get_or_init(|| Mutex::new(town_on(&world().ground, 1.0))).lock().unwrap_or_else(|e| e.into_inner())
}

/// The second of the third day at which it is `hour`.
fn at_hour(hour: f64) -> f64 {
    2.0 * 86_400.0 + hour * 3600.0
}

/// All the blocks of the first `groups` groups that hold anybody between two moments.
fn blocks(town: &mut Town, groups: usize, from: f64, to: f64) -> Vec<(i64, Arc<Block>)> {
    (0..groups).flat_map(|g| (block_of(from) - 1..=block_of(to)).map(move |n| (g, n))).map(|(g, n)| (n, town.block(g, n))).collect()
}

fn busy() -> usize {
    day().groups_of("busy")
}

/// Pairs nearer than half a metre, in words.
fn too_near(people: &[Here], t: f64, least: f32) -> Vec<String> {
    let mut out = Vec::new();
    for (i, a) in people.iter().enumerate() {
        for b in &people[i + 1..] {
            let d = a.feet - b.feet;
            if d.y.abs() < 1.5 && d.x * d.x + d.z * d.z < least * least {
                out.push(format!("{} (errand {}) and {} (errand {}) stand {:.2} m apart at {:?} at {t:.1}", a.id, a.errand, b.id, b.errand, (d.x * d.x + d.z * d.z).sqrt(), a.feet));
            }
        }
    }
    out
}

/// People in or against what stands there, by the walls and the furniture themselves, not by the walking
/// map they were planned on. A cell of the map is 0.1 m, so a body is let that much nearer a corner.
fn in_a_wall(w: &World, people: &[Here], t: f64) -> Vec<String> {
    let mut out = Vec::new();
    for p in people {
        let at = p.feet + w.corner;
        let eye = at.y + EYE_HEIGHT_M;
        let least = BODY_RADIUS_M - 0.08;
        for s in w.walls.iter().filter(|s| s.stops_body(eye)) {
            let (a, b, me) = (Vec2::new(s.a.0, s.a.1), Vec2::new(s.b.0, s.b.1), Vec2::new(at.x, at.z));
            let k = if a == b { 0.0 } else { ((me - a).dot(b - a) / a.distance_squared(b)).clamp(0.0, 1.0) };
            let d = me.distance(a.lerp(b, k)) - s.half_thickness;
            if d < least {
                out.push(format!("{} (errand {}) is {d:.2} m from the wall {:?} to {:?} at {:?} at {t:.1}", p.id, p.errand, a - flat(w.corner), b - flat(w.corner), p.feet));
            }
        }
        for (id, f) in w.pieces.iter().filter(|(_, f)| f.stops_body(at.y)) {
            let d = f.distance(at.x, at.z);
            if d < least {
                out.push(format!("{} (errand {}) is {d:.2} m from {id} at {:?} at {t:.1}", p.id, p.errand, p.feet));
            }
        }
    }
    out
}

/// How far `p` is from the line from `a` to `b`, and how far along it the nearest of it is, both metres.
fn off_a_line(p: Vec2, a: Vec2, b: Vec2) -> (f32, f32) {
    let along = if a == b { 0.0 } else { ((p - a).dot(b - a) / a.distance(b)).clamp(0.0, a.distance(b)) };
    (p.distance(a + (b - a).normalize_or_zero() * along), along)
}

/// The doors on hinges near the town centre, as the game hangs them.
fn hinged(w: &World) -> Vec<PanelPlacement> {
    let near = |p: Vec3| p.x > -5.0 && p.x < 115.0 && p.z > -5.0 && p.z < 60.0;
    let mut doors = ship_panel_placements(&w.ship);
    doors.retain(|p| !p.is_window && p.style == "swing" && near(p.center - w.corner) && feet_reach_door(w.corner.y, p.center.y, p.center.y + p.size.y));
    doors
}

/// People in or against a door that stands open to the one side or the other, and people standing where
/// its leaf comes past: turned about its hinge here, as `door_anim::panel_motion` turns it, not by the
/// walking map.
fn in_a_door(w: &World, doors: &[PanelPlacement], people: &[Here], t: f64) -> Vec<String> {
    let mut out = Vec::new();
    for p in people {
        let at = p.feet + w.corner;
        for d in doors.iter().filter(|d| feet_reach_door(at.y, d.center.y, d.center.y + d.size.y)) {
            let hinge = flat(d.hinge);
            for side in [1.0f32, -1.0] {
                let leaf = glam::Quat::from_rotation_y(side * std::f32::consts::FRAC_PI_2) * (d.center - d.hinge) * 2.0;
                // A wide door has room beside its leaf for a shoulder and an arm.
                let least = if d.size.x > 1.1 { SHOULDER_M - 0.1 } else { BODY_RADIUS_M - 0.08 };
                let near = off_a_line(flat(at), hinge, hinge + flat(leaf)).0 - d.size.z * 0.5;
                if near < least {
                    out.push(format!("{} (errand {}) is {near:.2} m from the open door hinged at {:?} at {:?} at {t:.1}", p.id, p.errand, hinge - flat(w.corner), p.feet));
                }
            }
            let from = flat(at) - hinge;
            if p.pace < 0.02 && from.length() < d.size.x && from.dot(flat(d.center - d.hinge)) > 0.0 {
                out.push(format!("{} (errand {}) stands in the way of the door hinged at {:?} at {:?} at {t:.1}", p.id, p.errand, hinge - flat(w.corner), p.feet));
            }
        }
    }
    out
}

/// People with a shoulder in a wall: nearer than its width to one as high as that, away from the wall's
/// ends, where a doorway may be narrower. The ways in's own points (a stair, its glass door) are set by hand.
fn shoulder_in_a_wall(w: &World, people: &[Here], t: f64) -> Vec<String> {
    let ways: Vec<&Vec<Vec3>> = w.ground.ways.iter().flatten().flat_map(|w| [&w.come, &w.go]).collect();
    let by_hand = |p: Vec3| ways.iter().any(|w| w.windows(2).any(|ab| off_a_line(flat(p), flat(ab[0]), flat(ab[1])).0 < 0.05));
    let tall: Vec<&WallSegment> = w.walls.iter().filter(|s| s.stops_body(w.corner.y + EYE_HEIGHT_M) && s.y1 >= w.corner.y + SHOULDER_HIGH_M).collect();
    let mut out = Vec::new();
    for p in people.iter().filter(|p| p.feet.y.abs() < 0.05 && !by_hand(p.feet)) {
        let me = flat(p.feet + w.corner);
        for s in &tall {
            let (a, b) = (Vec2::new(s.a.0, s.a.1), Vec2::new(s.b.0, s.b.1));
            let (far, along) = off_a_line(me, a, b);
            let near = far - s.half_thickness;
            if near < SHOULDER_M - 0.1 && along > MORE_M && along < a.distance(b) - MORE_M {
                out.push(format!("{} (errand {}) is {near:.2} m from the wall {:?} to {:?} at {:?} at {t:.1}", p.id, p.errand, a - flat(w.corner), b - flat(w.corner), p.feet));
            }
        }
    }
    out
}

fn flat(p: Vec3) -> Vec2 {
    Vec2::new(p.x, p.z)
}

/// People who are somewhere else a moment later than walking takes them, and people who appear or go
/// anywhere but at the far end of a way in.
fn jumps(ground: &Ground, before: &[Here], after: &[Here], dt: f32, t: f64) -> Vec<String> {
    let ends: Vec<Vec3> = ground.ways.iter().flatten().flat_map(|w| [w.come.first(), w.go.last()]).flatten().copied().collect();
    // A stride's room round the end, for the sample falls between two frames.
    let at_an_end = |p: Vec3| ends.iter().any(|e| e.distance(p) < 1.7 * dt + 0.05);
    let was: BTreeMap<u32, &Here> = before.iter().map(|h| (h.id, h)).collect();
    let is: BTreeMap<u32, &Here> = after.iter().map(|h| (h.id, h)).collect();
    let mut out = Vec::new();
    for (id, a) in &is {
        match was.get(id) {
            Some(b) if a.feet.distance(b.feet) > 1.7 * dt => out.push(format!("{id} (errand {}) went {:.2} m in {dt} s at {:?} at {t:.1}", a.errand, a.feet.distance(b.feet), b.feet)),
            None if !at_an_end(a.feet) => out.push(format!("{id} (errand {}) appeared at {:?} at {t:.1}", a.errand, a.feet)),
            _ => {}
        }
    }
    out.extend(was.iter().filter(|(id, b)| !is.contains_key(id) && !at_an_end(b.feet)).map(|(id, b)| format!("{id} (errand {}) was gone from {:?} at {t:.1}", b.errand, b.feet)));
    out
}

fn some(problems: &[String]) -> String {
    format!("{}:\n{}", problems.len(), problems.iter().take(12).cloned().collect::<Vec<_>>().join("\n"))
}

/// How many the timetable puts on the square at `hour`, at a level of `people` times "as in life".
fn wanted(day: &TownDay, hour: usize, people: f32) -> f32 {
    // The crew have a break in every round.
    day.errands.iter().map(|e| if e.rounds { e.here[hour] * 0.8 } else { e.here[hour] * people }).sum()
}

#[test]
fn the_shipped_day_reads_and_its_numbers_are_a_town_s() {
    let day = day();
    assert_eq!(day.groups(), vec![(0.0, 0.5), (0.5, 1.0), (1.0, 3.0)]);
    assert_eq!(["off", "few", "life", "busy"].map(|l| day.groups_of(l)), [0, 1, 2, 3]);
    assert_eq!(day.groups_of("no such level"), day.groups_of(DEFAULT_LEVEL), "a level the file does not list is the new player's");
    let evening = wanted(&day, 18, 3.0);
    assert!((105.0..=125.0).contains(&evening), "about 120 at the evening's height when busy: {evening}");
    let life = wanted(&day, 18, 1.0);
    assert!((35.0..=50.0).contains(&life), "about 42 at the evening's height as in life: {life}");
    for hour in 0..24 {
        let crew: f32 = day.errands.iter().filter(|e| e.rounds).map(|e| e.here[hour]).sum();
        assert!((3.0..=6.0).contains(&crew), "three to six of the crew at work at {hour}:00: {crew}");
    }
    // What a person would get wrong editing it is told in words, and changes nothing.
    let broken = text(FILE).replace("\"shop-home\", 2.0", "\"shop-hmoe\", 2.0");
    assert!(TownDay::parse(&broken).is_err_and(|e| e.contains("shop-hmoe")), "a way in that is not there is named");
    assert!(TownDay::parse("(").is_err());

    let folk = Folk::parse(&text(FOLK_FILE)).unwrap_or_else(|e| panic!("data/{FOLK_FILE}: {e}"));
    let seed = seed_of("town-centre", day.seed);
    let all: std::collections::BTreeSet<String> = (0..day.people).map(|id| folk.name(seed, id)).collect();
    assert!(all.len() > day.people as usize * 8 / 10, "most people's name is theirs alone: {} names for {}", all.len(), day.people);
    assert_ne!(seed, seed_of("town-centre-2", day.seed), "another town has other people");
    let nights = (0..residents(&day)).filter(|id| person(&day, seed, *id).shift == 2).count();
    assert!((0.10..0.14).contains(&(nights as f32 / residents(&day) as f32)), "the night shift is an eighth: {nights}");
}

#[test]
fn the_square_s_ways_and_places_are_found_where_they_are_built() {
    let (w, day) = (world(), day());
    for (way, on) in day.ways_in.iter().zip(&w.ground.ways) {
        assert!(on.is_some(), "the way in {:?} leads onto the square", way.id);
    }
    let count = |id: &str| w.ground.spots[day.places.iter().position(|p| p.id == id).expect("a place")].len();
    let counts = ["planter", "lamp", "fountain", "open"].map(|id| (id, count(id)));
    assert!(count("planter") >= 60 && count("lamp") >= 9 && count("open") >= 40, "{counts:?}");
    for s in w.ground.spots.iter().flatten() {
        assert!(w.ground.open(s.at) && w.ground.square.contains(s.at.x, s.at.y), "{s:?} is on the square's open floor");
        if let Some(toward) = s.toward {
            assert!((toward.length() - 1.0).abs() < 1e-3 && !w.ground.clear(s.at, s.at + toward * 0.6), "{s:?} is beside something");
        }
    }
    // A basin put on the square is found, and nothing on the way to it moved but where people stand.
    let mut with = w.pieces.clone();
    let middle = w.ground.square.min.0 + 20.0;
    with.push(("fountain_0".into(), Footprint { centre: (w.corner.x + middle, w.corner.z + 35.0), half: (2.0, 2.0), yaw: 0.0, y0: w.corner.y, y1: w.corner.y + 0.5 }));
    let there = ground_of(&w.ship, &day, &with);
    let round = &there.spots[2];
    assert!(round.len() >= 16, "people can stop all round a fountain 4 m across: {}", round.len());
    assert!(round.iter().all(|s| (s.at - Vec2::new(middle, 35.0)).abs().max_element() > 2.2), "outside its rim: {round:?}");
}

/// The walls every game has near the town centre, from its corner.
fn walls_round(w: &World) -> Vec<WallSegment> {
    let (min, max) = day().ground;
    let near = |p: (f32, f32)| p.0 > min.0 - 2.0 && p.0 < max.0 + 2.0 && p.1 > min.1 - 2.0 && p.1 < max.1 + 2.0;
    shared_walls(&w.ship).iter().map(|s| s.moved(-w.corner)).filter(|s| near(s.a) || near(s.b)).collect()
}

/// Those of `here` that `there` has nowhere within 2 mm, in words.
fn only_here(here: &[WallSegment], there: &[WallSegment]) -> Vec<String> {
    let numbers = |s: &WallSegment| [s.a.0, s.a.1, s.b.0, s.b.1, s.half_thickness, s.y0, s.y1];
    let same = |s: &WallSegment, o: &WallSegment| s.kind == o.kind && numbers(s).iter().zip(numbers(o)).all(|(p, q)| (p - q).abs() < 2e-3);
    let say = |s: &WallSegment| format!("{:.3?} to {:.3?}, {:.3} thick, {:.3} to {:.3}, {:?}", s.a, s.b, s.half_thickness, s.y0, s.y1, s.kind);
    here.iter().filter(|s| !there.iter().any(|o| same(s, o))).map(say).collect()
}

/// SOMEBODY IS THERE SOON AFTER A PERSON ARRIVES (until 2027-01-01 the square a newcomer first sees stayed empty for 20 to 45
/// seconds): the first people of a half hour are worked out in so many steps of work (`crowd_nav::path::steps`). Counted and not
/// timed, so a slow machine cannot turn it red, nor a quick one hide that it got slower.
#[test]
fn the_first_people_are_there_after_a_few_steps_of_work() {
    const MOST: u64 = 2_000_000;
    let w = world();
    let mut told = Vec::new();
    // By night and by day, in even half hours and odd ones.
    for hour in [2.6, 8.1, 12.6, 18.1, 18.6] {
        let (began, first) = (steps(), std::cell::Cell::new(None));
        let mut town = town_on(&w.ground, 1.0);
        let rest = town.in_turn(busy(), at_hour(hour), &|| first.get().is_none(), &mut |_, people| {
            first.set(Some((steps() - began, people_at(people, at_hour(hour)).len())));
        });
        let (took, about) = first.get().expect("the first group is told of");
        assert!(rest.is_none() && about > 0, "somebody is about at {hour}");
        told.push((took, format!("{took} steps to the first {about} at {hour}")));
    }
    assert!(told.iter().all(|t| t.0 <= MOST), "{:#?}", told);
}

/// A plan told to stop does so before the next visit, and what is asked afterwards is what it would have been.
#[test]
fn a_plan_told_to_stop_works_out_nobody_more() {
    let (w, t) = (world(), at_hour(12.25));
    let mut town = town_on(&w.ground, 1.0);
    let asked = std::cell::Cell::new(0);
    let a_few = || {
        asked.set(asked.get() + 1);
        asked.get() <= 25
    };
    assert!(town.in_turn(1, t, &a_few, &mut |_, _| ()).is_none());
    assert_eq!(asked.get(), 26, "asked before each visit, and not once after the no");
    assert_eq!(town.around(1, t), town_on(&w.ground, 1.0).around(1, t), "nobody is half worked out");
}

/// THE ONE RULE EVERYTHING RESTS ON: a computer whose player has another home, whose ship stands somewhere
/// else, and which looked at other moments first, has the same people at the same places, to the bit.
#[test]
fn two_computers_put_the_same_people_at_the_same_places() {
    let (mine, theirs) = (world(), world_on(Some("r0-30-0"), (1234.3, -3.1, 567.7)));
    assert!(mine.corner.distance(theirs.corner) > 1000.0, "the two games have the town centre in two places, or this shows nothing");
    assert_eq!(mine.ground.ways, theirs.ground.ways);
    assert_eq!(mine.ground.spots, theirs.ground.spots);
    let (here, there) = (walls_round(mine), walls_round(&theirs));
    let (ours, others) = (only_here(&here, &there), only_here(&there, &here));
    assert!(ours.is_empty() && others.is_empty(), "walls only one of the two has: {} and {}", some(&ours), some(&others));
    // Cell by cell: a wall a hair to one side can close a place no wider than a person.
    let (min, max) = day().ground;
    let every = |a: f32, b: f32| (0..((b - a) / mine.ground.mesh.cell) as i32).map(move |k| a + (k as f32 + 0.5) * mine.ground.mesh.cell);
    let apart: Vec<String> = every(min.1, max.1).flat_map(|z| every(min.0, max.0).map(move |x| Vec2::new(x, z)))
        .filter(|p| mine.ground.mesh.poly_at(*p).is_some() != theirs.ground.mesh.poly_at(*p).is_some())
        .map(|p| format!("{p:.2?}")).collect();
    assert!(apart.is_empty(), "only one of the two can walk at {}", some(&apart));
    assert!(mine.ground == theirs.ground, "the two walking maps differ");
    let t = at_hour(17.4);
    let mut other = town_on(&theirs.ground, 1.0);
    // Theirs looked at the hour after first, and worked backwards.
    for n in (block_of(t)..=block_of(t) + 2).rev() {
        other.block(1, n);
    }
    let there = blocks(&mut other, 2, t, t);
    let here = blocks(&mut town(), 2, t, t);
    assert!(here == there, "a block of time came out two ways");
    let (a, b) = (people_at(&here, t), people_at(&there, t));
    assert!(a.len() > 30 && a == b, "{} people here, {} there", a.len(), b.len());
    // And a level shows the people of the ones under it, whatever else it shows.
    let all = people_at(&blocks(&mut town(), busy(), t, t), t);
    assert!(all.len() > a.len() * 2 && a.iter().all(|p| all.contains(p)), "{} of {} people", a.len(), all.len());
}

#[test]
fn nobody_stands_in_a_wall_or_in_another_person() {
    let w = world();
    let someone = |id: u32, feet: Vec3| Here { id, errand: 0, feet, face: Vec2::Y, pace: 0.0, stopped: true };
    let planter = w.ship.zones.iter().find(|z| z.origin_vec() == w.corner).and_then(|z| z.body.walls.iter().find(|x| (x.height - 0.45).abs() < 0.01)).expect("a planter's low wall");
    let on_it = Vec3::new((planter.a.0 + planter.b.0) * 0.5, 0.0, (planter.a.1 + planter.b.1) * 0.5);
    let two = [someone(1, on_it), someone(2, on_it + Vec3::new(0.3, 0.0, 0.3))];
    assert!(!too_near(&two, 0.0, 0.5).is_empty() && !in_a_wall(w, &two, 0.0).is_empty(), "the readers see what is wrong");

    let (mut near, mut wall, mut most) = (Vec::new(), Vec::new(), 0);
    // The evening's height, over a change of blocks, and the small hours.
    for (from, minutes) in [(18.35, 20.0), (3.4, 12.0)] {
        let (from, to) = (at_hour(from), at_hour(from) + minutes * 60.0);
        let about = blocks(&mut town(), busy(), from, to);
        for i in 0..((to - from) * 2.0) as u32 {
            let t = from + f64::from(i) * 0.5;
            let people = people_at(&about, t);
            most = most.max(people.len());
            near.extend(too_near(&people, t, 0.5));
            if i % 4 == 0 {
                wall.extend(in_a_wall(w, &people, t));
            }
        }
    }
    let told = wanted(&day(), 18, day().levels.iter().find(|l| l.id == "busy").map_or(0.0, |l| l.people));
    assert!(most as f32 > 0.85 * told, "a busy evening was looked at: {most} people at the most, {told:.0} wanted");
    assert!(near.is_empty(), "people in people, {}", some(&near));
    assert!(wall.is_empty(), "people in walls, {}", some(&wall));
}

/// ROOM FOR A SHOULDER. In the picture tour of 2026-12-25 a head, a shoulder and a hand stuck out of the
/// council chamber's door: it stood open in the room, and the walking map knew the doorway and not the
/// leaf. So: over the evening's height nobody is in a door that stands open, to whichever side, nobody
/// stands where one swings, and nobody has a shoulder in a wall.
#[test]
fn people_keep_a_shoulder_from_doors_and_walls() {
    let w = world();
    let doors = hinged(w);
    let chamber = doors.iter().find(|d| (d.hinge - w.corner - Vec3::new(33.9, 0.0, 26.4)).length() < 0.1).expect("the council chamber's door onto the square");
    let someone = |x: f32, z: f32| [Here { id: 1, errand: 0, feet: Vec3::new(x, 0.0, z), face: Vec2::Y, pace: 0.0, stopped: true }];
    assert!(chamber.size.x > 2.0 && doors.len() >= 8, "a wide one, one of {}", doors.len());
    assert_eq!(in_a_door(w, &doors, &someone(32.6, 26.5), 0.0).len(), 2, "the reader sees somebody in the leaf, and that they stand where it swings");
    assert!(in_a_door(w, &doors, &someone(32.0, 24.6), 0.0).is_empty() && shoulder_in_a_wall(w, &someone(32.0, 24.6), 0.0).is_empty(), "and nothing of somebody well beside it");
    assert_eq!(shoulder_in_a_wall(w, &someone(24.4, 27.0), 0.0).len(), 1, "and a shoulder in the chamber's back wall");

    let (from, to) = (at_hour(18.35), at_hour(18.35) + 1200.0);
    let about = blocks(&mut town(), busy(), from, to);
    let (mut door, mut wall, mut inside) = (Vec::new(), Vec::new(), 0);
    for i in 0..((to - from) * 2.0) as u32 {
        let t = from + f64::from(i) * 0.5;
        let people = people_at(&about, t);
        // The chamber is a way through from the passage and the reading room to the square.
        inside += people.iter().filter(|p| p.feet.x > 24.0 && p.feet.x < 34.0 && p.feet.z > 21.0 && p.feet.z < 34.0).count();
        door.extend(in_a_door(w, &doors, &people, t));
        if i % 4 == 0 {
            wall.extend(shoulder_in_a_wall(w, &people, t));
        }
    }
    assert!(inside > 100, "people walked through the chamber while this looked: {inside}");
    assert!(door.is_empty(), "people in doors, {}", some(&door));
    assert!(wall.is_empty(), "shoulders in walls, {}", some(&wall));
}

/// Every step from one quarter of a second to the next, over a whole day of the fewest people and over
/// the changes of block when it is busy: everybody walks, and comes and goes only behind the doors.
#[test]
fn a_day_has_no_jumps() {
    let ground = &world().ground;
    let someone = |feet: Vec3| vec![Here { id: 1, errand: 0, feet, face: Vec2::Y, pace: 0.0, stopped: true }];
    let (a, b) = (Vec3::new(50.0, 0.0, 20.0), Vec3::new(51.0, 0.0, 20.0));
    assert!(!jumps(ground, &someone(a), &someone(b), 0.25, 0.0).is_empty(), "a metre in a quarter second is a jump");
    assert!(!jumps(ground, &[], &someone(a), 0.25, 0.0).is_empty() && !jumps(ground, &someone(a), &[], 0.25, 0.0).is_empty(), "and so is somebody out of nowhere");

    let mut wrong = Vec::new();
    for (groups, from, to, dt) in [(1, 0.0, 24.0, 1.0), (busy(), 17.95, 18.05, 0.25)] {
        let (from, to) = (at_hour(from), at_hour(to));
        let mut was: Option<Vec<Here>> = None;
        let mut about = (i64::MIN, Vec::new());
        for i in 0..=((to - from) / dt) as u32 {
            let t = from + f64::from(i) * dt;
            if about.0 != block_of(t) {
                about = (block_of(t), blocks(&mut town(), groups, t, t));
            }
            let is = people_at(&about.1, t);
            if let Some(was) = &was {
                wrong.extend(jumps(ground, was, &is, dt as f32, t));
            }
            was = Some(is);
        }
    }
    assert!(wrong.is_empty(), "jumps, {}", some(&wrong));
}

/// The camera's picture through a day: about as many on the square as the timetable says, hardly anybody
/// kept away for want of room, and never nobody for long, also at the quietest hour.
#[test]
fn the_square_holds_the_people_the_timetable_says() {
    let (day, ground) = (day(), &world().ground);
    let mut told = Vec::new();
    for (level, hour) in [("busy", 18), ("life", 10), ("life", 18), ("few", 3), ("few", 21)] {
        let people = day.levels.iter().find(|l| l.id == level).map_or(0.0, |l| l.people);
        let (from, to) = (at_hour(hour as f64), at_hour(hour as f64 + 1.0));
        let about = blocks(&mut town(), day.groups_of(level), from, to);
        let counts: Vec<usize> = (0..240).map(|i| people_at(&about, from + f64::from(i) * 15.0).iter().filter(|p| ground.on_the_square(p.feet)).count()).collect();
        let (mean, least) = (counts.iter().sum::<usize>() as f32 / counts.len() as f32, counts.iter().min().copied().unwrap_or(0));
        let wanted = wanted(&day, hour, people);
        told.push(format!("{level} at {hour}:00: {mean:.1} on the square, {wanted:.1} wanted, {least} at the least"));
        assert!((0.72 * wanted..=1.28 * wanted + 1.0).contains(&mean), "{}", told.join("\n"));
    }
    // Somebody is always at work there at night, and mostly two or three.
    let (from, to) = (at_hour(1.0), at_hour(5.0));
    let about = blocks(&mut town(), 1, from, to);
    let crew: Vec<usize> = (0..((to - from) / 5.0) as u32)
        .map(|i| people_at(&about, from + f64::from(i) * 5.0).iter().filter(|p| day.errands[p.errand].rounds && ground.on_the_square(p.feet)).count())
        .collect();
    assert!(crew.iter().all(|n| *n > 0), "nobody at work for {} s of the night", crew.iter().filter(|n| **n == 0).count() * 5);
    assert!(crew.iter().sum::<usize>() as f32 / crew.len() as f32 > 1.9, "two or three at work at night");
    let all = blocks(&mut town(), busy(), at_hour(18.0), at_hour(18.9));
    let (came, away) = all.iter().fold((0, 0), |s, b| (s.0 + b.1.visits.len(), s.1 + b.1.turned_away as usize));
    // By chance alone it is 4.8 to 6.4 in 100: three seeds, each with the fountain, without its places and without
    // its basin (2026-12-25; the most at once was 124 to 146 of 117 wanted). Whatever stands there, it stays under 10.
    assert!(away * 9 < came, "{away} found no room and {came} came");
}

/// A day at the simplified speed is 20 minutes, less than one block: everybody still walks at a person's
/// pace round everybody else, and the square fills by day and empties at night.
#[test]
fn a_day_that_goes_round_fast_is_still_a_day() {
    let ground = &world().ground;
    let mut fast = town_on(ground, 72.0);
    let hour = |h: f64| (86_400.0 * 3.0 + h * 3600.0) / 72.0;
    let about = blocks(&mut fast, day().groups_of("life"), hour(0.0), hour(24.0));
    let on = |h: f64| (0..10).map(|i| people_at(&about, hour(h) + f64::from(i) * 5.0).iter().filter(|p| ground.on_the_square(p.feet)).count()).sum::<usize>() / 10;
    let (night, evening) = (on(4.0), on(18.0));
    assert!(evening > 20 && night * 3 < evening, "{night} at four in the morning, {evening} at six in the evening");
    let near: Vec<String> = (0..1200).flat_map(|i| too_near(&people_at(&about, hour(0.0) + f64::from(i)), f64::from(i), 0.5)).collect();
    assert!(near.is_empty(), "people in people, {}", some(&near));
    // Asleep, a night goes by in moments: nobody is drawn flickering through it. Nor while it stands still.
    assert!(!rhythm(3600.0).walks() && !rhythm(0.0).walks() && rhythm(72.0).walks());
    assert_eq!(rhythm(1.0).hour(at_hour(18.5)), 18.5);
    assert!((Rhythm { rate: 1.0, day_s: 30.0 * 3600.0, ahead_h: -8.0 }.hour(15.0 * 3600.0) - 4.0).abs() < 1e-3, "noon of a longer day, eight hours behind");
}

/// Nobody is seen to come out of nowhere: the far end of every way in is hidden from everybody on the
/// square by walls that are walls (glass is not), all the way down the body.
#[test]
fn people_come_and_go_out_of_sight_of_the_square() {
    let (w, day) = (world(), day());
    // What hides a body from the knee to the eye.
    let hides: Vec<[f32; 4]> = ship_sight_segments(&w.ship)
        .iter()
        .filter(|s| s.y0 <= w.corner.y + 0.5 && s.y1 >= w.corner.y + EYE_HEIGHT_M)
        .map(|s| [s.a.0 - w.corner.x, s.a.1 - w.corner.z, s.b.0 - w.corner.x, s.b.1 - w.corner.z])
        .collect();
    let seen_from = |p: Vec3| -> Option<(f32, f32)> {
        let q = w.ground.square;
        (0..34).flat_map(|i| (0..55).map(move |j| (i, j))).map(|(i, j)| (q.min.0 + i as f32 + 0.5, q.min.1 + j as f32 + 0.5)).find(|c| !sight_blocked(*c, (p.x, p.z), &hides))
    };
    assert!(seen_from(Vec3::new(50.0, 0.0, 20.0)).is_some(), "somebody on the square is seen");
    for (way, on) in day.ways_in.iter().zip(&w.ground.ways) {
        let on = on.as_ref().expect("a way");
        for end in [on.come[0], on.go[on.go.len() - 1]] {
            // Two metres and more under the floor is out of sight already.
            assert!(end.y < -4.0 || seen_from(end).is_none(), "{:?} ends at {end:?}, in sight of {:?}", way.id, seen_from(end));
        }
    }
}

/// One person walking along x from nought at 1.3 m a second, 60 frames a second for 8 seconds, with
/// `other` standing there: how near the two come, how far to a side they went at the most, and how far
/// they are from their line at the end.
fn passes(other: Vec3, open: impl Fn(Vec2) -> bool) -> (f32, Vec2, Vec2) {
    let (mut aside, dt, keep) = (Aside::default(), 1.0 / 60.0, day().make_way_m);
    let (mut nearest, mut widest, mut was) = (f32::INFINITY, Vec2::ZERO, Vec2::ZERO);
    for i in 0..480 {
        let at = Vec3::new(i as f32 * dt * 1.3, 0.0, 0.0);
        let off = aside.step(&[Planned { id: 7, at, going: Vec2::X * 1.3 }], &[other], keep, &open, dt)[0];
        assert!(off.distance(was) < 1.25 * dt, "a step aside is walked: {:.3} m in a frame", off.distance(was));
        assert!(open(flat(at) + off), "into the wall at {off:?}");
        nearest = nearest.min((flat(at) + off).distance(flat(other)));
        widest = if off.length() > widest.length() { off } else { widest };
        was = off;
    }
    (nearest, widest, was)
}

/// Somebody the plan does not know stands on a person's line: they step round on the right, on the left
/// when there is a wall, and are back on their line after; and nothing happens for anybody else.
#[test]
fn people_step_round_a_player_and_back() {
    let keep = day().make_way_m;
    let (nearest, widest, end) = passes(Vec3::new(5.0, 0.0, 0.0), |_| true);
    assert!(nearest > keep - 0.03 && widest.y > keep - 0.03 && end == Vec2::ZERO, "on the right: {nearest:.2} m, {widest:?}, {end:?}");
    let (nearest, widest, end) = passes(Vec3::new(5.0, 0.0, 0.0), |p| p.y < 0.3);
    assert!(nearest > keep - 0.03 && widest.y < 0.03 - keep && end == Vec2::ZERO, "on the left, by a wall: {nearest:.2} m, {widest:?}, {end:?}");
    for (what, other) in [("beside their way", Vec3::new(5.0, 0.0, 1.0)), ("on the deck below", Vec3::new(5.0, -5.0, 0.0))] {
        assert_eq!(passes(other, |_| true).1, Vec2::ZERO, "nobody steps aside for somebody {what}");
    }
    // Somebody standing, whom a player walks up to, stops by for a while, and leaves.
    let (mut aside, dt, mut nearest, mut off) = (Aside::default(), 1.0 / 60.0, f32::INFINITY, Vec2::ZERO);
    for i in 0..900 {
        let s = i as f32 * dt;
        let player = Vec3::new(if s < 2.0 { -3.0 + 1.4 * s } else if s < 8.0 { -0.2 } else { -0.2 - 1.4 * (s - 8.0) }, 0.0, 0.0);
        off = aside.step(&[Planned { id: 7, at: Vec3::ZERO, going: Vec2::ZERO }], &[player], keep, |_| true, dt)[0];
        nearest = nearest.min(off.distance(flat(player)));
    }
    assert!(nearest > 0.5 && off == Vec2::ZERO, "{nearest:.2} m from a player who walks up to them, {off:?} at the end");
    assert_eq!(aside, Aside::default(), "and nobody is kept in mind");
}

/// The same on the square at its fullest, with a player walking to and fro between the station and the
/// mall, where everybody goes, and another standing half way: people hardly ever pass through a player
/// (they would all the time), and nobody is pushed into a wall.
#[test]
fn a_full_square_makes_way_for_its_players() {
    let (w, dt) = (world(), 0.05f32);
    let ways = |i: usize| w.ground.ways[i].as_ref().expect("a way");
    let path = w.ground.walk(flat(ways(0).go[0]), flat(ways(3).come[ways(3).come.len() - 1])).expect("from the station to the mall");
    let long: f32 = path.windows(2).map(|ab| ab[0].distance(ab[1])).sum();
    let along = |mut m: f32| -> Vec3 {
        for ab in path.windows(2) {
            let d = ab[0].distance(ab[1]);
            if m <= d {
                let p = ab[0].lerp(ab[1], m / d.max(1e-6));
                return Vec3::new(p.x, 0.0, p.y);
            }
            m -= d;
        }
        Vec3::new(path[path.len() - 1].x, 0.0, path[path.len() - 1].y)
    };
    let from = at_hour(18.4);
    let about = blocks(&mut town(), busy(), from, from + 200.0);
    let (mut aside, mut through, mut would, mut brushed, mut wall, mut jumped) = (Aside::default(), 0, 0, 0, Vec::new(), 0);
    let mut was: BTreeMap<u32, Vec3> = BTreeMap::new();
    for i in 0..(200.0 / dt) as u32 {
        let t = from + f64::from(i) * f64::from(dt);
        let walked = (i as f32 * dt * 1.4) % (2.0 * long);
        let players = [along(if walked < long { walked } else { 2.0 * long - walked }), along(long * 0.5)];
        let mut people = people_at(&about, t);
        let hits = |people: &[Here]| people.iter().map(|p| players.iter().filter(|q| (p.feet - **q).length() < 0.35).count()).sum::<usize>();
        would += hits(&people);
        let planned: Vec<Planned> = people.iter().map(|p| Planned { id: p.id, at: p.feet, going: p.face * p.pace }).collect();
        let off = aside.step(&planned, &players, day().make_way_m, |p| w.ground.open(p), dt);
        people.iter_mut().zip(off).for_each(|(p, off)| p.feet += Vec3::new(off.x, 0.0, off.y));
        through += hits(&people);
        jumped += people.iter().filter(|p| was.get(&p.id).is_some_and(|b| b.distance(p.feet) > 3.0 * dt + 0.05)).count();
        was = people.iter().map(|p| (p.id, p.feet)).collect();
        if i % 5 == 0 {
            brushed += too_near(&people, t, 0.3).len() * 5;
            wall.extend(in_a_wall(w, &people, t));
        }
    }
    let told = format!("{through} frames of somebody inside a player, {would} if nobody made way, {brushed} of two people in each other, {jumped} jumps");
    assert!(would > 200 && through * 8 < would && brushed * 8 < would && jumped * 8 < would, "{told}");
    assert!(wall.is_empty(), "people in walls, {}", some(&wall));
}

/// THE PROMISE THAT NOTHING IS SENT: the relay and the app's network code know nothing of the town, and
/// neither does what the town is worked out from: a file, the ship and a clock (`Town::new`).
#[test]
fn nothing_about_the_town_goes_over_the_network() {
    fn scan(dir: &Path, found: &mut Vec<String>, read: &mut usize) {
        for e in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())).flatten() {
            let path = e.path();
            if path.is_dir() {
                scan(&path, found, read);
            } else if path.extension().is_some_and(|x| x == "rs") {
                *read += 1;
                let code = std::fs::read_to_string(&path).unwrap_or_default();
                found.extend(code.lines().filter(|l| l.contains("town_life") || l.contains("town_day")).map(|l| format!("{}: {}", path.display(), l.trim())));
            }
        }
    }
    let root = Path::new(env!("HUMANITY_REPO_ROOT"));
    let (mut found, mut read) = (Vec::new(), 0);
    for dir in ["src/relay", "src/net", "crates/humanity-protocol/src", "crates/humanity-dm/src"] {
        scan(&root.join(dir), &mut found, &mut read);
    }
    assert!(read > 50, "the network code was read: {read} files");
    assert!(found.is_empty(), "the network code names the town: {found:?}");
    let (mut own, mut files) = (Vec::new(), 0);
    scan(&root.join("crates/humanity-ship/src/town_life"), &mut own, &mut files);
    assert!(!own.is_empty() && files >= 4, "the reader sees the name where it is");
}

/// `Block` of nothing is nobody.
#[test]
fn an_empty_town_is_nobody() {
    assert!(people_at(&[(0, Arc::new(Block::default()))], 12.0).is_empty());
    assert!(people_at(&[], BLOCK_S).is_empty());
}
