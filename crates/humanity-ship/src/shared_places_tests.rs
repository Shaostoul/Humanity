//! THE SHARED PLACES AS THEY ARE WRITTEN (2026-12-23): what holds of every place of
//! data/ship/shared_places.ron, whoever wrote it. What each holds of its own is with its subject: its
//! furniture in furniture_fit_tests.rs, its lamps' light in lamps_tests.rs, its garden in gardens.rs.

use crate::home_structure::{HomeStructure, ShellPart};
use crate::ring_plots::SharedPlaces;

fn places() -> SharedPlaces {
    SharedPlaces::load(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("data/ship/shared_places.ron")
}

/// EVERY LAMP OF A PLACE HANGS IN IT (2026-12-23): inside the place's own floor and under its height, and
/// so does every further point of a strip.
///
/// The two Commons came over from the seed ship with the lamps of rooms long gone, which hung over the
/// street and in the next place, lighting neither. Seen red that day on the data before their rebuilding:
/// "6 lamp point(s) outside their place".
#[test]
fn every_lamp_of_a_place_hangs_in_it() {
    let mut out = Vec::new();
    let mut lamps = 0;
    for p in &places().places {
        let b = &p.zone.body;
        for l in &b.lights {
            lamps += 1;
            for at in std::iter::once(&l.pos).chain(&l.path) {
                if at.0 < 0.0 || at.0 > b.width || at.2 < 0.0 || at.2 > b.depth || at.1 < 0.0 || at.1 > b.height {
                    out.push(format!("{}: a {} at {at:?}", p.zone.id, l.type_id));
                }
            }
        }
    }
    assert!(lamps > 80, "the places' lamps are read: {lamps}");
    assert!(out.is_empty(), "{} lamp point(s) outside their place:\n{}", out.len(), out.join("\n"));
}

/// A PLACE FILLS THE CELLS IT TAKES (2026-12-23): a place takes its pair's two rows, 68 m along the ship,
/// and whole cells of 55 m round it (`ring_plots::layout`), and nothing else can stand on what it leaves,
/// so a smaller body leaves bare deck beside it. Seen red the same day: "2 place(s) leave bare deck in their
/// cells of 68 by 55 m: commons is 34 by 55 m, commons-2 is 24 by 40 m".
#[test]
fn a_place_fills_the_cells_it_takes() {
    let short: Vec<String> = places()
        .places
        .iter()
        .filter(|p| p.zone.body.width != 68.0 || p.zone.body.depth % 55.0 != 0.0)
        .map(|p| format!("{} is {} by {} m", p.zone.id, p.zone.body.width, p.zone.body.depth))
        .collect();
    assert!(short.is_empty(), "{} place(s) leave bare deck in their cells of 68 by 55 m: {}", short.len(), short.join(", "));
}

/// A HALL'S OUTSIDE WALLS WEAR ITS FINISH (2026-12-25): each wall of a place that parts a roofed room from the open air,
/// but a glass one, is marked `part: Walls`, so its outside takes the place's `walls` and its doors and windows get their
/// frames; no wall between two rooms is, which would paint a room.
///
/// Seen red 2026-12-25 with one wall of the town hall left unmarked: "town-centre: (0.0, 0.1) to (34.0, 0.1), 68 of 68 half
/// metres look outside, part Fixed".
#[test]
fn a_halls_outside_walls_wear_its_finish() {
    let (mut marked, mut wrong) = (0, Vec::new());
    for p in &places().places {
        let b = &p.zone.body;
        let roofed = |x: f32, z: f32| b.floors.iter().any(|s| s.roof_eaves.is_some() && s.contains(x, z));
        for w in &b.walls {
            let way = glam::Vec2::new(w.b.0 - w.a.0, w.b.1 - w.a.1);
            // A lamp post is a wall 10 cm long.
            if way.length() < 1.0 || HomeStructure::material_color(w.exposed_material())[3] < 0.999 {
                continue;
            }
            let (along, off) = (way.normalize(), w.resolved_thickness() * 0.5 + 0.3);
            let steps = (way.length() / 0.5) as usize;
            let outside = (0..steps)
                .map(|i| glam::Vec2::new(w.a.0, w.a.1) + along * (0.25 + 0.5 * i as f32))
                .filter(|m| roofed(m.x - along.y * off, m.y + along.x * off) != roofed(m.x + along.y * off, m.y - along.x * off))
                .count();
            let is = w.part == ShellPart::Walls;
            marked += usize::from(is);
            if is != (outside * 2 >= steps) {
                wrong.push(format!("{}: {:?} to {:?}, {} of {steps} half metres look outside, part {:?}", p.zone.id, w.a, w.b, outside, w.part));
            }
        }
        assert!(b.finishes.contains_key("walls") || !b.walls.iter().any(|w| w.part == ShellPart::Walls), "{} names no finish for its walls", p.zone.id);
    }
    assert!(marked > 20, "the halls have outside walls: {marked}");
    assert!(wrong.is_empty(), "{} wall(s) marked wrongly:\n{}", wrong.len(), wrong.join("\n"));
}

/// A ROOM'S NAME COVERS MOST OF THE ROOM (2026-12-23). The game finds a place's rooms by its walls, and a
/// room takes the name and the actions of the smallest area over its middle
/// (`HomeStructure::detect_rooms`), so in a place that is mostly open ground a stall in the middle would
/// name all of it. An area's further parts ("commons-market-part-2") count with it.
#[test]
fn a_rooms_name_covers_most_of_it() {
    let mut named = 0;
    let mut out = Vec::new();
    for p in &places().places {
        let b = &p.zone.body;
        let of = |id: &str| id.split("-part-").next().unwrap_or(id).to_string();
        for r in b.detect_rooms() {
            let area: f32 = b.zones.iter().filter(|z| of(&z.id) == of(&r.id)).map(|z| z.size.0 * z.size.2).sum();
            if area == 0.0 {
                continue; // no area names it: it goes by the place's own name
            }
            named += 1;
            let room = r.dimensions.x * r.dimensions.z;
            if area < room * 0.5 {
                out.push(format!("{}: {} is {area:.0} m2 and names a room of {room:.0} m2", p.zone.id, r.id));
            }
        }
    }
    assert!(named > 25, "the places' named rooms are found: {named}");
    assert!(out.is_empty(), "{} room(s) named by a small part of them:\n{}", out.len(), out.join("\n"));
}

/// THE SHIP'S CAMERAS FILM PUBLIC PLACES AND NO GARDEN CLOSE BY (2026-12-23, docs/design/in-world-screens.md "The
/// ship's cameras"): every camera of data/machines/ship.ron stands in a shared place and has a name in
/// data/i18n/en.json (`ship_cameras.<id>`), every screen of that file showing a camera names one that stands,
/// and a person in any home's garden is at most `MOST_PX` of a camera's 360 lines tall: seen as somebody across a
/// wide street, too small to know. The gardens are the ship's homes' and those that will stand beside a shared
/// place as the ring fills. A camera under a roof sees its own room. Every camera, and every screen showing one,
/// is on a cable to a box near by, never on a radio, and no longer than the cable can be (2026-12-24, the
/// operator: "All systems must be wired+shielded").
///
/// Seen red 2026-12-24 with the square's mast turned round (rotation 180): "camera_square shows a person in the garden
/// at Vec3(129.0, 0.85, 56.0) 32.3 px tall".
#[test]
fn the_ships_cameras_film_public_places_and_no_garden_close_by() {
    use crate::machines::MachineHome;
    const PERSON_M: f32 = 1.7;
    const MOST_PX: f32 = 12.0;
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let ship = crate::ring_plots::world_ship(&data).expect("the world ship");
    let rows = MachineHome::load_file(&data.join("machines/ship.ron")).expect("ship.ron");
    let words: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(data.join("i18n/en.json")).unwrap()).unwrap();
    let placed = rows.placements(&Default::default(), Some(&ship.zone_rects()));
    let filming: Vec<_> = placed.iter().filter_map(|p| Some((p, p.camera_pose()?))).collect();
    assert!(filming.len() >= 3, "the ship's cameras are read: {}", filming.len());
    for id in placed.iter().filter_map(|p| p.screen.as_ref()?.source.strip_prefix("camera:")) {
        assert!(filming.iter().any(|(p, _)| p.id == id), "a screen shows {id}, which is no camera of the ship");
    }
    let runs = humanity_core::run_materials::RunMaterials::parse(&std::fs::read_to_string(data.join("piping/pipe_materials.ron")).unwrap()).expect("the cables");
    let shows = |p: &crate::machines::PlacedMachine| p.screen.as_ref().is_some_and(|s| s.source.starts_with("camera:"));
    for p in placed.iter().filter(|p| p.camera_pose().is_some() || shows(p)) {
        let to_box = rows.connections.iter().filter(|c| c.kind == "data" && c.under_floor).find_map(|c| {
            let other = if c.from == p.id { &c.to } else if c.to == p.id { &c.from } else { return None };
            Some((placed.iter().find(|b| b.id == *other && b.id.starts_with("cable_box"))?, c))
        });
        let (cable_box, c) = to_box.unwrap_or_else(|| panic!("{} has no cable to a box", p.id));
        let (_, cable) = runs.size(c.spec.as_deref().unwrap_or("")).unwrap_or_else(|| panic!("{} is on no cable: {:?}", p.id, c.spec));
        let long = (p.pos.0 - cable_box.pos.0).abs() + (p.pos.1 - cable_box.pos.1).abs() + (p.pos.2 - cable_box.pos.2).abs() + 2.0;
        assert!(cable.rf_emission == 0.0 && cable.range_m.is_some_and(|most| long < most), "{}: {long:.0} m of {}", p.id, cable.id);
    }
    // The gardens, corner to corner in ship metres (x along, z round), a plot 34 by 55 m.
    let shared: Vec<String> = places().places.into_iter().map(|p| p.zone.id).collect();
    let places: Vec<(f32, f32, f32, f32)> = ship.zones.iter().filter(|z| shared.contains(&z.id)).map(|z| (z.origin.0, z.origin.2, z.origin.0 + z.body.width, z.origin.2 + z.body.depth)).collect();
    let homes = ship.plots.iter().filter(|p| crate::home_cells::PlotKey::of(&p.id).is_some()).map(|p| (p.origin.0, p.origin.2, p.origin.0 + 34.0, p.origin.2 + 55.0));
    let beside = places.iter().flat_map(|&(x0, _, x1, z1)| [0.0, 55.0].map(|m| (x0, z1 + m, x1, z1 + m + 55.0)));
    let gardens: Vec<_> = homes.chain(beside).filter(|g| !places.iter().any(|p| g.0 < p.2 - 0.1 && g.2 > p.0 + 0.1 && g.1 < p.3 - 0.1 && g.3 > p.1 + 0.1)).collect();
    assert!(gardens.len() > 50, "the gardens are there: {}", gardens.len());
    let mut out = Vec::new();
    for (p, cam) in &filming {
        let name = words.pointer(&format!("/ship_cameras/{}", p.id)).and_then(|n| n.as_str());
        assert!(name.is_some_and(|n| !n.is_empty()), "{} has no name (ship_cameras.{} in en.json)", p.id, p.id);
        let eye = glam::Vec3::from(cam.position);
        let zone = ship.zones.iter().find(|z| {
            let at = eye - z.origin_vec();
            (0.0..=z.body.width).contains(&at.x) && (0.0..=z.body.depth).contains(&at.z)
        });
        let zone = zone.filter(|z| shared.contains(&z.id)).unwrap_or_else(|| panic!("{} stands in no shared place", p.id));
        let at = eye - zone.origin_vec();
        if zone.body.floors.iter().any(|f| f.top > at.y && (f.a.0..=f.b.0).contains(&at.x) && (f.a.1..=f.b.1).contains(&at.z)) {
            continue; // under a roof
        }
        let ((sy, cy), (sp, cp)) = (crate::det_math::sin_cos(cam.yaw_deg.to_radians()), crate::det_math::sin_cos(cam.pitch_deg.to_radians()));
        let ahead = glam::Vec3::new(-sy * cp, sp, -cy * cp);
        let right = glam::Vec3::new(cy, 0.0, -sy);
        let up = right.cross(ahead);
        let (s, c) = crate::det_math::sin_cos((cam.fov_deg * 0.5).to_radians());
        let (tan_v, tan_h) = (s / c, s / c * cam.px.0 as f32 / cam.px.1 as f32);
        let mut tallest = (0.0_f32, glam::Vec3::ZERO);
        for g in &gardens {
            let steps = |a: f32, b: f32| (0..((b - a) / 2.0) as usize).map(move |i| a + 1.0 + i as f32 * 2.0);
            for x in steps(g.0, g.2) {
                for z in steps(g.1, g.3) {
                    let person = glam::Vec3::new(x, zone.origin.1 + PERSON_M * 0.5, z);
                    let d = person - eye;
                    let deep = d.dot(ahead);
                    if deep <= 0.0 || d.dot(up).abs() > deep * tan_v || d.dot(right).abs() > deep * tan_h {
                        continue;
                    }
                    let px = cam.px.1 as f32 * PERSON_M / (2.0 * tan_v * d.length());
                    if px > tallest.0 {
                        tallest = (px, person);
                    }
                }
            }
        }
        if tallest.0 > MOST_PX {
            out.push(format!("{} shows a person in the garden at {:?} {:.1} px tall", p.id, tallest.1, tallest.0));
        }
    }
    assert!(out.is_empty(), "{} camera(s) look into a garden:\n{}", out.len(), out.join("\n"));
}
