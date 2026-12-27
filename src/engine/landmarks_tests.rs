//! `landmarks` against the map packs that ship: they meet the map's roads, and nothing stands twice.

use super::*;
use humanity_terrain::map_ground::home_set;
use humanity_terrain::map_tiles::tile_containing_dir;
use humanity_terrain::osm_region::{dir_to_latlon_f64, latlon_to_dir_f64, region_from_pack};
use std::path::Path;

fn all() -> Vec<Bridge> {
    let all = landmarks::load(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data"));
    let files = std::fs::read_dir(Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(LANDMARKS_DIR)).unwrap().count();
    assert_eq!(all.len(), files, "every file reads");
    all
}

/// At both ends the road lies on the land there, or it would end in a step or in the air.
#[test]
fn a_bridge_meets_the_land() {
    let set = home_set().expect("the home packs ship");
    for b in all() {
        let ends = [(b.line.0, b.parts[0].road_m.0), (b.line.1, b.parts.last().unwrap().road_m.1)];
        for ((lat, lon), road) in ends {
            let (land, _) = set.raw_land_m(latlon_to_dir_f64(lat, lon)).expect("in a pack that ships");
            assert!((land - f64::from(road)).abs() < 1.0, "{}: at {lat}, {lon} the land lies {land:.1} m up and the road {road}", b.id);
        }
    }
}

/// The map draws a bridge's road along its line today, and none once the landmark has cleared it.
#[test]
fn the_maps_own_road_goes() {
    let set = home_set().expect("the home packs ship");
    for b in all() {
        let line = b.line(1.0);
        let (mut had, mut has) = (0, 0);
        for i in 0..40 {
            let tile = tile_containing_dir(line.at(line.long_m * (i as f64 + 0.5) / 40.0, 0.0, 0.0), set.levels.finest());
            let (lat, lon) = dir_to_latlon_f64(crate::engine::map_meshes::centre(&tile));
            let mut region = region_from_pack(set.pack_with(&tile).unwrap(), &[tile], "", lat, lon, 1_000.0, 1_000.0, &|_| None);
            let named = |r: &OsmRegion| r.roads.iter().filter(|w| w.bridge && w.name.as_deref().is_some_and(|n| b.replaces.iter().any(|x| x == n))).count();
            had += named(&region);
            clear(std::slice::from_ref(&b), &mut region);
            has += named(&region);
        }
        assert!(had > 0 && has == 0, "{}: {had} pieces of its road on the map, {has} left", b.id);
    }
}

#[test]
fn every_surface_has_its_look() {
    let looks = ShipLooks::load(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).unwrap();
    for b in all() {
        for of in [Of::Concrete, Of::Road, Of::EdgeLine, Of::MiddleLine, Of::Steel] {
            assert_eq!(looks.of(&b.surfaces.of(of).look).material, b.surfaces.of(of).look, "{}", b.id);
        }
    }
}
