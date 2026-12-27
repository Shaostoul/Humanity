//! town_map.rs's tests.

use super::*;
use crate::map_ground::home_set;

fn silverdale() -> Town {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    crate::towns::load(&data).into_iter().find(|t| t.id == "silverdale").expect("Silverdale is a town")
}

fn shape(map: &TownMap, layer: Layer) -> &Shape {
    &map.layers.iter().find(|l| l.0 == layer).unwrap().1
}

/// Every triangle of `s` looks up (a sliver may turn over in the last bit of its corners).
fn looks_up(s: &Shape) -> bool {
    s.triangles.chunks_exact(3).all(|t| Shape { points: s.points.clone(), triangles: t.to_vec() }.area() > -0.5)
}

#[test]
fn silverdale_laid_flat() {
    let map = TownMap::of(&home_set().expect("the home packs ship"), &silverdale()).expect("a map");
    assert!((map.reach_m - 4_339.0).abs() < 5.0, "its farthest corner is {} m from its middle", map.reach_m);
    for (layer, s) in &map.layers {
        assert!(s.area() > 0.0, "{layer:?} is empty");
    }
    assert!(map.layers.windows(2).all(|w| w[0].0 < w[1].0), "the layers lie in their order");
    let (land, water) = (shape(&map, Layer::Land).area(), shape(&map, Layer::Water).area());
    assert!(water > land * 0.05 && water < land * 0.5, "{water:.0} square metres of water on {land:.0}");
    // Thirteen triangles of one size, to a tenth.
    let one = |t: &PatchId| {
        let c = patch_corners(t);
        (c[1] - c[0]).cross(c[2] - c[0]).length() * 0.5 * R * R
    };
    let whole: f64 = silverdale().patches().iter().map(one).sum();
    assert!((land / whole - 1.0).abs() < 1e-3, "the land is the triangles: {land:.0} for {whole:.0}");
    // Its hall is on it, east and north the right way round: south-west of the middle.
    let hall = map.at(silverdale().hall.unwrap().middle());
    assert!(hall.0 < -500.0 && hall.1 < -1_000.0, "the hall lies at {hall:?}");
}

#[test]
fn the_map_is_seen_from_above() {
    let map = TownMap::of(&home_set().expect("the home packs ship"), &silverdale()).expect("a map");
    for layer in [Layer::Land, Layer::Island, Layer::Border] {
        assert!(looks_up(shape(&map, layer)), "{layer:?} has a triangle that looks down");
    }
    assert!(looks_up(&map.lit(&small_triangle(silverdale().hall.unwrap().middle()))));
}

#[test]
fn a_town_of_a_small_triangle_is_cut_to_it() {
    let town = Town { triangles: vec!["f00-32023012120101".into()], ..silverdale() };
    let map = TownMap::of(&home_set().expect("the home packs ship"), &town).expect("a map");
    let land = shape(&map, Layer::Land).area();
    assert!(shape(&map, Layer::Water).area() > 0.0 && shape(&map, Layer::Water).area() < land, "the shore runs through it");
    // Half a street's width past its corners and no farther.
    let far = map.layers.iter().flat_map(|l| &l.1.points).map(|p| p.0.hypot(p.1)).fold(0.0, f32::max);
    assert!(far < map.reach_m + 40.0, "something of it lies {far} m out, and its corners {} m", map.reach_m);
}

#[test]
fn a_ring_cut_by_the_clipper_is_filled_once() {
    let filled = |ring: &[(f64, f64)]| {
        let mut s = Shape::default();
        s.fill(ring);
        assert!(looks_up(&s));
        s.area()
    };
    // A square, and it run the other way round.
    let square = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)];
    assert!((filled(&square) - 100.0).abs() < 1e-3);
    assert!((filled(&[square[3], square[2], square[1], square[0]]) - 100.0).abs() < 1e-3);
    // Two bays along one side, joined by a run there and back with nothing between.
    let bays = [(0.0, 0.0), (0.0, 3.0), (4.0, 3.0), (0.0, 3.0), (0.0, 7.0), (4.0, 7.0), (0.0, 7.0), (0.0, 10.0), (4.0, 10.0), (4.0, 0.0)];
    assert!((filled(&bays) - 40.0).abs() < 1e-3, "{}", filled(&bays));
}
