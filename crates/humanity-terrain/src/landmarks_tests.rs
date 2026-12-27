//! `landmarks`: the bridge kit against its own numbers.

use super::*;
use crate::osm_region::OsmRoad;

const R: f64 = 6_371_000.0;

fn text() -> String {
    std::fs::read_to_string(Path::new(env!("HUMANITY_REPO_ROOT")).join("data/landmarks/hood_canal_bridge.ron")).unwrap()
}

fn hood() -> Bridge {
    Bridge::parse(&text()).expect("the file reads")
}

/// The state's numbers: halves of 3,750 and 2,670 feet, approaches of 489 and 940.
#[test]
fn the_hood_canal_bridge_is_as_long_as_the_real_one() {
    let feet = 3_750.0 + 2_670.0 + 489.0 + 940.0;
    assert!((hood().line(R).long_m - feet * 0.3048).abs() < 25.0, "{:.0} m", hood().line(R).long_m);
}

/// The road goes on from end to end without a gap, looks up, and is as wide as the deck.
#[test]
fn the_road_is_whole() {
    let b = hood();
    let line = b.line(R);
    let (anchor, made) = b.mesh(R);
    let road = &made[&Of::Road];
    let mut spans: Vec<(f64, f64)> = Vec::new();
    for q in road.vertices.chunks(4) {
        let p: Vec<(f64, f64)> = q.iter().map(|v| line.find((anchor + glam::Vec3::from(v.position).as_dvec3()).normalize())).collect();
        spans.push((p[0].0, p[1].0));
        assert!((p[3].1 - p[0].1 - f64::from(b.deck_wide_m)).abs() < 0.02, "{p:?}");
        assert!(glam::Vec3::from(q[0].normal).as_dvec3().dot(anchor.normalize()) > 0.99);
    }
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert!(spans[0].0.abs() < 0.05 && (spans.last().unwrap().1 - line.long_m).abs() < 0.05, "{spans:?}");
    assert!(spans.windows(2).all(|w| (w[0].1 - w[1].0).abs() < 0.05), "{spans:?}");
}

/// The pontoons float: their tops as high over the water at the far end as in the middle, though the planet bends between.
#[test]
fn the_bridge_follows_the_water() {
    let b = hood();
    let (anchor, made) = b.mesh(R);
    let over = |v: &Vertex| (anchor + glam::Vec3::from(v.position).as_dvec3()).length() - R;
    let highest = made[&Of::Road].vertices.iter().map(over).fold(f64::MIN, f64::max);
    assert!((highest - 17.5).abs() < 0.05, "{highest}");
    let (mut tops, mut lowest) = (0, f64::MAX);
    for q in made[&Of::Concrete].vertices.chunks(4) {
        lowest = q.iter().map(over).fold(lowest, f64::min);
        // A pontoon's top: level, 2 m up, and wider than the deck.
        let wide = (glam::Vec3::from(q[1].position) - glam::Vec3::from(q[2].position)).length();
        if q.iter().all(|v| (over(v) - 2.0).abs() < 0.02) && wide > 18.0 {
            tops += 1;
        }
    }
    assert!((15..=22).contains(&tops), "{tops} pontoons");
    assert!(lowest > -20.1);
    let bytes: usize = made.values().map(|m| m.vertices.len() * 32 + m.indices.len() * 4).sum();
    println!("[landmarks] {}: {} triangles, {:.2} MB", b.id, made.values().map(|m| m.indices.len() / 3).sum::<usize>(), bytes as f64 / 1e6);
    assert!(bytes < 3_500_000);
}

/// Its rails and joints are of their own, to be left out from afar; and how far you are is counted from its line, not its middle.
#[test]
fn the_fine_things_are_apart() {
    let b = hood();
    let (_, made) = b.mesh(R);
    let n = made[&Of::Fittings].indices.len() / 3;
    assert!(n > 10_000, "{n} triangles of rails, joints and bollards");
    assert!(made[&Of::Fittings].vertices.iter().all(|v| glam::Vec3::from(v.normal).length() > 0.99));
    let line = b.line(R);
    for (s, off) in [(100.0, 30.0), (2_300.0, 80.0)] {
        assert!((line.off(line.at(s, off, 0.0)) - off).abs() < 0.01);
    }
    assert!((line.off(line.at(-50.0, 0.0, 0.0)) - 50.0).abs() < 0.01, "past its end");
}

/// Every body is closed and turned outward: the faces of a closed body add up to nothing, and its volume is not negative.
#[test]
fn nothing_is_inside_out() {
    let (_, made) = hood().mesh(R);
    let steel = &made[&Of::Steel];
    for body in steel.vertices.chunks(24) {
        let p = |i: usize| glam::Vec3::from(body[i].position) - glam::Vec3::from(body[0].position);
        let volume: f32 = (0..6).map(|f| f * 4).map(|f| (p(f).dot(p(f + 1).cross(p(f + 2))) + p(f).dot(p(f + 2).cross(p(f + 3)))) / 6.0).sum();
        assert!(volume > 0.1, "{volume}");
    }
}

#[test]
fn it_takes_its_own_road_and_no_other() {
    let b = hood();
    let ends = [b.line.0, b.line.1];
    let origin = ((ends[0].0 + ends[1].0) * 0.5, (ends[0].1 + ends[1].1) * 0.5);
    let at = |lat: f64, lon: f64| {
        let (e, n) = crate::osm_region::latlon_to_region_meters(origin.0, origin.1, lat, lon);
        (e as f32, n as f32)
    };
    let along = vec![at(ends[0].0, ends[0].1), at(ends[1].0, ends[1].1)];
    let road = |name: &str, bridge: bool, points: Vec<(f32, f32)>| OsmRoad { class: 0, name: Some(name.into()), points, bounds: (0.0, 0.0, 0.0, 0.0), width_m: 0.0, bridge, tunnel: false };
    let far = along.iter().map(|p| (p.0 + 3_000.0, p.1)).collect();
    let roads = vec![
        road("Hood Canal Floating Bridge", true, along.clone()),
        road("Hood Canal Floating Bridge", true, far),
        road("Hood Canal Floating Bridge", false, along.clone()),
        road("Another Road", true, along),
    ];
    let mut region = OsmRegion { name: String::new(), origin_lat: origin.0, origin_lon: origin.1, half_east_m: 5_000.0, half_north_m: 5_000.0, roads, buildings: Vec::new(), water: Vec::new() };
    b.clear(&mut region);
    assert_eq!(region.roads.len(), 3);
    assert!(region.roads.iter().all(|r| !(r.bridge && r.points[0].0 < 2_000.0 && r.name.as_deref() == Some("Hood Canal Floating Bridge"))));
}

#[test]
fn a_file_that_cannot_be_a_bridge_is_refused() {
    let wrong = |from: &str, to: &str| {
        let t = text();
        assert!(t.contains(from), "{from}");
        Bridge::parse(&t.replacen(from, to, 1)).err().unwrap_or_else(|| panic!("{to} was taken"))
    };
    assert!(wrong("road_m: (17.2, 15.8)", "road_m: (14.0, 15.8)").contains("step"));
    assert!(wrong("long_m: 1000.0", "long_m: 9000.0").contains("longer"));
    assert!(wrong("columns_every_m: 18.3", "columns_every_m: 0.5").contains("3 m apart"));
    wrong("deck_wide_m", "deck_width_m");
}
