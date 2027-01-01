//! THE WEBSITE'S COPY OF THE SHIP'S PLAN (data/maps/ship_plan.json), written and kept current here.
//! It stood with the desktop Maps page's tests until 2026-12-22; everything it is made of is this
//! crate's, so a changed home writes it again without the engine's 20 GB test build. What Find finds
//! aboard (data/maps/ship_find.json) needs the Maps page's rules and stays with them.

use crate::levels;
use crate::room_types::{RoomBounds, RoomTypeRegistry};
use crate::ship_structure::ShipStructure;

fn shipped() -> (ShipStructure, Vec<RoomBounds>, bool) {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let (ship, partly) = crate::ring_plots::web_ship(&data).expect("the website's part of the ship");
    let rooms = RoomTypeRegistry::load(&data).room_bounds(&ship.generate_meshes().room_info);
    (ship, rooms, partly)
}

/// The web Maps page's copy of the ship's plan (Maps increment 3, the web mirror): the levels,
/// every body standing in the ship with its storeys and walls (a neighbour's home by its design,
/// drawn on its plot), and the rooms on each level with the HUD's names and their room types'
/// colours, all from the app's own rules (ship/levels.rs, `detect_rooms`, `RoomTypeRegistry`). The
/// web cannot read RON (the deploy copies only JSON), so the app writes it. A body carries no name:
/// the plan names rooms, and a place's words are Find's (`finds::place_words`, ship_find.json).
fn web_ship_plan() -> serde_json::Value {
    let (ship, rooms, partly) = shipped();
    let r2 = |v: f32| ((v as f64) * 100.0).round() / 100.0;
    let levels = levels::ship_levels(&ship);
    let body_json = |o: glam::Vec3, b: &crate::home_structure::HomeStructure| {
        let storeys: Vec<[f64; 2]> = b.storeys().iter().map(|s| [r2(s.floor), r2(s.top)]).collect();
        let walls: Vec<[f64; 6]> = b
            .walls
            .iter()
            .map(|w| {
                let (base, top) = w.y_range();
                [r2(w.a.0), r2(w.a.1), r2(w.b.0), r2(w.b.1), r2(base), r2(top)]
            })
            .collect();
        serde_json::json!({ "origin": [r2(o.x), r2(o.y), r2(o.z)], "size": [r2(b.width), r2(b.height), r2(b.depth)], "storeys": storeys, "walls": walls })
    };
    let mut bodies = Vec::new();
    for (_, z) in ship.zones.iter().enumerate().filter(|(zi, _)| !ship.is_away_home(*zi)) {
        let mut j = body_json(z.origin_vec(), &z.body);
        j["id"] = serde_json::json!(z.id);
        bodies.push(j);
    }
    let mut designs = serde_json::Map::new();
    let view = crate::neighbours::neighbour_view(&ship);
    for n in &view.neighbours {
        let o = glam::Vec3::new(n.plot.origin.0, n.plot.origin.1, n.plot.origin.2);
        designs.entry(n.design.kind.clone()).or_insert_with(|| {
            let mut d = body_json(glam::Vec3::ZERO, &n.design.body);
            d.as_object_mut().unwrap().remove("origin");
            d
        });
        bodies.push(serde_json::json!({ "id": format!("plot:{}", n.plot.id), "origin": [r2(o.x), r2(o.y), r2(o.z)], "design": n.design.kind }));
    }
    let room_list: Vec<serde_json::Value> = rooms
        .iter()
        .filter_map(|r| {
            let level = levels[levels::level_at(&levels, r.min.y)?].ordinal;
            Some(serde_json::json!({
                "id": r.id, "name": r.display_name, "level": level,
                "min": [r2(r.min.x), r2(r.min.z)], "max": [r2(r.max.x), r2(r.max.z)],
                "fill": r.fill.map(|c| [r2(c[0]), r2(c[1]), r2(c[2])]),
            }))
        })
        .collect();
    // The lowest floor of the block on either side of Main Street, which is where these homes are, with the lanes at both ends of it: what
    // lies on it, and its fire walls.
    let low = ship.lowest.as_ref().expect("a lowest floor");
    let plates = -low.floor.per()..low.floor.per() + 1;
    let d2 = |v: f64| (v * 100.0).round() / 100.0;
    let along = [low.halls[0][0], low.halls[low.halls.len() - 1][1]];
    let grounds: Vec<serde_json::Value> = plates
        .clone()
        .flat_map(|n| low.grounds(n, along).into_iter().map(move |(what, x)| (n, what, x)))
        .map(|(n, what, x)| {
            let z = low.floor.plate(n).z;
            serde_json::json!([what.id(), d2(x[0]), d2(z[0]), d2(x[1]), d2(z[1])])
        })
        .collect();
    let cargo = crate::ways::cargo::entrance(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"), low);
    let says = |k: Option<usize>| k.map_or_else(|| humanity_core::i18n::t("carts.hall").to_string(), |k| humanity_core::i18n::tf("maps.hall", &[("n", &k)]));
    let names: Vec<serde_json::Value> = plates
        .clone()
        .flat_map(|n| low.names(n, along, cargo).into_iter().map(move |(k, x)| (n, k, x)))
        .map(|(n, k, x)| serde_json::json!([says(k), d2(x), d2(low.floor.plate(n).middle())]))
        .collect();
    let mut fire_walls: Vec<[f64; 3]> = Vec::new();
    for (strip, side) in (0..low.strips.len()).flat_map(|s| [(s, crate::ways::lowest::Side::Fore), (s, crate::ways::lowest::Side::Aft)]) {
        let pieces = plates.clone().flat_map(|n| low.wall_pieces(strip, side, n));
        fire_walls.extend(pieces.map(|z| [d2(low.wall_x(strip, side)), d2(z[0]), d2(z[1])]));
    }
    let lowest = serde_json::json!({ "level": levels[levels::level_at(&levels, low.y as f32 + 0.1).expect("its level")].ordinal, "grounds": grounds, "walls": fire_walls, "names": names });
    serde_json::json!({
        "_generated": "By the app (crates/humanity-ship/src/web_plan_tests.rs, `the_web_ship_plan_is_current`) from the ship generated from data/ship/, data/homes/ and data/rooms.ron. Do not edit by hand: run HUMANITY_WRITE_SHIP_PLAN=1 node scripts/lib-tests.js the_web_ship_plan to write it and ship_find.json again after a change to the ship (it alone, in about two minutes: --crate humanity-ship).",
        "ship": ship.id,
        "name": crate::station::home(&crate::station::load_all(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"))).name,
        "home_plot": ship.home_plot().map(|p| p.id.clone()),
        // More homes are open than the plan shows (`ring_plots::web_ship`): the page says so.
        "partly": partly,
        "levels": levels.iter().map(|l| serde_json::json!({ "ordinal": l.ordinal, "name": l.name(), "short": l.short_name(), "floor": r2(l.floor), "top": r2(l.top) })).collect::<Vec<_>>(),
        "bodies": bodies,
        "designs": designs,
        "rooms": room_list,
        "lowest": lowest,
    })
}

/// THE WEB'S PLAN IS THE APP'S: data/maps/ship_plan.json is what the app makes of the shipped ship
/// today (`web_ship_plan`). Fails when the ship, the homes or the rooms changed and the file was
/// not written again (`HUMANITY_WRITE_SHIP_PLAN=1` writes it).
///
/// Seen red 2026-10-22 before the file existed: "data/maps/ship_plan.json is not the app's plan
/// of the shipped ship (missing); write it again with HUMANITY_WRITE_SHIP_PLAN=1".
#[test]
fn the_web_ship_plan_is_current() {
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/maps/ship_plan.json");
    let want = serde_json::to_string(&web_ship_plan()).expect("the plan serialises") + "\n";
    if std::env::var("HUMANITY_WRITE_SHIP_PLAN").as_deref() == Ok("1") {
        std::fs::write(&path, &want).expect("write data/maps/ship_plan.json");
    }
    let have = std::fs::read_to_string(&path).map(|t| t.replace("\r\n", "\n"));
    let why = match &have {
        Ok(t) if *t == want => return,
        Ok(_) => "stale",
        Err(_) => "missing",
    };
    panic!("data/maps/ship_plan.json is not the app's plan of the shipped ship ({why}); write it again with HUMANITY_WRITE_SHIP_PLAN=1");
}
