//! Respawners as places, on the SHIPPED data (docs/design/game-setting-and-intro.md rung 2).
//!
//! RED EVIDENCE (2026-11-21): every test here that finds a respawner was run first with
//! `respawners::PROVIDES` set to "respawn_x", which no machine type provides (what the data was
//! before the pods: nothing a respawner), and each failed: `the_homestead_wakes_you_upstairs...`
//! "the Homestead (home.ron) has its own pod: []", `a_cabin_holder_wakes_at_the_block_pod...` (since
//! 2026-12-18 `a_residents_pod_wakes_the_homes...`)
//! "a cabin holder's home place is the block's pod", `a_guest_has_only_general_services`
//! "left: [] right: [\"general-services-1\"]", `the_choice_follows_the_ask...` (no places at all),
//! `the_relay_knows_where_general_services_is` "the relay's ship has General Services' pod".
//! `you_wake_just_outside_the_pods_door` was run with `DOOR_CLEARANCE_M` at -0.45 (the eye at the
//! pod's middle, inside it) and failed with "Vec3(10.0, 3.0, 20.0)".

use crate::machines::MachineHome;
use crate::respawners::*;
use crate::ship_structure::{ShipPlots, ShipStructure};
use std::path::{Path, PathBuf};

fn data() -> PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn machines(file: &str) -> MachineHome {
    MachineHome::load(&data().join("machines").join(file)).unwrap_or_else(|| panic!("{file} loads"))
}

fn ship_on(plot: &str) -> ShipStructure {
    ShipStructure::load_and_assemble_shipped(&data(), Some(plot)).expect("the shipped ship assembles")
}

/// The box of a zone's labelled volume (or the zone itself), ship metres, (min, max) on x and z.
fn area(ship: &ShipStructure, zone: &str, volume: Option<&str>) -> ((f32, f32), (f32, f32)) {
    let z = ship.zones.iter().find(|z| z.id == zone).expect("the zone");
    let (ox, _, oz) = z.origin;
    match volume {
        None => ((ox, ox + z.body.width), (oz, oz + z.body.depth)),
        Some(v) => {
            let v = z.body.zones.iter().find(|x| x.id == v).expect("the volume");
            ((ox + v.origin.0, ox + v.origin.0 + v.size.0), (oz + v.origin.2, oz + v.origin.2 + v.size.2))
        }
    }
}

fn inside(p: glam::Vec3, a: ((f32, f32), (f32, f32))) -> bool {
    p.x > a.0 .0 && p.x < a.0 .1 && p.z > a.1 .0 && p.z < a.1 .1
}

/// The homestead on its cell has its own pod in the warm greenhouse, by the lift (2026-12-18): you
/// wake on the home's floor, inside that room. The two-storey homestead's households (the test
/// fixture, `crate::test_homes`) have theirs in the main bedroom, UPSTAIRS: you wake on the upper
/// floor (3.0 m). The ship's public pod is in General Services' hall on its floor, beside the
/// Medical Bay.
#[test]
fn the_homestead_wakes_you_at_home_and_general_services_is_public() {
    let ship = ship_on("p1");
    let wake_in = |ship: &ShipStructure, file: &str, room: &str, floor: f32| {
        let all = respawners_in(ship, &machines(file));
        let own: Vec<&Respawner> = all.iter().filter(|r| r.access == Access::Own).collect();
        assert_eq!(own.len(), 1, "the homestead ({file}) has its own pod: {all:?}");
        let pod = own[0];
        assert_eq!(pod.zone, "home");
        let home_y = ship.zones[ship.home_zone_index()].origin.1;
        assert!((pod.floor.y - home_y - floor).abs() < 1e-4, "{file}: you wake {floor} m over the home's floor, not at {}", pod.floor.y - home_y);
        assert!(inside(pod.floor, area(ship, "home", Some(room))), "{file}: you wake inside {room}, at {:?}", pod.floor);
    };
    wake_in(&ship, "home_cell.ron", "room-warm", 0.0);
    let two = crate::test_homes::two_storey_ship();
    for file in crate::test_homes::TWO_STOREY_HOUSEHOLDS {
        wake_in(&two, file, "room-bedroom", 3.0);
    }
    // The household merges the ship's rows, so General Services' pod is among them, public.
    let all = respawners_in(&ship, &machines("home_cell.ron"));
    let gs: Vec<&Respawner> = all.iter().filter(|r| r.zone == "general-services-1").collect();
    assert_eq!(gs.len(), 1, "one pod in General Services: {all:?}");
    assert_eq!(gs[0].access, Access::Public);
    assert_eq!(gs[0].zone_label, "General Services");
    let gs_y = ship.zones.iter().find(|z| z.id == "general-services-1").expect("General Services").origin.1;
    assert!((gs[0].floor.y - gs_y).abs() < 1e-4, "on General Services' floor");
    let ((x0, x1), (z0, z1)) = area(&ship, "general-services-1", None);
    // The hall is the zone's floor north of its barracks wall (local z 34).
    assert!(inside(gs[0].floor, ((x0, x1), (z0 + 34.0, z1))), "in the hall, at {:?}", gs[0].floor);
}

/// EVERY HOUSEHOLD DRAWS THE SHIP'S PODS (2026-11-21): the world draws a household's machine file
/// (`placements`, what the world load and the editor place), so the ship's own machines, General
/// Services' pod among them (and Cabin Block A's until the cabins went, 2026-12-18), are drawn only for a household file that links
/// the ship's rows (`ship_machines`). Every household of every start in data/homes/starts.ron whose
/// file exists does, and draws General Services' pod in its hall. A new household file that
/// forgets the link fails here.
///
/// The one-person homestead (home_solo.ron) linked none until a household's figures counted only
/// its own machines (crates/humanity-ship/src/machines/owner.rs): its power, water and food
/// figures added up every machine in its file, so the ship's would have counted as its own, and
/// its composter and wall screen were smaller types of the same names (now composter_small and
/// wall_screen_small). Seen red twice: written as "every household draws them" before the solo
/// file linked the ship's rows ("homestead/solo (home_solo.ron) draws no General Services pod;
/// ... no Cabin Block A pod"), and with the arrival follow-ups' one exception still expected
/// after it did: "the households that draw none of the ship's pods: left [] right
/// ["home_solo.ron"]".
#[test]
fn every_household_draws_the_ships_pods() {
    let starts = crate::starts::Starts::load(&data());
    let ship = ship_on("p1");
    let zones = ship.zone_rects();
    let mut missing = Vec::new();
    let mut checked = 0;
    for s in &starts.starts {
        for h in &s.households {
            let path = data().join("machines").join(&h.machines);
            if !path.exists() {
                continue; // the Apartment, shown but not offered: its file comes with its block
            }
            checked += 1;
            let home = MachineHome::load(&path).unwrap_or_else(|| panic!("{} loads", h.machines));
            let placed = home.placements(&std::collections::HashMap::new(), Some(&zones));
            match placed.iter().find(|p| p.id == "respawn_pod_gs") {
                Some(p) => {
                    let ((x0, x1), (z0, z1)) = area(&ship, "general-services-1", None);
                    let at = glam::Vec3::new(p.pos.0, p.pos.1, p.pos.2);
                    assert!(inside(at, ((x0, x1), (z0 + 34.0, z1))), "{}/{} ({}): the pod stands in General Services' hall, at {at:?}", s.id, h.id, h.machines);
                }
                None => {
                    assert!(home.ship_machines.is_none(), "{}/{} ({}) links the ship's rows and still draws no General Services pod", s.id, h.id, h.machines);
                    missing.push(h.machines.clone());
                }
            }
        }
    }
    // The homestead's one household (2026-12-18; until then its two and the cabin's, and eight
    // until the room program's six drafts were deleted on 2026-12-11).
    assert!(checked >= 1, "the households checked: {checked}");
    assert!(missing.is_empty(), "the households that draw none of the ship's pods: {missing:?}");
}

/// A home with no room for a pod wakes its holder at the shared pod of the residence zone their
/// door opens on, and nobody else wakes there. The cabins were the shipped case until they went
/// (2026-12-18); the rule is held on the ring with General Services made a residence and the
/// ship's rows alone (no household pod).
#[test]
fn a_residents_pod_wakes_the_homes_whose_door_opens_on_it_and_nobody_else() {
    let mut ship = ship_on("p1");
    ship.zones.iter_mut().find(|z| z.id == "general-services-1").expect("General Services").purpose = "residence".to_string();
    let all = respawners_in(&ship, &machines("ship.ron"));
    assert!(all.iter().all(|r| r.access != Access::Own), "the ship's rows hold no household's pod");
    let places = wake_places(&all, true, Some("general-services-1"));
    let home = places.iter().find(|w| w.is_home()).expect("a resident's home place is the shared pod");
    assert_eq!(home.respawner.zone, "general-services-1");
    assert_eq!(home.respawner.access, Access::Residents);
    // Someone whose door opens elsewhere (a street) is not a resident, and it is nobody's public pod.
    let not_theirs = wake_places(&all, true, Some("street-1"));
    assert!(not_theirs.iter().all(|w| w.respawner.zone != "general-services-1"), "{not_theirs:?}");
}

/// A guest (no home aboard) may wake only at the public pods: General Services.
#[test]
fn a_guest_has_only_general_services() {
    let ship = ship_on("p1");
    let all = respawners_in(&ship, &machines("home_cell.ron"));
    let places: Vec<String> = wake_places(&all, false, None).into_iter().map(|w| w.place).collect();
    assert_eq!(places, vec!["general-services-1".to_string()]);
}

/// Where a player wakes: what they asked for when allowed, else their usual place, else home,
/// else the first public one; and the death screen's list has the usual place first.
#[test]
fn the_choice_follows_the_ask_then_the_usual_place_then_home() {
    let ship = ship_on("p1");
    let all = respawners_in(&ship, &machines("home_cell.ron"));
    let places = wake_places(&all, true, Some("street-1"));
    let ids = |v: &[WakePlace]| v.iter().map(|w| w.place.clone()).collect::<Vec<_>>();
    assert_eq!(ids(&places), vec!["home", "general-services-1"]);
    assert_eq!(choose(&places, None, None).unwrap().place, "home");
    assert_eq!(choose(&places, Some("general-services-1"), None).unwrap().place, "general-services-1");
    assert_eq!(choose(&places, None, Some("general-services-1")).unwrap().place, "general-services-1");
    // A place they may not wake (another block's pod) or that does not exist falls back.
    assert_eq!(choose(&places, Some("cabins-1"), Some("nowhere")).unwrap().place, "home");
    assert_eq!(ids(&usual_first(&places, Some("general-services-1"))), vec!["general-services-1", "home"]);
    assert_eq!(ids(&usual_first(&places, None)), vec!["home", "general-services-1"]);
    let guest = wake_places(&all, false, None);
    assert_eq!(choose(&guest, Some("home"), Some("home")).unwrap().place, "general-services-1", "a guest has no home pod");
    assert!(choose(&[], None, None).is_none());
}

/// The relay reads the same public pods from the ship's own rows, so a waking guest, or a
/// player who chose General Services, stands where the game stands them.
#[test]
fn the_relay_knows_where_general_services_is() {
    let plots = ShipPlots::load(&data()).expect("the relay's ship loads");
    let eye = plots.wake_eye("general-services-1", None).expect("the relay's ship has General Services' pod");
    assert_eq!(plots.public_wake_eye(), Some(eye), "where a guest wakes");
    let ship = ship_on("p1");
    let game = wake_places(&respawners_in(&ship, &machines("home_cell.ron")), false, None);
    assert_eq!(game[0].respawner.eye(), eye, "the game and the relay agree to the millimetre");
    let gs_y = ship.zones.iter().find(|z| z.id == "general-services-1").expect("General Services").origin.1;
    assert!((eye.y - gs_y - crate::ship_structure::SPAWN_EYE_HEIGHT_M).abs() < 1e-4, "at eye height over General Services' floor");
    assert_eq!(plots.wake_eye("nowhere", None), None);
}

/// The door is the pod's +Z face turned by its yaw, as the renderer turns it.
#[test]
fn you_wake_just_outside_the_pods_door() {
    let p = glam::Vec3::new(10.0, 3.0, 20.0);
    let f = wake_floor(p, 0.9, 0.0);
    assert!((f - glam::Vec3::new(10.0, 3.0, 20.95)).length() < 1e-4, "{f:?}");
    let f = wake_floor(p, 0.9, 90.0);
    assert!((f - glam::Vec3::new(10.95, 3.0, 20.0)).length() < 1e-4, "{f:?}");
    let f = wake_floor(p, 0.9, 270.0);
    assert!((f - glam::Vec3::new(9.05, 3.0, 20.0)).length() < 1e-4, "{f:?}");
}
