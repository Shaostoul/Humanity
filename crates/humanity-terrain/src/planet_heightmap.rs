//! Real-elevation heightmaps for sky planets (Earth ships with one).
//!
//! A planet def (data/planets/<id>.ron) can point at a lat/lon elevation grid
//! via its `heightmap` field. When present, `terrain::planet_surface` samples
//! vertex elevations from this grid instead of the seeded Perlin noise, so
//! the sky planet shows REAL continents (Earth's grid is 7200x3600 cells,
//! 0.05 degree, box-averaged 12x12 from the NOAA ETOPO 2022 15 arc-second
//! tiles, public domain; see examples/build_earth_grid.rs for the full
//! provenance + the writer of the exact file format below).
//!
//! File format ("HOSHGT1", all little-endian; ours ships packed without loss, `packed_grid`):
//!   bytes 0..7   magic b"HOSHGT1"
//!   bytes 7..11  u32 width   (longitude samples; wraps around)
//!   bytes 11..15 u32 height  (latitude samples; clamps at the poles)
//!   bytes 15..19 f32 min_m   (elevation in meters encoded by quantum 0)
//!   bytes 19..23 f32 max_m   (elevation in meters encoded by quantum 65535)
//!   bytes 23..   width*height u16 quantized samples, row-major, row 0 = the
//!                northernmost row, column 0 = the westernmost column.
//!
//! Grid registration is CELL-CENTERED: sample (row r, col c) is the mean
//! elevation of the cell centered at
//!   lat = 90 - (r + 0.5) * 180 / height    (degrees, +north)
//!   lon = -180 + (c + 0.5) * 360 / width   (degrees, +east)
//! Bilinear interpolation between the four surrounding cell centers gives a
//! continuous field; longitude wraps (col width-1 blends into col 0 across
//! the antimeridian), latitude clamps (above the northernmost cell center
//! the top row's value holds -- correct for polar caps, which are near-flat).
//!
//! Everything here is pure math + std IO, no GPU and no native-only deps, so
//! it compiles in every feature set (terrain/ is an ungated module) and is
//! fully unit-testable headless.

use glam::Vec3;
use std::path::Path;

/// Magic bytes at the start of every HumanityOS planet heightmap file.
pub const HEIGHTMAP_MAGIC: &[u8; 7] = b"HOSHGT1";

// ── Shared lat/lon grid sampling math ──
// Both planet grid files (elevation "HOSHGT1" here, color "HOSALB1" in
// `planet_albedo`) use the SAME registration: cell-centered equirectangular,
// row 0 north, col 0 at lon -180, longitude wrapping, latitude clamping.
// The direction->lat/lon handedness and the bilinear tap derivation live
// here ONCE so the two samplers cannot drift (a drift would misalign
// Earth's colors against its real elevation) -- a shared-code unit test in
// planet_albedo locks the agreement.

/// Unit-sphere direction -> (lat, lon) in degrees.
///
/// Coordinate convention (matches the icosphere/renderer): +Y is the north
/// pole, so sin(latitude) = y. Longitude = atan2(-z, x): the -z makes EAST
/// point to a viewer's right when looking at the sphere from outside with
/// north up (right-handed Y-up space), so the continents are not
/// mirror-flipped. The absolute lon-0 meridian orientation is arbitrary
/// (the planet visibly rotates anyway); the handedness is not.
#[inline]
pub fn dir_to_latlon_deg(unit: Vec3) -> (f32, f32) {
    let lat = crate::det_math::asin(unit.y.clamp(-1.0, 1.0)).to_degrees();
    let lon = crate::det_math::atan2(-unit.z, unit.x).to_degrees();
    (lat, lon)
}

/// f64 twin of `dir_to_latlon_deg` (v0.1010): the terrain-tile sampler
/// needs full double precision - an f32 longitude quantizes the 86,400-cell
/// global grid at ~3.6 m ground steps, which drew staircase ripples on
/// smooth slopes (operator's bm-7 report). Same handedness, same formula.
pub fn dir_to_latlon_deg_f64(unit: glam::DVec3) -> (f64, f64) {
    let lat = crate::det_math::asin(unit.y.clamp(-1.0, 1.0)).to_degrees();
    let lon = crate::det_math::atan2(-unit.z, unit.x).to_degrees();
    (lat, lon)
}

/// Inverse of `dir_to_latlon_deg`: (lat, lon) in degrees -> unit direction in
/// the body's UNROTATED local frame. Used to pin a scenic camera (v0.824) to a
/// real coordinate on the surface instead of a random sunlit vantage. Kept
/// next to its inverse so the handedness convention lives in ONE place; the
/// `latlon_dir_round_trips` test locks them together.
pub fn latlon_to_dir(lat_deg: f32, lon_deg: f32) -> Vec3 {
    let lat = lat_deg.to_radians();
    let lon = lon_deg.to_radians();
    let cl = crate::det_math::cos(lat);
    Vec3::new(cl * crate::det_math::cos(lon), crate::det_math::sin(lat), -cl * crate::det_math::sin(lon))
}

/// One bilinear sample's integer/fractional decomposition on a
/// cell-centered equirectangular grid. `x0`/`y0` are RAW (possibly out of
/// range) floor coordinates; the per-grid accessor applies longitude wrap
/// (x) and latitude clamp (y), so the caller can pass floor()+1 neighbors
/// without its own edge handling.
#[derive(Debug, Clone, Copy)]
pub struct BilinearTap {
    pub x0: i64,
    pub y0: i64,
    /// Fraction toward x0+1 (east neighbor).
    pub tx: f32,
    /// Fraction toward y0+1 (south neighbor).
    pub ty: f32,
}

/// Continuous grid coordinates of a lat/lon on a width x height
/// cell-centered grid: cell centers sit at (index + 0.5) cell-widths from
/// the grid edge, so subtract 0.5 to make integer coordinates land exactly
/// on cell centers.
#[inline]
pub fn latlon_bilinear_tap(lat_deg: f32, lon_deg: f32, width: u32, height: u32) -> BilinearTap {
    let fx = (lon_deg + 180.0) / 360.0 * width as f32 - 0.5;
    let fy = (90.0 - lat_deg) / 180.0 * height as f32 - 0.5;
    let x0 = fx.floor();
    let y0 = fy.floor();
    BilinearTap {
        x0: x0 as i64,
        y0: y0 as i64,
        tx: fx - x0,
        ty: fy - y0,
    }
}

/// Header size in bytes: magic(7) + width(4) + height(4) + min(4) + max(4).
pub(crate) const HEADER_LEN: usize = 23;

/// A loaded planet elevation grid. Earth's shipped grid is 7200x3600
/// (0.05 degree cells) = ~52 MB resident, loaded once per session.
pub struct PlanetHeightmap {
    width: u32,
    height: u32,
    /// Elevation (meters relative to sea level) encoded by quantum 0.
    min_m: f32,
    /// Elevation (meters relative to sea level) encoded by quantum 65535.
    max_m: f32,
    /// Quantized samples, row-major, north-to-south / west-to-east.
    samples: Vec<u16>,
}

impl PlanetHeightmap {
    /// Parse a heightmap from raw file bytes. Errors are strings because the
    /// only caller path is "log a warning + fall back to procedural noise".
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() < HEADER_LEN {
            return Err(format!("heightmap too small: {} bytes", bytes.len()));
        }
        if &bytes[0..7] != HEIGHTMAP_MAGIC {
            return Err("bad heightmap magic (expected HOSHGT1)".to_string());
        }
        let u32_at = |o: usize| u32::from_le_bytes([bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]]);
        let f32_at = |o: usize| f32::from_le_bytes([bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]]);
        let width = u32_at(7);
        let height = u32_at(11);
        let min_m = f32_at(15);
        let max_m = f32_at(19);
        if width == 0 || height == 0 {
            return Err(format!("heightmap has degenerate dimensions {width}x{height}"));
        }
        if !(max_m > min_m) {
            // Also catches NaN: a NaN range would poison every sample.
            return Err(format!("heightmap range invalid: min {min_m} max {max_m}"));
        }
        let expected = width as usize * height as usize * 2;
        let payload = &bytes[HEADER_LEN..];
        if payload.len() != expected {
            return Err(format!(
                "heightmap payload is {} bytes, expected {expected} for {width}x{height}",
                payload.len()
            ));
        }
        let samples: Vec<u16> = payload
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        Ok(Self { width, height, min_m, max_m, samples })
    }

    /// Load a heightmap file from disk, packed (as ours ship, packed_grid.rs) or plain.
    pub fn load(path: &Path) -> Result<Self, String> {
        Self::from_bytes(&super::packed_grid::read(path)?)
    }

    /// Build a heightmap from an in-memory grid (the synthesized-terrain
    /// path, v0.919 — bodies with no measured elevation file). Same
    /// validations as `from_bytes` so a synthesized grid can never poison
    /// the samplers with what a malformed file could not.
    pub fn from_grid(
        width: u32,
        height: u32,
        min_m: f32,
        max_m: f32,
        samples: Vec<u16>,
    ) -> Result<Self, String> {
        if width == 0 || height == 0 {
            return Err(format!("heightmap has degenerate dimensions {width}x{height}"));
        }
        if !(max_m > min_m) {
            return Err(format!("heightmap range invalid: min {min_m} max {max_m}"));
        }
        let expected = width as usize * height as usize;
        if samples.len() != expected {
            return Err(format!(
                "heightmap grid is {} samples, expected {expected} for {width}x{height}",
                samples.len()
            ));
        }
        Ok(Self { width, height, min_m, max_m, samples })
    }

    pub fn width(&self) -> u32 { self.width }
    pub fn height(&self) -> u32 { self.height }
    pub fn min_meters(&self) -> f32 { self.min_m }
    pub fn max_meters(&self) -> f32 { self.max_m }

    /// Where real sea level (0 m) lands in the normalized 0..1 elevation
    /// domain that `planet_surface`'s color/sea machinery consumes. The
    /// loader overrides the RON `sea_level` with this so the data's true
    /// coastline is exact instead of hand-tuned.
    pub fn sea_level_normalized(&self) -> f32 {
        (0.0 - self.min_m) / (self.max_m - self.min_m)
    }

    /// Dequantized elevation (meters) of one grid cell, with longitude WRAP
    /// and latitude CLAMP applied to the integer coordinates. Accepting i64
    /// lets the bilinear caller pass raw floor()+1 neighbors without its own
    /// edge handling.
    fn grid_meters(&self, x: i64, y: i64) -> f32 {
        let w = self.width as i64;
        let h = self.height as i64;
        // rem_euclid wraps negatives correctly (-1 -> w-1), unlike %.
        let xi = x.rem_euclid(w) as usize;
        let yi = y.clamp(0, h - 1) as usize;
        let q = self.samples[yi * self.width as usize + xi] as f32;
        self.min_m + (q / 65535.0) * (self.max_m - self.min_m)
    }

    /// Bilinear elevation (meters) at a geographic coordinate.
    /// lat in degrees (+north), lon in degrees (+east); any lon accepted.
    pub fn sample_meters_latlon(&self, lat_deg: f32, lon_deg: f32) -> f32 {
        // Shared tap derivation (see the module-shared helpers above).
        let t = latlon_bilinear_tap(lat_deg, lon_deg, self.width, self.height);
        // Four surrounding cell centers; grid_meters handles wrap/clamp.
        let h00 = self.grid_meters(t.x0, t.y0);
        let h10 = self.grid_meters(t.x0 + 1, t.y0);
        let h01 = self.grid_meters(t.x0, t.y0 + 1);
        let h11 = self.grid_meters(t.x0 + 1, t.y0 + 1);
        let top = h00 + (h10 - h00) * t.tx;
        let bot = h01 + (h11 - h01) * t.tx;
        top + (bot - top) * t.ty
    }

    /// Bilinear elevation (meters) at a unit-sphere direction, through the
    /// shared `dir_to_latlon_deg` handedness (see its doc for the
    /// convention; `planet_albedo` routes through the same function so
    /// color and elevation can never mirror-flip apart).
    pub fn sample_meters(&self, unit: Vec3) -> f32 {
        let (lat, lon) = dir_to_latlon_deg(unit);
        self.sample_meters_latlon(lat, lon)
    }

    /// Bicubic (Catmull-Rom) elevation in meters at a geographic coordinate.
    /// Where bilinear produces linear facets between the grid cells
    /// (the "jagged voxel edges" / pyramid-Fuji look, operator 2026-07-16),
    /// Catmull-Rom fits a smooth curve through a 4x4 neighborhood, so slopes
    /// roll instead of crease. Slight overshoot at sharp cliffs is inherent
    /// (and mildly restores peaks the cell-averaging flattened); the
    /// normalized consumer clamps to the file's 0..1 domain.
    pub fn sample_meters_latlon_smooth(&self, lat_deg: f32, lon_deg: f32) -> f32 {
        fn catmull(p0: f32, p1: f32, p2: f32, p3: f32, t: f32) -> f32 {
            p1 + 0.5
                * t
                * (p2 - p0
                    + t * (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3
                        + t * (3.0 * (p1 - p2) + p3 - p0)))
        }
        let t = latlon_bilinear_tap(lat_deg, lon_deg, self.width, self.height);
        let mut rows = [0.0f32; 4];
        for (i, row) in rows.iter_mut().enumerate() {
            let y = t.y0 + i as i64 - 1;
            *row = catmull(
                self.grid_meters(t.x0 - 1, y),
                self.grid_meters(t.x0, y),
                self.grid_meters(t.x0 + 1, y),
                self.grid_meters(t.x0 + 2, y),
                t.tx,
            );
        }
        catmull(rows[0], rows[1], rows[2], rows[3], t.ty)
    }

    /// Smooth (bicubic) elevation at a unit-sphere direction; the geometry
    /// counterpart of `sample_meters`.
    pub fn sample_meters_smooth(&self, unit: Vec3) -> f32 {
        let (lat, lon) = dir_to_latlon_deg(unit);
        self.sample_meters_latlon_smooth(lat, lon)
    }

    /// Elevation at a unit-sphere direction, normalized to the 0..1 domain
    /// `planet_surface::displaced_radius` / `classify_color` consume
    /// (0 = min_m, 1 = max_m -- pair with `sea_level_normalized`).
    /// Uses the SMOOTH sampler: every geometry consumer (patch meshes, the
    /// uniform sphere, the player ground clamp in lib.rs) routes through
    /// here, so the drawn surface and the stand height can never disagree
    /// (the v0.835 see-through-ground rule). Color/texture paths keep the
    /// plain bilinear samplers above.
    pub fn normalized_at(&self, unit: Vec3) -> f32 {
        ((self.sample_meters_smooth(unit) - self.min_m) / (self.max_m - self.min_m))
            .clamp(0.0, 1.0)
    }
}

/// Quantize meters to the file's u16 domain. Lives here so the round-trip
/// precision is lockable by a Rust test, and the grid writer
/// (examples/build_earth_grid.rs) calls this same function, so writer and
/// loader cannot drift.
pub fn quantize_meters(h_m: f32, min_m: f32, max_m: f32) -> u16 {
    let t = ((h_m - min_m) / (max_m - min_m)).clamp(0.0, 1.0);
    (t * 65535.0).round() as u16
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn latlon_dir_round_trips() {
        // latlon_to_dir must invert dir_to_latlon_deg for representative
        // coordinates (equator, mid-latitudes, meridians), so a scenic camera
        // lands on the coordinate it names.
        for &(lat, lon) in &[
            (0.0f32, 0.0f32),
            (21.3, -157.8), // Oahu-ish (land + ocean coastline)
            (-33.9, 18.4),  // Cape Town-ish
            (51.5, -0.1),
            (-45.0, 170.0),
            (80.0, -60.0),
        ] {
            let dir = latlon_to_dir(lat, lon);
            assert!((dir.length() - 1.0).abs() < 1e-5, "not unit: {dir}");
            let (rlat, rlon) = dir_to_latlon_deg(dir);
            assert!((rlat - lat).abs() < 1e-3, "lat drift: {rlat} vs {lat}");
            // Longitude wraps; compare on the circle.
            let dlon = ((rlon - lon + 540.0) % 360.0) - 180.0;
            assert!(dlon.abs() < 1e-3, "lon drift: {rlon} vs {lon}");
        }
    }

    /// Build an in-memory heightmap from a meters grid (row-major,
    /// north-first) via the same byte format the JS script writes.
    fn synth(width: u32, height: u32, min_m: f32, max_m: f32, meters: &[f32]) -> PlanetHeightmap {
        assert_eq!(meters.len(), (width * height) as usize);
        let mut bytes = Vec::new();
        bytes.extend_from_slice(HEIGHTMAP_MAGIC);
        bytes.extend_from_slice(&width.to_le_bytes());
        bytes.extend_from_slice(&height.to_le_bytes());
        bytes.extend_from_slice(&min_m.to_le_bytes());
        bytes.extend_from_slice(&max_m.to_le_bytes());
        for &m in meters {
            bytes.extend_from_slice(&quantize_meters(m, min_m, max_m).to_le_bytes());
        }
        PlanetHeightmap::from_bytes(&bytes).expect("synthetic heightmap parses")
    }

    /// 4 wide x 2 tall test grid. Cell centers: lats +45 (row 0) and -45
    /// (row 1); lons -135, -45, +45, +135 (cols 0..3). Range chosen so
    /// every test value quantizes EXACTLY (multiples of 1000 over a 65535
    /// span do not, so assertions below use a 1-quantum epsilon).
    #[test]
    fn smooth_sampler_hits_cell_centers_and_reproduces_linear_ramps() {
        // Catmull-Rom interpolates THROUGH the samples: at a cell center it
        // must return the stored value, and on linearly-varying data it must
        // agree with bilinear (cubics reproduce linear functions exactly).
        // Pins the smooth sampler to the contract the ground clamp relies on.
        let hm = synth(
            8,
            4,
            -1000.0,
            1000.0,
            &[
                0.0, 100.0, 200.0, 300.0, 400.0, 500.0, 600.0, 700.0,
                0.0, 100.0, 200.0, 300.0, 400.0, 500.0, 600.0, 700.0,
                0.0, 100.0, 200.0, 300.0, 400.0, 500.0, 600.0, 700.0,
                0.0, 100.0, 200.0, 300.0, 400.0, 500.0, 600.0, 700.0,
            ],
        );
        // Cell centers: smooth == stored (within one quantization step).
        // 8 cols over 360 deg -> centers at -180+22.5+k*45; col 2 center:
        let lon_c2 = -180.0 + 22.5 + 2.0 * 45.0;
        assert!((hm.sample_meters_latlon_smooth(0.0, lon_c2) - 200.0).abs() <= 2.0 * Q);
        // Between centers on the interior linear span, smooth == bilinear.
        // Start at k=1: the cubic stencil reaches ONE cell further than
        // bilinear, so the k=0 midpoint's stencil crosses the wrap seam
        // where the ramp is genuinely nonlinear.
        for k in 1..6 {
            let lon = -180.0 + 22.5 + k as f32 * 45.0 + 22.5; // midpoints
            if lon > 90.0 { break; }
            let a = hm.sample_meters_latlon(0.0, lon);
            let b = hm.sample_meters_latlon_smooth(0.0, lon);
            assert!(
                (a - b).abs() <= 2.0 * Q,
                "smooth diverged from bilinear on a linear ramp at lon {lon}: {a} vs {b}"
            );
        }
    }

    fn grid_2x4() -> PlanetHeightmap {
        synth(
            4,
            2,
            -1000.0,
            1000.0,
            &[
                // north row: -135, -45, +45, +135
                100.0, 200.0, 300.0, 400.0,
                // south row
                -100.0, -200.0, -300.0, -400.0,
            ],
        )
    }

    /// One quantum of the test grid's 2000 m range: the max error the u16
    /// encoding can introduce on any single stored value.
    const Q: f32 = 2000.0 / 65535.0;

    #[test]
    fn exact_cell_centers_return_stored_values() {
        let hm = grid_2x4();
        assert!((hm.sample_meters_latlon(45.0, -135.0) - 100.0).abs() <= Q);
        assert!((hm.sample_meters_latlon(45.0, 45.0) - 300.0).abs() <= Q);
        assert!((hm.sample_meters_latlon(-45.0, 135.0) - -400.0).abs() <= Q);
    }

    #[test]
    fn bilinear_midpoints_average_neighbors() {
        let hm = grid_2x4();
        // Halfway between cols 0 and 1 on the north row: (100+200)/2.
        assert!((hm.sample_meters_latlon(45.0, -90.0) - 150.0).abs() <= Q);
        // Halfway between the rows at col 1: (200 + -200)/2 = 0.
        assert!((hm.sample_meters_latlon(0.0, -45.0) - 0.0).abs() <= Q);
        // Center of all four: (100+200-100-200)/4 = 0.
        assert!((hm.sample_meters_latlon(0.0, -90.0) - 0.0).abs() <= Q);
    }

    #[test]
    fn longitude_wraps_across_antimeridian() {
        let hm = grid_2x4();
        // lon 180 is halfway between col 3 (+135) and col 0 (-135, wrapped):
        // north row (400+100)/2 = 250. Both +180 and -180 must agree.
        assert!((hm.sample_meters_latlon(45.0, 180.0) - 250.0).abs() <= Q);
        assert!((hm.sample_meters_latlon(45.0, -180.0) - 250.0).abs() <= Q);
    }

    #[test]
    fn latitude_clamps_at_poles() {
        let hm = grid_2x4();
        // Above the northernmost cell centers the top row holds; the pole
        // itself still bilinears in LONGITUDE along that row.
        assert!((hm.sample_meters_latlon(90.0, -135.0) - 100.0).abs() <= Q);
        assert!((hm.sample_meters_latlon(-90.0, -135.0) - -100.0).abs() <= Q);
        // No panic at extreme inputs beyond the physical range.
        let _ = hm.sample_meters_latlon(9999.0, -9999.0);
    }

    #[test]
    fn direction_sampling_matches_latlon_convention() {
        let hm = grid_2x4();
        // +Y is the north pole -> clamps to the north row.
        let north = hm.sample_meters(Vec3::new(0.0, 1.0, 0.0));
        assert!((north - hm.sample_meters_latlon(90.0, 0.0)).abs() <= Q);
        // +X on the equator is lon 0 (atan2(-0, 1) = 0).
        let px = hm.sample_meters(Vec3::new(1.0, 0.0, 0.0));
        assert!((px - hm.sample_meters_latlon(0.0, 0.0)).abs() <= Q);
        // -Z on the equator must be lon +90 EAST (handedness: east is -z).
        let mz = hm.sample_meters(Vec3::new(0.0, 0.0, -1.0));
        assert!((mz - hm.sample_meters_latlon(0.0, 90.0)).abs() <= Q);
    }

    #[test]
    fn quantization_roundtrip_within_one_quantum() {
        let (min_m, max_m) = (-11000.0_f32, 9000.0_f32);
        let quantum = (max_m - min_m) / 65535.0; // ~0.305 m for Earth's range
        for h in [-11000.0, -7000.0, -3210.5, 0.0, 1.25, 848.86, 8848.0, 9000.0] {
            let q = quantize_meters(h, min_m, max_m);
            let back = min_m + (q as f32 / 65535.0) * (max_m - min_m);
            assert!(
                (back - h).abs() <= quantum,
                "{h} m round-tripped to {back} m (err {} > quantum {quantum})",
                (back - h).abs()
            );
        }
        // Out-of-range inputs clamp instead of wrapping.
        assert_eq!(quantize_meters(-99999.0, min_m, max_m), 0);
        assert_eq!(quantize_meters(99999.0, min_m, max_m), 65535);
    }

    #[test]
    fn sea_level_normalized_maps_zero_meters() {
        let hm = grid_2x4();
        // min -1000, max 1000 -> 0 m sits exactly at 0.5.
        assert!((hm.sea_level_normalized() - 0.5).abs() < 1e-6);
    }

    #[test]
    fn normalized_at_spans_zero_to_one() {
        let hm = grid_2x4();
        for dir in [
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.577, 0.577, 0.577),
        ] {
            let n = hm.normalized_at(dir);
            assert!((0.0..=1.0).contains(&n), "normalized out of range: {n}");
        }
    }

    #[test]
    fn rejects_malformed_files() {
        assert!(PlanetHeightmap::from_bytes(b"short").is_err());
        // Wrong magic.
        let mut bad = Vec::from(*b"NOTHGT1");
        bad.extend_from_slice(&[0u8; 16]);
        assert!(PlanetHeightmap::from_bytes(&bad).is_err());
        // Right magic, payload size mismatch (claims 2x2 but carries 1 sample).
        let mut trunc = Vec::from(*HEIGHTMAP_MAGIC);
        trunc.extend_from_slice(&2u32.to_le_bytes());
        trunc.extend_from_slice(&2u32.to_le_bytes());
        trunc.extend_from_slice(&0.0f32.to_le_bytes());
        trunc.extend_from_slice(&1.0f32.to_le_bytes());
        trunc.extend_from_slice(&[0u8, 0u8]);
        assert!(PlanetHeightmap::from_bytes(&trunc).is_err());
        // Inverted range.
        let mut inv = Vec::from(*HEIGHTMAP_MAGIC);
        inv.extend_from_slice(&1u32.to_le_bytes());
        inv.extend_from_slice(&1u32.to_le_bytes());
        inv.extend_from_slice(&5.0f32.to_le_bytes());
        inv.extend_from_slice(&(-5.0f32).to_le_bytes());
        inv.extend_from_slice(&[0u8, 0u8]);
        assert!(PlanetHeightmap::from_bytes(&inv).is_err());
    }

    /// Anchor test over the COMMITTED Earth grid: reads the shipped
    /// data/planets/earth_heightmap.bin directly and checks real-world
    /// features are where they belong. Locks provenance + byte order +
    /// row/column orientation all at once (a flipped or byte-swapped file
    /// cannot pass all three).
    #[test]
    fn shipped_earth_heightmap_has_real_features() {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT"))
            .join("data")
            .join("planets")
            .join("earth_heightmap.bin");
        let hm = PlanetHeightmap::load(&path).expect("shipped earth heightmap loads");
        // ETOPO 2022-derived grid (v0.870, examples/build_earth_grid.rs):
        // 0.05-degree cells with the TRUE peak window -11000..8900 m
        // restored, so sea level lands at 11000/19900 of the domain.
        assert_eq!(hm.width(), 7200, "expected 0.05-degree grid");
        assert_eq!(hm.height(), 3600, "expected 0.05-degree grid");
        assert!((hm.sea_level_normalized() - 11000.0 / 19900.0).abs() < 1e-3);

        // Everest region (28.0 N, 86.9 E): cell averaging still pulls the
        // 8849 m summit down, but far less than the old 0.1-degree grid
        // (which clamped the whole world at 6394.5 m).
        let everest = hm.sample_meters_latlon(28.0, 86.9);
        assert!(everest > 6500.0, "Everest region too low: {everest} m");

        // Challenger Deep, Mariana Trench (11.37 N, 142.59 E).
        let mariana = hm.sample_meters_latlon(11.37, 142.59);
        assert!(mariana < -7000.0, "Mariana region too shallow: {mariana} m");

        // Mid-Pacific abyssal plain (5 N, 135 W): open deep ocean.
        let pacific = hm.sample_meters_latlon(5.0, -135.0);
        assert!(pacific < -3000.0, "mid-Pacific too shallow: {pacific} m");

        // Sahara (23 N, 10 E): dry land well above sea level, far below
        // mountain heights -- catches an inverted elevation encoding.
        let sahara = hm.sample_meters_latlon(23.0, 10.0);
        assert!(
            (100.0..3000.0).contains(&sahara),
            "Sahara implausible: {sahara} m"
        );
    }
}
