//! towns.rs's tests: the towns' files as they ship, and each hall's lot against the real place in the map pack.

use super::*;
use crate::map_ground::{load_packs, MapSet};
use crate::map_levels::MapLevels;

fn data() -> std::path::PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// The home packs, with the towns' halls on them or the map as it is without.
fn packs(halls: bool) -> MapSet {
    let mut levels = MapLevels::load(&data()).unwrap();
    assert!(!levels.halls.is_empty(), "the map knows of the towns' halls");
    if !halls {
        levels.halls.clear();
    }
    MapSet::new(levels, load_packs(&[&data().join("maps").join("packs")]))
}

/// Every spot of a hall's lot a metre and a half apart.
fn spots(h: &HallPlace) -> Vec<(f64, f64)> {
    let steps = |to: f64| (0..=(to / 1.5) as i32).map(|i| f64::from(i) * 1.5);
    steps(h.house_m.0).flat_map(|x| steps(h.house_m.1 + h.green_m).map(move |z| (x, z))).collect()
}

#[test]
fn the_towns_files_are_right() {
    let towns = load(&data());
    let files = std::fs::read_dir(data().join(TOWNS_DIR)).unwrap().filter(|e| e.as_ref().unwrap().path().extension().is_some_and(|x| x == "ron")).count();
    assert_eq!(towns.len(), files, "a town's file does not read");
    assert_eq!(problems(&towns), Vec::<String>::new());
    let silverdale = towns.iter().find(|t| t.id == "silverdale").expect("Silverdale is a town");
    assert_eq!(silverdale.patches().len(), 13);
    assert!(silverdale.hall.is_some());
}

#[test]
fn a_triangle_is_in_one_town_only() {
    let town = |id: &str, triangles: &[&str]| Town {
        id: id.into(),
        name: id.into(),
        within: Vec::new(),
        hall: None,
        triangles: triangles.iter().map(|t| t.to_string()).collect(),
    };
    let one = town("one", &["f00-320230121201"]);
    let clear = |other: &[&str]| problems(&[one.clone(), town("two", other)]);
    assert!(clear(&["f00-320230121202", "f01-320230121201"]).is_empty(), "the one beside it, and the same way down on another face");
    for taken in ["f00-320230121201", "f00-32023012120103", "f00-32023012120"] {
        assert_eq!(clear(&[taken]).len(), 1, "{taken} is the town's own, a part of it or holds it");
    }
    for none in ["f00-3202", "f00-320230121204", "silverdale"] {
        assert_eq!(clear(&[none]).len(), 1, "{none} is no triangle for a town");
    }
}

#[test]
fn a_hall_keeps_clear_of_the_real_town_and_of_the_water() {
    let map = packs(false);
    for t in load(&data()) {
        let Some(h) = &t.hall else { continue };
        for (x, z) in spots(h) {
            let (lat, lon) = h.lat_lon(x, z);
            assert_eq!(map.built_weight_at_deg(lat, lon), 0.0, "{}: a road, a building or water at ({x:.1}, {z:.1}) of its hall's lot", t.id);
        }
    }
    // The check can fail: the first spot named for Silverdale's was in the inlet.
    assert_eq!(map.built_weight_at_deg(47.6455, -122.693), 1.0);
}

#[test]
fn no_tree_stands_on_a_halls_lot_and_grass_only_on_its_green() {
    let map = packs(true);
    for h in load(&data()).iter().filter_map(|t| t.hall.as_ref()) {
        let at = |x: f64, z: f64| {
            let (lat, lon) = h.lat_lon(x, z);
            map.built_weight_at_deg(lat, lon)
        };
        let (w, d) = h.house_m;
        assert_eq!(at(w * 0.5, d * 0.5), 1.0, "nothing grows in the house");
        assert_eq!(at(w * 0.5, d + h.green_m * 0.5), 0.5, "grass and no trees on the green");
        assert_eq!(at(-4.0, d * 0.5), 0.0, "the ground beside it is as it was");
    }
}

#[test]
fn a_lots_front_looks_the_way_its_file_says() {
    let towns = load(&data());
    let h = towns.iter().find_map(|t| t.hall.as_ref()).unwrap();
    let (e, n) = h.east_north(h.middle_m().0, h.middle_m().1 + 10.0);
    let (s, c) = (h.faces_deg.to_radians().sin(), h.faces_deg.to_radians().cos());
    assert!((e - 10.0 * s).abs() < 1e-6 && (n - 10.0 * c).abs() < 1e-6, "ten metres ahead lie at ({e}, {n})");
    // Its x runs to the left of someone who looks out of the front, so that the building is not mirrored.
    let (e, n) = h.east_north(h.middle_m().0 + 10.0, h.middle_m().1);
    assert!((e + 10.0 * c).abs() < 1e-6 && (n - 10.0 * s).abs() < 1e-6, "ten metres along it lie at ({e}, {n})");
}
