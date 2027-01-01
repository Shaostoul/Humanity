//! The ship view's tests (Maps increment 3). Each was seen red first; what broke it and what it
//! said is in its comment.

use super::*;
use crate::gui::pages::maps::camera::tests::feed_at;
use humanity_ship::ship_structure::ShipStructure;

/// THE MAP'S PLACES ARE WHERE THE PICTURE HAS THEM (2026-12-24, found by a review: names and the way stood in the air below homes some
/// streets away): seen aslant, a place round the ring is up the ring, as `HomeFrame` lays out what is drawn; on the plan, which
/// is flat, and on the plate you are on, it is where its numbers say.
#[test]
fn a_place_round_the_ring_is_where_the_picture_has_it() {
    let data = std::path::Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data"));
    let (.., floor) = humanity_ship::ring_plots::world_plan(data).expect("the world ship");
    let mut me = feed_at(0.0, DVec3::ZERO);
    let (near, far) = (DVec3::new(20.0, 0.0, 30.0), DVec3::new(20.0, 0.0, 1000.0));
    assert_eq!(me.place_to_world(far), me.ship_to_world(far));
    me.floor = Some((floor, 1));
    assert_eq!(me.place_to_world(near), me.ship_to_world(near));
    let drawn = me.ship_rot.inverse() * (me.place_to_world(far) - me.ship_pos_m);
    let frame = humanity_ship::home_frame::HomeFrame { on: me.floor, ..humanity_ship::home_frame::HomeFrame::at(glam::Vec3::ZERO) };
    assert!((drawn - frame.to_render(far.as_vec3()).as_dvec3()).length() < 0.05 && drawn.y > 150.0, "{drawn}");
    // And the other way, which a pan needs.
    for at in [near, far, DVec3::new(-40.0, 2.0, -2_500.0)] {
        assert!((me.world_to_place(me.place_to_world(at)) - at).length() < 1e-4, "{at} comes back as {}", me.world_to_place(me.place_to_world(at)));
    }
}

fn shipped() -> (ShipStructure, Vec<RoomBounds>) {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let ship = ShipStructure::load_and_assemble_shipped(&data, Some("r0-32-0")).expect("the shipped ship assembles at r0-32-0");
    let rooms = humanity_ship::room_types::RoomTypeRegistry::load(&data).room_bounds(&ship.generate_meshes().room_info);
    (ship, rooms)
}

/// The two-storey homestead's world (test_homes.rs) and its rooms: the shipped ship until
/// 2026-12-18, for the rules that need an upstairs.
fn two_storey() -> (ShipStructure, Vec<RoomBounds>) {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let ship = humanity_ship::test_homes::two_storey_ship();
    let rooms = humanity_ship::room_types::RoomTypeRegistry::load(&data).room_bounds(&ship.generate_meshes().room_info);
    (ship, rooms)
}

/// The page as opening it leaves it: the feed of the shipped home, following you.
fn opened() -> MapsState {
    let me = feed_at(3600.0, DVec3::ZERO);
    let mut maps = MapsState::default();
    maps.sim_time_seconds = me.sky_seconds;
    maps.camera.open_on_me(Some(&me));
    maps.me = Some(me);
    maps
}

/// THE UPSTAIRS BEDROOM IS NAMED ON STOREY 2 AND THE ROOM UNDER IT IS NOT (the design's
/// `maps-ship-upstairs` proof, held without an engine): on the shipped homestead, the rooms on the
/// upper level include the Bedroom and never the Dining Room under it, and the ground level the
/// other way round. The names are the HUD's (`RoomBounds::display_name`), and every room has a
/// fill colour from its room type in data/rooms.ron when it has a type.
///
/// Seen red 2026-10-22 with a room's level found from the TOP of its box: "the ground: []" (every
/// room's top is at or over the upper floor's 3 m, so the ground level had no room at all).
///
/// Since 2026-12-18 on the frozen two-storey homestead's world (`two_storey`): the shipped
/// homestead is one storey since then.
#[test]
fn the_bedroom_is_upstairs_and_the_dining_room_under_it_is_not() {
    let (ship, rooms) = two_storey();
    let levels = levels::ship_levels(&ship);
    let names = |i: usize| rooms_on_level(&rooms, &levels, i).iter().map(|r| r.display_name.clone()).collect::<Vec<_>>();
    let (ground, upstairs) = (names(0), names(1));
    assert!(upstairs.iter().any(|n| n == "Bedroom"), "Storey 2 has no Bedroom: {upstairs:?}");
    assert!(!upstairs.iter().any(|n| n == "Dining Room"), "Storey 2 holds the Dining Room, which is under it");
    assert!(ground.iter().any(|n| n == "Dining Room") && !ground.iter().any(|n| n == "Bedroom"), "the ground: {ground:?}");
    let bedroom = rooms.iter().find(|r| r.display_name == "Bedroom").unwrap();
    assert!(bedroom.fill.is_some(), "the bedroom has no fill colour from data/rooms.ron");
}

/// A corridor tube is filled but not named, and a zone's own floor is named as its zone: on the
/// shipped ship's ground level the corridor tubes (`corridor_0`) are not named, the Commons' floor
/// (`commons:room_1`) is "The Commons" (since 2026-11-21 a zone's floor reads as the zone, by key;
/// until then it showed its id and was left unnamed), and the Dining Room is named. Only the zone's
/// floor counts as `zone_floor`, which the map names once however many pockets it has. Since
/// 2026-12-18 on the generated ship: the street floor is r0-32-0's own street's (First Street's,
/// "street-1:home", until then) and the named room of the home any of the shipped homestead's (the
/// two-storey homestead's Dining Room until then).
///
/// Seen red 2026-10-23 with every room named: "corridor_0 is named on the map" (the first rig run
/// showed "corridor_0" and "commons:room_1" over the Commons and its corridors). Seen red again
/// 2026-11-21 once corridors had names of their own and the map still named every room whose name
/// is not its id: "corridor_0 is named on the map".
#[test]
fn a_corridor_is_not_named_and_a_zones_floor_is_named_as_its_zone() {
    let (ship, rooms) = shipped();
    let by_id = |id: &str| rooms.iter().find(|r| r.id == id).unwrap_or_else(|| panic!("no room {id}"));
    assert!(!room_is_named(by_id("corridor_0")), "corridor_0 is named on the map");
    let floor = by_id("commons:room_1");
    assert!(room_is_named(floor) && floor.display_name == "The Commons", "the Commons' floor: {:?}", floor.display_name);
    let street = ship.plots.iter().find(|p| p.id == "r0-32-0").expect("the ship has r0-32-0").door.zone.clone();
    let street_floor = rooms
        .iter()
        .find(|r| r.id.starts_with(&format!("{street}:")))
        .unwrap_or_else(|| panic!("no room of {street}: {:?}", rooms.iter().map(|r| r.id.as_str()).collect::<Vec<_>>()));
    assert!(zone_floor(floor) && zone_floor(street_floor), "{} is its zone's floor", street_floor.id);
    let dining = rooms
        .iter()
        .find(|r| r.id.starts_with("room-") && room_is_named(r))
        .unwrap_or_else(|| panic!("a named room of the home: {:?}", rooms.iter().map(|r| r.id.as_str()).collect::<Vec<_>>()));
    assert!(room_is_named(dining) && !zone_floor(dining));
    assert!(!zone_floor(by_id("corridor_0")));
}

/// The picker shows near your ship and a level picked is shown there; zoomed far out, neither
/// (the whole ship is the view again); on the plan with nothing picked, your own level.
///
/// Seen red 2026-10-22 with `shown_level` not asking whether the picker shows: "8 ship lengths
/// out, Storey 2 is still shown cut open".
#[test]
fn a_level_is_shown_near_your_ship_and_not_from_far_out() {
    let mut maps = opened();
    assert!(picker_shown(&maps), "the opening view (1.5 ship lengths) shows the picker");
    assert_eq!(shown_level(&maps), None, "the page opens on the whole ship");
    pick_level(&mut maps, Some(1));
    assert_eq!(shown_level(&maps), Some(1));
    assert!(maps.camera.fly.as_ref().is_some_and(|f| f.to == MapAnchor::You), "picking from the opening view flies to you");
    maps.camera.tick(10.0);
    assert!(maps.camera.follows_me() && maps.camera.anchor == MapAnchor::You);
    let length = maps.me.as_ref().unwrap().ship_length_m();
    maps.camera.set_distance(length * 8.0);
    assert!(!picker_shown(&maps));
    assert_eq!(shown_level(&maps), None, "8 ship lengths out, Storey 2 is still shown cut open");
    maps.camera.set_distance(INSIDE_VIEW_M);
    pick_level(&mut maps, None);
    maps.me.as_mut().unwrap().level = Some(0);
    set_plan(&mut maps, true);
    assert_eq!(shown_level(&maps), Some(0), "the plan with nothing picked shows your level");
    assert!(plan_shown(&maps));
}

/// The plan asks for the tiles that cover its view, at the zoom its pixels need (a tile pixel no
/// bigger than a screen pixel), only over the ship, the one under the centre first, and never more
/// than `MAX_TILES_WANTED`.
///
/// Seen red 2026-10-22 with the floor hits taken in the world's axes, not the ship's: "the plan
/// 90 m over you wants no tile (its view missed the floor)".
#[test]
fn the_plan_wants_the_tiles_under_its_view() {
    let mut maps = opened();
    maps.me.as_mut().unwrap().level = Some(0);
    pick_level(&mut maps, Some(0));
    set_plan(&mut maps, true);
    maps.camera.tick(10.0);
    maps.camera.set_distance(INSIDE_VIEW_M);
    let me = maps.me.clone().unwrap();
    let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1000.0, 800.0));
    let proj = MapProjector::new(maps.camera.pose(&maps.scene()), rect);
    let level = ShipLevel { ordinal: 0, floor: 0.0, top: 3.0 };
    let keys = tiles_wanted(&proj, &me, &level);
    assert!(!keys.is_empty(), "the plan 90 m over you wants no tile (its view missed the floor)");
    assert!(keys.len() <= MAX_TILES_WANTED);
    let z = keys[0].z;
    assert!(keys.iter().all(|k| k.z == z && k.level == 0), "one zoom, one level");
    let hits = floor_hits(&proj, &me, 0.0).unwrap();
    let m_per_px = (hits[1] - hits[0]).length() / 1000.0;
    assert!(TileKey::size_m(z) as f64 / 512.0 <= m_per_px * 1.0001 || z == crate::gui::pages::maps::tile_grid::MAX_ZOOM, "zoom {z} is coarser than the view's {m_per_px:.3} m pixels");
    let under = DVec3::new(me.you_ship_m.x, 0.0, me.you_ship_m.z);
    let first = keys[0].rect();
    assert!(under.x as f32 >= first[0] - 1.0 && under.x as f32 <= first[2] + 1.0 && under.z as f32 >= first[1] - 1.0 && under.z as f32 <= first[3] + 1.0, "the first tile is not the one under you: {first:?}");
}
