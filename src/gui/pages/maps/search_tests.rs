//! Find and Directions aboard on the Map page (Maps increment 4, rung 1; search.rs). Each was seen
//! red first; what broke it and what it said is in its comment.

use super::*;
use crate::gui::pages::maps::camera::tests::feed_at;
use humanity_ship::crowd_nav::mesh::Footprint;
use humanity_ship::finds::FindKind;
use humanity_ship::room_types::RoomBounds;
use humanity_ship::ship_structure::HomeDesign;

fn data() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// The shipped ship at p1, its rooms, its machines' footprints and what can be found aboard.
fn shipped() -> (ShipStructure, Vec<RoomBounds>, Vec<Footprint>, Vec<Find>) {
    let ship = ShipStructure::load_and_assemble_shipped(&data(), Some("p1")).expect("the shipped ship assembles at p1");
    let rooms = humanity_ship::room_types::RoomTypeRegistry::load(&data()).room_bounds(&ship.generate_meshes().room_info);
    let (things, prints) = finds::ship_things(&data(), &ship);
    let hangars = finds::hangars(&data()).expect("the plan has hangars");
    let list = finds::finds(&FindInputs { ship: &ship, rooms: &rooms, things: &things, hangars: &hangars });
    (ship, rooms, prints, list)
}

/// Your front door on p1, on its floor.
fn front_door(ship: &ShipStructure) -> Vec3 {
    let plot = ship.home_plot().unwrap();
    let at = ShipStructure::plot_spawn(plot, &HomeDesign::built_in(&plot.kind).unwrap());
    Vec3::new(at.x, plot.origin.1, at.z)
}

fn by_id<'a>(list: &'a [Find], id: &str) -> &'a Find {
    list.iter().find(|f| f.id == id).unwrap_or_else(|| panic!("no find {id}"))
}

/// DIRECTIONS WALK FROM YOUR FRONT DOOR TO THE COMMONS, AND SAY WHY WHEN THERE IS NO WALK: from
/// your front door the Commons is a walk whose legs start in your home and end in the Commons,
/// read with its minutes on foot; your home pod is on the deck below ("below"); from your pod no
/// walk starts ("not on the deck"); and inside the Commons you are already there ("arrived").
///
/// Seen red 2026-12-20 with both "you are there" checks taken out: "left: Walk { line:
/// [Vec3(-205.0, 0.0, 27.5)], length_m: 0.0, legs: [] }, right: Not("maps.find.arrived")".
/// And with `directions` leaving its points in the kept ways (no `rewind`): "a request leaves the
/// kept ways as it found them: left: (61, 151), right: (60, 150)".
#[test]
fn directions_walk_from_your_front_door_and_say_why_when_there_is_none() {
    let (ship, _, prints, list) = shipped();
    let door = front_door(&ship);
    let commons = by_id(&list, "zone:commons");
    let (mut ways, _) = Ways::build(&ship, &prints, &[]);
    let before = (ways.nodes.len(), ways.edges.len());
    let first = directions(&ship, &mut ways, door, commons);
    assert_eq!((ways.nodes.len(), ways.edges.len()), before, "a request leaves the kept ways as it found them");
    assert_eq!(directions(&ship, &mut ways, door, commons), first, "the same walk again over the kept ways");
    match first {
        MapDirections::Walk { line, length_m, legs } => {
            assert!(line.len() >= 3 && length_m > 50.0, "a walk of {length_m} m in {} points", line.len());
            assert_eq!(legs.first().map(|l| l.0.as_str()), Some(t("maps.find.your_home")), "it starts in your home: {legs:?}");
            assert_eq!(legs.last().map(|l| l.0.clone()), Some(commons.name.clone()), "it ends in the Commons: {legs:?}");
            assert!(walk_words(length_m).contains("min"), "{}", walk_words(length_m));
        }
        other => panic!("no walk to the Commons: {other:?}"),
    }
    let pod = by_id(&list, "pod:p1");
    assert_eq!(directions(&ship, &mut ways, door, pod), MapDirections::Not("maps.find.below"));
    let in_pod = Vec3::new(pod.at.x, pod.at.y, pod.at.z);
    assert_eq!(directions(&ship, &mut ways, in_pod, commons), MapDirections::Not("maps.find.not_on_deck"));
    assert_eq!(directions(&ship, &mut ways, commons.at, commons), MapDirections::Not("maps.find.arrived"));
}

/// DISTANCES AND MINUTES READ PLAINLY: metres to a whole metre under a kilometre, kilometres to one
/// place over it; a walk of a minute or less says so, a longer one its minutes rounded up at
/// 1.4 m/s.
///
/// Seen red 2026-12-20 with kilometres as `format!("{:.1}", m / 1000.0)`: "left: "1.2 km", right:
/// "1.3 km"" (a half to even).
#[test]
fn distances_and_minutes_read_plainly() {
    assert_eq!(distance_words(42.4), "42 m");
    assert_eq!(distance_words(1250.0), "1.3 km");
    assert_eq!(distance_words(1150.0), "1.2 km", "a half up, though 1.15 is a hair under it in floating point");
    assert_eq!(walk_words(60.0), "60 m, under a minute on foot");
    assert_eq!(walk_words(250.0), "250 m, about 3 min on foot");
}

/// CHOOSING A FIND FLIES THE MAP TO IT, SHOWS ITS LEVEL AND DRAWS THE WAY: with you standing at
/// your front door, typing "commons" lists the Commons first; choosing it starts a flight to the
/// point aboard (`MapAnchor::Aboard`, which the scene finds where the ship carries it), shows the
/// ground level, and works out a walk; Clear takes it all away.
///
/// Seen red 2026-12-20 with `choose` flying to you: "the map flies to the Commons: left: Some(You),
/// right: Some(Aboard(DVec3(-205.0, 0.0, 27.5)))".
#[test]
fn choosing_a_find_flies_the_map_to_it_shows_its_level_and_draws_the_way() {
    let (ship, rooms, _, _) = shipped();
    let door = front_door(&ship);
    let mut state = crate::gui::GuiState::default();
    let mut me = feed_at(3600.0, DVec3::ZERO);
    me.you_ship_m = DVec3::new(door.x as f64, door.y as f64 + 1.6, door.z as f64);
    me.level = Some(0);
    state.tools.maps.sim_time_seconds = me.sky_seconds;
    state.tools.maps.camera.open_on_me(Some(&me));
    state.tools.maps.me = Some(me.clone());
    state.build.ship_structure = Some(ship);
    state.world.room_bounds = rooms;
    assert!(shown(&state.tools.maps), "Find shows aboard");
    state.tools.maps.find.query = "commons".into();
    search(&mut state);
    let first = state.tools.maps.find.results.first().cloned().expect("'commons' finds something");
    assert_eq!((first.id.as_str(), first.kind), ("zone:commons", FindKind::Place));
    choose(&mut state, first.clone());
    let maps = &state.tools.maps;
    let to = maps.camera.fly.as_ref().map(|f| f.to.clone());
    let at = DVec3::new(first.at.x as f64, first.at.y as f64, first.at.z as f64);
    assert_eq!(to, Some(MapAnchor::Aboard(at)), "the map flies to the Commons");
    let scene = MapScene::new(Some(&me), maps.sim_time_seconds, maps.live);
    assert_eq!(scene.anchor_m(&MapAnchor::Aboard(at)), Some(me.ship_to_world(at)), "where the ship carries it");
    assert_eq!(maps.level_pick, Some(0), "the ground level shown");
    assert!(matches!(maps.find.directions, Some(MapDirections::Walk { .. })), "a walk: {:?}", maps.find.directions);
    clear(&mut state.tools.maps);
    let f = &state.tools.maps.find;
    assert!(f.query.is_empty() && f.results.is_empty() && f.chosen.is_none() && f.directions.is_none());
}

/// WHAT THE WEBSITE'S FIND AND DIRECTIONS READ (web/shared/ship-find.js): every find aboard, the
/// ways built with a node at every find a walk reaches (so a walk can start from any of them: the
/// web cannot know where you stand), and the app's own answers for the website's test to match
/// (scripts/tests/ship-find-web.test.js): the walks from your front door to the shared places, a
/// neighbour's home, a machine and a room of your home, and what a few searches list.
fn web_ship_find() -> serde_json::Value {
    use std::collections::HashMap;
    let (ship, _, prints, list) = shipped();
    let r2 = |v: f32| ((v as f64) * 100.0).round() / 100.0;
    let r1 = |v: f32| ((v as f64) * 10.0).round() / 10.0;
    let with_goal: Vec<&Find> = list.iter().filter(|f| f.goal.is_some()).collect();
    let points: Vec<(String, Vec3)> = with_goal.iter().map(|f| f.goal.clone().unwrap()).collect();
    let (ways, nodes) = Ways::build(&ship, &prints, &points);
    let node_of: HashMap<&str, usize> = with_goal.iter().zip(&nodes).filter_map(|(f, n)| n.map(|n| (f.id.as_str(), n))).collect();
    let finds_json: Vec<serde_json::Value> = list
        .iter()
        .map(|f| {
            serde_json::json!({
                "id": f.id, "kind": f.kind, "name": f.name, "also": f.also, "place": f.place,
                "at": [r2(f.at.x), r2(f.at.y), r2(f.at.z)], "node": node_of.get(f.id.as_str()), "whole_place": f.whole_place,
            })
        })
        .collect();
    let places: Vec<serde_json::Value> = ways
        .places
        .iter()
        .map(|p| serde_json::json!({ "id": p.id, "words": finds::place_words(&ship, &p.id), "min": [r2(p.min.x), r2(p.min.z)], "max": [r2(p.max.x), r2(p.max.z)], "floor": r2(p.min.y) }))
        .collect();
    let nodes_json: Vec<serde_json::Value> = ways.nodes.iter().map(|n| serde_json::json!([r2(n.at.x), r2(n.at.y), r2(n.at.z), n.place])).collect();
    let edges: Vec<serde_json::Value> = ways
        .edges
        .iter()
        .map(|e| {
            let line: Vec<f64> = e.line.iter().flat_map(|p| [r1(p.x), r1(p.z)]).collect();
            serde_json::json!([e.a, e.b, r2(e.length_m), e.place.map(|p| p as i64).unwrap_or(-1), line])
        })
        .collect();
    // The app's answers: walks from your front door, by the rule `directions` uses.
    let from = node_of["home:p1"];
    let mut targets: Vec<&str> = vec!["zone:commons", "zone:general-services-1", "zone:commons-2", "home:p3"];
    let commons_thing = list.iter().find(|f| f.kind == FindKind::Thing && f.goal.as_ref().is_some_and(|g| g.0 == "zone:commons")).expect("the Commons holds a machine");
    let home_room = list.iter().find(|f| f.kind == FindKind::Room && f.goal.as_ref().is_some_and(|g| g.0 == "plot:p1")).expect("your home has a named room");
    targets.extend([commons_thing.id.as_str(), home_room.id.as_str()]);
    let routes: Vec<serde_json::Value> = targets
        .iter()
        .map(|id| {
            let f = by_id(&list, id);
            let n = node_of[id];
            let goal = if f.whole_place { Goal::Place(ways.nodes[n].place) } else { Goal::Node(n) };
            let r = ways.route(from, goal).unwrap_or_else(|| panic!("a walk reaches {id}"));
            let legs: Vec<serde_json::Value> = r.legs.iter().map(|(p, m)| serde_json::json!([ways.places[*p].id, r2(*m)])).collect();
            serde_json::json!({ "from": "home:p1", "to": id, "length_m": r2(r.length_m), "legs": legs })
        })
        .collect();
    let near = by_id(&list, "home:p1").at;
    let queries = ["commons".to_string(), zone_words_lower("street-16"), FindKind::Hangar.word().to_lowercase(), FindKind::Store.word().to_lowercase(), "mushroom".to_string()];
    let searches: Vec<serde_json::Value> = queries
        .iter()
        .map(|q| serde_json::json!({ "query": q, "near": "home:p1", "ids": finds::search(&list, q, Some(near), MOST_RESULTS).iter().map(|f| f.id.clone()).collect::<Vec<_>>() }))
        .collect();
    serde_json::json!({
        "_generated": "By the app (src/gui/pages/maps/search_tests.rs, `the_web_ship_plan_finds_are_current`) from the ship generated from data/ship/, data/homes/, data/machines/ship.ron and data/rooms.ron. Do not edit by hand: run HUMANITY_WRITE_SHIP_PLAN=1 node scripts/lib-tests.js the_web_ship_plan to write it and ship_plan.json again after a change to the ship.",
        "ship": ship.id,
        "walk_mps": WALK_MPS,
        "most_results": MOST_RESULTS,
        "home": "home:p1",
        "finds": finds_json,
        "places": places,
        "nodes": nodes_json,
        "edges": edges,
        "checks": { "routes": routes, "searches": searches },
    })
}

/// A street's words in lower case, as a person might type them.
fn zone_words_lower(id: &str) -> String {
    humanity_ship::room_types::zone_words(id, "").to_lowercase()
}

/// THE WEB'S FIND IS THE APP'S: data/maps/ship_find.json is what the app makes of the shipped ship
/// today (`web_ship_find`). Fails when the ship, its machines or its rooms changed and the file was
/// not written again (`HUMANITY_WRITE_SHIP_PLAN=1` writes it).
///
/// Seen red 2026-12-20 before the file was written: "data/maps/ship_find.json is not the app's finds
/// on the shipped ship (missing); write it again with HUMANITY_WRITE_SHIP_PLAN=1".
#[test]
fn the_web_ship_plan_finds_are_current() {
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/maps/ship_find.json");
    let want = serde_json::to_string(&web_ship_find()).expect("the finds serialise") + "\n";
    if std::env::var("HUMANITY_WRITE_SHIP_PLAN").as_deref() == Ok("1") {
        std::fs::write(&path, &want).expect("write data/maps/ship_find.json");
    }
    let have = std::fs::read_to_string(&path).map(|t| t.replace("\r\n", "\n"));
    let why = match &have {
        Ok(t) if *t == want => return,
        Ok(_) => "stale",
        Err(_) => "missing",
    };
    panic!("data/maps/ship_find.json is not the app's finds on the shipped ship ({why}); write it again with HUMANITY_WRITE_SHIP_PLAN=1");
}
