//! `map_houses`: the windows' light by the sun's height, and the near and close layers' houses.

use super::*;
use humanity_terrain::houses::Part;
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
    for p in [&s.walls, &s.roofs, &s.trims, &s.doors, &s.big_walls, &s.big_roofs].into_iter().chain(s.parts.values()).flatten() {
        assert_eq!(looks.of(&p.look).material, p.look);
    }
}

/// Silverdale's fullest triangles: their houses have their windows and their yards, and what each layer costs.
#[test]
fn a_triangle_of_silverdale_has_its_windows() {
    let set = humanity_terrain::map_ground::home_set().expect("the home packs ship");
    let (hm, _om, def) = humanity_terrain::drawn_surface::fixtures::real_earth();
    let style = Style::load(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).unwrap();
    let tile = tile_containing_dir(osm_region::latlon_to_dir_f64(47.6445, -122.6950), set.levels.finest());
    let (lat, lon) = osm_region::dir_to_latlon_f64(centre(&tile));
    let town = osm_region::region_from_pack(set.pack_with(&tile).unwrap(), &[tile], "", lat, lon, 1_000.0, 1_000.0, &|_| None);
    // What a house of a layer may cost at the most, bytes.
    for (ring, most) in RINGS.iter().zip([60_000, 90_000]) {
        let mut count: BTreeMap<PatchId, usize> = BTreeMap::new();
        for b in &town.buildings {
            *count.entry(house_mesh::filed_in(&town, b, ring.level).unwrap()).or_default() += 1;
        }
        let (id, houses) = count.into_iter().max_by_key(|c| c.1).expect("Silverdale has houses");
        let began = std::time::Instant::now();
        let (anchor, layer) = near(&def, &hm, &set, &style, id);
        let made = layer.meshes;
        let ms = began.elapsed().as_secs_f64() * 1e3;
        let bytes: usize = made.values().map(|m| m.vertices.len() * 32 + m.indices.len() * 4).sum();
        let of = |which: fn(&Wears) -> bool| made.iter().filter(|m| which(m.0)).map(|m| m.1.indices.len() / 6).sum::<usize>();
        let (panes, yards) = (of(|w| *w == Wears::Pane), of(|w| matches!(w, Wears::Part(Part::Drive | Part::Fence | Part::Hedge | Part::Shrub, _))));
        let streets = of(|w| matches!(w, Wears::Part(Part::Curb | Part::Path | Part::White | Part::Yellow, _)));
        println!("[houses] {:?} layer of {}/{}: {houses} houses, {} colours, {panes} dark panes, {yards} faces round them, {streets} on the streets, {} street lamps, {:.2} MB, {ms:.0} ms", ring.which, id.depth, id.path, made.len(), layer.lamps.len(), bytes as f64 / 1e6);
        assert!(yards > houses && bytes < houses * most, "{houses} houses, {yards} faces round them, {bytes} bytes");
        assert!(ring.which == Which::Close || panes > houses * 2 && streets > 200 && !layer.lamps.is_empty(), "{houses} houses, {panes} panes, {streets} faces on the streets");
        assert!((anchor.length() - def.radius).abs() < 9_000.0);
        // Offsets stay small enough for a millimetre in f32.
        assert!(made.values().flat_map(|m| &m.vertices).all(|v| glam::Vec3::from(v.position).length() < 1_500.0));
    }
}

/// A house at the edge of a tile finds its street and its neighbours in the next one.
#[test]
fn the_tiles_round_a_triangle_are_read_too() {
    let level = 12;
    let d = osm_region::latlon_to_dir_f64(47.6445, -122.6950);
    for ring in &RINGS {
        let id = tile_containing_dir(d, ring.level);
        let tiles = tiles_round(&id, level, 6_371_000.0);
        assert!(tiles.contains(&ancestor_at(id, level).unwrap()) && tiles.len() <= 6, "{tiles:?}");
        for c in humanity_terrain::planet_chunks::patch_corners(&id) {
            assert!(tiles.contains(&tile_containing_dir((c * 1.0001 - centre(&id) * 0.0001).normalize(), level)), "{ring_level}: a corner's tile", ring_level = ring.level);
        }
    }
}

/// The streets come nearer as you rise, stay where they are on the screen, and lie as they lie for one who stands on them.
#[test]
fn streets_come_nearer_only_from_above() {
    let eye = DVec3::new(3.0, 1.0, -2.0);
    let v = |over_m: f64| View { cam_local: eye, render_off: DVec3::ZERO, rot: DQuat::IDENTITY, rotation: glam::Quat::IDENTITY, over_m };
    let (at, corner) = (DVec3::new(40.0, -44.0, 60.0), glam::Vec3::new(12.0, 0.5, -30.0));
    assert_eq!(v(1.7).street(at), (at.as_vec3(), glam::Vec3::ONE));
    for (over_m, wins) in [(45.0, 0.45), (100.0, 1.0), (3_000.0, 1.2)] {
        let (position, scale) = v(over_m).street(at);
        let (from, to) = (at + corner.as_dvec3() - eye, (position + scale * corner).as_dvec3() - eye);
        assert!((from.normalize() - to.normalize()).length() < 1e-6, "it moves on the screen");
        assert!((over_m * (1.0 - to.length() / from.length()) - wins).abs() < 0.01 * wins, "from {over_m} m");
    }
}
