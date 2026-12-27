//! town_halls.rs's tests: the halls as they ship, made from the home map packs.

use super::*;
use humanity_core::ecs::components::EYE_HEIGHT_M;

const SEA_R: f64 = 6_371_000.0;

fn data() -> std::path::PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn halls() -> Vec<(Town, HallPlace)> {
    let of = |t: Town| t.hall.clone().map(|h| (t, h));
    let halls: Vec<_> = humanity_terrain::towns::load(&data()).into_iter().filter_map(of).collect();
    assert!(!halls.is_empty(), "a town has a hall");
    halls
}

/// The room light finds the hall's own metres again from where the hall is drawn: a planet turned anyhow, the eye by its walls.
#[test]
fn the_room_light_finds_the_halls_metres_again() {
    let rot = DQuat::from_euler(glam::EulerRot::YXZ, 1.1, -0.4, 0.7);
    for (town, hall) in halls() {
        let place = Place::of(&hall, SEA_R + 3.0);
        let render_off = -(rot * place.to_body(Vec3::new(5.0, 1.7, 12.0)));
        let (at, turn) = place.render_pose(render_off, rot);
        let stands = Stands { turn, at };
        for p in [Vec3::ZERO, Vec3::new(9.0, 2.5, 3.0), Vec3::new(place.size.0, 4.0, place.size.1)] {
            let drawn = (render_off + rot * place.to_body(p)).as_vec3();
            let again = stands.place(drawn);
            assert!((again - p).length() < 5e-3, "{}: {p} is found at {again}", town.id);
        }
        // Up in the hall is up from the ground there.
        let up = stands.way((rot * place.to_body(Vec3::ZERO).normalize()).as_vec3());
        assert!(up.y > 0.9999, "{}: the sky's up is {up} in the hall", town.id);
    }
}

/// The lamps and the rooms go by where the hall is drawn, which `frame` keeps: the planet's own place in the frame is used up by
/// the time they are asked for.
#[test]
fn lamps_and_rooms_go_by_where_the_hall_is_drawn() {
    let set = humanity_terrain::map_ground::home_set().expect("the home packs ship");
    let (town, _) = halls().remove(0);
    let (place, walls, _, _, (lamps, rooms)) = make(&data(), &set, &town, SEA_R).expect("it is made");
    let (size, many) = (place.size, lamps.len());
    let standing = Standing { town: town.id.clone(), built: Some((place, walls)), lamps, rooms, at: Instant::now() };
    let mut halls = TownHalls { standing: Some(standing), ..Default::default() };
    assert!(halls.lamps().is_empty() && halls.rooms_near(Vec3::ZERO).is_none(), "a hall that is not drawn lights nothing");
    let stands = Stands { turn: Quat::from_euler(glam::EulerRot::YXZ, 0.9, 0.3, -0.5), at: Vec3::new(14.0, -3.0, 22.0) };
    halls.stands = Some(stands);
    let lit = halls.lamps();
    assert!(many > 0 && lit.len() == many, "{} of its {many} lamps", lit.len());
    for l in &lit {
        let p = stands.place(l.pos);
        assert!((-1.0..size.0 + 1.0).contains(&p.x) && (1.5..5.0).contains(&p.y) && (-1.0..size.1 + 1.0).contains(&p.z), "a lamp hangs at {p}");
    }
    let within = stands.at + stands.turn * Vec3::new(5.0, 1.7, 5.0);
    assert_eq!(halls.rooms_near(within).map(|h| h.stands), Some(stands));
    assert!(halls.rooms_near(within + Vec3::X * 200.0).is_none(), "far off the ship has its rooms again");
}

#[test]
fn a_place_takes_the_buildings_metres_there_and_back() {
    for (town, hall) in halls() {
        let place = Place::of(&hall, SEA_R + 3.0);
        for (x, z) in [(0.0, 0.0), (hall.house_m.0, 0.0), (4.0, hall.house_m.1 + hall.green_m)] {
            let p = Vec3::new(x as f32, 0.0, z as f32);
            let there = place.to_body(p);
            assert!((place.to_house(there) - p).length() < 2e-3, "{}: {p} comes back as {}", town.id, place.to_house(there));
            // The level ground is made from the same corners by another way.
            let (lat, lon) = hall.lat_lon(x, z);
            let off = (there.normalize() - humanity_terrain::osm_region::latlon_to_dir_f64(lat, lon)).length() * SEA_R;
            assert!(off < 0.02, "{}: the building's ({x}, {z}) is {off:.3} m from its lot's", town.id);
        }
    }
}

#[test]
fn every_towns_hall_is_made() {
    let set = humanity_terrain::map_ground::home_set().expect("the home packs ship");
    for (town, hall) in halls() {
        let (_, walls, meshes, more, inside) = make(&data(), &set, &town, SEA_R).unwrap_or_else(|e| panic!("{}: {e}", town.id));
        assert!(!walls.is_empty() && !meshes.material_walls.is_empty() && !meshes.trim.is_empty(), "{}", town.id);
        // A pane in every window, each with a face to either side that looks out of the pane.
        let house = design(&data(), &hall).unwrap();
        let windows = house.walls.iter().flat_map(|w| &w.openings).filter(|o| o.kind == humanity_ship::home_structure::OpeningKind::Window).count();
        let (v, i) = &meshes.windows;
        assert!(windows > 0 && (v.len(), i.len()) == (windows * 8, windows * 12), "{}: {} corners for {windows} windows", town.id, v.len());
        for t in i.chunks(3) {
            let p = [0, 1, 2].map(|k| Vec3::from(v[t[k] as usize].position));
            assert!((p[1] - p[0]).cross(p[2] - p[0]).normalize().dot(Vec3::from(v[t[0] as usize].normal)) > 0.99, "{}: a pane is inside out", town.id);
        }
        let of_lamps = hall_lamps::bodies(&house).len();
        assert!(of_lamps > 0 && !inside.0.is_empty(), "{}: it has lamps", town.id);
        assert!(!inside.1.rooms.is_empty() && !inside.1.openings.is_empty(), "{}: it has rooms with windows", town.id);
        let green = grounds(&data(), &hall).len();
        assert_eq!(more.len(), 8 + of_lamps + green, "{}: its map's seven layers, the triangle it stands in, its lamps and its green", town.id);
        // A town whose file and building do not agree has none, and says why.
        let wider = Town { hall: Some(HallPlace { house_m: (hall.house_m.0 + 1.0, hall.house_m.1), ..hall }), ..town };
        assert!(make(&data(), &set, &wider, SEA_R).err().is_some_and(|e| e.contains("house_m")));
    }
}

/// The map lies on open floor: under no wall, and inside the house.
#[test]
fn the_map_lies_clear_of_the_walls() {
    for (town, hall) in halls() {
        let walls = walls_of(&design(&data(), &hall).unwrap());
        for i in 0..72 {
            let (s, c) = (i as f32 * 5.0).to_radians().sin_cos();
            let p = (hall.map_at.0 + c * hall.map_m * 0.5, hall.map_at.1 + s * hall.map_m * 0.5);
            assert!(p.0 > 0.0 && p.1 > 0.0 && p.0 < hall.house_m.0 as f32 && p.1 < hall.house_m.1 as f32, "{}: {p:?} is out of the house", town.id);
            for w in &walls {
                let (vx, vz) = (w.b.0 - w.a.0, w.b.1 - w.a.1);
                let t = (((p.0 - w.a.0) * vx + (p.1 - w.a.1) * vz) / (vx * vx + vz * vz).max(1e-6)).clamp(0.0, 1.0);
                let off = (p.0 - w.a.0 - t * vx).hypot(p.1 - w.a.1 - t * vz);
                assert!(off > w.half_thickness, "{}: the map's edge at {p:?} lies under a wall", town.id);
            }
        }
    }
}

/// Walk from `from` to `to` in steps of a tenth of a metre, as the planet's walk does; where that ends, in the house's metres.
fn walk(place: &Place, walls: &[WallSegment], from: (f32, f32), to: (f32, f32)) -> (f32, f32) {
    let eye = |p: (f32, f32)| place.to_body(Vec3::new(p.0, EYE_HEIGHT_M as f32, p.1));
    let steps = ((to.0 - from.0).hypot(to.1 - from.1) / 0.1).ceil() as i32;
    let step = (eye(to) - eye(from)) / f64::from(steps);
    let mut at = eye(from);
    for _ in 0..steps {
        at = place.hold(walls, at, at + step);
    }
    let p = place.to_house(at);
    (p.x, p.z)
}

#[test]
fn you_walk_in_by_the_doors_and_not_through_the_glass() {
    let (_, hall) = halls().into_iter().find(|h| h.1.design == "shore_hall").expect("a town has the shore hall");
    let (place, walls) = (Place::of(&hall, SEA_R + 3.0), walls_of(&design(&data(), &hall).unwrap()));
    let green = 20.0;
    let (x, z) = walk(&place, &walls, (15.0, green), (15.0, 6.0));
    assert!((x - 15.0).abs() < 0.05 && (z - 6.0).abs() < 0.05, "in by the front door: ({x:.2}, {z:.2})");
    let (x, z) = walk(&place, &walls, (15.0, 6.0), (15.0, -4.0));
    assert!((x - 15.0).abs() < 0.05 && (z + 4.0).abs() < 0.05, "and out at the back: ({x:.2}, {z:.2})");
    let (_, z) = walk(&place, &walls, (11.0, green), (11.0, 6.0));
    assert!(z > 11.6, "the glass beside the door holds you at {z:.2}");
    let (x, z) = walk(&place, &walls, (12.0, 5.8), (26.0, 5.8));
    assert!((x - 26.0).abs() < 0.05, "into the council room: ({x:.2}, {z:.2})");
    let (x, _) = walk(&place, &walls, (12.0, 8.0), (4.0, 8.0));
    assert!((x - 4.0).abs() < 0.05, "to the town desk: {x:.2}");
}

#[test]
fn you_stand_on_the_floor_and_beside_it_on_the_ground() {
    let (_, hall) = halls().remove(0);
    let floor_r = SEA_R + 3.0;
    let place = Place::of(&hall, floor_r);
    let at = |x: f32, z: f32, feet: f64| place.floor_radius(place.to_body(Vec3::new(x, 0.0, z)).normalize(), feet);
    let (w, d) = (hall.house_m.0 as f32, hall.house_m.1 as f32);
    for (x, z) in [(w * 0.5, d * 0.5), (0.1, 0.1), (w - 0.1, d - 0.1)] {
        let r = at(x, z, floor_r - FLOOR_UP_M).expect("a floor");
        assert!((r - floor_r).abs() < 1e-3, "({x}, {z}): {r}");
    }
    assert_eq!(at(w * 0.5, d + 1.0, floor_r), None, "the green is the ground's own");
    assert_eq!(at(-1.0, 1.0, floor_r), None);
    assert_eq!(at(w * 0.5, d * 0.5, floor_r - 2.0), None, "no floor over someone far under it");
}

#[test]
fn the_nearest_town_is_the_one_whose_hall_stands() {
    let (town, hall) = halls().remove(0);
    let far = Town { id: "far".into(), hall: Some(HallPlace { lat: hall.lat + 0.02, ..hall.clone() }), ..town.clone() };
    let none = Town { id: "none".into(), hall: None, ..town.clone() };
    let towns = [none, far, town.clone()];
    let id = |lat: f64| nearest(&towns, humanity_terrain::osm_region::latlon_to_dir_f64(lat, hall.lon), STANDS_M).map(|t| t.id.as_str());
    assert_eq!(id(hall.lat), Some(town.id.as_str()));
    assert_eq!(id(hall.lat + 0.015), Some("far"));
    assert_eq!(id(hall.lat - 1.0), None);
}

/// The green of the shore hall has its paths and beds, each in a look that is a row of the ship's file.
#[test]
fn the_green_is_planted() {
    let (_, hall) = halls().into_iter().find(|h| h.1.design == "shore_hall").expect("a town has the shore hall");
    let looks = ShipLooks::load(&data()).expect("looks.ron");
    let g = Grounds::load(&data(), &hall.design).expect("it has a file").expect("which reads");
    for paint in g.kinds.iter().map(|k| &k.paint).chain([&g.path, &g.soil]) {
        assert_eq!(looks.of(&paint.look).material, paint.look);
    }
    // One mesh a paint: they are drawn each by itself.
    assert_eq!(grounds(&data(), &hall).len(), g.kinds.len() + 2);
}
