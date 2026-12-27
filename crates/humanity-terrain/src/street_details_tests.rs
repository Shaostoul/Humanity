//! What a street has: curbs that open where another comes in and sink before a drive, lines that break at a crossing, bars where
//! a path goes over, and lamps beside it where somebody lives.

use super::*;
use crate::osm_region::{OsmBuilding, OsmRoad};

fn style() -> Style {
    Style::load(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the region's file reads")
}

fn way(class: u8, points: &[(f32, f32)]) -> OsmRoad {
    OsmRoad { class, name: None, points: points.to_vec(), bounds: (0.0, 0.0, 0.0, 0.0), width_m: 0.0, bridge: false, tunnel: false }
}

/// A house of 10 by 8 metres whose first corner is `at`.
fn house(at: (f32, f32)) -> OsmBuilding {
    let ring = vec![at, (at.0 + 10.0, at.1), (at.0 + 10.0, at.1 + 8.0), (at.0, at.1 + 8.0)];
    let id = crate::houses::house_id(&[(476_438_670 + at.0 as i32, -1_226_958_500 + at.1 as i32)]);
    OsmBuilding { height_m: 0.0, levels: 0, house: id, bounds: (at.0, at.1, at.0 + 10.0, at.1 + 8.0), ring }
}

fn region(roads: Vec<OsmRoad>, buildings: Vec<OsmBuilding>) -> OsmRegion {
    OsmRegion { name: String::new(), origin_lat: 47.6, origin_lon: -122.7, half_east_m: 500.0, half_north_m: 500.0, roads, buildings, water: Vec::new() }
}

fn all(r: &OsmRegion, drives: &[[Vec2; 4]]) -> Made {
    made(r, &Round::of(r, true), &style(), drives, &|_| true)
}

/// The middles of the faces that look up and wear `part`, with how high they lie.
fn tops(m: &Made, part: Part) -> Vec<(Vec2, f32)> {
    let of = |h: &House| {
        let up = h.near.iter().filter(|f| matches!(f.wears, Wears::Part(p, _) if p == part) && f.normal().z > 0.9);
        up.map(|f| ((f.corners[0] + f.corners[2]).truncate() * 0.5 + h.corner, f.corners[0].z)).collect::<Vec<_>>()
    };
    m.pieces.iter().flat_map(of).collect()
}

/// A street of 6.5 m along x, and one of 8 m that crosses it.
fn cross() -> OsmRegion {
    region(vec![way(3, &[(-60.0, 0.0), (60.0, 0.0)]), way(2, &[(0.0, -60.0), (0.0, 60.0)])], Vec::new())
}

#[test]
fn curbs_run_along_both_edges_and_open_where_a_street_comes_in() {
    let style = style();
    let m = all(&cross(), &[]);
    let curbs = tops(&m, Part::Curb);
    assert!(curbs.len() > 120, "{} pieces", curbs.len());
    for (p, z) in &curbs {
        let of = |off: f32, half: f32| (off.abs() - half - style.streets.curb_m.0 * 0.5).abs() < 0.02;
        assert!(of(p.y, 3.25) && p.x.abs() > 3.9 || of(p.x, 4.0) && p.y.abs() > 3.1, "a curb on a street at {p}");
        assert!((z - style.streets.curb_m.1).abs() < 1e-4);
    }
    // Every face looks out of its body: down none.
    assert!(m.pieces.iter().flat_map(|h| &h.near).filter(|f| matches!(f.wears, Wears::Part(Part::Curb | Part::Path, _))).all(|f| f.normal().z > -0.01));
}

#[test]
fn a_curb_is_low_before_a_drive() {
    let drive = [Vec2::new(-32.0, 3.3), Vec2::new(-27.0, 3.3), Vec2::new(-27.0, 9.0), Vec2::new(-32.0, 9.0)];
    let m = all(&cross(), &[drive]);
    let low: Vec<Vec2> = tops(&m, Part::Curb).into_iter().filter(|t| t.1 < 0.06).map(|t| t.0).collect();
    assert!((1..=4).contains(&low.len()) && low.iter().all(|p| p.x > -34.0 && p.x < -25.0 && p.y > 0.0), "{low:?}");
}

/// The larger street has its lines, which stop where the other crosses; the smaller has none.
#[test]
fn lines_break_at_a_crossing() {
    let m = all(&cross(), &[]);
    let yellow = tops(&m, Part::Yellow);
    assert!(yellow.len() > 60);
    assert!(yellow.iter().all(|(p, _)| p.x.abs() < 0.3 && p.y.abs() > 3.0), "{yellow:?}");
    assert!(tops(&m, Part::White).iter().all(|(p, _)| p.x.abs() > 3.0 && p.x.abs() < 4.0));
}

#[test]
fn a_path_is_a_slab_and_bars_over_a_street() {
    let r = region(vec![way(3, &[(-60.0, 0.0), (60.0, 0.0)]), way(5, &[(10.0, -30.0), (10.0, 30.0)])], Vec::new());
    let m = all(&r, &[]);
    let (slabs, bars) = (tops(&m, Part::Path), tops(&m, Part::White));
    assert!(slabs.len() > 15 && slabs.iter().all(|(p, _)| p.y.abs() > 3.0), "{slabs:?}");
    assert!((6..=9).contains(&bars.len()) && bars.iter().all(|(p, _)| p.y.abs() < 3.3 && (p.x - 10.0).abs() < 0.1), "{bars:?}");
    // The curb sinks where the path comes to it.
    assert!(tops(&m, Part::Curb).iter().filter(|t| (t.0.x - 10.0).abs() < 1.0).all(|t| t.1 < 0.06));
}

#[test]
fn lamps_stand_beside_a_street_where_somebody_lives() {
    let street = || way(3, &[(-200.0, 0.0), (200.0, 0.0)]);
    assert!(all(&region(vec![street()], Vec::new()), &[]).lamps.is_empty(), "nobody lives there");
    let homes = (0..8).map(|i| house((-190.0 + 26.0 * i as f32, 14.0))).collect();
    let m = all(&region(vec![street()], homes), &[]);
    assert!((4..=9).contains(&m.lamps.len()), "{:?}", m.lamps);
    // Its light hangs over the street, and its post stands off it.
    for (p, high) in &m.lamps {
        assert!(p.y.abs() < 3.25 && *high > 5.0 && p.x < 60.0, "{p}");
    }
    let posts: Vec<&House> = m.pieces.iter().filter(|h| h.near.iter().any(|f| f.wears == Wears::StreetLamp)).collect();
    assert_eq!(posts.len(), m.lamps.len());
    assert!(posts.iter().all(|h| h.corner.y.abs() > 3.6 && h.near.iter().all(|f| !f.laid)));
    let sides: std::collections::BTreeSet<bool> = posts.iter().map(|h| h.corner.y > 0.0).collect();
    assert_eq!(sides.len(), 2, "on both sides");
}

/// A bridge and a tunnel have nothing of this: their road does not lie on the ground.
#[test]
fn nothing_hangs_from_a_bridge() {
    let r = region(vec![OsmRoad { bridge: true, ..way(1, &[(-60.0, 0.0), (60.0, 0.0)]) }, OsmRoad { tunnel: true, ..way(5, &[(0.0, -60.0), (0.0, 60.0)]) }], Vec::new());
    assert!(all(&r, &[]).pieces.is_empty());
}
