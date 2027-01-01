//! The roofs and frames of a finished home (home_exterior.rs), on the shipped homestead with the
//! shipped finishes.

use super::*;
use crate::home_variety::Finishes;
use crate::ship_structure::HomeDesign;

fn homestead() -> &'static HomeStructure {
    &HomeDesign::built_in_ref("homestead").expect("the shipped homestead").body
}

fn finishes() -> Finishes {
    Finishes::load(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("data/homes/finishes.ron")
}

/// A group's triangles, each its corners.
fn triangles(g: &ShellGroup) -> impl Iterator<Item = [&Vertex; 3]> {
    g.indices.chunks_exact(3).map(|t| [0, 1, 2].map(|k| &g.vertices[t[k] as usize]))
}

fn at(v: &Vertex) -> Vec3 {
    Vec3::from(v.position)
}

/// The height of the highest triangle of `g` over (x, z), if one covers it.
fn height_over(g: &ShellGroup, x: f32, z: f32) -> Option<f32> {
    triangles(g)
        .filter_map(|t| {
            let [a, b, c] = t.map(at);
            let area = (b.x - a.x) * (c.z - a.z) - (c.x - a.x) * (b.z - a.z);
            if area.abs() < 1e-9 {
                return None;
            }
            let w1 = ((x - a.x) * (c.z - a.z) - (c.x - a.x) * (z - a.z)) / area;
            let w2 = ((b.x - a.x) * (z - a.z) - (x - a.x) * (b.z - a.z)) / area;
            (w1 >= -1e-4 && w2 >= -1e-4 && w1 + w2 <= 1.0 + 1e-4).then(|| a.y + (b.y - a.y) * w1 + (c.y - a.y) * w2)
        })
        .reduce(f32::max)
}

/// EVERY ROOF COVERS ITS HOUSE. In each shape of data/homes/finishes.ron the covering lies over the
/// whole of the house and its eaves, clear of its ceiling, and under the 5 m the glass beside it
/// stands to.
///
/// Seen red 2026-12-22 with a gable that stopped at its wall: "gable: nothing over (28.921, 33.551)".
#[test]
fn every_roof_covers_its_house_and_stays_under_the_glass() {
    let body = homestead();
    let slab = body.floors.iter().find(|s| s.roof_eaves.is_some()).expect("the homestead's house has a roof");
    let (x0, z0, x1, z1) = slab.rect();
    let (ex0, ez0, ex1, ez1) = slab.roof_eaves.unwrap();
    for shape in &finishes().roof_shapes {
        let groups = body.bake_roof(shape);
        let cover = groups.iter().find(|g| g.part == ShellPart::Roof).unwrap_or_else(|| panic!("{} has no covering", shape.id));
        for i in 0..=20 {
            for j in 0..=20 {
                let t = |a: f32, b: f32, k: i32| a + 0.001 + (b - a - 0.002) * k as f32 / 20.0;
                let (x, z) = (t(x0 - ex0, x1 + ex1, i), t(z0 - ez0, z1 + ez1, j));
                let y = height_over(cover, x, z).unwrap_or_else(|| panic!("{}: nothing over ({x}, {z})", shape.id));
                let inside = x >= x0 && x <= x1 && z >= z0 && z <= z1;
                assert!(!inside || y >= slab.top + 0.09, "{}: the covering is {} over the ceiling at ({x}, {z})", shape.id, y - slab.top);
            }
        }
        let top = groups.iter().flat_map(|g| &g.vertices).map(|v| v.position[1]).fold(f32::MIN, f32::max);
        assert!((top - slab.top - shape.rise_m).abs() < 0.1, "{}: rises {} m, not {}", shape.id, top - slab.top, shape.rise_m);
        assert!(top < body.height, "{}: its top at {top} m is over the glass", shape.id);
    }
}

/// Every face of a roof is wound to the side its normal looks to (one wound the other way is not
/// drawn), the covering looks up, and its texture runs in metres, so a shingle is as long on a steep
/// roof as on a flat one.
///
/// Seen red 2026-12-22 as first written: "gable Walls: a face at [29, 3, 34] is wound away from its
/// normal", a gable's end whose first two corners are one point.
#[test]
fn a_roofs_faces_look_out_and_its_texture_runs_in_metres() {
    for shape in &finishes().roof_shapes {
        for g in homestead().bake_roof(shape) {
            for t in triangles(&g) {
                let [a, b, c] = t.map(at);
                let toward = (b - a).cross(c - a);
                for v in t {
                    assert!(toward.dot(Vec3::from(v.normal)) > 0.0, "{} {:?}: a face at {a} is wound away from its normal", shape.id, g.part);
                }
                if g.part == ShellPart::Roof {
                    assert!(t[0].normal[1] > 0.2, "{}: the covering at {a} looks {:?}", shape.id, t[0].normal);
                    for (p, q) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                        let uv = ((p.uv[0] - q.uv[0]).powi(2) + (p.uv[1] - q.uv[1]).powi(2)).sqrt();
                        let m = (at(p) - at(q)).length();
                        assert!((uv - m).abs() < 1e-3, "{}: an edge {m} m long is {uv} m of texture", shape.id);
                    }
                }
            }
        }
    }
}

/// THE SHELL IN ITS PARTS. The homestead's shell has the house's walls, its fences and its frames
/// apart from the rest, the walls and fences with their texture in metres; the parts together are
/// the shell the design draws; and a frame stands round each outside opening and never across it.
///
/// Seen red 2026-12-22 with the frames left out: "no Trim in the homestead's shell".
#[test]
fn the_homestead_shell_comes_in_parts_with_a_frame_round_each_opening() {
    let mut body = homestead().clone();
    body.put_fence(true);
    let shell = body.bake_shell(&[], true);
    let count = |part| shell.opaque.iter().filter(|g| g.part == part).count();
    for part in [ShellPart::Fixed, ShellPart::Walls, ShellPart::Fence, ShellPart::Screen, ShellPart::Trim] {
        assert!(count(part) > 0, "no {part:?} in the homestead's shell");
    }
    assert_eq!(count(ShellPart::Roof), 0, "the plot's own roof is not the design's");
    for g in shell.opaque.iter().filter(|g| matches!(g.part, ShellPart::Walls | ShellPart::Fence | ShellPart::Screen)) {
        for v in &g.vertices {
            assert_eq!(v.uv, planar_uv(v.position, v.normal), "{:?} at {:?}", g.part, v.position);
        }
    }
    let frames: Vec<&ShellGroup> = shell.opaque.iter().filter(|g| g.part == ShellPart::Trim).collect();
    let outside: Vec<_> = body.walls.iter().filter(|w| w.part == ShellPart::Walls).collect();
    assert_eq!(outside.len(), 4, "a house has four outside walls");
    for w in outside {
        let (a, b) = (Vec3::new(w.a.0, 0.0, w.a.1), Vec3::new(w.b.0, 0.0, w.b.1));
        let u = (b - a).normalize();
        for o in &w.openings {
            // A frame's own corners on this wall, along it and up it, about this opening's middle.
            let mid = (o.at + o.width * 0.5, w.base + o.sill + o.height * 0.5);
            let near: Vec<(f32, f32)> = frames
                .iter()
                .flat_map(|g| &g.vertices)
                .map(|v| (at(v) - a, v.position[1]))
                .filter(|(d, _)| (*d - u * d.dot(u)).with_y(0.0).length() < 0.12)
                .map(|(d, y)| (d.dot(u) - mid.0, y - mid.1))
                .filter(|(s, _)| s.abs() < o.width * 0.5 + 0.2)
                .collect();
            assert!(near.iter().any(|(s, _)| *s < -o.width * 0.5) && near.iter().any(|(s, _)| *s > o.width * 0.5), "an opening at {} m of the wall from {:?} has no jambs", o.at, w.a);
            let in_the_way = near.iter().find(|(s, y)| s.abs() < o.width * 0.5 - 0.02 && y.abs() < o.height * 0.5 - 0.02);
            assert!(in_the_way.is_none(), "a frame stands in the opening at {} m of the wall from {:?}: {in_the_way:?}", o.at, w.a);
        }
    }
}

/// A HOUSE'S CEILING STOPS INSIDE ITS WALLS (2026-12-22): no edge of the slab over the house lies in
/// the face of an outside wall, where the two would flicker through each other as you move; and it
/// still reaches well into the walls, so no light shows between them.
///
/// Seen red 2026-12-22: "the ceiling's edge (0, 29000) lies in a wall's
/// face for 0.125 m" (the first it met; the one seen on screen was the back wall's, at x 34).
#[test]
fn a_house_s_ceiling_stops_inside_its_walls() {
    let body = homestead();
    let slab = body.floors.iter().find(|s| s.roof_eaves.is_some()).expect("the homestead's house has a roof");
    let shell = body.bake_shell(&[], true).opaque;
    // Each upright face as the axis it looks along and where it stands there, millimetres, with its
    // span along the other: a wall face up at the ceiling, and the ceiling's own edges.
    let faces = |g: &ShellGroup| -> Vec<((usize, i32), (f32, f32))> {
        triangles(g)
            .filter_map(|v| {
                let axis = [0, 2].into_iter().find(|&k| v[0].normal[k].abs() > 0.99)?;
                let span = |k: usize| v.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p.position[k]), hi.max(p.position[k])));
                let (y0, y1) = span(1);
                let there = y1 > slab.underside() + 0.01 && y0 < slab.top && y1 < slab.top + 0.02;
                there.then(|| ((axis, (v[0].position[axis] * 1000.0).round() as i32), span(2 - axis)))
            })
            .collect()
    };
    let of = |part: ShellPart| shell.iter().filter(|g| g.part == part).flat_map(faces).collect::<Vec<_>>();
    let edges: Vec<_> = shell
        .iter()
        .filter(|g| g.part == ShellPart::Fixed)
        .filter(|g| g.vertices.iter().any(|v| (v.position[1] - slab.underside()).abs() < 1e-3 && v.normal[1] < -0.99))
        .flat_map(faces)
        .collect();
    let walls = of(ShellPart::Walls);
    assert!(edges.len() >= 8 && walls.len() >= 8, "{} edges of the ceiling, {} wall faces", edges.len(), walls.len());
    for (plane, e) in &edges {
        for (_, w) in walls.iter().filter(|(p, _)| p == plane) {
            let shared = e.1.min(w.1) - e.0.max(w.0);
            assert!(shared < 0.01, "the ceiling's edge {plane:?} lies in a wall's face for {shared} m");
        }
        let near = walls.iter().any(|(p, _)| p.0 == plane.0 && (p.1 - plane.1).abs() <= 60);
        assert!(near, "the ceiling's edge {plane:?} stops short of every wall");
    }
}

/// THE DRAWING ON THE HOME PAGE HOLDS THE HOUSE AND NOTHING ELSE, whichever house it is: its floor under
/// every roof, so a window never shows the grass; nothing over its flat roof, where a greenhouse's post
/// beside it once stood up like a spike; and the tower's balcony with its floor and its rail.
///
/// Seen red 2026-12-23 with the greenhouse's post in it: "homestead: something stands 4 m high over a
/// flat roof at 3 m".
#[test]
fn a_houses_drawing_holds_the_house_alone() {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let finishing = crate::home_variety::Finishing::load(&data, "", std::iter::empty()).expect("the finishes read");
    for id in HomeDesign::built_in_of("homestead") {
        let body = &HomeDesign::built_in_ref(id).expect("built in").body;
        let facets = body.house_facets(&finishing);
        let roofs: Vec<&FloorSlab> = body.floors.iter().filter(|s| s.roof_eaves.is_some()).collect();
        let top = roofs.iter().map(|r| r.top).fold(0.0, f32::max);
        let highest = facets.iter().flat_map(|f| f.corners).map(|p| p.y).fold(0.0, f32::max);
        assert!(highest <= top + 0.05, "{id}: something stands {highest} m high over a flat roof at {top} m");
        for r in &roofs {
            let (x0, z0, x1, z1) = r.rect();
            let floor: f32 = facets
                .iter()
                .filter(|f| f.normal.y > 0.99 && f.corners.iter().all(|c| c.y < 0.05 && r.contains(c.x, c.z)))
                .map(|f| (f.corners[1] - f.corners[0]).cross(f.corners[2] - f.corners[0]).length() * 0.5)
                .sum();
            assert!(floor > (x1 - x0) * (z1 - z0) * 0.98, "{id}: {floor} m2 of floor under a roof of {} m2", (x1 - x0) * (z1 - z0));
        }
        let out = |y0: f32, y1: f32| facets.iter().flat_map(|f| f.corners).any(|c| c.z < 33.0 && c.y > y0 && c.y < y1);
        assert_eq!((out(2.7, 3.05), out(3.9, 4.05)), (id == "homestead_tower", id == "homestead_tower"), "{id}: a balcony's floor and its rail");
    }
}
