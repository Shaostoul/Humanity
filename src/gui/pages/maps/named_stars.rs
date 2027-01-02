//! Every star with a name, from `data/stars-named.json` (`scripts/build-stars-named.js` takes them from the catalog; the website's
//! Galaxy view draws the same file). The app's Galaxy view draws them when `data/stars-map.bin`, the whole catalog, is not there.
//! Out of galaxy_view.rs, 2026-12-31.

use std::sync::OnceLock;

use super::catalog_text;

/// One named star in 3D galactic coordinates (light-years from Sol).
#[derive(Debug, Clone)]
pub(super) struct NamedStar {
    pub(super) name: String,
    /// 3D position in light-years from Sol.
    pub(super) pos_ly: glam::DVec3,
    pub(super) spectral: String,
    pub(super) apparent_magnitude: f64,
    pub(super) distance_ly: f64,
    /// Alternate / common name, may equal `name`.
    pub(super) alt_name: String,
}

static NAMED_STARS: OnceLock<Vec<NamedStar>> = OnceLock::new();

/// The stars of the file, read once.
pub(super) fn named_stars() -> &'static [NamedStar] {
    NAMED_STARS.get_or_init(|| {
        let text = catalog_text("stars-named.json");
        let json = text.as_str();
        // Schema per data/stars-named.json:
        //   [name, x_ly, y_ly, z_ly, spectral, apparent_mag, distance_ly, alt_name, ...]
        // (written from the catalog by scripts/build-stars-named.js; the website reads it too).
        let parsed: serde_json::Value = serde_json::from_str(json).unwrap_or(serde_json::Value::Null);
        let mut out = Vec::new();
        if let Some(arr) = parsed.as_array() {
            for row in arr {
                let r = match row.as_array() { Some(r) => r, None => continue };
                if r.len() < 7 { continue; }
                let name = r[0].as_str().unwrap_or("").to_string();
                let x = r[1].as_f64().unwrap_or(0.0);
                let y = r[2].as_f64().unwrap_or(0.0);
                let z = r[3].as_f64().unwrap_or(0.0);
                let spec = r[4].as_str().unwrap_or("").to_string();
                let am = r[5].as_f64().unwrap_or(99.0);
                let dist = r[6].as_f64().unwrap_or(0.0);
                let alt = r.get(7).and_then(|v| v.as_str()).unwrap_or(&name).to_string();
                out.push(NamedStar {
                    name,
                    pos_ly: glam::DVec3::new(x, y, z),
                    spectral: spec,
                    apparent_magnitude: am,
                    distance_ly: dist,
                    alt_name: alt,
                });
            }
        }
        log::info!("Maps: loaded {} named stars", out.len());
        out
    })
}
