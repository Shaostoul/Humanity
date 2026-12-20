//! From ship/build_frames.rs's tests: the shipped ship's build frames, and where a piece placed by
//! the simulation's build rules (`placement_pose`) lands against a plot's line.

use humanity_ship::build_frames::*;
use humanity_ship::ship_structure::ShipStructure;
use crate::construction::placement::placement_pose;
use crate::construction::BlueprintRegistry;
use glam::{Quat, Vec3};
use humanity_core::ecs::components::Transform;

fn data_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn assembled(plot: &str) -> ShipStructure {
    ShipStructure::load_and_assemble_shipped(&data_dir(), Some(plot)).expect("the shipped ship assembles")
}

fn shipped_blueprints() -> BlueprintRegistry {
    BlueprintRegistry::from_ron(include_bytes!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/blueprints/basic.ron"))).unwrap()
}

/// THE SHIPPED SHIP'S FRAMES, the same from every side. The relay's ship, the game's ship
/// assembled at p1 and at p2, and a guest's ship (the home put away) all give the same frames:
/// the shared zones in the ship's order, then its plots, with the ship's corners and sizes, and
/// never the assembled ship's `home` zone, which is the player's own home standing inside its
/// plot. `frame_at` finds the plot, the street or the Commons a point stands over, and nothing in
/// a door's front walk or off the ship; `parse_frame_id` knows a plot from a zone and refuses a
/// planet site; moving a pose to a frame's metres and back gives the same bits; and the floor
/// distances from p1's door are the ones the relay's view radius (250 m) will judge by.
///
/// Since 2026-12-18 the ship is the generated one (crates/humanity-ship/src/ring_plots.rs): the
/// Commons, General Services and the South Commons, each with its street, the homes' streets and
/// Main Street, then the twelve homesteads p1 to p12, each 21 x 6 x 34 m, stood wherever the
/// generator stands them, so the numbers here are read off the ship rather than written down.
/// Until then the seed ship's file gave the Commons at (65, 0, 20), First Street, the cabin
/// block's hall, the South Commons and General Services, the twelve 55 x 89 m homesteads and the
/// sixteen cabins c1 to c16, and the distances from p1's door at (53.5, 1.7, 40.5): p2 58.5 m, p3
/// 157.5 m, p4 256.5 m (out of a 250 m view), the Commons 11.5 m.
///
/// Seen red 2026-10-05 with the `home` zone not filtered out of `of_ship`: "assembled at p1:
/// the game's frames are the relay's", left: `BuildFrames { frames: [BuildFrame { id:
/// "zone:home", kind: Zone, origin: Vec3(0.0, 0.0, 0.0), size: Vec3(55.0, 3.0, 89.0) },
/// BuildFrame { id: "zone:commons", ...`. The home fills p1's box and comes first, so
/// `frame_at` would have taken a piece in your own home for one in the ship's shared spaces.
#[test]
fn frames_of_the_shipped_ship() {
    let relay = ShipStructure::ship_for_relay(&data_dir()).expect("the relay's ship loads");
    let frames = BuildFrames::of_ship(&relay);
    let ids: Vec<&str> = frames.frames.iter().map(|f| f.id.as_str()).collect();
    // The zones in the ship's order, then the plots in theirs.
    let mut want: Vec<String> = relay.zones.iter().map(|z| format!("zone:{}", z.id)).collect();
    want.extend(relay.plots.iter().map(|p| format!("plot:{}", p.id)));
    assert_eq!(ids, want, "the relay's frames");
    let plots: Vec<&str> = relay.plots.iter().map(|p| p.id.as_str()).collect();
    // Twelve homesteads, then the parks across Main Street (2026-12-20): plots too, each a frame
    // nobody holds (nobody claims a park), so nobody builds in one yet.
    let mut want_plots: Vec<String> = (1..=12).map(|n| format!("p{n}")).collect();
    want_plots.extend([23, 31, 39, 47].map(|row| format!("park-r{row}")));
    assert_eq!(plots, want_plots, "twelve homesteads, p1 to p12, and four parks");
    assert_eq!(ids[0], "zone:commons", "the Commons first, where a guest arrives");
    for zone in ["zone:general-services-1", "zone:commons-2", "zone:spine"] {
        assert!(ids.contains(&zone), "{zone} is a frame: {ids:?}");
    }
    for (game, ship) in [("assembled at p1", assembled("p1")), ("assembled at p2", assembled("p2"))] {
        assert_eq!(BuildFrames::of_ship(&ship), frames, "{game}: the game's frames are the relay's");
    }
    let guest = assembled("p1").put_home_away().expect("the home can be put away");
    assert_eq!(BuildFrames::of_ship(&guest), frames, "a guest's frames are the relay's");
    assert!(frames.get("zone:home").is_none());

    // The ship's numbers: each frame is its zone's or its plot's box.
    for z in &relay.zones {
        let f = frames.get(&format!("zone:{}", z.id)).unwrap();
        assert_eq!((f.kind, f.origin, f.size), (FrameKind::Zone, z.origin_vec(), Vec3::new(z.body.width, z.body.height, z.body.depth)), "{}", z.id);
    }
    let commons = frames.get("zone:commons").unwrap();
    assert_eq!(commons.size, Vec3::new(34.0, 8.0, 55.0), "the Commons' body, data/ship/shared_places.ron");
    let p3 = frames.get("plot:p3").unwrap();
    let plot3 = relay.plots.iter().find(|p| p.id == "p3").unwrap();
    // 6 m tall since ship homes increment 7 (two storeys); one plot of the ring, 34 x 55 m since
    // 2026-12-19 (master plan 1.12; 21 x 34 m from 2026-12-18).
    assert_eq!((p3.kind, p3.origin, p3.size), (FrameKind::Plot, Vec3::from(plot3.origin), Vec3::new(34.0, 6.0, 55.0)));
    assert_eq!((p3.place_id(), p3.plot_id(), commons.plot_id()), ("p3", Some("p3"), None));

    // Where a point stands.
    let at = |p: Vec3| frames.frame_at(Vec3::new(p.x, 0.0, p.z)).map(|f| f.id.as_str());
    let p1 = frames.get("plot:p1").unwrap();
    let plot1 = relay.plots.iter().find(|p| p.id == "p1").unwrap();
    assert_eq!(at(p3.origin + Vec3::new(10.0, 0.0, 17.0)), Some("plot:p3"));
    assert_eq!(at(p3.origin + Vec3::new(p3.size.x, 0.0, 17.0)), Some("plot:p3"), "a wall's centre on the plot's line is the plot's");
    assert_eq!(at(commons.origin + commons.size * 0.5), Some("zone:commons"));
    let street = frames.get(&format!("zone:{}", plot1.door.zone)).expect("p1's street is a frame");
    assert_eq!(at(street.origin + street.size * 0.5), Some(street.id.as_str()), "p1's street");
    assert_eq!(at(Vec3::new(p1.origin.x - 0.5, 0.0, plot1.door.lat)), None, "p1's front walk is no frame");
    assert_eq!(at(p1.origin + Vec3::new(p1.size.x + 10.0, 0.0, 17.0)), None, "nor the empty row behind p1");
    assert_eq!(at(Vec3::new(-5000.0, 0.0, -5000.0)), None, "nor off the ship");

    // Frame ids.
    assert_eq!(parse_frame_id("plot:p3"), Some((FrameKind::Plot, "p3")));
    assert_eq!(parse_frame_id("zone:commons"), Some((FrameKind::Zone, "commons")));
    for not_a_frame in ["site:moon-1", "p3", "plot:", "zone:", "", "home"] {
        assert_eq!(parse_frame_id(not_a_frame), None, "{not_a_frame:?}");
    }
    assert_eq!((plot_frame_id("p3"), zone_frame_id("commons")), ("plot:p3".to_string(), "zone:commons".to_string()));

    // Ship metres to frame metres and back, exactly, for the poses the placer makes.
    let reg = shipped_blueprints();
    let world = hecs::World::new();
    for (id, x, z, turns) in [("wood_foundation", 10.0, 17.0, 0u8), ("wood_wall", 21.0, 20.0, 1), ("roof", 12.0, 30.0, 3)] {
        let ship = placement_pose(reg.get(id).unwrap(), p3.origin + Vec3::new(x, 0.0, z), turns, &world, &reg, None);
        let local = p3.to_local(&ship);
        assert!((local.position - Vec3::new(x, 0.0, z)).length() < 1e-3, "{id}: measured from p3's corner: {}", local.position);
        let back = p3.to_ship(&local);
        let bits = |t: &Transform| (t.position.to_array().map(f32::to_bits), t.rotation.to_array().map(f32::to_bits), t.scale.to_array().map(f32::to_bits));
        assert_eq!(bits(&back), bits(&ship), "{id}: there and back, to the bit");
    }
    let lifted = Transform { position: p3.origin + Vec3::new(10.0, 3.2, 17.0), rotation: Quat::IDENTITY, scale: Vec3::ONE };
    let back = p3.to_ship(&p3.to_local(&lifted)).position;
    assert_eq!(back.to_array().map(f32::to_bits), lifted.position.to_array().map(f32::to_bits), "a roof's height survives too");

    // How far each frame's floor is from p1's door: 0 for p1, and for every other home the gap
    // along the axis between its box and the door (the homes all span the same metres round); a
    // park across Main Street (2026-12-20) stands round the ring from them, so its gap has a part
    // round as well.
    let door = humanity_ship::door_points::door_points(&relay)
        .places
        .iter()
        .find(|p| p.id == "plot:p1")
        .and_then(|p| p.door)
        .map(Vec3::from)
        .expect("p1's door");
    let dist = |id: &str| frames.get(id).unwrap().floor_distance(door);
    assert_eq!(dist("plot:p1"), 0.0);
    let (mut in_view, mut out_of_view) = (Vec::new(), Vec::new());
    for p in &relay.plots {
        let f = frames.get(&format!("plot:{}", p.id)).unwrap();
        let along = (f.origin.x - door.x).max(door.x - (f.origin.x + f.size.x)).max(0.0);
        let round = (f.origin.z - door.z).max(door.z - (f.origin.z + f.size.z)).max(0.0);
        if humanity_ship::ring_plots::shared_cell_plot(&p.id).is_none() {
            assert_eq!(round, 0.0, "{}: a home spans the metres round of p1's door", f.id);
        }
        let gap = (along * along + round * round).sqrt();
        assert!((dist(&f.id) - gap).abs() < 1e-3, "{}: {} m from p1's door, {along} m along the axis and {round} m round", f.id, dist(&f.id));
        if dist(&f.id) <= 250.0 { in_view.push(p.id.clone()) } else { out_of_view.push(p.id.clone()) }
    }
    eprintln!("in a 250 m view of p1's door: {in_view:?}; out of it: {out_of_view:?}");
    assert!(in_view.len() > 1, "p1's neighbours are in a 250 m view: {in_view:?}");
    assert!(dist("zone:commons") > 0.0, "the Commons is off p1");
}

/// A FOOTPRINT OVER THE PLOT LINE IS OUTSIDE (the plot cases of engine/build_place.rs's
/// `a_piece_goes_aboard_only_inside_your_own_plot`, moved here with the rule). On p1 (its corner
/// at the ship's origin, 21 x 34 m, its door on its fore line x 0), with real blueprints placed
/// the way the ghost places them: a foundation in the yard and one flush in the far corner are
/// inside; a 4 x 4 m foundation centred 1 m inside the door is not, because it spans x -1..3
/// across the home's door (the critic's case against a centre-only test); a wall on the aft line
/// running round the floor is inside and running along the axis it reaches 2 m past it; every
/// wall laid ON a line (stone 0.3 m, wood 0.2, metal 0.15), on all four lines, is inside, the case
/// the slack is for; a chest turned to run along the axis on the aft line pokes 30 cm over and is
/// not; nor is the Commons or p2 for p1. On p2 the same pieces measured from p2's corner follow
/// its box. Heights: a roof on walls is inside, a piece below the deck by more than a metre or
/// over 40 m is not.
///
/// Since 2026-12-18 on the generated ship's p1 and p2 (34 x 55 m since 2026-12-19, 21 x 34 m until
/// then; the door on the fore line);
/// until then on the seed ship's (0..55 x 0..89, the door on the east line at z 40.5, p2's
/// corner at z 99).
/// Seen red 2026-10-05 with the slack doubled to 0.30 m: "a chest pokes 30 cm over the line".
#[test]
fn a_footprint_over_the_plot_line_is_outside() {
    let relay = ShipStructure::ship_for_relay(&data_dir()).unwrap();
    let frames = BuildFrames::of_ship(&relay);
    let (p1, p2) = (frames.get("plot:p1").unwrap(), frames.get("plot:p2").unwrap());
    let door_z = relay.plots.iter().find(|p| p.id == "p1").unwrap().door.lat - p1.origin.z;
    let (w, d) = (p1.size.x, p1.size.z);
    assert_eq!((w, d), (34.0, 55.0), "p1 is one plot of the ring");
    let reg = shipped_blueprints();
    let world = hecs::World::new();
    // `x`, `z`: metres from frame `f`'s corner.
    let pose = |f: &BuildFrame, id: &str, x: f32, z: f32, turns: u8| {
        placement_pose(reg.get(id).unwrap_or_else(|| panic!("{id} in basic.ron")), f.origin + Vec3::new(x, 0.0, z), turns, &world, &reg, None)
    };
    let inside = |f: &BuildFrame, id: &str, x: f32, z: f32, turns: u8| f.footprint_inside(&f.to_local(&pose(f, id, x, z, turns)));
    assert!(inside(p1, "wood_foundation", 10.0, 10.0, 0), "a foundation in the yard");
    assert!(inside(p1, "wood_foundation", w - 2.0, d - 2.0, 0), "flush in the far corner");
    assert!(!inside(p1, "wood_foundation", 1.0, door_z, 0), "centred inside, but it covers the door and a metre of the front walk");
    assert!(inside(p1, "wood_wall", w, 15.0, 1), "a wall on the aft line, running round the floor");
    assert!(!inside(p1, "wood_wall", w, 15.0, 0), "running along the axis from the line it reaches 2 m past it");
    // Every wall laid on each of the four lines: half its thickness over, never more than the slack.
    for wall in ["stone_wall", "wood_wall", "metal_wall"] {
        for (x, z, turns) in [(w, 15.0, 1u8), (w, 15.0, 3), (0.0, 15.0, 1), (0.0, 15.0, 3), (10.0, 0.0, 0), (10.0, 0.0, 2), (10.0, d, 0), (10.0, d, 2)] {
            assert!(inside(p1, wall, x, z, turns), "a {wall} laid on p1's line at ({x}, {z}), {turns} turns");
        }
    }
    // A chest (1.0 x 0.6) turned so its 0.6 m side runs along the axis, centred on the aft line: 0.3 m over.
    assert!(!inside(p1, "storage_chest", w, 15.0, 1), "a chest pokes 30 cm over the line");
    let commons = frames.get("zone:commons").unwrap();
    let commons_middle = commons.origin + commons.size * 0.5 - p1.origin;
    assert!(!inside(p1, "wood_foundation", commons_middle.x, commons_middle.z, 0), "the Commons is not p1");
    let p2_yard = p2.origin + Vec3::new(10.0, 0.0, 17.0) - p1.origin;
    assert!(!inside(p1, "wood_foundation", p2_yard.x, p2_yard.z, 0), "p2 is not p1");
    assert!(inside(p2, "wood_foundation", 10.0, 17.0, 0), "p2's yard, measured from p2's corner");
    let p1_yard = p1.origin + Vec3::new(10.0, 0.0, 10.0) - p2.origin;
    assert!(!inside(p2, "wood_foundation", p1_yard.x, p1_yard.z, 0), "and p1 is not p2");
    assert!(inside(p2, "wood_wall", 10.0, 0.0, 0), "a wall on p2's line at its corner's z");
    assert!(!inside(p2, "wood_foundation", 10.0, -1.0, 0), "a foundation a metre over it");

    // Heights: no plot box bounds them, a sanity range does.
    let roof = p1.to_local(&Transform { position: p1.origin + Vec3::new(10.0, 3.2, 20.0), ..pose(p1, "roof", 10.0, 20.0, 0) });
    assert!(p1.height_inside(&roof), "a roof on walls on a foundation, inside the 6 m plot box");
    let sunk = Transform { position: Vec3::new(10.0, -1.5, 20.0), ..roof.clone() };
    let high = Transform { position: Vec3::new(10.0, 39.9, 20.0), ..roof.clone() };
    assert!(!p1.height_inside(&sunk) && !p1.height_inside(&high), "below the deck, or reaching past 40 m");
    // A NaN reads as outside, never inside: in x for the footprint, in y for the height (each
    // looks only at its own axes; the relay's `validate_pose` refuses any NaN before either).
    let nan_x = Transform { position: Vec3::new(f32::NAN, 0.0, 20.0), ..roof.clone() };
    let nan_y = Transform { position: Vec3::new(10.0, f32::NAN, 20.0), ..roof };
    assert!(!p1.footprint_inside(&nan_x), "a NaN in x is outside the footprint");
    assert!(!p1.height_inside(&nan_y), "a NaN in y is outside the heights");
}
