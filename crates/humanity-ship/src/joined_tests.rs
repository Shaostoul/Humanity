//! Tests of the room two homes back to back share (joined.rs, data/homes/joined.ron). Its furniture is held against its walls in
//! furniture_fit_tests.rs and off its doors in doorway_tests.rs, both over [`pair`].

use super::*;
use crate::gardens::GardenPlan;
use crate::machines::MachineHome;
use crate::wall_collision::{resolve, ship_wall_segments, WallSegment, PLAYER_RADIUS};
use glam::Vec3;
use std::collections::BTreeMap;

fn data() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn room() -> SharedRoom {
    Joined::load(&data()).expect("data/homes/joined.ron reads").room_for(2).expect("a room for two").clone()
}

/// The first homestead with the room on it, as its file would have it, and the room's furniture as rows.
fn homestead() -> (HomeDesign, HouseholdMachines) {
    let mut design = HomeDesign::built_in("homestead").expect("the shipped homestead");
    let mut rows = HouseholdMachines::default();
    build(&mut design, &mut rows, &room()).expect("the room fits the first homestead");
    (design, rows)
}

/// Both homes of a joined pair as one body with a wall round it, the player's as its file has it and the one behind turned half round past
/// the line; and what stands in the room.
pub(crate) fn pair() -> (HomeDesign, MachineHome) {
    let (mut design, rows) = homestead();
    let behind = design.body.half_turned();
    let line = design.body.width;
    let over = |p: (f32, f32)| (p.0 + line, p.1);
    let b = &mut design.body;
    b.width = line * 2.0;
    b.open_shell.clear();
    b.walls.extend(behind.walls.into_iter().map(|w| InteriorWall { a: over(w.a), b: over(w.b), ..w }));
    b.floors.extend(behind.floors.into_iter().map(|s| FloorSlab { a: over(s.a), b: over(s.b), ..s }));
    b.zones.extend(behind.zones.into_iter().map(|z| Zone { id: format!("{}-behind", z.id), origin: (z.origin.0 + line, z.origin.1, z.origin.2), ..z }));
    b.lights.extend(behind.lights.into_iter().map(|l| PlacedLight { pos: (l.pos.0 + line, l.pos.1, l.pos.2), ..l }));
    let mut home = MachineHome::load(&data().join("machines/home_cell.ron")).expect("the household reads");
    home.set_household_rows(rows);
    (design, home)
}

/// The shipped ship with the player's home on `plot`, the room built onto it.
fn aboard(plot: &str) -> ShipStructure {
    let ship = ShipStructure::load_and_assemble_shipped(&data(), Some(plot)).expect("the shipped ship assembles");
    let mut design = ship.home_design().expect("a home");
    build(&mut design, &mut HouseholdMachines::default(), &room()).expect("the room fits");
    ship.ship_file().assemble(design, plot).expect("the home with its room assembles")
}

/// THE TWO HALVES ARE ONE ROOM: of the pair, one room 10 m by 13 m reaches from house to house, with no wall in it, and each house's front
/// door opens into it. Its roof is one gable: the two slabs meet at the line and climb to it from both sides.
#[test]
fn two_halves_make_one_room() {
    let (pair, _) = pair();
    let line = pair.body.width * 0.5;
    let rooms = pair.body.detect_rooms();
    let one = rooms.iter().find(|r| (r.dimensions.x - 10.0).abs() <= 1.0 && (r.dimensions.z - 13.0).abs() <= 1.0);
    let one = one.unwrap_or_else(|| panic!("no room 10 by 13 m: {:?}", rooms.iter().map(|r| (r.id.clone(), r.dimensions)).collect::<Vec<_>>()));
    assert!((one.center.x - line).abs() < 0.6, "its middle is on the line: {:?}", one.center);
    let inside = |p: (f32, f32)| p.0 > line - 4.8 && p.0 < line + 4.8 && p.1 > 21.2 && p.1 < 33.8;
    for w in &pair.body.walls {
        let steps = (0..=20).map(|i| i as f32 / 20.0).map(|t| (w.a.0 + (w.b.0 - w.a.0) * t, w.a.1 + (w.b.1 - w.a.1) * t));
        assert!(!steps.into_iter().any(inside), "a wall from {:?} to {:?} stands in the room", w.a, w.b);
    }
    let halves: Vec<&FloorSlab> = pair.body.floors.iter().filter(|s| s.climbs.is_some()).collect();
    let [mine, theirs] = halves[..] else { panic!("two halves of a roof, not {}", halves.len()) };
    assert_eq!((mine.rect().2, theirs.rect().0), (line, line), "they meet at the line");
    assert_eq!((mine.rect().1, mine.rect().3, mine.top), (theirs.rect().1, theirs.rect().3, theirs.top), "side by side");
    assert!(mine.climbs > Some(1.0) && theirs.climbs == mine.climbs.map(|up| 0.0 - up), "and climb to it: {:?} and {:?}", mine.climbs, theirs.climbs);
}

/// TAKEN DOWN, THE HOME IS WHAT IT WAS: its walls, roof, lamps, rooms and fence, and the household's rows. What the person put there
/// themselves stays: a wall inside the room, a chair of theirs.
#[test]
fn the_home_is_whole_again_when_the_room_goes() {
    let text = |d: &HomeDesign| ron::to_string(d).unwrap();
    let was = HomeDesign::built_in("homestead").unwrap();
    let mut household = MachineHome::load(&data().join("machines/home_cell.ron")).unwrap().household_rows();
    let rows_were = ron::to_string(&household).unwrap();
    let mut design = was.clone();
    build(&mut design, &mut household, &room()).unwrap();
    assert!(design.body.walls.len() == was.body.walls.len() + 2 && household.instances.iter().filter(|i| i.id.starts_with(THINGS)).count() == room().furniture.len());
    assert!(take_down(&mut design, &mut household));
    assert_eq!(text(&design), text(&was));
    assert_eq!(ron::to_string(&household).unwrap(), rows_were);
    assert!(!take_down(&mut design, &mut household), "there is none any more");

    build(&mut design, &mut household, &room()).unwrap();
    let theirs = InteriorWall { a: (31.0, 25.0), b: (31.0, 28.0), ..design.body.walls.last().unwrap().clone() };
    design.body.walls.push(theirs.clone());
    assert!(!Half::of(&design.body).unwrap().walls.contains(&theirs), "a wall of theirs is no part of the room, so the other half has none");
    take_down(&mut design, &mut household);
    assert_eq!(design.body.walls.last(), Some(&theirs));
    assert_eq!(design.body.walls.len(), was.body.walls.len() + 1);
}

/// Whether `a` and `b` are one half to the millimetre: turned half round and back, a length differs in its last digit.
fn same_half(a: &Half, b: &Half) -> bool {
    let near = |a: &[f32], b: &[f32]| a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-3);
    let walls = |h: &Half| h.walls.iter().flat_map(|w| [w.a.0, w.a.1, w.b.0, w.b.1, w.height]).collect::<Vec<_>>();
    let openings = |h: &Half| h.walls.iter().map(|w| w.openings.clone()).collect::<Vec<_>>();
    let lamps = |h: &Half| h.lamps.iter().flat_map(|l| [l.pos.0, l.pos.1, l.pos.2]).collect::<Vec<_>>();
    let roof = |h: &Half| {
        let ((x0, z0, x1, z1), eaves) = (h.roof.rect(), h.roof.roof_eaves.unwrap());
        [x0, z0, x1, z1, h.roof.top, h.roof.climbs.unwrap(), eaves.0, eaves.1, eaves.2, eaves.3]
    };
    let zone = |h: &Half| [h.zone.origin.0, h.zone.origin.2, h.zone.size.0, h.zone.size.1, h.zone.size.2];
    near(&walls(a), &walls(b)) && openings(a) == openings(b) && near(&lamps(a), &lamps(b)) && near(&roof(a), &roof(b)) && near(&zone(a), &zone(b))
}

/// THE HOME BEHIND HAS THE SAME HALF, whichever of the two is the player's: read back out of it, it is their own; and it stands as the
/// kind's first house, whatever the ship dealt it.
#[test]
fn the_home_behind_carries_the_same_half() {
    for (mine, theirs) in [("r0-32-0", "r0-33-0"), ("r0-33-0", "r0-32-0")] {
        let ship = aboard(mine);
        assert_eq!(joined_with(&ship).as_deref(), Some(theirs));
        let own = own_half(&ship).expect("the player's half");
        assert!(own_half_is(&ship, &Some(own.clone())) && !own_half_is(&ship, &None));
        let view = crate::neighbours::neighbour_view(&ship);
        let behind = view.on_plot(theirs).expect("the home behind is drawn");
        assert_eq!(behind.design_id, "homestead");
        let as_filed = |body: &HomeStructure, turned: bool| Half::of(&if turned { body.half_turned() } else { body.clone() }).unwrap();
        let home = &ship.zones[ship.home_zone_index()].body;
        let (theirs_filed, mine_filed) = (as_filed(&behind.design.body, theirs == "r0-33-0"), as_filed(home, mine == "r0-33-0"));
        assert!(mine_filed.walls.len() == 2 && !mine_filed.lamps.is_empty());
        assert!(same_half(&theirs_filed, &mine_filed), "{mine} and {theirs}: {theirs_filed:?} and {mine_filed:?}");
        let next = view.on_plot("r0-30-0").expect("another neighbour is drawn");
        assert!(Half::of(&next.design.body).is_none(), "nobody else has one");
    }
    let alone = ShipStructure::load_and_assemble_shipped(&data(), Some("r0-32-0")).unwrap();
    assert!(joined_with(&alone).is_none() && behind(&alone).is_none() && own_half_is(&alone, &None));
}

/// ONE FLOOR AND ONE CEILING THROUGH THE WHOLE ROOM: at the same heights, in the same colours and patterns on both sides of the line,
/// though the player's own home draws one half and the neighbours' view the other.
#[test]
fn the_room_has_one_floor_and_one_ceiling() {
    for mine in ["r0-32-0", "r0-33-0"] {
        let ship = aboard(mine);
        let ((x0, z0), (x1, z1)) = own_ground(&ship).expect("the room stands");
        let (line, up) = ((x0 + x1) * 0.5, ship.home_plot().unwrap().origin.1);
        let m = ship.generate_meshes();
        // What lies flat over a spot of the floor: its height in centimetres, its colour, and its pattern (a wall's mesh has none).
        let flat = |x: f32| {
            let z = (z0 + z1) * 0.5 + 0.31;
            let side = |a: Vec3, b: Vec3| (b.x - a.x) * (z - a.z) - (b.z - a.z) * (x - a.x);
            let over = |[a, b, c]: [Vec3; 3]| {
                let s = [side(a, b), side(b, c), side(c, a)];
                s.iter().all(|s| *s > 0.0) || s.iter().all(|s| *s < 0.0)
            };
            let floors = m.floors.iter().map(|(v, i, c, kind)| (v, i, *c, Some(*kind)));
            let mut found = Vec::new();
            for (v, i, c, kind) in floors.chain(m.material_walls.iter().map(|(v, i, c)| (v, i, *c, None))) {
                for t in i.chunks_exact(3) {
                    let t = [t[0], t[1], t[2]].map(|n| Vec3::from(v[n as usize].position));
                    let y = ((t[0].y - up) * 100.0).round() as i32;
                    if over(t) && (-5..=310).contains(&y) {
                        found.push((y, c.map(|c| (c * 255.0).round() as i32), kind));
                    }
                }
            }
            found.sort_unstable();
            found.dedup();
            found
        };
        let own = if mine == "r0-32-0" { -2.13 } else { 2.13 };
        let (here, there) = (flat(line + own), flat(line - own));
        assert!(here.len() >= 2, "{mine}: a floor and a ceiling: {here:?}");
        assert_eq!(there, here, "{mine}: the floor and the ceiling over the line");
    }
}

/// THE CORNICE AND THE PICTURE RAIL RUN ON OVER THE LINE, each with as many corners as in the player's own half.
#[test]
fn the_room_has_one_cornice() {
    for mine in ["r0-32-0", "r0-33-0"] {
        let ship = aboard(mine);
        let ((x0, z0), (x1, z1)) = own_ground(&ship).expect("the room stands");
        let (line, up) = ((x0 + x1) * 0.5, ship.home_plot().unwrap().origin.1);
        let m = ship.generate_meshes();
        // The heights of their corners, over every door and window and under the ceiling. They stand where a run ends: at the far
        // wall, five metres from the line.
        let trim = |own: bool| {
            let half = |x: f32| if (mine == "r0-32-0") == own { line - x } else { x - line };
            let inside = |p: &[f32; 3]| (0.3..5.0).contains(&half(p[0])) && p[2] > z0 && p[2] < z1 && (2.3..2.755).contains(&(p[1] - up));
            let mut at: Vec<f32> = m.trim.iter().flat_map(|t| &t.verts).map(|v| v.position).filter(inside).map(|p| p[1] - up).collect();
            at.sort_by(f32::total_cmp);
            at.dedup_by(|a, b| (*a - *b).abs() < 2e-4);
            at
        };
        let (here, there) = (trim(true), trim(false));
        assert!(here.len() > 4, "{mine}: a cornice and a rail: {here:?}");
        assert!(here.len() == there.len() && here.iter().zip(&there).all(|(a, b)| (a - b).abs() < 1e-3), "{mine}: the cornice over the line: {there:?}, not {here:?}");
    }
}

fn walk(from: Vec3, to: Vec3, walls: &[WallSegment]) -> Vec3 {
    let mut p = from;
    for _ in 0..400 {
        let left = Vec3::new(to.x - p.x, 0.0, to.z - p.z);
        if left.length() < 0.01 {
            break;
        }
        p = resolve(p, p + left.normalize() * left.length().min(0.1), PLAYER_RADIUS, walls, &[]);
    }
    p
}

/// FROM ONE HOUSE INTO THE OTHER: out of my front door, over the line and to the front door behind; and the rest of the line, in the
/// garden, holds as before. On both sides of the pair.
#[test]
fn a_person_walks_from_one_house_to_the_other() {
    for mine in ["r0-32-0", "r0-33-0"] {
        let mut ship = aboard(mine);
        let theirs = joined_with(&ship).unwrap();
        ship.open.plots.insert(theirs);
        let walls = ship_wall_segments(&ship);
        let plot = ship.home_plot().unwrap().clone();
        let at = |x: f32, z: f32| plot.home_to_ship(Vec3::new(x, 1.7, z));
        let (house, my_door, over_there, their_door) = (at(31.5, 35.2), at(31.5, 32.5), at(36.5, 22.5), at(36.5, 19.8));
        for (from, to, what) in [(house, my_door, "out of my front door"), (my_door, over_there, "over the line"), (over_there, their_door, "in at theirs")] {
            let end = walk(from, to, &walls);
            assert!((end - to).length() < 0.1, "{mine}: {what}: {end:?}, not {to:?}");
        }
        let (from, to) = (at(32.0, 12.0), at(36.0, 12.0));
        let end = walk(from, to, &walls);
        assert!((end - to).length() > 1.5, "{mine}: the fence in the garden lets nobody through: {end:?}");
        assert!(on_the_pair(&ship, (over_there.x, over_there.z)) && on_the_pair(&ship, (house.x, house.z)));
        let street = at(-3.0, 30.0);
        assert!(!on_the_pair(&ship, (street.x, street.z)), "the street is nobody's");
    }
}

/// THE GROUND THE ROOM STANDS ON IS THE GROUND IT WAS BUILT FOR, whichever way the home lies on the ship.
#[test]
fn the_room_stands_on_the_ground_it_was_built_for() {
    for mine in ["r0-32-0", "r0-33-0"] {
        let ship = aboard(mine);
        let half = Half::of(&ship.home_design().unwrap().body).unwrap();
        let ((lo, hi), (a, b)) = (own_ground(&ship).unwrap(), ground(&ship, &half).unwrap());
        // The roof goes over the walls.
        for (is, was) in [(lo.0, a.0), (lo.1, a.1), (hi.0, b.0), (hi.1, b.1)] {
            assert!((is - was).abs() < 0.3, "{mine}: it stands on {lo:?} to {hi:?} and was built for {a:?} to {b:?}");
        }
    }
    let bare = ShipStructure::load_and_assemble_shipped(&data(), Some("r0-33-0")).unwrap();
    assert_eq!(own_ground(&bare), None, "a home that shares no room");
}

/// A HOME HAS ANOTHER BEHIND IT, of its kind and as long, the two sharing a side, and that one's is the first again. A few have a cell the ring
/// shares there instead (a park, a public stair), and then the player has no home behind them.
#[test]
fn a_home_has_a_home_or_a_shared_cell_behind_it() {
    let ship = ShipStructure::load_ship_file(&data()).expect("the ship file loads");
    let homes: BTreeMap<&str, &crate::ship_structure::Plot> = ship.plots.iter().filter(|p| p.kind == "homestead").map(|p| (p.id.as_str(), p)).collect();
    assert!(homes.len() > 100, "{} homes", homes.len());
    let mut alone = Vec::new();
    for (id, p) in &homes {
        let behind = plot_behind(id).unwrap_or_else(|| panic!("{id} has a plot behind it"));
        let Some(b) = homes.get(behind.as_str()) else {
            alone.push(*id);
            continue;
        };
        assert_eq!(plot_behind(&behind).as_deref(), Some(*id));
        let ((lo, hi), (blo, bhi)) = (p.aabb(), b.aabb());
        assert!((lo.z, hi.z) == (blo.z, bhi.z) && ((hi.x - blo.x).abs() < 1e-3 || (bhi.x - lo.x).abs() < 1e-3), "{id} and {behind} do not stand back to back");
    }
    assert!(!alone.is_empty() && alone.len() * 5 < homes.len(), "{} of {} homes have no home behind them: {alone:?}", alone.len(), homes.len());
    let on = |id: &str| ShipStructure::load_and_assemble_shipped(&data(), Some(id)).unwrap();
    assert_eq!(home_behind(&on("r0-32-0")).map(|p| p.id.as_str()), Some("r0-33-0"));
    assert!(home_behind(&on(alone[0])).is_none(), "{}", alone[0]);
}

/// NOTHING OF A HOUSEHOLD'S STANDS WHERE THE ROOM GOES as the ship hands a home out, so anybody can build it at once; and a chair of theirs
/// on that ground is found, on either side of the line, and one beside it is not.
#[test]
fn a_new_household_can_build_it_at_once() {
    let ship = ShipStructure::load_and_assemble_shipped(&data(), Some("r0-32-0")).unwrap();
    let design = ship.home_design().unwrap();
    let ground = ground(&ship, &Half::made(&design, &room()).unwrap()).unwrap();
    let mut home = MachineHome::load(&data().join("machines/home_cell.ron")).unwrap();
    let there = |home: &MachineHome| -> Vec<String> {
        let of_home: Vec<String> = home.all_instances().into_iter().filter(|i| i.zone == HOME_ZONE_ID).map(|i| i.id).collect();
        let placed = home.placements(&Default::default(), Some(&ship.zone_rects()));
        in_the_way(placed.iter().filter(|p| of_home.contains(&p.id)), ground).into_iter().map(|p| p.id.clone()).collect()
    };
    assert_eq!(there(&home), Vec::<String>::new());
    let frame = design.machine_frame();
    for (x, z, found) in [(30.0, 24.0, true), (33.5, 33.0, true), (27.0, 24.0, false), (30.0, 19.0, false)] {
        let mut rows = home.household_rows();
        rows.instances.retain(|i| i.id != "chair_x");
        rows.instances.push(MachineInstance { id: "chair_x".into(), machine: "chair".into(), room: "room-garden".into(), offset: (x - frame.0, 0.0, z - frame.2), rotation: 0.0, zone: HOME_ZONE_ID.into(), screen_source: None, screen_size_m: None });
        home.set_household_rows(rows);
        assert_eq!(there(&home), if found { vec!["chair_x".to_string()] } else { Vec::new() }, "a chair at ({x}, {z})");
    }
    let ship = aboard("r0-32-0");
    let p = ship.home_plot().unwrap();
    let past = p.home_to_ship(Vec3::new(37.0, 0.0, 25.0));
    assert!(on_ground(ground, (past.x, past.z)), "the other half's ground counts too");
}

/// NO GARDEN IS LAID IN IT: the kind's usual garden grows nothing there and its paths and lawn stop at the walls; a garden with a tree
/// there is seen to be in the way (the plot takes the usual one instead, engine/plot_gardens.rs).
#[test]
fn no_garden_is_laid_in_the_room() {
    let (design, _) = homestead();
    let zones = &design.body.zones;
    let (id, usual) = GardenPlan::for_design(&data(), "homestead").expect("the homestead's usual garden");
    assert!(!garden_in_the_way(&usual, zones), "{id} grows something in the room");
    let r = zones.iter().find(|z| z.id == ROOM).unwrap();
    let (x0, z0, x1, z1) = (r.origin.0, r.origin.2, r.origin.0 + r.size.0, r.origin.2 + r.size.2);
    let laid = usual.stood(zones).expect("it stands");
    assert!(!laid.ground.is_empty());
    for g in &laid.ground {
        let (a0, b0, a1, b1) = g.rect();
        assert!(a1.min(x1) - a0.max(x0) < 1e-3 || b1.min(z1) - b0.max(z0) < 1e-3, "{id}: {} from {:?} to {:?} lies in the room", g.look, g.from, g.to);
    }
    let was = HomeDesign::built_in_ref("homestead").unwrap();
    let covered = |g: &[crate::gardens::GroundArea]| g.iter().any(|g| { let (a0, b0, a1, b1) = g.rect(); a0 < 31.0 && a1 > 31.0 && b0 < 27.0 && b1 > 27.0 });
    assert!(covered(&usual.stood(&was.body.zones).unwrap().ground), "without the room there is garden there");
    let (_, orchard) = GardenPlan::load_all(&data()).into_iter().find(|(id, _)| id == "orchard").expect("the orchard");
    assert!(garden_in_the_way(&orchard, zones), "its trees stand there");
    assert!(!garden_in_the_way(&orchard, &was.body.zones), "with no room nothing is in the way");
}

/// A HOUSE IT DOES NOT FIT gets no room and a reason, and nothing about it changes: the tower house's front is another. A file with a
/// size of nothing is refused.
#[test]
fn a_house_it_does_not_fit_is_left_alone() {
    let mut fits = Vec::new();
    for id in HomeDesign::built_in_of("homestead") {
        let mut design = HomeDesign::built_in(id).unwrap();
        let was = ron::to_string(&design).unwrap();
        let mut rows = HouseholdMachines::default();
        match build(&mut design, &mut rows, &room()) {
            Ok(()) => fits.push(id),
            Err(why) => {
                assert!(!why.is_empty() && rows.instances.is_empty());
                assert_eq!(ron::to_string(&design).unwrap(), was, "{id}");
            }
        }
    }
    assert!(fits.contains(&"homestead") && fits.len() < 5, "it fits {fits:?}");
    let text = std::fs::read_to_string(data().join(JOINED_FILE)).unwrap();
    assert!(Joined::parse(&text).is_ok());
    assert!(Joined::parse(&text.replace("tall_m: 3.0", "tall_m: 0.0")).is_err());
    assert_eq!(room().furniture.iter().filter(|p| p.machine == "chair").count(), 8, "eight at one table");
}
