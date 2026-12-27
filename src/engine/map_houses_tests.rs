//! `map_houses`: the windows' light by the sun's height, and the near layer's houses.

use super::*;
use std::path::Path;

#[test]
fn windows_are_lit_as_the_sun_goes_down() {
    assert_eq!((dusk(0.7), dusk(0.05), dusk(-0.06), dusk(-1.0)), (0.0, 0.0, 1.0, 1.0));
    assert!((dusk(-0.01) - 0.5).abs() < 0.01, "half of them at the edge of the world");
}

#[test]
fn a_saved_style_is_read_again() {
    assert!(Houses::reads("buildings/pacific_northwest.ron") && Houses::reads("data\\buildings\\x.ron"));
    assert!(!Houses::reads("towns/silverdale.ron"));
}

/// Every colour of the region's file is of a look the ship's file has: an unknown one would be drawn plain.
#[test]
fn every_paint_has_its_look() {
    let data = Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let (s, looks) = (Style::load(&data).unwrap(), ShipLooks::load(&data).unwrap());
    for p in [&s.walls, &s.roofs, &s.trims, &s.doors, &s.big_walls, &s.big_roofs].into_iter().flatten() {
        assert_eq!(looks.of(&p.look).material, p.look);
    }
}

/// Silverdale's fullest triangle: its houses have their windows, and what that costs.
#[test]
fn a_triangle_of_silverdale_has_its_windows() {
    let set = humanity_terrain::map_ground::home_set().expect("the home packs ship");
    let (hm, _om, def) = humanity_terrain::drawn_surface::fixtures::real_earth();
    let style = Style::load(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).unwrap();
    let tile = tile_containing_dir(osm_region::latlon_to_dir_f64(47.6445, -122.6950), set.levels.finest());
    let (lat, lon) = osm_region::dir_to_latlon_f64(centre(&tile));
    let town = osm_region::region_from_pack(set.pack_with(&tile).unwrap(), &[tile], "", lat, lon, 1_000.0, 1_000.0, &|_| None);
    let mut count: BTreeMap<PatchId, usize> = BTreeMap::new();
    for b in &town.buildings {
        *count.entry(house_mesh::filed_in(&town, b, NEAR_LEVEL).unwrap()).or_default() += 1;
    }
    let (id, houses) = count.into_iter().max_by_key(|c| c.1).expect("Silverdale has houses");
    let (anchor, made) = near(&def, &hm, &set, &style, id);
    let bytes: usize = made.values().map(|m| m.vertices.len() * 32 + m.indices.len() * 4).sum();
    let panes = made.get(&Wears::Pane).map_or(0, |m| m.indices.len() / 6);
    println!("[houses] near layer of {}/{}: {houses} houses, {} colours, {panes} dark panes, {:.2} MB", id.depth, id.path, made.len(), bytes as f64 / 1e6);
    assert!(panes > houses * 2 && bytes < houses * 40_000, "{houses} houses, {panes} panes, {bytes} bytes");
    assert!((anchor.length() - def.radius).abs() < 9_000.0);
    // Offsets stay small enough for a millimetre in f32.
    assert!(made.values().flat_map(|m| &m.vertices).all(|v| glam::Vec3::from(v.position).length() < 1_500.0));
}
