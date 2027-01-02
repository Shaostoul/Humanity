//! EVERY ROOM OF EVERY HOME IS WALKED INTO FROM ITS FRONT DOOR (2027-01-01).
//!
//! The operator, standing in home 1's living room that day: "there's the room in the screenshots in the house that I can't
//! get into. This door I'm looking at doesn't open." It was the command center: its doorway was written as a door that is
//! "fixed", meant as an opening with nothing in it, so a shut leaf was drawn there that nothing could open. The test in
//! doorway_tests.rs leaves such a doorway out (a door that never opens is no way in) and was content with a room reached
//! from "any doorway on its storey", so nothing was red.
//!
//! This walks as a person does. From the front door of every home and every place we ship (data/homes/shipped/), with the
//! household the home starts with set out in it, at the player's own width, through every doorway whose door somebody can
//! open and up every stair:
//!
//! - **every room is walked into**: its floor is joined to the front door, all of it but small pieces nobody is meant to stand
//!   on (the earth in the courtyard's planter, the ledge over the foot of the tower's stair). A room too narrow to stand in (the
//!   trunk's shaft) is reached into: it has a door that opens, and the floor before that door is reached;
//! - **every door opens**, for somebody who stands before it.
//!
//! The message names the home and the room.
//!
//! Seen red 2027-01-01 on the homes as they were (run 53266933156), 24 findings: "homestead with home_cell.ron: Command center
//! and stair down (room-command): nobody can get into it from the front door" and the trunk, "nobody can reach into it", in all
//! five homes, each with the door nobody can open, and the courtyard house's courtyard with its two gateways. The last of the
//! 24 was no room but the ledge of the tower, and with the mend (run 53267359514) the courtyard's planter stood alone beside it:
//! the walk had taken the floor nearest a room's middle for the room, which is why it weighs the pieces now (`A_PART`).

use crate::crowd_nav::{Footprint, NavInput, NavMesh};
use crate::door_panels::{panel_placements, PanelPlacement};
use crate::doorway_tests::{floor_of, placed, repo};
use crate::home_structure::{HomeStructure, Zone};
use crate::machines::MachineHome;
use crate::ship_structure::HomeDesign;
use crate::starts::Starts;
use crate::structure::{structure_type, StructureKind};
use crate::wall_collision::{door_panel_segment, wall_segments_with_shell_cuts, PLAYER_RADIUS};
use glam::Vec2;
use std::collections::{BTreeMap, BTreeSet};

/// A room as narrow as this, metres, is reached into through its door and not walked into.
const NARROW_M: f32 = 1.5;
/// A piece of a room's floor counts from this share of its largest piece on: a corner behind a shelf or a planter is no room.
const A_PART: f32 = 0.25;
/// Somebody stands this far before a door's middle, or a stair's first step, metres.
const BEFORE_M: f32 = 0.45;
/// The floor somebody stands on is looked for this far round such a point, metres.
const NEAR_M: f32 = 0.3;

/// Whether somebody can open this door: by walking up to it, or with E at its panel, its lock or its leaf.
fn opens(p: &PanelPlacement) -> bool {
    !p.locked && (p.auto_open || p.opened_at(false, p.center).is_some())
}

/// A piece of floor: its storey, and which connected piece of that storey's floor.
type Piece = (usize, u32);

/// The homes and places we ship, each by its file's name, with the household its start gives it set out in it.
fn shipped() -> Vec<(String, HomeDesign, Vec<(String, MachineHome)>)> {
    let data = repo().join("data");
    let mut names: Vec<String> = std::fs::read_dir(data.join("homes").join("shipped"))
        .expect("data/homes/shipped")
        .filter_map(|f| f.ok()?.file_name().to_str()?.strip_suffix(".ron").map(str::to_string))
        .collect();
    names.sort();
    let homestead = HomeDesign::built_in("homestead").expect("the first homestead");
    let households: BTreeSet<String> =
        Starts::load(&data).starts.iter().filter(|s| s.design == "homestead").flat_map(|s| s.households.iter().map(|h| h.machines.clone())).collect();
    assert!(!households.is_empty(), "the homestead's start names a household");
    let read = |name: &String| {
        let text = std::fs::read_to_string(data.join("homes").join("shipped").join(format!("{name}.ron"))).expect("a shipped home");
        let design: HomeDesign = ron::from_str(&text).unwrap_or_else(|e| panic!("data/homes/shipped/{name}.ron: {e}"));
        let furnished = households.iter().filter(|_| design.kind == homestead.kind).map(|file| {
            let laid = MachineHome::load(&data.join("machines").join(file)).unwrap_or_else(|| panic!("data/machines/{file}"));
            let mut home = laid.clone();
            home.set_household_rows(crate::house_move::set_out(&laid, &homestead, &design));
            (file.clone(), home)
        });
        (name.clone(), design.clone(), furnished.collect())
    };
    names.iter().map(read).collect()
}

/// What cannot be reached in `design` with `home` standing in it, from its front door, and how many rooms and doors were looked at.
fn problems(name: &str, design: &HomeDesign, home: Option<&MachineHome>) -> (Vec<String>, usize, usize) {
    let body: &HomeStructure = &design.body;
    let doors: Vec<PanelPlacement> = panel_placements(body).into_iter().filter(|p| !p.is_window).collect();
    let mut walls = wall_segments_with_shell_cuts(body, &[]);
    walls.extend(doors.iter().filter(|p| !opens(p)).map(|p| door_panel_segment(p.center, p.rotation, p.size)));
    let prints: Vec<Footprint> = home.map(|h| placed(design, h)).unwrap_or_default().iter().map(Footprint::of_placed).collect();
    let storeys = body.storeys();
    let floors: Vec<_> = (0..storeys.len()).map(|k| floor_of(body, k)).collect();
    let input = |k: usize| NavInput {
        min: (0.0, 0.0),
        max: (body.width, body.depth),
        feet_y: storeys[k].floor,
        walls: &walls,
        footprints: &prints,
        floor: &floors[k],
        radius: PLAYER_RADIUS,
    };
    let meshes: Vec<NavMesh> = (0..storeys.len()).map(|k| NavMesh::build(&input(k))).collect();
    let piece = |k: usize, at: Vec2| {
        let on = meshes[k].nearest_walkable(at, NEAR_M)?;
        Some((k, meshes[k].component(meshes[k].poly_at(on)?)))
    };

    // The stairs and lifts inside it join the storeys: from the floor before the first step to the floor past the last.
    let mut joins: Vec<(Piece, Piece)> = Vec::new();
    for s in &body.structures {
        let Some(ty) = structure_type(&s.type_id).filter(|t| matches!(t.kind, StructureKind::Stairs)) else { continue };
        let (sin, cos) = crate::det_math::sin_cos(s.rot_deg.to_radians());
        let along = |z: f32| Vec2::new(s.pos.0 + z * sin, s.pos.2 + z * cos);
        let (from, to) = (body.storey_of_y(s.pos.1), body.storey_of_y(s.pos.1 + ty.size.1 + 0.01));
        let ends = (piece(from, along(-ty.size.2 * 0.5 - BEFORE_M)), piece(to, along(ty.size.2 * 0.5 + BEFORE_M)));
        if let (Some(a), Some(b)) = ends {
            joins.push((a, b));
        }
    }

    let mut out = Vec::new();
    let at = Vec2::new(design.door.0.clamp(BEFORE_M, body.width - BEFORE_M), design.door.1.clamp(BEFORE_M, body.depth - BEFORE_M));
    let Some(front) = piece(0, at) else {
        return (vec![format!("{name}: nobody can stand inside its front door, at ({:.1}, {:.1})", at.x, at.y)], 0, 0);
    };
    let mut reached = BTreeSet::from([front]);
    while let Some(next) = joins.iter().flat_map(|&(a, b)| [(a, b), (b, a)]).find(|(a, b)| reached.contains(a) && !reached.contains(b)) {
        reached.insert(next.1);
    }

    // The floor on either side of a door, where somebody stands to open it.
    let before = |p: &PanelPlacement| {
        let across = p.rotation * glam::Vec3::Z * BEFORE_M;
        let k = body.storey_of_y(p.center.y);
        [1.0, -1.0].map(|side| piece(k, Vec2::new(p.center.x + across.x * side, p.center.z + across.z * side)))
    };
    let opened = |p: &PanelPlacement| opens(p) && before(p).into_iter().flatten().any(|f| reached.contains(&f));
    for p in doors.iter().filter(|p| !opened(p)) {
        let why = if opens(p) { "nobody can get to it" } else { "nobody can open it" };
        out.push(format!("{name}: the {:.1} m door at ({:.2}, {:.2}), {:.1} m up ({}): {why}", p.size.x, p.center.x, p.center.z, p.center.y, p.style));
    }

    // The pieces of floor in an area, and how much of each, in cells of the walk.
    let floor_in = |z: &Zone, sums: &mut BTreeMap<Piece, u32>| {
        let k = body.storey_of_zone(z);
        let step = meshes[k].cell;
        for a in 1..(z.size.0 / step) as i32 {
            for c in 1..(z.size.2 / step) as i32 {
                let p = Vec2::new(z.origin.0 + a as f32 * step, z.origin.2 + c as f32 * step);
                if let Some(poly) = meshes[k].poly_at(p) {
                    *sums.entry((k, meshes[k].component(poly))).or_insert(0) += 1;
                }
            }
        }
    };
    // A room may be several areas ("room-barn-part-2"): every large piece of their floor is got to.
    let mut rooms: BTreeMap<&str, Vec<&Zone>> = BTreeMap::new();
    for z in &body.zones {
        rooms.entry(crate::house_move::room_of(&z.id)).or_default().push(z);
    }
    for (id, areas) in &rooms {
        let mut floor: BTreeMap<Piece, u32> = BTreeMap::new();
        areas.iter().for_each(|z| floor_in(z, &mut floor));
        let least = floor.values().max().map_or(0.0, |most| *most as f32 * A_PART);
        let beside = |p: &PanelPlacement, z: &Zone| {
            let (x, y) = (p.center.x.clamp(z.origin.0, z.origin.0 + z.size.0), p.center.z.clamp(z.origin.2, z.origin.2 + z.size.2));
            body.storey_of_y(p.center.y) == body.storey_of_zone(z) && Vec2::new(x, y).distance(Vec2::new(p.center.x, p.center.z)) < 0.2
        };
        let why = if !floor.is_empty() {
            if floor.iter().all(|(piece, much)| (*much as f32) < least || reached.contains(piece)) {
                continue;
            }
            "nobody can get into it from the front door"
        } else if areas.iter().any(|z| z.size.0 >= NARROW_M && z.size.2 >= NARROW_M) {
            "there is no floor free to stand on in it"
        } else if doors.iter().any(|p| areas.iter().any(|z| beside(p, z)) && opened(p)) {
            continue;
        } else {
            "nobody can reach into it"
        };
        out.push(format!("{name}: {} ({id}): {why}", areas[0].label));
    }
    (out, rooms.len(), doors.len())
}

/// EVERY ROOM OF EVERY HOME WE SHIP IS WALKED INTO FROM THE FRONT DOOR, AND EVERY DOOR IN IT OPENS.
#[test]
fn every_room_is_walked_into_from_the_front_door() {
    let (mut out, mut rooms, mut doors) = (Vec::new(), 0, 0);
    for (name, design, households) in shipped() {
        let bare = households.is_empty().then(|| (name.clone(), None));
        let furnished = households.iter().map(|(file, home)| (format!("{name} with {file}"), Some(home)));
        for (who, home) in bare.into_iter().chain(furnished) {
            let (found, r, d) = problems(&who, &design, home);
            out.extend(found);
            rooms += r;
            doors += d;
        }
    }
    assert!(rooms >= 60 && doors >= 60, "the walk looked at {rooms} rooms and {doors} doors");
    assert!(out.is_empty(), "{} thing(s) nobody can get to:\n{}", out.len(), out.join("\n"));
}
