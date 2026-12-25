//! THE WATER SHELL's own patch meshes: the sea sphere, tessellated and
//! skirted by the same quadtree the ground uses, but built by different rules.
//!
//! Extracted VERBATIM from `terrain::planet_chunks` (2026-09-19) under the
//! file-size ratchet, which planet_chunks.rs had outgrown at 4,878 lines
//! against a 4,820 budget.
//!
//! WHY THIS IS THE CLUSTER. planet_chunks is the quadtree: patch identity,
//! culling, the per-frame LOD selection, the ground mesh, the runtime cache.
//! The water shell BORROWS all of that and then builds something else
//! entirely - a mesh at exactly `def.radius` with spherical normals and no
//! elevation, present only where the connected-ocean mask says water, and
//! carrying no vegetation. Three builders and a band, and nothing in the
//! ground path calls any of them.
//!
//! The three rules that make water different from ground, kept together here
//! so they are read together:
//!   * THE MESH IS UNDISPLACED. The type-16 material's vertex stage adds the
//!     analytic wave height on the GPU, and the CPU physics twin
//!     (`terrain::ocean_waves`) adds the same height from the same formula, so
//!     drawn == sampled. Baking crests into the mesh would break that.
//!   * THE BAND IS CONSERVATIVE. `water_band` has to cover the worst-case
//!     wind-driven crest (`MAX_SEA_HEIGHT_M`), not the trains' amplitude,
//!     because it is a CULLING bound: over-estimating costs a little less
//!     culling, under-estimating culls a patch the shader then displaces into
//!     view.
//!   * AN ALL-LAND PATCH RETURNS None, and the driver caches that miss so
//!     selection stops asking. The shell genuinely has no geometry there.
//!
//! Declared as a `#[path]` CHILD of `planet_chunks`, the way `near_trees` is,
//! so one `use super::*` brings in `RadialBand`, `PatchId`, `PatchMesh`,
//! `SKIRT_MAX_M` and the rest, and the parent's `pub use` keeps every
//! `chunks::water_band` / `chunks::build_water_patch_mesh_at` /
//! `chunks::WATER_MAX_LEAVES` call in `engine/frame_water.rs` resolving
//! unchanged. terrain/mod.rs needed no edit.
//!
//! THE ONLY TEXT THAT CHANGED in the move, and it is worth knowing about:
//! two `super::ocean_mask::OceanMask` parameter types became
//! `crate::ocean_mask::OceanMask`. `super` used to mean `terrain`;
//! from a child of `planet_chunks` it means `planet_chunks`. Everything else
//! is byte-identical to what it replaced.

use super::*;

/// Water-shell patch cap. History: 14 (~38 m verts - only km swells were
/// meshable, the "flat 2D shape" report); 17 (v0.957, ~4.8 m - the 18-50 m
/// chop became real); 20 (v0.964, operator: "I imagine we wouldn't need
/// resolution for water any lower than 0.1m... maybe 0.5m") = ~0.6 m
/// vertices right at the eye, so even the 6 m ripple train is true
/// geometry at the waterline. Selection stays pixel-driven, so the deep
/// tiers exist only within tens of metres of the camera - the far ocean
/// costs exactly what it did.
pub const WATER_MAX_PATCH_DEPTH: u8 = 20;

/// Divisor that packs a water patch's vertex spacing into the vertex blue
/// channel (which `pack_color_to_uv` clamps to 0..1 and forwards as `uv.y`).
/// 65536 m covers the coarsest water leaf ever drawn (depth 3 = ~52 km cells
/// clamp to 1.0, and anything that coarse is gated off entirely anyway).
/// LOCKSTEP with `WATER_CELL_CODE_SCALE` in 00-bindings-vertex.wgsl.
pub const WATER_CELL_CODE_SCALE: f32 = 65536.0;

/// Water-shell leaf budget: six deeper tiers need more near-camera
/// leaves; MAX_OBJECTS is 16384 today, so 512 is still a small slice.
///
/// v0.1048: 512 -> 1024. With the water error floor added alongside (see
/// the wparams split_px in lib.rs) this is headroom for a high eye over open
/// ocean, where the visible sea area - and so the leaf demand - grows with
/// altitude; 512 covered a 3 m eye but not a 13 m one.
///
/// MEASURED, v0.1045: at 512 the ocean genuinely runs ~1.5 LOD levels
/// COARSER than the pixel-error target (the split heap hits the cap and
/// cuts every request above ~11-14 px of error instead of the 4.6 px the
/// selector asks for), so cross-LOD borders carry a bigger wave-height
/// mismatch than the selector intends. Raising this to 2048 was tried and
/// REVERTED: at a grazing dusk vantage it cost ~26 ms/frame (34 -> 60 ms)
/// and changed nothing visible, because the artifact it was meant to fix
/// (the operator's flat pale tiles) was the BACKSTOP's mismatched shading,
/// not coverage - see the type-16 backstop branch in 90-fragment-main.wgsl.
/// If the residual dusk seam ever needs attacking, make this a Settings
/// slider like terrain_patch_budget rather than raising the default.
pub const WATER_MAX_LEAVES: usize = 1024;

/// From cells this wide on a point is told how much of what lies round it is sea (`sea_share`). LOCKSTEP with
/// `sea_painted` in 90-fragment-main.wgsl, which goes by the depth alone up to here.
const SHARE_FROM_CELL_M: f64 = 100.0;

/// How many spots a side `sea_share` asks.
const SHARE_SPOTS: i32 = 4;

/// How much of what lies round `dir` is sea, 0 to 1: the share of `SHARE_SPOTS` times `SHARE_SPOTS` spots that are
/// `wet`, on a square as wide as the patch's cells (`cell`, in radii). Its sides run east and north, so two patches of
/// a level make the same of a point they share. Where its middle and its corners agree the rest is not asked.
fn sea_share(dir: DVec3, cell: f64, wet: impl Fn(DVec3) -> bool) -> f32 {
    let pole = if dir.y.abs() < 0.99 { DVec3::Y } else { DVec3::X };
    let east = pole.cross(dir).normalize() * cell;
    let north = dir.cross(east);
    let off = |i: i32| (f64::from(2 * i + 1) / f64::from(2 * SHARE_SPOTS)) - 0.5;
    let at = |i: i32, j: i32| wet((dir + east * off(i) + north * off(j)).normalize());
    let last = SHARE_SPOTS - 1;
    let first = at(0, 0);
    if [at(0, last), at(last, 0), at(last, last), wet(dir)].iter().all(|w| *w == first) {
        return if first { 1.0 } else { 0.0 };
    }
    let wet = (0..SHARE_SPOTS * SHARE_SPOTS).filter(|k| at(k % SHARE_SPOTS, k / SHARE_SPOTS)).count();
    wet as f32 / (SHARE_SPOTS * SHARE_SPOTS) as f32
}

/// What one patch of the sea takes on the graphics card: its points (their lists of triangles are shared).
pub const WATER_PATCH_BYTES: usize = crate::sea_borders::POINTS * 32;

/// Conservative radial band for water-shell selection/culling: the sea
/// sphere plus the worst-case analytic wave height either way (the vertex
/// shader displaces within this envelope), plus skirt + slop.
pub fn water_band(radius_m: f64) -> RadialBand {
    // v0.1051: the real waves' crest scales with wind (up to ~10 m), so this
    // CULLING bound must cover the worst case, not the trains' 3.1 m. It is a
    // conservative bound only - over-estimating costs a little less culling.
    let wave = crate::ocean_waves::MAX_SEA_HEIGHT_M as f64;
    RadialBand {
        min_r_m: radius_m - wave - SKIRT_MAX_M - 1.0,
        max_r_m: radius_m + wave + 1.0,
    }
}

/// Build one WATER-SHELL patch (v0.876 real-water Stage 1): the flat sea
/// sphere at exactly `def.radius`, only where the connected-ocean mask says
/// water. Returns None for all-land patches (the shell simply has no
/// geometry there -- the driver caches the miss so selection stops asking).
/// Faces are water-style (spherical normals); the type-16 material's vertex
/// stage displaces by the analytic wave height and its fragment stage draws
/// the Fresnel sky mirror + sun glitter, so the MESH stays the undisplaced
/// sphere -- the CPU physics twin (terrain::ocean_waves) adds the same
/// height analytically and drawn == sampled holds.
pub fn build_water_patch_mesh(
    def: &PlanetDef,
    ocean: &crate::ocean_mask::OceanMask,
    hm: Option<&PlanetHeightmap>,
    id: &PatchId,
) -> Option<PatchMesh> {
    build_water_patch_mesh_at(def, ocean, hm, id, 0.0)
}

/// `lift_offset_m` lowers (negative) or raises the shell radius relative to
/// the standard SURFACE_LIFT sphere (the calm layer under the waves).
///
/// The mesh is the patch's own points, each once, with the triangles it is drawn with while its neighbours are
/// as fine as itself. In the normal's place a point carries where it is on the patch (`sea_borders::mark`; the
/// sea's own normal follows from its place), which is what the vertex step and `Renderer::join_sea` go by, and
/// how much of the cell round it is sea (`sea_share`), by which a coarse patch is painted up to its coasts.
pub fn build_water_patch_mesh_at(
    def: &PlanetDef,
    ocean: &crate::ocean_mask::OceanMask,
    hm: Option<&PlanetHeightmap>,
    id: &PatchId,
    lift_offset_m: f64,
) -> Option<PatchMesh> {
    let n = PATCH_TESS;
    let corners = patch_corners(id);
    let radius_m =
        def.radius + crate::ocean_waves::SURFACE_LIFT_M as f64 + lift_offset_m;
    let anchor = (corners[0] + corners[1] + corners[2]).normalize() * radius_m;

    // Same bit-identical border walk as the terrain builder (commutative
    // f64 midpoint math), so same-depth water neighbors share borders.
    // The map packs' sea (OSM's coastline, map_ground, rung 2) extends
    // coverage into inlets the 5.56 km ocean mask misses: one snapshot per patch.
    let map = crate::map_ground::snapshot();
    let region_sea = |dir: DVec3| -> f32 { map.as_ref().map_or(0.0, |m| m.sea_weight(dir)) };
    let vert_count = ((n + 1) * (n + 2) / 2) as usize;
    let mut dirs: Vec<DVec3> = Vec::with_capacity(vert_count);
    let mut any_ocean = false;
    for r in 0..=n {
        for c in 0..=r {
            let w0 = (n - r) as f64;
            let w1 = (r - c) as f64;
            let w2 = c as f64;
            let dir = (corners[0] * w0 + corners[1] * w1 + corners[2] * w2).normalize();
            // DILATED coverage test (v0.1056): the mask's 5.56 km cells are
            // 12x coarser than the seabed actually drawn, so an undilated test
            // clipped the shell along mask-cell edges and left kilometre-wide
            // strips of drawn-underwater seabed bare. The per-vertex depth
            // feather trims the shell back to the real waterline, so being
            // generous here costs nothing but closes those strips.
            if ocean.is_ocean_near(dir.as_vec3()) || region_sea(dir) > 0.0 {
                any_ocean = true;
            }
            dirs.push(dir);
        }
    }
    if !any_ocean {
        return None;
    }
    let offsets: Vec<glam::Vec3> = dirs
        .iter()
        .map(|d| ((*d * radius_m) - anchor).as_vec3())
        .collect();

    // Per-vertex WATER DEPTH baked into the color transport (v0.917,
    // shoreline increment): the builder already knows the seafloor from
    // the heightmap, so the shader gets a smooth interpolated depth field
    // with zero runtime cost - no depth-texture pass needed. Encoding:
    // color r/g carry depth in decimetres as (hi, lo) bytes; the packed
    // UV then equals water_bit + depth_dm, and LINEAR interpolation of
    // that scalar across a triangle IS linear depth interpolation.
    // Without a heightmap every vertex reads 30 m (open-deep default).
    let depth_color = |dir: DVec3| -> [f32; 3] {
        // sample_meters is real elevation relative to sea level, so depth
        // below the surface is simply its negation. Inside a map pack the
        // pack's own ground decides (the shore band's seabed, 0 on land), so
        // the shader's shoreline feather trims the shell exactly where that
        // ground meets the sea.
        let base_depth = hm
            .map(|h| (-h.sample_meters(dir.as_vec3())).max(0.0))
            .unwrap_or(300.0);
        let depth_m = map.as_ref().and_then(|m| m.sea_depth_m(dir)).unwrap_or(base_depth);
        let dm = (depth_m * 10.0).clamp(0.0, 65535.0) as u32;
        [((dm >> 8) & 255) as f32 / 255.0, (dm & 255) as f32 / 255.0, 0.0]
    };
    // CELL SIZE baked into the free blue channel (v0.1049 - the far-field
    // facets). The wave fades are Nyquist gates written in DISTANCE: each
    // train dies at 60 * lambda because the vertex spacing there is assumed
    // to be ~dist/325 (screen-error LOD at split_px 4), which lands the
    // fade at cell ~ lambda/5.4. But the water shell's leaf budget SATURATES
    // (measured [WaterDiag] at 700 m: coarsest drawn leaf carries 38-60 px of
    // error against a 4 px target), so the real spacing out there is 10-15x
    // coarser than the fade assumes: the shader keeps displacing waves the
    // mesh cannot represent, and 16 verts spanning hundreds of metres draw a
    // wave field as big randomly-tilted facets. That is the operator's
    // "flat triangles... only the very furthest", and why ascending makes it
    // worse (a higher eye sees more sea, so the budget cuts coarser).
    // Telling the spacing instead of assuming it makes the same gate
    // correct at any budget. color.b -> uv.y (pack_color_to_uv keeps it as a
    // plain float, and water always wrote 0 there). It is the level's, not the patch's own: a patch
    // of the next level has exactly half of it, so what two patches make of one point is the same.
    let cell_code = (vertex_spacing_m(id.depth, radius_m) as f32 / WATER_CELL_CODE_SCALE).min(1.0);
    let depth_colors: Vec<[f32; 3]> = dirs
        .iter()
        .map(|d| {
            let mut c = depth_color(*d);
            c[2] = cell_code;
            c
        })
        .collect();
    // How much of the cell round each point is sea (BUG-NEW-9). A finer patch is painted by its depth and does not ask.
    let cell_m = vertex_spacing_m(id.depth, radius_m);
    let wet = |d: DVec3| -> bool {
        let (lat, lon) = crate::planet_heightmap::dir_to_latlon_deg(d.as_vec3());
        // The sea floor's own zero line, which is smooth, kept to the sea by the mask: dry land may lie under the sea's height.
        hm.map_or_else(|| ocean.is_ocean_latlon(lat, lon), |h| h.sample_meters_latlon(lat, lon) < 0.0 && ocean.is_ocean_near_latlon(lat, lon))
    };
    let shares: Vec<f32> = dirs.iter().map(|d| if cell_m < SHARE_FROM_CELL_M { 1.0 } else { sea_share(*d, cell_m / radius_m, wet) }).collect();
    let vertices: Vec<SurfaceVertexData> = (0..=n)
        .flat_map(|r| (0..=r).map(move |c| (r, c)))
        .map(|(r, c)| SurfaceVertexData {
            position: offsets[grid_idx(r, c)].to_array(),
            normal: [f32::from(crate::sea_borders::mark(r, c)), shares[grid_idx(r, c)], 0.0],
            color: depth_colors[grid_idx(r, c)],
            water: true,
            tree_card: false,
        })
        .collect();
    let indices = crate::sea_borders::triangles([0; 3]);

    // NO skirts on water (v0.878.2, operator: visible triangle seams across
    // the whole ocean). The shell draws in the TRANSPARENT pass (no depth
    // write), so a skirt wall behind the surface blend-stacks along every
    // patch border - each border became a darker seam line. None are needed: neighbours share every
    // point of their edge (sea_borders.rs).

    Some(PatchMesh {
        mesh: SurfaceMeshData { vertices, indices },
        anchor,
        // Water shells never carry tree cards.
        tree_density: 0.0,
        card_trees: 0,
        band: water_band(radius_m),
    })
}

#[cfg(test)]
mod tests {
    use super::super::tests::{earth_like, synth_heightmap};
    use super::*;

    /// How much of the sea the shader paints (90-fragment-main.wgsl `sea_painted`, held to it below).
    fn painted(depth_m: f64, cell_m: f64, share: f64) -> f64 {
        let smoothstep = |from: f64, to: f64, v: f64| {
            let t = ((v - from) / (to - from)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let by_depth = smoothstep(0.02, 1.0 + cell_m * 0.05, depth_m);
        by_depth + (smoothstep(0.5, 0.9, share) - by_depth) * smoothstep(SHARE_FROM_CELL_M, 400.0, cell_m)
    }

    /// A SHALLOW SEA IS PAINTED TO ITS COAST FROM AFAR (2026-12-25, BUG-NEW-9): a flat shelf 50 m deep along a straight coast,
    /// at every level a coarse patch is drawn at. The sea has its paint to within a cell and a half of the coast,
    /// and dry land has none. By the depth alone the shelf kept a tenth of it with cells of 5 km and none past that.
    #[test]
    fn a_shallow_sea_is_painted_to_its_coast_from_afar() {
        // Land east of `COAST` degrees, sea west of it. A hundredth of a degree a cell: the shelf is flat but for its last kilometre.
        const COAST: f64 = 10.0;
        let (w, h) = (36_000u32, 4u32);
        let is_sea = |x: u32| (f64::from(x) + 0.5) * 0.01 - 180.0 < COAST;
        let hm = synth_heightmap(w, h, -11_000.0, 6_500.0, |x, _| if is_sea(x) { -50.0 } else { 50.0 });
        let mut bytes = crate::ocean_mask::OCEAN_MASK_MAGIC.to_vec();
        bytes.extend_from_slice(&w.to_le_bytes());
        bytes.extend_from_slice(&h.to_le_bytes());
        let mut bits = vec![0u8; (w * h / 8) as usize];
        (0..w * h).filter(|i| is_sea(i % w)).for_each(|i| bits[(i >> 3) as usize] |= 1 << (i & 7));
        bytes.extend_from_slice(&bits);
        let ocean = crate::ocean_mask::OceanMask::from_bytes(&bytes).expect("the mask");

        let def = earth_like();
        let holds = |id: &PatchId, d: DVec3| {
            let [a, b, c] = patch_corners(id);
            let side = |p: DVec3, q: DVec3, r: DVec3| p.cross(q).dot(d) * p.cross(q).dot(r) >= 0.0;
            d.dot(a) > 0.0 && side(a, b, c) && side(b, c, a) && side(c, a, b)
        };
        for lat in [-38.0, 4.0, 27.0] {
            let on_coast = crate::osm_region::latlon_to_dir_f64(lat, COAST);
            let mut id = (0..20).map(PatchId::root).find(|r| holds(r, on_coast)).expect("a face with the coast");
            for level in 1..=11u8 {
                id = (0..4).map(|k| id.child(k)).find(|k| holds(k, on_coast)).expect("a child with the coast");
                if level < 3 {
                    continue;
                }
                let cell_m = vertex_spacing_m(level, def.radius);
                let pm = build_water_patch_mesh(&def, &ocean, Some(&hm), &id).expect("a patch with sea in it");
                let (mut seas, mut lands) = (0, 0);
                for t in pm.mesh.indices.chunks(3) {
                    for part in [[1.0 / 3.0; 3], [0.8, 0.1, 0.1], [0.1, 0.8, 0.1], [0.1, 0.1, 0.8]] {
                        let of = |f: &dyn Fn(&SurfaceVertexData) -> f64| (0..3).map(|k| part[k] * f(&pm.mesh.vertices[t[k] as usize])).sum::<f64>();
                        let at = pm.anchor + DVec3::new(of(&|v| f64::from(v.position[0])), of(&|v| f64::from(v.position[1])), of(&|v| f64::from(v.position[2])));
                        let (la, lo) = crate::planet_heightmap::dir_to_latlon_deg_f64(at.normalize());
                        // How many cells east of the coast.
                        let past = (lo - COAST).to_radians() * la.to_radians().cos() * def.radius / cell_m;
                        let depth = of(&|v| f64::from(v.color[0]) * 255.0 * 25.6 + f64::from(v.color[1]) * 25.5);
                        let paint = painted(depth, cell_m, of(&|v| f64::from(v.normal[1])));
                        if past < -1.5 {
                            seas += 1;
                            assert!(paint > 0.9, "level {level}, {lat} north, {past:.2} cells of {cell_m:.0} m: sea painted {paint:.2}");
                        } else if past > 0.25 {
                            lands += 1;
                            assert!(paint < 0.1, "level {level}, {lat} north, {past:.2} cells of {cell_m:.0} m: land painted {paint:.2}");
                        }
                    }
                }
                assert!(seas + lands > 100, "level {level}: the patch lies on the coast");
            }
        }
        let shader = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("assets/shaders/pbr/90-fragment-main.wgsl")).expect("the shader");
        for line in ["return 1.0 + cell_m * 0.05;", "smoothstep(0.02, water_shore_feather_top(cell_m), depth_m)", "return mix(by_depth, smoothstep(0.5, 0.9, share), smoothstep(100.0, 400.0, cell_m));"] {
            assert!(shader.contains(line), "the shader paints as this test does: {line}");
        }
    }
}
