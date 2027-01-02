//! The greenhouses are whole houses (greenhouse.rs): shut but for their doors, clear among the beds,
//! and holding the air their rooms say they do.

use glam::Vec3;

use crate::greenhouse::{Builds, House, GREENHOUSES_FILE};
use crate::home_structure::HomeStructure;
use crate::ship_structure::HomeDesign;

fn builds() -> Builds {
    Builds::load(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"))
}

fn homestead() -> HomeStructure {
    HomeDesign::built_in("homestead").expect("the homestead is built in").body
}

/// The zone a greenhouse is.
fn zone_of<'a>(body: &'a HomeStructure, h: &House) -> &'a crate::home_structure::Zone {
    let near = |a: f32, b: f32| (a - b).abs() < 1e-3;
    body.zones.iter().find(|z| near(z.origin.0, h.rect.0) && near(z.origin.2, h.rect.1) && near(z.size.0, h.rect.2 - h.rect.0) && near(z.size.2, h.rect.3 - h.rect.1)).expect("a greenhouse is a room of its own")
}

/// Every triangle a home is drawn with, but its floor.
fn triangles(body: &HomeStructure) -> Vec<[Vec3; 3]> {
    let m = body.generate_meshes();
    let mut out = Vec::new();
    for (v, i) in m.material_walls.iter().map(|g| (&g.0, &g.1)).chain(m.floors.iter().map(|g| (&g.0, &g.1))) {
        out.extend(i.chunks_exact(3).map(|t| [0, 1, 2].map(|k| Vec3::from(v[t[k] as usize].position))));
    }
    out
}

/// How far along `dir` from `from` the triangle is met.
fn hit(from: Vec3, dir: Vec3, t: &[Vec3; 3]) -> Option<f32> {
    let (e1, e2) = (t[1] - t[0], t[2] - t[0]);
    let p = dir.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1e-9 {
        return None;
    }
    let s = from - t[0];
    let u = s.dot(p) / det;
    let q = s.cross(e1);
    let v = dir.dot(q) / det;
    let d = e2.dot(q) / det;
    ((-1e-4..=1.0001).contains(&u) && v >= -1e-4 && u + v <= 1.0001 && d > 1e-3).then_some(d)
}

/// EACH GREENHOUSE IS SHUT BUT FOR ITS DOORS: from the middle of each, whichever way one looks above
/// the floor, there is glass, metal, a wall or a doorway before the outside. Until 2026-12-22 the
/// cool and the warm ones stood open from the house's wall, 3 m up, to their lid at 5 m.
///
/// Seen red 2026-12-22 with the gable ends left open: "Cool greenhouse: nothing stands between (28.19,
/// 3.10, 33.80) and the outside".
#[test]
fn every_greenhouse_is_shut_but_for_its_doors() {
    let (body, builds) = (homestead(), builds());
    let tris = triangles(&body);
    let houses = body.greenhouses(&builds);
    assert_eq!(houses.len(), 4, "the homestead has four greenhouses");
    for h in &houses {
        let name = &zone_of(&body, h).label;
        let (x0, z0, x1, z1) = h.rect;
        let eye = Vec3::new((x0 + x1) * 0.5 + 0.13, 1.7, (z0 + z1) * 0.5 + 0.17);
        for i in 0..900 {
            // Evenly over the sphere from a little under level up (a golden-angle spiral).
            let y = -0.15 + 1.14 * (i as f32 + 0.5) / 900.0;
            let (r, a) = ((1.0 - y * y).sqrt(), i as f32 * 2.399_963);
            let dir = Vec3::new(r * a.cos(), y, r * a.sin());
            let near = tris.iter().filter_map(|t| hit(eye, dir, t)).fold(f32::MAX, f32::min);
            // Where the look leaves the house's walls (0.2 m to spare).
            let out = |lo: f32, hi: f32, e: f32, d: f32| if d > 0.0 { (hi + 0.2 - e) / d } else if d < 0.0 { (lo - 0.2 - e) / d } else { f32::MAX };
            let edge = out(x0, x1, eye.x, dir.x).min(out(z0, z1, eye.z, dir.z));
            let at = eye + dir * edge;
            let door = body.walls.iter().any(|w| {
                let (a, b) = (Vec3::new(w.a.0, 0.0, w.a.1), Vec3::new(w.b.0, 0.0, w.b.1));
                let u = (b - a).normalize();
                let s = (at - a).dot(u);
                let off = ((at - a) - u * s).with_y(0.0).length();
                off < 0.5 && w.openings.iter().any(|o| s > o.at - 0.2 && s < o.at + o.width + 0.2 && at.y > o.sill - 0.1 && at.y < o.sill + o.height + 0.1)
            });
            assert!(near <= edge || door || at.y < 0.0, "{name}: nothing stands between ({:.2}, {:.2}, {:.2}) and the outside", at.x, at.y, at.z);
        }
    }
}

/// NO POST STANDS AMONG THE BEDS: under 2.2 m, a greenhouse's metal keeps to its walls (its posts,
/// bars and downpipes); what carries the roof between them hangs over head height. And its panes and
/// bars all face out: each face is drawn from the side its light comes from.
///
/// Seen red 2026-12-22 with the girders' lower chord 2 m up: "Cool greenhouse: metal 0.41 m in from the
/// walls at [21.410925, 2.0049655, 38.012]".
#[test]
fn a_greenhouses_metal_keeps_to_its_walls_and_faces_out() {
    let (body, builds) = (homestead(), builds());
    let m = body.generate_meshes();
    let metal = HomeStructure::material_color(builds.builds[0].frame);
    let (v, i, _) = m.material_walls.iter().find(|g| g.2 == metal).expect("the frames are drawn in their metal");
    for h in body.greenhouses(&builds) {
        let (x0, z0, x1, z1) = h.rect;
        for p in v.iter().map(|v| v.position).filter(|p| p[1] < 2.2) {
            let in_by = (p[0] - x0).min(x1 - p[0]).min(p[2] - z0).min(z1 - p[2]);
            assert!(in_by < 0.4, "{}: metal {in_by:.2} m in from the walls at {p:?}", zone_of(&body, &h).label);
        }
    }
    for t in i.chunks_exact(3) {
        let p = [0, 1, 2].map(|k| Vec3::from(v[t[k] as usize].position));
        let n = Vec3::from(v[t[0] as usize].normal);
        let face = (p[1] - p[0]).cross(p[2] - p[0]);
        assert!(face.length() < 1e-6 || face.dot(n) > 0.0, "a face at {:?} looks away from its normal", p[0]);
    }
}

/// EACH ROOM IS AS TALL AS THE AIR OVER ITS FLOOR: a greenhouse's zone stands its mean height, so what
/// reads a room's size (its air, its warmth) reads the air under the pitched roof.
///
/// Seen red 2026-12-22 with the ridge's height for the mean: "Cool greenhouse is 4 m tall, and the air
/// over its floor 5.00 m".
#[test]
fn a_greenhouse_room_holds_the_air_under_its_roof() {
    let (body, builds) = (homestead(), builds());
    let mut air = 0.0;
    for h in body.greenhouses(&builds) {
        let z = zone_of(&body, &h);
        assert!((z.size.1 - h.mean_height()).abs() < 0.05, "{} is {} m tall, and the air over its floor {:.2} m", z.label, z.size.1, h.mean_height());
        assert!(h.top() <= 6.01, "{} stands {:.2} m", z.label, h.top());
        air += h.mean_height() * z.size.0 * z.size.2;
    }
    // The house's own air is 40 m2 under its ceiling slab, 2.75 m up.
    let home = crate::ship_space::home_air_volume_m3(&body);
    assert!((home - air - 110.0).abs() < 10.0, "the home holds {home:.0} m3, its greenhouses {air:.0}");
}

/// A greenhouses file no house can be built from says what is wrong with it.
///
/// Seen red 2026-12-22 with a span's least width not checked: a house of half-metre roofs was read whole.
#[test]
fn a_greenhouse_that_cannot_be_built_is_refused() {
    let text = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(GREENHOUSES_FILE)).unwrap();
    for (from, to, says) in [("span_m: 8.0", "span_m: 0.5", "under 1 m"), ("pitch: 0.5", "pitch: 9.0", "between 0 and 3"), ("vents: 0.15", "vents: 15.0", "between 0 and 1")] {
        assert!(text.contains(from), "the file no longer has {from}");
        let e = Builds::parse(&text.replacen(from, to, 1)).expect_err(says);
        assert!(e.contains(says), "{from} as {to} says: {e}");
    }
}

/// A GREENHOUSE'S DOOR READS AS ONE: every door in the homestead's glass walls is a pane in a frame over
/// a kick board as high as the low wall beside it, hung in front of the opening and lapping over both
/// its sides and its head; the house's own doors stay plain leaves, but for the one that slides into the cool
/// greenhouse, which is of its glass (the operator's doors plan, 2026-12-29: "Greenhouses: sliding glass").
///
/// Seen red 2026-12-22 with the doors hung in their walls' middle: "the door at Vec3(13.0, 0.0, 43.6)
/// hangs 0.00 m off its wall, inside its posts".
#[test]
fn a_greenhouses_doors_are_glazed_and_hang_in_front_of_their_openings() {
    let (body, builds) = (homestead(), builds());
    let panels = crate::door_panels::panel_placements(&body);
    let openings: Vec<_> = body.walls.iter().flat_map(|w| w.openings.iter().map(move |o| (w, o))).filter(|(_, o)| o.width > 0.01 && o.has_leaf()).collect();
    assert_eq!(panels.len(), openings.len());
    let (mut glazed, mut into) = (0, 0);
    for (p, (w, o)) in panels.iter().zip(&openings) {
        let build = w.greenhouse().and_then(|id| builds.of(id));
        // The house's side door, in its wall toward the cool greenhouse.
        let side = build.is_none() && p.glazed.is_some();
        if side {
            assert!((p.center.x - 29.0).abs() < 0.01 && (34.0..42.0).contains(&p.center.z) && o.style == "slide", "the door at {:?}", p.center);
            into += 1;
        }
        assert_eq!(p.glazed.is_some(), side || build.is_some() && !p.is_window, "the door at {:?}", p.center);
        assert_eq!(p.pieces().is_some(), p.glazed.is_some());
        let (Some(b), Some(pieces)) = (build, p.pieces()) else { continue };
        assert_eq!(p.glazed.map(|g| g.glass), Some(b.glass), "the door's pane is the glass of the wall it stands in");
        glazed += 1;
        let (a, along) = (Vec3::new(w.a.0, 0.0, w.a.1), Vec3::new(w.b.0 - w.a.0, 0.0, w.b.1 - w.a.1).normalize());
        let from_line = (p.center.with_y(0.0) - a).cross(along).length();
        let (half_wall, half_leaf) = (b.post_m.1 * 0.5, p.size.z * 0.5);
        assert!(from_line > half_wall + half_leaf, "the door at {:?} hangs {from_line:.2} m off its wall, inside its posts", p.center);
        assert!(p.size.x > o.width && p.size.y > o.height, "the door at {:?} is {:?} over an opening {} x {}", p.center, p.size, o.width, o.height);
        let glass: Vec<_> = pieces.iter().filter(|x| x.glass).collect();
        assert_eq!(glass.len(), 1);
        assert!((glass[0].foot.y - b.low_wall.1).abs() < 1e-4 && glass[0].size.y > 1.2, "its pane: {:?}", glass[0]);
        for x in &pieces {
            assert!(x.size.min_element() > 0.0 && x.foot.x.abs() + x.size.x * 0.5 <= p.size.x * 0.5 + 1e-4 && x.foot.y + x.size.y <= p.size.y + 1e-4, "a piece outside its leaf: {x:?}");
        }
    }
    assert!(glazed >= 5, "the homestead's glass walls hold {glazed} doors");
    assert_eq!(into, 1, "the house's own doors of glass");
}

/// A NEIGHBOUR'S GREENHOUSES ARE GLAZED like the player's own: their shell keeps the panes of the walls
/// as well as the roofs', in the glass the build names; with the glass left out there is none.
///
/// Seen red 2026-12-22 with the walls' panes dropped, as every neighbour's were until then: "66 m2
/// of panes stand in the walls" (the gables' own, over the walls).
#[test]
fn a_neighbours_greenhouses_are_glazed() {
    let (body, builds) = (homestead(), builds());
    let shell = body.bake_shell(&[], true);
    let glass = HomeStructure::material_color(builds.builds[0].glass);
    let (mut upright, mut pitched) = (0.0, 0.0);
    for (v, i, _) in shell.glass_walls.iter().filter(|g| g.2 == glass) {
        for t in i.chunks_exact(3).map(|t| [0, 1, 2].map(|k| &v[t[k] as usize])) {
            let [a, b, c] = t.map(|v| Vec3::from(v.position));
            // A pane is seen from both sides: half of each face is one pane's.
            let area = (b - a).cross(c - a).length() * 0.25;
            *if t[0].normal[1].abs() < 0.1 { &mut upright } else { &mut pitched } += area;
        }
    }
    let floors: f32 = body.greenhouses(&builds).iter().map(|h| (h.rect.2 - h.rect.0) * (h.rect.3 - h.rect.1)).sum();
    let slope = (1.0 + builds.builds[0].pitch.powi(2)).sqrt();
    assert!((pitched - floors * slope).abs() < 1.0, "{pitched:.0} m2 of roof panes over {floors:.0} m2 of floor");
    assert!(upright > 200.0, "{upright:.0} m2 of panes stand in the walls");
    assert!(body.bake_shell(&[], false).glass_walls.is_empty(), "the glass is left out when it is not kept");
}

/// EVERY PANE LOOKS SOMEWHERE (BUG-800): each corner of the greenhouses' glass has a direction one long,
/// and each side of a pane is wound to face it. The pane in one tip of every gable had two corners in one
/// place and so no direction at all, and was drawn as a black triangle.
#[test]
fn every_pane_of_a_greenhouse_looks_somewhere() {
    let (body, builds) = (homestead(), builds());
    let shell = body.bake_shell(&[], true);
    let glass = HomeStructure::material_color(builds.builds[0].glass);
    let mut panes = 0;
    for (v, i, _) in shell.glass_walls.iter().filter(|g| g.2 == glass) {
        for t in i.chunks_exact(3).map(|t| [0, 1, 2].map(|k| &v[t[k] as usize])) {
            let [a, b, c] = t.map(|v| Vec3::from(v.position));
            let n = Vec3::from(t[0].normal);
            assert!((n.length() - 1.0).abs() < 1e-3, "a pane at {a:?} looks along {n:?}");
            let face = (b - a).cross(c - a);
            assert!(face.length() < 1e-5 || face.dot(n) > 0.0, "a pane at {a:?} is wound away from {n:?}");
            panes += 1;
        }
    }
    assert!(panes > 100, "{panes} triangles of glass");
}

/// A SLIDING DOOR IN A WALL OF GLASS IS OF THAT GLASS: the station's head on the square had three slabs of steel in its glass. It
/// slides away beside its opening, so it is not drawn once it is open, as a greenhouse's in front of its wall is.
#[test]
fn a_sliding_door_in_a_wall_of_glass_is_of_glass() {
    let ship = crate::ring_plots::world_ship(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the world ship");
    let town = ship.zones.iter().find(|z| z.id == "town-centre").expect("a town centre");
    let doors: Vec<_> = crate::door_panels::panel_placements(&town.body).into_iter().filter(|p| p.style == "slide" && (p.center.x - 39.8).abs() < 0.2).collect();
    assert_eq!(doors.len(), 3, "the head's two lifts and its stair");
    for p in &doors {
        let g = p.glazed.unwrap_or_else(|| panic!("the door at {:?} is a slab", p.center));
        assert!(g.glass == 4 && !g.hangs, "{g:?}");
    }
}
