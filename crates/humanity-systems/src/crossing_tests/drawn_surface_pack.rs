//! From terrain/drawn_surface_pack_tests.rs (BUG-156): the player's feet inside a map pack, stood by
//! the simulation's walk clamp (`surface_walk`) on the ground the terrain draws, inside the home map
//! pack (whole-Earth maps rung 2). The fixtures stay with terrain's tests
//! (`drawn_surface::pack_tests`), which share them.

use humanity_core::ecs::components::EYE_HEIGHT_M;
use crate::surface_walk::{rest_radius, walk_ground_radius, DRAWN_CLEARANCE_M};
use humanity_terrain::drawn_surface::fixtures::{home_map, probe_grid, real_earth, Meshes};
use humanity_terrain::planet_chunks::{drawn_elevation_normalized, DetailNoise, ElevationSource};
use humanity_terrain::map_ground::{self, PublishedForTest};
use std::collections::HashMap;

/// The player's feet, the third client of the same sampler: standing on the
/// park's slope, the eye rests one body height above the ground drawn
/// under it (the walk clamp's own chain: walk_ground_radius, then
/// rest_radius), not above the coarse grid the pack replaced.
#[test]
fn the_player_stands_on_the_drawn_ground_inside_a_map_pack() {
    let (hm, om, def) = real_earth();
    let dn = DetailNoise::new(def.terrain_seed);
    let src = ElevationSource::Heightmap { hm: &hm, detail: &dn, tiles: None, ocean: Some(&om) };
    let _published = PublishedForTest::publish(home_map());
    let mut meshes = Meshes { def: &def, src: &src, built: HashMap::new() };
    let want = EYE_HEIGHT_M + DRAWN_CLEARANCE_M;
    let (mut worst, mut n) = (0.0f64, 0usize);
    let mut stood = Vec::new();
    for depth in [17u8, 20] {
        for dir in probe_grid().into_iter().step_by(4) {
            let Some(mesh_r) = meshes.ground(dir, depth) else { continue };
            // The field sample the engine feeds in as the fallback (it is not
            // the reference while standing on drawn ground).
            let e = drawn_elevation_normalized(&hm, &def, &dn, None, dir);
            let field_r = def.radius * humanity_terrain::planet_surface::displaced_radius_f64_true(&def, e as f64);
            let (g, clearance) =
                walk_ground_radius(field_r, Some(&def), Some(&hm), Some(&dn), None, Some(&om), depth, 0.0, dir);
            let eye_above = rest_radius(g, EYE_HEIGHT_M, clearance) - mesh_r;
            worst = worst.max((eye_above - want).abs());
            n += 1;
            stood.push((dir, depth, mesh_r));
        }
    }
    println!("[pack eye] {n} stands, worst |eye above drawn ground - {want}| {worst:.3} m");
    assert!(n >= 40, "only {n} stands landed on a built patch");
    assert!(
        worst < 0.02,
        "standing in the shore park the eye is {worst:.2} m away from one body height above the drawn \
         ground: the walk clamp stands the player on a surface the map pack replaced"
    );
    // The registry really is what moved it (a check that could not fail
    // would be worth nothing): the same chain with the packs withdrawn
    // stands somewhere else, by the most at any of the stands above, as the
    // drawn surface's own test measures it. Their drawn ground was read BEFORE
    // the withdrawal, since a patch built after it would be without the pack too.
    map_ground::clear();
    let mut control = 0.0f64;
    for (dir, depth, mesh_r) in stood {
        let e = drawn_elevation_normalized(&hm, &def, &dn, None, dir);
        let field_r = def.radius * humanity_terrain::planet_surface::displaced_radius_f64_true(&def, e as f64);
        let (g, _) = walk_ground_radius(field_r, Some(&def), Some(&hm), Some(&dn), None, Some(&om), depth, 0.0, dir);
        control = control.max((g - mesh_r).abs());
    }
    assert!(
        control > 2.0,
        "without the pack the walk ground is at most {control:.2} m from the drawn ground: this place no \
         longer tests the pack"
    );
}
