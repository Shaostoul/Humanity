//! The map ground's tests (whole-earth-maps.md 5.2 and 5.5, rung 2), run against the SHIPPED home
//! packs (data/maps/packs) through the very surface the player stands on (`DrawnPatchSurface`, the
//! walk oracle, at the two depths the game draws: 13 for a release without the tile tier, 20 with
//! it). They are the shore probe's rules in miniature, so the rig gate's red and green can be seen
//! without booting the game. Each was seen red; the switch or mutation and what it printed are in
//! its comment.

use super::*;
use crate::drawn_surface::fixtures::real_earth;
use crate::drawn_surface::DrawnPatchSurface;
use crate::osm_region::latlon_to_dir_f64;
use crate::planet_chunks::{DetailNoise, ElevationSource};

fn set() -> Arc<MapSet> {
    home_set().expect("the home map packs ship in data/maps/packs")
}

/// The ground (metres above the sea) every `step_m` along a great circle, through the walk oracle
/// at `depth`, with each sample's class from the pack.
fn transect(a: (f64, f64), b: (f64, f64), step_m: f64, depth: u8) -> Vec<(f64, Option<WaterRingKind>)> {
    let (hm, om, def) = real_earth();
    let dn = DetailNoise::new(def.terrain_seed);
    let src = ElevationSource::Heightmap { hm: &hm, detail: &dn, tiles: None, ocean: Some(&om) };
    let s = set();
    let mut surf = DrawnPatchSurface::new(&def, &src, depth).with_map(Some(s.clone()));
    let sea_r = def.radius * crate::planet_surface::displaced_radius_f64_true(&def, def.sea_level.clamp(0.0, 1.0) as f64);
    let (pa, pb) = (latlon_to_dir_f64(a.0, a.1), latlon_to_dir_f64(b.0, b.1));
    let ang = pa.angle_between(pb);
    let n = (ang * def.radius / step_m).ceil() as usize;
    (0..=n)
        .map(|i| {
            let t = i as f64 / n as f64;
            let d = (pa * ((1.0 - t) * ang).sin() + pb * (t * ang).sin()).normalize();
            (surf.radius_at(d) - sea_r, s.class_at(d).and_then(|c| c.0))
        })
        .collect()
}

/// The shore rules on a land-to-water transect: (worst wet sample past 15 m offshore, lowest dry
/// sample past 15 m inland, worst 10 m rise within 60 m of the coast).
fn shore_rules(samples: &[(f64, Option<WaterRingKind>)], step_m: f64) -> (f64, f64, f64) {
    let coast = samples.iter().rposition(|s| s.1.is_none()).expect("the land end is land") as f64 * step_m + step_m * 0.5;
    let (mut wet, mut dry, mut wall) = (f64::MIN, f64::MAX, 0.0f64);
    let k = (10.0 / step_m).round() as usize;
    for (i, s) in samples.iter().enumerate() {
        let at = i as f64 * step_m;
        if at - coast > 15.0 {
            wet = wet.max(s.0);
        }
        if coast - at > 15.0 {
            dry = dry.min(s.0);
        }
        // Going inland is going back along the transect.
        if (at - coast).abs() < 60.0 && i >= k {
            wall = wall.max(samples[i - k].0 - s.0);
        }
    }
    (wet, dry, wall)
}

/// THE WATERFRONT THE OPERATOR REPORTED TWICE (coast-silverdale-waterfront's own transect, 140 m
/// inland to 400 m out on longitude -122.695): water right up to the shore, the ground walking
/// down into it, at both depths the game draws. Seen red 2026-11-09 with the shore band off
/// (`band_on: false`, what `HUMANITY_SHORE_BAND=0` does): GEDTM30's land met ETOPO's seabed raw at
/// the coastline, "depth 13: a sample more than 15 m offshore stands at +0.99 m (a dry harbour)".
#[test]
fn the_silverdale_waterfront_is_wet_dry_and_walks_into_the_water() {
    for depth in [13u8, 20] {
        let s = transect((47.6450, -122.6950), (47.6400, -122.6950), 2.5, depth);
        let (wet, dry, wall) = shore_rules(&s, 2.5);
        println!("[shore] Silverdale waterfront depth {depth}: wettest past 15 m out {wet:+.2} m, driest past 15 m in {dry:+.2} m, steepest 10 m near the coast {wall:.2} m");
        assert!(wet <= -0.3, "depth {depth}: a sample more than 15 m offshore stands at {wet:+.2} m (a dry harbour)");
        assert!(dry >= 0.3, "depth {depth}: a sample more than 15 m inland stands at {dry:+.2} m (a drowned shore)");
        assert!(wall < 2.5, "depth {depth}: the ground rises {wall:.2} m in 10 m at the waterline (a wall)");
    }
}

/// THE OLD BOX EDGE (coast-silverdale-old-edge's meridian, -122.658, along the water across
/// latitude 47.590 where the region rectangle's carve and DEM used to stop; lengthened here to
/// 1.3 km so it also crosses level-12 tile borders, the seams a tile grid could make): one sheet of
/// water with an even bed. The rung 1 build stepped 16 m in 2.5 m at depth 20 (the probe's
/// numbers). Seen red 2026-11-09 with the tile borders' clip edges taken as shoreline
/// (`if true || !r.clip...` in the shore field): "depth 20: the bed rises to +0.90 m" (the shore
/// band drawn along a tile border in the middle of the inlet: the old box edge's seam, reborn).
#[test]
fn the_old_box_edge_is_one_sheet_of_water() {
    let set = set();
    // Where the transect crosses a level-12 tile border (it must, past its first 150 m: the
    // meridian passes about 20 m from a point of land near 47.599, where the shore band rightly
    // rises to the waterline).
    let tile_at = |lat: f64| -> u64 {
        let d = latlon_to_dir_f64(lat, -122.658);
        set.packs.iter().find(|p| p.holds(d)).map(|p| p.descend(d, 12).last().unwrap().0.path).unwrap()
    };
    let crossing = (61..=480).find(|i| tile_at(47.6000 - 0.000025 * *i as f64) != tile_at(47.6000 - 0.000025 * (*i - 1) as f64));
    assert!(crossing.is_some_and(|i| i > 60), "the transect crosses a level-12 tile border past 150 m ({crossing:?})");
    for depth in [13u8, 20] {
        let s = transect((47.6000, -122.6580), (47.5880, -122.6580), 2.5, depth);
        assert!(s.iter().all(|x| x.1 == Some(WaterRingKind::Sea)), "depth {depth}: every sample is the sea");
        let step = s.windows(2).map(|w| (w[1].0 - w[0].0).abs()).fold(0.0, f64::max);
        let high = s.iter().skip(60).map(|x| x.0).fold(f64::MIN, f64::max);
        println!("[shore] old box edge depth {depth}: largest step {step:.3} m, highest bed past 150 m {high:+.2} m");
        assert!(step < 0.5, "depth {depth}: a {step:.2} m step in 2.5 m along the water");
        // The fine mesh is the field: open water stays wet (the coarse one only must not step).
        if depth == 20 {
            assert!(high < -0.3, "depth {depth}: the bed rises to {high:+.2} m");
        }
    }
}

/// A lattice vertex well inland reads the pack's own sample exactly (section 4.2: no
/// interpolation at a vertex). Seen red 2026-11-09 before the vertex snap in `lattice_value`:
/// "inland vertex reads 38.799997 m, the pack says 38.799999 m" (a 27 m cell's barycentric
/// weights carry about 1e-6 of error, so a vertex read 0.9999993 of its own sample).
#[test]
fn a_lattice_vertex_reads_its_sample() {
    let s = set();
    let ps = &s.packs[0];
    let field = ps.shore(&s);
    let t = *ps.descend(latlon_to_dir_f64(47.55, -122.60), 12).last().unwrap();
    let tile = t.0;
    let dirs = crate::map_tiles::tile_lattice(&tile, 64).unwrap();
    let hs = ps.pack.heights(ChunkKind::LandH, 12, tile.path).unwrap();
    let mut checked = 0;
    for (i, d) in dirs.iter().enumerate() {
        if field.nearest(field.plane.to(*d), 650.0).is_some() || field.class(&t, *d).is_some() || i % 7 != 0 {
            continue;
        }
        let g = s.ground(*d, 14).expect("inside the pack");
        assert_eq!(g.h_m, hs[i] as f64, "inland vertex {i} reads {:.6} m, the pack says {:.6} m", g.h_m, hs[i]);
        checked += 1;
    }
    println!("[lattice] {checked} inland vertices of tile {} read their samples", tile.path);
    assert!(checked > 20, "only {checked} inland vertices checked");
}

/// Residency: a tile decoded on use is dropped once no patch has needed it for EVICT_FRAMES
/// frames, and a fresh generation (the reuse switch) starts with nothing decoded. Seen red
/// 2026-11-09 with `evict_if_older` comparing `used + EVICT_FRAMES > frame` (evicting the busy
/// instead of the idle): "a tile the selection still reads stays".
#[test]
fn tiles_leave_when_no_patch_needs_them() {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let packs = load_packs(&[&data.join("maps").join("packs")]);
    let s = MapSet::new(MapLevels::load(&data).unwrap(), packs);
    let d = latlon_to_dir_f64(47.55, -122.60);
    let ps = s.pack_of(d).unwrap();
    assert!(ps.land_h(&s, d, 12).is_some());
    assert!(s.resident() >= 1);
    let tile = ps.descend(d, 14).last().unwrap().0;
    for _ in 0..700 {
        s.tick(std::iter::once(tile));
    }
    assert!(s.resident() >= 1, "a tile the selection still reads stays");
    for _ in 0..700 {
        s.tick(std::iter::empty());
    }
    assert_eq!(s.resident(), 0, "after 700 idle frames {} tile(s) are still decoded", s.resident());
    assert!(ps.land_h(&s, d, 12).is_some());
    assert_eq!(s.fresh_generation().resident(), 0, "a fresh generation decodes everything again");
}

/// Across the border the two home packs share (it runs through Silverdale's old rectangle), the
/// distance to the nearest shore is continuous: each pack's shore index holds only its own tiles'
/// edges, so the reading takes every installed pack within reach. Checked at points 0.6 m either
/// side of the shared edge every 50 m along it. Seen red 2026-11-09 with `nearest_shore` reading
/// only the home pack (the first build of this rung did): "the shore distance jumps 579.6 m across
/// the pack border", a step in the ground wherever a shore lies within reach of the border.
#[test]
fn the_shore_is_continuous_across_a_pack_border() {
    let s = set();
    assert!(s.packs.len() >= 2, "the two home packs ship");
    let (a, b) = (&s.packs[0], &s.packs[1]);
    let shared: Vec<DVec3> = a.corners.iter().copied().filter(|c| b.corners.iter().any(|d| (*c - *d).length() < 1e-12)).collect();
    assert_eq!(shared.len(), 2, "the home packs share an edge");
    let n = a.normals.iter().copied().find(|n| n.dot(shared[0]).abs() < 1e-9 && n.dot(shared[1]).abs() < 1e-9).expect("the shared edge's normal");
    let steps = (shared[0].angle_between(shared[1]) * R / 50.0) as usize;
    let (mut worst, mut near_water) = (0.0f64, 0usize);
    for i in 1..steps {
        let t = i as f64 / steps as f64;
        let m = (shared[0] * (1.0 - t) + shared[1] * t).normalize();
        let (ga, gb) = (s.ground((m + n * 1e-7).normalize(), 20), s.ground((m - n * 1e-7).normalize(), 20));
        let (Some(ga), Some(gb)) = (ga, gb) else { continue };
        if ga.shore_m.abs() < s.levels.shore.reach_m || gb.shore_m.abs() < s.levels.shore.reach_m {
            near_water += 1;
            worst = worst.max((ga.shore_m - gb.shore_m).abs());
        }
    }
    println!("[shore] across the home packs' border: {near_water} points within reach of a shore, the shore distance jumps at most {worst:.2} m");
    assert!(near_water > 10, "only {near_water} border points near a shore: the test measures nothing");
    assert!(worst < 2.0, "the shore distance jumps {worst:.1} m across the pack border");
}

/// Every vertex of the drawn mesh over the open Sound west of Seattle stands under the water, the
/// ones on a level-12 tile border included. Those sit exactly on the edges of the rings cut at that
/// border, whose corners are rounded to OSM's 1e-7 degree integers, and the even-odd test read
/// about half of them as land: the ground there took the land layer (GEDTM30 reads 0 over water),
/// so a ridge rose from 190 m down to the surface along every tile border in the Sound, the
/// straight dark lines with stars at the tile corners in the 5 km capture over Seattle (and the
/// pale stepped streaks near the Silverdale waterfront, where the water is shallow). The vertices
/// here are the 16-segment lattices of the depth-13 patches over a 4.5 by 1.5 km box of open water
/// (ETOPO 150 to 200 m deep, no shore within 600 m). Seen red 2026-11-09 with `EDGE_NUDGE_M` at
/// 0 (the test-as-written before it): "174 of 3060 vertices of the drawn mesh in the open Sound read
/// land or stand within 20 m of the surface; the highest at 47.594045, -122.428793 stands at +0.00 m
/// (None)".
#[test]
fn vertices_on_tile_borders_stand_in_the_water_they_lie_in() {
    let s = set();
    let mut patches = std::collections::BTreeSet::new();
    for i in 0..=15 {
        for j in 0..=5 {
            let d = latlon_to_dir_f64(47.585 + i as f64 * 0.0027, -122.44 + j as f64 * 0.0027);
            patches.insert(crate::map_tiles::tile_containing_dir(d, 13));
        }
    }
    let (mut vertices, mut on_border, mut wrong) = (0usize, 0usize, Vec::new());
    for id in &patches {
        for v in crate::map_tiles::lattice_from_corners(&patch_corners(id), 16).unwrap() {
            let ps = s.packs.iter().find(|p| p.holds(v)).expect("inside a home pack");
            let t12 = *ps.descend(v, 12).last().unwrap();
            if firmness(&t12.1, v).abs() < 1e-12 {
                on_border += 1;
            }
            let g = s.ground(v, 13).expect("inside the pack");
            vertices += 1;
            if g.water != Some(WaterRingKind::Sea) || g.h_m > -20.0 {
                wrong.push((v, g.h_m, g.water));
            }
        }
    }
    println!("[border] {} depth-13 patches, {vertices} vertices ({on_border} on a level-12 tile border), {} read land or shallower than 20 m", patches.len(), wrong.len());
    assert!(on_border > 50, "only {on_border} vertices on a tile border: the test measures nothing");
    if let Some((v, h, w)) = wrong.iter().copied().max_by(|a, b| a.1.total_cmp(&b.1)) {
        let (lat, lon) = crate::osm_region::dir_to_latlon_f64(v);
        panic!("{} of {vertices} vertices of the drawn mesh in the open Sound read land or stand within 20 m of the surface; the highest at {lat:.6}, {lon:.6} stands at {h:+.2} m ({w:?})", wrong.len());
    }
}

/// Where ground is missing, the pack's own fades out toward it without a step: 0 all over an OPEN
/// tile (one with no land heights) and along an edge whose neighbor is not installed, whole two
/// tiles further in, and the same from both sides of an edge two packs share. The two packs here
/// hold the directory only (a byte a tile): the weights ask which tiles there are, never the heights.
#[test]
fn ground_fades_out_toward_missing_tiles() {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let levels = MapLevels::load(&data).unwrap();
    let (finest, home) = (levels.finest(), set());
    let (a, b) = (home.packs[0].id, home.packs[1].id);
    let shared: Vec<DVec3> = home.packs[0].corners.iter().copied().filter(|c| home.packs[1].corners.iter().any(|d| (*c - *d).length() < 1e-12)).collect();
    let middle = ((shared[0] + shared[1]) * 0.5).normalize();
    let normal = shared[0].cross(shared[1]).normalize();
    // Open: a tile in the middle of the first pack, and one on the shared edge's first pack side.
    let c = crate::planet_chunks::patch_corners(&a);
    let centre = (c[0] + c[1] + c[2]).normalize();
    let inward = if (centre - middle).dot(normal) > 0.0 { normal } else { -normal };
    let at_edge = (middle + inward * 300.0 / R).normalize();
    let open: Vec<u64> = [centre, at_edge].iter().map(|d| crate::map_tiles::tile_containing_dir(*d, finest).path).collect();
    let pack = |id: crate::planet_chunks::PatchId, open: &[u64]| {
        let mut w = crate::map_pack::PackWriter::new();
        for t in crate::map_tiles::descendants_at(id, finest).into_iter().filter(|t| !open.contains(&t.path)) {
            w.add(crate::map_pack::ChunkKind::LandH, finest, t.path, vec![0]);
        }
        let mut m = home.packs[0].pack.manifest.clone();
        m.tile = (id.face, id.depth, id.path);
        m.build_id = w.content_hash();
        (Arc::new(Pack::open(w.finish(&m).unwrap()).unwrap()), format!("{}", id.path))
    };
    let s = MapSet::new(levels, vec![pack(a, &open), pack(b, &[])]);
    let weight = |d: DVec3| s.pack_of(d).map(|p| p.edge_weight(d));
    for d in [centre, at_edge] {
        assert_eq!(weight(d), Some(0.0), "an open tile shows none of the pack's ground");
    }
    let tile_m = s.packs[0].corners[0].angle_between(s.packs[0].corners[1]) * R / (1u64 << (finest - a.depth)) as f64;
    // Along the shared edge, away from the hole: whole ground, and the same from both sides.
    let (mut worst, mut lowest) = (0.0f64, 1.0f64);
    let steps = 4000;
    for i in 1..steps {
        let t = i as f64 / steps as f64;
        let m = (shared[0] * (1.0 - t) + shared[1] * t).normalize();
        let (x, y) = (weight((m + inward * 1e-7).normalize()).unwrap(), weight((m - inward * 1e-7).normalize()).unwrap());
        worst = worst.max((x - y).abs());
        lowest = lowest.min(x);
        if (0.1..0.4).contains(&t) {
            assert!(x > 0.999, "an edge both of whose packs are installed shows their ground whole: {x} at {t}");
        }
    }
    assert!(worst < 0.01, "the ground's weight jumps {worst:.3} across the edge the two packs share");
    assert_eq!(lowest, 0.0, "the hole beside the shared edge reaches it");
    // Straight across both packs, over the hole in the middle: never a step, and whole in between.
    let ends = [(centre - inward * 1.2 * centre.angle_between(middle)).normalize(), (middle - inward * 60_000.0 / R).normalize()];
    let len = ends[0].angle_between(ends[1]) * R;
    let n = (len / 10.0) as usize;
    let (mut last, mut steepest, mut most) = (None::<f64>, 0.0f64, 0.0f64);
    for i in 0..=n {
        let t = i as f64 / n as f64;
        let w = weight((ends[0] * (1.0 - t) + ends[1] * t).normalize()).unwrap_or(0.0);
        if let Some(l) = last {
            steepest = steepest.max((w - l).abs());
        }
        (last, most) = (Some(w), most.max(w));
    }
    println!("[edge] {:.0} km across two packs: the weight changes at most {steepest:.4} in 10 m", len / 1000.0);
    assert_eq!(most, 1.0, "the pack's ground shows whole away from its gaps");
    // Two tiles of fade, smoothstep's steepest slope 1.5, a tile's height sqrt(3)/2 of its edge.
    let limit = 10.0 * 1.5 / (2.0 * tile_m * 0.7);
    assert!(steepest < limit, "a step in the ground: the weight changes {steepest:.4} in 10 m (at most {limit:.4})");
}

/// Past the band beside a lake or a river the ground is the survey's own, however far below the
/// water it lies. SEEN RED 2026-12-27 with the sea's release grade for every water, 1 m in 20 over
/// 600 m: "the ground at (47.6689, -123.1452) is held 327.7 m over the survey's, 3524 of 85487 places over
/// 5 m" (the Olympic Mountains).
#[test]
fn the_land_below_a_lake_keeps_its_own_height() {
    let s = set();
    let (finest, sh) = (s.levels.finest(), &s.levels.shore);
    let (mut beside, mut lifted, mut most) = (0, 0, (0.0f64, DVec3::X));
    for ps in &s.packs {
        let field = ps.shore(&s);
        for t in crate::map_tiles::descendants_at(ps.id, finest) {
            for d in crate::map_tiles::tile_lattice(&t, 8).unwrap() {
                if s.nearest_shore(ps, &field, d, sh.reach_m).is_none_or(|n| n.sea || n.dist <= 150.0) {
                    continue;
                }
                let Some(g) = s.ground_without_beds(d, 20).filter(|g| g.water.is_none() && g.weight >= 1.0) else { continue };
                let up = g.h_m - s.raw_land_m(d).unwrap().0;
                beside += 1;
                lifted += (up > 5.0) as usize;
                if up > most.0 {
                    most = (up, d);
                }
            }
        }
    }
    let at = crate::osm_region::dir_to_latlon_f64(most.1);
    println!("[lakes] {beside} places 150 to 600 m from a lake or a river: {lifted} lifted over 5 m, at most {:.1} m at {at:?}", most.0);
    assert!(beside > 10_000, "only {beside} places looked at");
    assert!(most.0 < 5.0, "the ground at {at:?} is held {:.1} m over the survey's, {lifted} of {beside} places over 5 m", most.0);
}

/// A strait 120 m wide is as deep as the soundings of its own tile say; without them the ground takes the
/// coarse sea floor's word, which knows no strait. SEEN RED 2026-12-27 with every sounding blended in
/// over 460 m: its middle, 12 m deep by its soundings, stood at -2.1 m.
#[test]
fn a_narrow_strait_is_as_deep_as_its_soundings() {
    use crate::map_pack::{encode_lattice, encode_water, ChunkKind, PackWriter, WaterRing};
    let levels = MapLevels::load(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).unwrap();
    let (finest, home) = (levels.finest(), set());
    let id = home.packs[0].id;
    let flat = |m: i32| encode_lattice(&vec![m * 10; crate::map_tiles::lattice_len(levels.lattice_segments)]);
    let mid = |c: [DVec3; 3]| (c[0] + c[1] + c[2]).normalize();
    // Two tiles, each with its strait north to south: the first with soundings, the second without.
    let centre = mid(crate::planet_chunks::patch_corners(&id));
    let away = (centre + centre.any_orthonormal_vector() * 10_000.0 / R).normalize();
    let tiles = [centre, away].map(|d| crate::map_tiles::tile_containing_dir(d, finest));
    let mut w = PackWriter::new();
    for t in crate::map_tiles::descendants_at(id, finest) {
        w.add(ChunkKind::LandH, finest, t.path, flat(5));
    }
    for t in crate::map_tiles::descendants_at(id, 9) {
        w.add(ChunkKind::SeaH, 9, t.path, flat(-1));
    }
    w.add(ChunkKind::SeaH, finest, tiles[0].path, flat(-12));
    let straits = tiles.map(|t| mid(crate::planet_chunks::patch_corners(&t)));
    for (t, d) in tiles.iter().zip(straits) {
        let (lat, lon) = crate::osm_region::dir_to_latlon_f64(d);
        let (y, x) = (300.0 / 111_195.0, 60.0 / 111_195.0 / lat.to_radians().cos());
        let at = |a: f64, b: f64| (((lat + a) * 1e7) as i32, ((lon + b) * 1e7) as i32);
        let points = vec![at(-y, -x), at(-y, x), at(y, x), at(y, -x)];
        w.add(ChunkKind::Water, finest, t.path, encode_water(&[WaterRing { kind: WaterRingKind::Sea, feature: 0, name: None, clip: vec![false; 4], points }]));
    }
    let mut m = home.packs[0].pack.manifest.clone();
    m.build_id = w.content_hash();
    let s = MapSet::new(levels, vec![(Arc::new(Pack::open(w.finish(&m).unwrap()).unwrap()), "strait".into())]);
    let [sounded, coarse] = straits.map(|d| s.ground_without_beds(d, 20).expect("ground").h_m);
    assert!((sounded + 12.0).abs() < 0.5, "the middle of a strait 12 m deep by its soundings stands at {sounded:.1} m");
    assert!((-2.0..0.0).contains(&coarse), "with the coarse floor alone, 1 m under water: {coarse:.1} m");
}

/// A river's surface follows its valley down: along the river of the home packs that falls the most,
/// the drawn sheet falls with the land and never stands over the bank it lies in, and the ground
/// under it is under it. One flat surface a pack (the rule before 2026-12-26: the lowest shore point)
/// would have laid a river from Mount Rainier hundreds of metres down a trench.
#[test]
fn a_river_falls_with_its_valley() {
    let s = set();
    let finest = s.levels.finest();
    // Every river ring of the home packs: its surfaces, and the land at the same points.
    let mut seen: HashMap<u64, (f64, f64, String)> = HashMap::new();
    for ps in &s.packs {
        for t in crate::map_tiles::descendants_at(ps.id, finest) {
            for w in ps.pack.water(t.path).unwrap_or_default().iter().filter(|w| w.kind == WaterRingKind::River) {
                let c = crate::planet_chunks::patch_corners(&t);
                let centre = (c[0] + c[1] + c[2]).normalize();
                let Some(sheet) = s.sheet_m(centre, w) else { continue };
                assert_eq!(sheet.len(), w.points.len(), "a surface for every point of the ring");
                for (h, p) in sheet.iter().zip(&w.points) {
                    let d = e7_to_dir(p.0, p.1);
                    let land = s.raw_land_m(d).map_or(f64::MAX, |l| l.0);
                    assert!(*h <= land.max(0.5) + 1e-6, "the river stands {:.2} m over its bank at {p:?}", h - land);
                    let e = seen.entry(w.feature).or_insert((f64::MAX, f64::MIN, w.name.clone().unwrap_or_default()));
                    (e.0, e.1) = (e.0.min(*h), e.1.max(*h));
                }
            }
        }
    }
    let (lo, hi, name) = seen.values().max_by(|a, b| (a.1 - a.0).total_cmp(&(b.1 - b.0))).expect("the home packs hold a river");
    let fall = hi - lo;
    println!("[river] {} rivers in the home packs; the one that falls most, {name:?}, falls {fall:.1} m", seen.len());
    assert!(fall > 5.0, "every river lies flat: the one that falls most falls {fall:.2} m");
}
