//! THE REFUGE AT THE FOOT OF EVERY HOME'S LIFT (2026-12-22, the operator's yes to "A refuge at the
//! foot of every home's lift, one room for both storms and lost air",
//! docs/design/ship-life-support.md section 13.10): what the room in data/ship/home_pod.ron must keep
//! to be one, read from the shipped files. The rules are section 13.4's and 13.5's: its own steel
//! box of 25 m3, one door that opens toward the air it holds and is worked by hand from either
//! side, a window beside it, a valve with its gauge on each side, a week's air for two, and nothing
//! through the doorway.

use crate::crowd_nav::Footprint;
use crate::door_panels::panel_placements;
use crate::home_structure::{HomeStructure, OpeningKind, Zone};
use crate::machines::{MachineHome, PlacedMachine, ZoneRect};
use crate::ring_plots::HomePod;
use crate::ship_structure::HOME_POD_ZONE_ID;
use crate::wall_collision::{door_panel_segment, resolve, wall_segments, WallSegment, EYE_HEIGHT_M, PLAYER_RADIUS};
use glam::{Quat, Vec3};
use std::collections::HashMap;

/// The refuge's room in the pod (data/ship/home_pod.ron).
const REFUGE: &str = "pod-refuge";
/// Its air, m3 (section 13.4: one person for about 42 hours, two for a week with its canisters and
/// its oxygen).
const REFUGE_M3: f32 = 25.0;
/// Steel, data/blueprints/wall_materials.ron.
const STEEL: u32 = 1;
/// How far from the valve a person works the door, metres (E, engine/frame_look_env.rs).
const HAND_REACH_M: f32 = 2.5;

fn data() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn pod() -> HomeStructure {
    HomePod::load(&data()).expect("data/ship/home_pod.ron loads").body
}

fn room(body: &HomeStructure) -> Zone {
    body.zones.iter().find(|z| z.id == REFUGE).cloned().unwrap_or_else(|| panic!("the pod has no room {REFUGE}"))
}

/// The pod's furniture where the game draws it, pod-local, each with its type.
fn pieces(body: &HomeStructure) -> Vec<(String, PlacedMachine)> {
    let home = MachineHome::load(&data().join("machines/home_cell.ron")).expect("home_cell.ron parses");
    let types: HashMap<String, String> = home.all_instances().into_iter().filter(|i| i.zone == HOME_POD_ZONE_ID).map(|i| (i.id, i.machine)).collect();
    let zones = vec![ZoneRect { id: HOME_POD_ZONE_ID.into(), origin: (0.0, 0.0, 0.0), size: (body.width, body.depth, body.height), frame: Default::default(), half_turn: false }];
    home.placements(&HashMap::new(), Some(&zones)).into_iter().filter_map(|p| Some((types.get(&p.id)?.clone(), p))).collect()
}

/// The refuge's door: its panel, shut.
fn door(body: &HomeStructure) -> crate::door_panels::PanelPlacement {
    let r = room(body);
    let near = |p: &crate::door_panels::PanelPlacement| {
        p.center.x > r.origin.0 - 0.3 && p.center.x < r.origin.0 + r.size.0 + 0.3 && p.center.z > r.origin.2 - 0.3 && p.center.z < r.origin.2 + r.size.2 + 0.3
    };
    let mut doors: Vec<_> = panel_placements(body).into_iter().filter(|p| !p.is_window && near(p)).collect();
    assert_eq!(doors.len(), 1, "the refuge has one door");
    doors.remove(0)
}

/// THE GROUND BESIDE THE REFUGE IS OUTSIDE. The refuge stands out from the pod's square, so the pod's box
/// takes in a strip of the underside's floor on either side of it: no wall, no room and no air of the
/// pod's. The pod's rooms are its workshop round the lift, the lift's shaft and the refuge.
///
/// Seen red 2026-12-22 on GitHub, where the map's own test counts the pod's rooms: "the pod's rooms:
/// pod-p1:room_1,pod-p1:pod-lift,pod-p1:room_3,pod-p1:pod-refuge,pod-p1:room_5", room_3 and room_5
/// the two strips.
#[test]
fn the_ground_beside_the_refuge_is_no_room() {
    let rooms: Vec<String> = pod().detect_rooms().into_iter().map(|r| r.id).collect();
    assert_eq!(rooms, ["room_1", "pod-lift", REFUGE]);
}

/// Walks `from` to `to` in the pod with its furniture; the end reached.
fn walk(from: (f32, f32), to: (f32, f32), walls: &[WallSegment], doors: &[WallSegment]) -> (f32, f32) {
    let (dx, dz) = (to.0 - from.0, to.1 - from.1);
    let steps = ((dx * dx + dz * dz).sqrt() / 0.05).ceil().max(1.0);
    let mut at = Vec3::new(from.0, EYE_HEIGHT_M, from.1);
    for _ in 0..steps as usize {
        at = resolve(at, at + Vec3::new(dx / steps, 0.0, dz / steps), PLAYER_RADIUS, walls, doors);
    }
    (at.x, at.z)
}

/// THE REFUGE IS ITS OWN STEEL BOX OF 25 M3: its room holds that much air between its walls and
/// under its slab, every wall round it is steel, and its door is the only way through them.
///
/// Seen red 2026-12-22, before the room was drawn: "the pod has no room pod-refuge".
#[test]
fn the_refuge_is_a_steel_box_of_25_m3() {
    let body = pod();
    let r = room(&body);
    let (x0, z0, x1, z1) = (r.origin.0, r.origin.2, r.origin.0 + r.size.0, r.origin.2 + r.size.2);
    let mid = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    let lid = body.floors.iter().find(|f| f.contains(mid.0, mid.1)).expect("a slab over the refuge");
    for (x, z) in [(x0, z0), (x1, z0), (x1, z1), (x0, z1)] {
        assert!(lid.contains(x, z), "the slab covers the corner ({x}, {z})");
    }
    let air = (x1 - x0) * (z1 - z0) * lid.underside();
    assert!(air >= REFUGE_M3 && air < REFUGE_M3 * 1.1, "the refuge holds {air:.2} m3");
    // Round its edge, a wall stands along every side, steel, its face on the room's edge.
    for (side, a, b) in [("fore", (x0, z0), (x1, z0)), ("right", (x1, z0), (x1, z1)), ("aft", (x1, z1), (x0, z1)), ("left", (x0, z1), (x0, z0))] {
        for k in 1..20 {
            let t = k as f32 / 20.0;
            let p = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            let wall = body.walls.iter().find(|w| {
                let half = w.resolved_thickness() * 0.5;
                let (lo, hi) = ((w.a.0.min(w.b.0) - half, w.a.1.min(w.b.1) - half), (w.a.0.max(w.b.0) + half, w.a.1.max(w.b.1) + half));
                p.0 >= lo.0 - 1e-3 && p.0 <= hi.0 + 1e-3 && p.1 >= lo.1 - 1e-3 && p.1 <= hi.1 + 1e-3
            });
            let wall = wall.unwrap_or_else(|| panic!("the refuge is open on its {side} side at {p:?}"));
            assert_eq!(wall.material, STEEL, "the refuge's {side} side at {p:?} is steel");
            assert!(wall.base <= 0.0 && wall.base + wall.height >= lid.underside(), "the {side} side stands from the floor to the slab");
        }
    }
}

/// ITS DOOR OPENS TOWARD THE AIR IT HOLDS, BY HAND, FROM EITHER SIDE: the air inside presses it shut;
/// it opens on nobody's coming near and on no power, only by the hand at its valve, which stands
/// within reach on both sides; it is not locked; and a window stands beside it at eye height, to see
/// what is beyond.
///
/// Seen red 2026-12-22, before the room was drawn: "the pod has no room pod-refuge".
#[test]
fn the_refuge_s_door_opens_inward_by_hand_from_either_side() {
    let body = pod();
    let r = room(&body);
    let mid = Vec3::new(r.origin.0 + r.size.0 / 2.0, 0.0, r.origin.2 + r.size.2 / 2.0);
    let d = door(&body);
    assert!(!d.auto_open && !d.locked && d.locks.is_empty() && d.control_panel, "worked by hand, and never locked");
    assert_eq!(d.style, "pressure", "steel, held shut by a wheel");
    // A door nobody pushes turns the way its hinge angle grows (systems::door_anim, `Swing::default`),
    // a small turn of the leaf about its hinge:
    let turned = d.hinge + Quat::from_rotation_y(0.2) * (d.center - d.hinge);
    assert!((turned - mid).dot(mid - d.center) > (d.center - mid).dot(mid - d.center), "the leaf turns into the refuge");
    // And wide open it stands clear of the room's walls: it reaches no further than the room's depth.
    assert!(d.size.x < r.size.2, "the leaf turns inside the room");
    let hand = d.control_panel_pos;
    for (side, z) in [("inside", d.center.z + 0.6), ("outside", d.center.z - 0.6)] {
        let eye = Vec3::new(d.center.x, EYE_HEIGHT_M, z);
        assert!((hand - eye).length() < HAND_REACH_M, "the valve is in reach from {side}");
    }
    let window = panel_placements(&body).into_iter().find(|p| p.is_window && (p.center.z - d.center.z).abs() < 0.05).expect("a window beside the door");
    assert!(window.center.y < EYE_HEIGHT_M && window.center.y + window.size.y > EYE_HEIGHT_M, "the window is at eye height");
    let wall = body.walls.iter().find(|w| w.openings.iter().any(|o| o.kind == OpeningKind::Window)).expect("the window's wall");
    assert_eq!(wall.material, STEEL, "the window is in the refuge's own wall");
}

/// IT HOLDS A WEEK'S AIR FOR TWO, AND A VALVE ON EACH SIDE OF ITS DOOR: the canisters, the oxygen and
/// two benches stand in it, a valve with its gauge hangs on both faces of the door's wall where the
/// hand works the door, and nothing in it burns or draws power (it must do its work with the ship
/// dark).
///
/// Seen red 2026-12-22, before the room was drawn: "the pod has no room pod-refuge".
#[test]
fn the_refuge_holds_a_week_of_air_and_a_valve_on_each_side() {
    let body = pod();
    let r = room(&body);
    let d = door(&body);
    let all = pieces(&body);
    let inside: Vec<&(String, PlacedMachine)> = all.iter().filter(|(_, p)| p.pos.2 > r.origin.2 && p.pos.0 > r.origin.0 && p.pos.0 < r.origin.0 + r.size.0).collect();
    let count = |machine: &str| inside.iter().filter(|(m, _)| m == machine).count();
    for (machine, n) in [("co2_canisters", 1), ("oxygen_bottle", 1), ("steel_bench", 2), ("pressure_valve", 1)] {
        assert_eq!(count(machine), n, "{machine} in the refuge");
    }
    let valves: Vec<&PlacedMachine> = all.iter().filter(|(m, _)| m == "pressure_valve").map(|(_, p)| p).collect();
    assert_eq!(valves.len(), 2, "a valve on each side");
    for v in &valves {
        let hand = d.control_panel_pos;
        assert!((v.pos.0 - hand.x).abs() < 0.05 && (v.pos.2 - hand.z).abs() < 0.25, "{} hangs where the hand works the door", v.id);
        assert!(v.pos.1 < hand.y && v.pos.1 + v.size.1 > hand.y, "{} is at the hand's height", v.id);
    }
    assert!((valves[0].pos.2 - d.center.z) * (valves[1].pos.2 - d.center.z) < 0.0, "one on each side of the wall");
    let home = MachineHome::load(&data().join("machines/home_cell.ron")).expect("home_cell.ron parses");
    for (machine, p) in &inside {
        let def = &home.catalog[machine];
        assert!(def.power.is_none() && def.ports.is_empty() && def.burns_fuel.is_none(), "{} needs no power and burns nothing", p.id);
    }
}

/// A PERSON WALKS FROM THE LIFT INTO THE REFUGE, round the shaft's corner and past the water purifier,
/// with the pod's furniture standing; and its shut door stops them.
///
/// Seen red 2026-12-22, before the room was drawn: "the pod has no room pod-refuge".
#[test]
fn the_refuge_is_walked_into_from_the_lift() {
    let body = pod();
    let r = room(&body);
    let d = door(&body);
    let mut walls = wall_segments(&body);
    for (_, p) in pieces(&body) {
        walls.extend(Footprint::of_placed(&p).walls());
    }
    let lift = body.structures.iter().find(|s| s.id == "lift").expect("the pod's lift").pos;
    let route = [(5.75, lift.2), (5.75, 7.2), (d.center.x, 7.2), (d.center.x, r.origin.2 + 1.3)];
    let mut at = route[0];
    for &to in &route[1..] {
        at = walk(at, to, &walls, &[]);
        assert!((at.0 - to.0).abs() < 0.05 && (at.1 - to.1).abs() < 0.05, "the walk to {to:?} stopped at {at:?}");
    }
    let shut = [door_panel_segment(d.center, d.rotation, d.size)];
    let held = walk(route[2], route[3], &walls, &shut);
    assert!(held.1 < d.center.z, "the shut door let a walk through to {held:?}");
}
