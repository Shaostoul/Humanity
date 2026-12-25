//! Waking at a respawner, on the shipped ship and (since 2026-12-18, when the seed ship and its
//! two-storey acre went) in the frozen two-storey test world, measured against what the walk stands
//! on (docs/design/game-setting-and-intro.md rung 2's gate: "a respawn lands on the chosen pod's
//! floor on every storey; a guest wakes in general services; a bunk is a bed").
//!
//! RED EVIDENCE (2026-11-21, each with a sabotage put back after): `a_respawn_lands_on_the_chosen_
//! pods_floor_on_every_storey` with `Respawner::eye` put 3 m lower (an eye on the storey under the
//! pod): "home.ron, home: you wake on the pod's floor: floor 3, the walk stands at Some(0.0)".
//! (Put 3 m HIGHER it passed: the footing finds the floor under the feet, and the 6 m roof is no
//! floor, so the storey under is the one the test can catch, and the explicit floor-3 check
//! catches a pod placed on the wrong storey.) `you_wake_outside_the_pod_not_inside_it` with
//! `DOOR_CLEARANCE_M` at -0.45: "respawn_pod_1: the eye is 0.000 m from the pod's middle, inside
//! it". `a_bunk_is_a_bed` with the bunk's `provides` at None: "General Services' bunks sleep you:
//! []". `a_guest_wakes_in_general_services` was NOT seen red: with `places_on`'s has_home taken
//! out it still passed, because `respawners_in` leaves out a put-away home's pod twice over (its
//! zone is gone, and the away check); the relay's half of the rule was seen red (game_state.rs).

use super::*;
use crate::engine::footing::test_aboard::Aboard;
use humanity_ship::machines::MachineHome;
use std::path::{Path, PathBuf};

fn data() -> PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn machines(file: &str) -> MachineHome {
    humanity_systems::grow_machines::load_home(&data().join("machines").join(file)).unwrap_or_else(|| panic!("{file} loads"))
}

fn ship_on(plot: &str) -> ShipStructure {
    ShipStructure::load_and_assemble_shipped(&data(), Some(plot)).expect("the shipped ship assembles")
}

/// The household the shipped start lives in (data/homes/starts.ron: the homestead's only
/// household since 2026-12-18), laid out in the shipped one-storey home.
const SHIPPED_HOUSEHOLD: &str = "home_cell.ron";

/// The two-storey test world (`humanity_ship::test_homes::two_storey_ship`: the acre on r0-32-0 at the
/// origin and the Commons) with General Services added where the seed ship stood it (its corner at
/// x 182, z 93; its body is the shipped one, data/ship/shared_places.ron). The acre's households
/// (`TWO_STOREY_HOUSEHOLDS`, home.ron and home_solo.ron) are laid out in its rooms and merge the
/// ship's rows, General Services' public pod among them, so their pods are woken at in this world.
/// (Until 2026-12-18 these tests ran on the shipped seed ship, where that home and General Services
/// stood; both went on the operator's yes, "Yes, delete them".)
fn two_storey_with_general_services() -> ShipStructure {
    let mut ship = humanity_ship::test_homes::two_storey_ship();
    let shipped = ShipStructure::load_ship_file(&data()).expect("the world ship's places");
    let mut gs = shipped.zones.iter().find(|z| z.id == "town-centre").expect("General Services stands on the world ship").clone();
    gs.origin = (182.0, 0.0, 93.0);
    ship.zones.push(gs);
    ship
}

/// Every (what, world, household) the tests below wake in: the acre's two households in the
/// two-storey world, and the shipped household on the shipped world's r0-32-0.
fn every_home() -> Vec<(String, ShipStructure, &'static str)> {
    let mut out: Vec<(String, ShipStructure, &'static str)> = humanity_ship::test_homes::TWO_STOREY_HOUSEHOLDS
        .iter()
        .map(|file| (format!("{} with {file}", humanity_ship::test_homes::TWO_STOREY_KIND), two_storey_with_general_services(), *file))
        .collect();
    out.push((format!("the shipped homestead on r0-32-0 with {SHIPPED_HOUSEHOLD}"), ship_on("r0-32-0"), SHIPPED_HOUSEHOLD));
    out
}

/// The shortest distance across the floor from `p` to a wall segment that stops a body standing
/// with its eye at `eye_y`.
fn nearest_wall(walls: &[humanity_ship::wall_collision::WallSegment], p: Vec3, eye_y: f32) -> f32 {
    walls
        .iter()
        .filter(|w| w.stops_body(eye_y))
        .map(|w| {
            let (a, b) = (glam::Vec2::new(w.a.0, w.a.1), glam::Vec2::new(w.b.0, w.b.1));
            let q = glam::Vec2::new(p.x, p.z);
            let ab = b - a;
            let s = if ab.length_squared() > 0.0 { ((q - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
            (q - (a + ab * s)).length() - w.half_thickness
        })
        .fold(f32::INFINITY, f32::min)
}

/// Every place a player may wake, on both storeys a home has: the two-storey homestead's pod in the
/// main bedroom upstairs (both its households), the shipped homestead's pod on its ground floor, and
/// General Services' pod, on the ground. Waking there, the walk's own footing (what Respawn's
/// `reseat_floor` reads) stands the body on the pod's floor, not the storey under it or the roof
/// over it, clear of every wall and outside the pod.
///
/// Since 2026-12-18 the upstairs pod is the frozen two-storey homestead's (`every_home`), the
/// shipped homestead's one-storey home is walked beside it, and Cabin Block A's pod is gone with the
/// cabin block (its residents-only rule is the relay's test, game_state.rs). A storey is now counted
/// from its zone's own floor: the generated ship's shared places stand a few centimetres above the
/// homes (the floor curves, ring_plots.rs).
#[test]
fn a_respawn_lands_on_the_chosen_pods_floor_on_every_storey() {
    let mut storeys = std::collections::BTreeSet::new();
    for (what, ship, file) in every_home() {
        let file = file.to_string();
        let all = respawners::respawners_in(&ship, &machines(&file));
        let ship_rows = respawners::respawners_in(&ship, &MachineHome::load_file(&data().join("machines/ship.ron")).unwrap());
        let mut found = all.clone();
        for r in ship_rows {
            if !found.iter().any(|a| a.machine_id == r.machine_id) {
                found.push(r);
            }
        }
        let places = places_on(&ship, &found);
        assert!(places.iter().any(|w| w.is_home()), "{what}: a home place");
        assert!(places.iter().any(|w| w.place == "town-centre"), "{what}: General Services");
        let aboard = Aboard::of(ship.clone());
        let footing = aboard.footing();
        for w in &places {
            let eye = w.respawner.eye();
            let floor = footing.reseat(eye);
            assert_eq!(
                floor.map(|f| (f * 1000.0).round() / 1000.0),
                Some((w.respawner.floor.y * 1000.0).round() / 1000.0),
                "{what}, {}: you wake on the pod's floor: floor {}, the walk stands at {floor:?}",
                w.place,
                w.respawner.floor.y
            );
            let clear = nearest_wall(&aboard.walls, eye, eye.y);
            assert!(clear > 0.3, "{what}, {}: the eye at {eye:?} is {clear:.3} m from a wall", w.place);
            let zone_floor = ship.zones.iter().find(|z| z.id == w.respawner.zone).map_or(0.0, |z| z.origin.1);
            storeys.insert(((w.respawner.floor.y - zone_floor) * 10.0).round() as i32);
        }
        // The two-storey home's pod upstairs: a person waking there stands in the bedroom on the
        // upper floor. The shipped home's is on its only floor.
        let home = places.iter().find(|w| w.is_home()).unwrap();
        let want = if file == SHIPPED_HOUSEHOLD { 0.0 } else { 3.0 };
        assert!((home.respawner.floor.y - want).abs() < 1e-3, "{what}, home: you wake on the floor of the room the pod stands in ({want} m): floor {}", home.respawner.floor.y);
    }
    assert_eq!(storeys.into_iter().collect::<Vec<_>>(), vec![0, 30], "both storeys are woken on");
}

/// EVERY PLACE THE DEATH SCREEN OFFERS IS A POD THE WORLD DRAWS (2026-11-21). The world draws the
/// household's machine file (`MachineHome::placements`), and since a household's figures count only
/// its own machines (`humanity_ship::machines::owner`) every household file merges the ship's rows,
/// the one-person homestead's too, so both its own pod and General Services' are placed with its
/// home, and the death screen's entries carry no "its pod is not drawn" sentence (the entry has no
/// such field any more; `places_for` no longer reads data/machines/ship.ron on the side). The list
/// is the one the game makes (`places_for`, `entries`). Since 2026-12-18 on every home of
/// `every_home` (the acre's households in the two-storey world, the shipped one on the ring).
///
/// Seen red 2026-11-21 with home_solo.ron's `ship_machines` line taken out (the file as the
/// arrival follow-ups left it): "home_solo.ron: General Services: [WakeEntry { place: "home", ...
/// }]", General Services not even offered, `places_for` no longer reading ship.ron on the side.
#[test]
fn every_place_the_death_screen_offers_is_a_pod_the_world_draws() {
    for (what, ship, file) in every_home() {
        let zones = ship.zone_rects();
        let home = machines(file);
        let listed = respawners::usual_first(&places_for(&ship, Some(&home)), None);
        let list = entries(&listed);
        assert!(list.iter().any(|e| e.place == respawners::HOME && e.usual), "{what}: the home's own pod, first: {list:?}");
        assert!(list.iter().any(|e| e.place == "town-centre"), "{what}: General Services: {list:?}");
        let placed = home.placements(&std::collections::HashMap::new(), Some(&zones));
        for w in &listed {
            let id = &w.respawner.machine_id;
            assert!(placed.iter().any(|p| &p.id == id), "{what}: {}'s pod ({id}) is placed with the home", w.place);
        }
    }
}

/// The wake spot is outside the pod's box (a step out of its door), never inside it: in every home
/// of `every_home` (until 2026-12-18 the seed ship's acre with home.ron alone).
#[test]
fn you_wake_outside_the_pod_not_inside_it() {
    for (what, ship, file) in every_home() {
        let home = machines(file);
        let placed = home.placements(&std::collections::HashMap::new(), Some(&ship.zone_rects()));
        for r in respawners::respawners_in(&ship, &home) {
            let p = placed.iter().find(|p| p.id == r.machine_id).unwrap();
            let mid = Vec3::new(p.pos.0, r.floor.y, p.pos.2);
            let off = (r.floor - mid).length();
            assert!(off > p.size.0.max(p.size.2) * 0.5, "{what}, {}: the eye is {off:.3} m from the pod's middle, inside it", r.machine_id);
        }
    }
}

/// A guest (the shared world gave them no plot, so their home is put away) wakes in General
/// Services: the only place they may wake, and where the respawn stands them. (The shipped home and
/// household since 2026-12-18; the seed ship's acre with home.ron before.)
#[test]
fn a_guest_wakes_in_general_services() {
    let away = ship_on("r0-32-0").put_home_away().expect("the home is put away");
    let all = respawners::respawners_in(&away, &machines(SHIPPED_HOUSEHOLD));
    let places = places_on(&away, &all);
    let ids: Vec<&str> = places.iter().map(|w| w.place.as_str()).collect();
    assert_eq!(ids, vec!["town-centre"], "a guest's places");
    let w = respawners::choose(&places, Some("home"), Some("home")).expect("somewhere to wake");
    let gs = away.zones.iter().find(|z| z.id == "town-centre").unwrap();
    let (x, z) = (w.respawner.floor.x - gs.origin.0, w.respawner.floor.z - gs.origin.2);
    assert!(x > 0.0 && x < gs.body.width && z > 0.0 && z < gs.body.depth, "inside General Services: {:?}", w.respawner.floor);
    // The relay is told the place by its zone, and stands the guest there itself.
    assert_eq!(join_field(Some(&away), w, None), Some(serde_json::json!({ "place": "town-centre" })));
}

/// The home's pod goes to the relay in plot-local metres, its floor included, so a pod upstairs
/// is woken at upstairs on whichever plot the relay holds: the shipped home on r0-30-0 (off the origin,
/// so plot-local is not world), and the two-storey home's pod upstairs (its only plot, r0-32-0, is at the
/// origin). Until 2026-12-18 both were the seed ship's acre on r0-30-0.
#[test]
fn the_home_pod_goes_to_the_relay_plot_local_with_its_floor() {
    let two_storey = humanity_ship::test_homes::two_storey_ship();
    for (what, ship, file, floor) in [("the shipped homestead on r0-30-0", ship_on("r0-30-0"), SHIPPED_HOUSEHOLD, 0.0), ("the two-storey homestead on r0-32-0", two_storey, "home.ron", 3.0)] {
        let places = places_on(&ship, &respawners::respawners_in(&ship, &machines(file)));
        let home = places.iter().find(|w| w.is_home()).unwrap();
        let field = join_field(Some(&ship), home, None).expect("a field");
        let at = field["at"].as_array().expect("at");
        let plot = ship.home_plot().unwrap();
        let local = |i: usize, o: f32| (at[i].as_f64().unwrap() as f32, home.respawner.floor[i] - o);
        for (got, want) in [local(0, plot.origin.0), local(1, plot.origin.1), local(2, plot.origin.2)] {
            assert!((got - want).abs() < 1e-3, "{what}: {field}");
        }
        assert!((at[1].as_f64().unwrap() - floor).abs() < 1e-3, "{what}: the pod's floor, {floor} m up: {field}");
        assert_eq!(field["place"], "home");
    }
}

/// A HOME SHARED WITH A FRIEND IS A PLACE TO WAKE (docs/design/joined-homes.md, section 5), on a plot turned round
/// (r0-30-0, my own being r0-32-0): inside its front door, on its ground, where the server stands somebody who arrives
/// there. The join names the plot, the spot in that home's own metres, and the permit; somebody who only comes into the
/// world says that nobody died.
#[test]
fn a_shared_home_is_a_place_to_wake() {
    let ship = ship_on("r0-32-0");
    let theirs = ship.plots.iter().find(|p| p.id == "r0-30-0").expect("the ship has r0-30-0");
    let place = shared_home(&ship, "r0-30-0", "Ada").expect("a place");
    assert_eq!((place.is_home(), name_of(&place).as_str(), place.respawner.access), (false, "Ada's home", Access::Shared));
    let door = ShipStructure::plot_spawn(theirs, HomeDesign::built_in_ref(&theirs.kind).expect("its design"));
    assert!((place.respawner.floor + Vec3::Y * SPAWN_EYE_HEIGHT_M - door).length() < 1e-3, "{:?} is not under {door:?}", place.respawner.floor);
    assert!(crate::engine::home_plot::plot_ground_of(&ship, place.respawner.floor).is_some_and(|p| p.id == "r0-30-0"), "on their ground");
    assert!(shared_home(&ship, "p99", "Ada").is_none(), "a plot this ship has not");

    let permit = Permit {
        issuer: "ada".into(),
        aud: "relay.example".into(),
        plot: "r0-30-0".into(),
        grantee: "did:hum:me".into(),
        may: humanity_core::build_permission::PermitMay::Live,
        serial: "01".repeat(16),
        expiry: 1,
        sig: "c2ln".into(),
    };
    assert_eq!(join_field(Some(&ship), &place, None), None, "without a permit there is nothing to ask");
    let died = join_field(Some(&ship), &place, Some(&permit)).expect("a field");
    let at = |field: &serde_json::Value| Vec3::from_array([0usize, 1, 2].map(|i| field["at"][i].as_f64().expect("a number") as f32));
    assert!((theirs.home_to_ship(at(&died)) - place.respawner.floor).length() < 1e-3, "{died}");
    assert_eq!((died["place"].as_str(), died["permit"]["may"].as_str(), died.get("rest")), (Some("r0-30-0"), Some("live"), None));
    let arrives = at_a_shared_home(&ship, "r0-30-0", &permit).expect("a field");
    assert_eq!((at(&arrives), arrives["rest"].as_bool()), (at(&died), Some(true)));
}

/// General Services' bunks are beds: E at one asks for the night, as at the bedroom's bed.
#[test]
fn a_bunk_is_a_bed() {
    let rows = MachineHome::load_file(&data().join("machines/ship.ron")).expect("ship.ron");
    let sleepers: Vec<String> = rows
        .all_instances()
        .into_iter()
        .filter(|i| i.zone == "town-centre")
        .filter(|i| rows.catalog.get(&i.machine).and_then(crate::engine::built_uses::machine_use) == Some(humanity_systems::construction::uses::StructureUse::Sleep))
        .map(|i| i.id)
        .collect();
    assert!(sleepers.len() >= 8, "General Services' bunks sleep you: {sleepers:?}");
    let bunk = &rows.catalog["bunk"];
    let label = crate::gui::MachineLabel {
        pos: Vec3::ZERO,
        foot_y: 0.0,
        name: "Bunk".into(),
        stats: Vec::new(),
        room: "gs-barracks".into(),
        machine_id: "bunk_gs_1".into(),
        on_use: crate::engine::built_uses::machine_use(bunk),
    };
    let mut data = DataStore::new();
    data.insert(humanity_systems::sleep::REQUEST_SLOT, Mutex::new(None::<String>));
    assert!(crate::engine::built_uses::use_machine_label(&data, &label), "E at a bunk is used, not opened");
    let asked = data.get::<Mutex<Option<String>>>(humanity_systems::sleep::REQUEST_SLOT).unwrap().lock().unwrap().clone();
    assert_eq!(asked.as_deref(), Some("Bunk"), "the night is asked for in the Bunk");
}

/// The usual place goes into a save as the game holds it, and a save written before any was
/// applied keeps the file's.
#[test]
fn the_usual_place_is_kept_in_the_save() {
    let mut data = DataStore::new();
    assert_eq!(usual_for_save(&data, || Some("town-centre".into())), Some("town-centre".into()), "the file's, before any");
    put_usual(&mut data, None);
    assert_eq!(usual_for_save(&data, || Some("town-centre".into())), None, "home, as the game holds it");
    set_usual(&data, Some("town-centre".into()));
    assert_eq!(usual(&data), Some(Some("town-centre".into())));
}
