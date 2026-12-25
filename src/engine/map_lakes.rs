//! LAKES, PONDS AND RIVERS (2026-12-23, docs/design/water-rendering.md section 2.8): how clear the map's inland waters
//! are and how fine their waves, from data/water/lakes.ron. Until then a lake was a sheet of dark blue-green
//! paint. The sheets themselves are the map's (engine/map_meshes.rs), their light is
//! assets/shaders/pbr/93-lakes.wgsl's, and they are drawn with the sea (renderer/clear_water.rs).

use humanity_terrain::map_ground::{Body, MapSet};
use humanity_terrain::map_pack::WaterRingKind;
use humanity_terrain::osm_region::{OsmRegion, WaterKind};
use serde::Deserialize;

/// Its file under the data folder.
pub const FILE: &str = "water/lakes.ron";
/// The key its material has among the planets' waters (`EngineState::planet_water_materials`).
pub(crate) const WATERS_KEY: &str = "earth::lakes";
/// The longest strong waves of the pattern the water is drawn with, metres: 16 m of it hold three of them at least
/// (renderer/ground_textures.rs `ocean_wave_layer`).
const PATTERN_WAVE_M: f32 = 5.0;
/// Finer than this the pattern is not drawn: its shortest waves are then under two centimetres.
const FINEST: f32 = 24.0;

/// A lake that has been measured.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Named {
    pub name: String,
    pub seen_m: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lakes {
    pub seen_m: f32,
    pub river_seen_m: f32,
    pub river_across_m: f32,
    pub wind_mps: f32,
    pub sends: [f32; 3],
    pub named: Vec<Named>,
}

impl Lakes {
    fn parse(text: &str) -> Result<Self, String> {
        let l: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        let seen = [("seen_m", l.seen_m), ("river_seen_m", l.river_seen_m)].into_iter().chain(l.named.iter().map(|n| (n.name.as_str(), n.seen_m)));
        for (what, m) in seen {
            if !(0.1..=80.0).contains(&m) {
                return Err(format!("{what}: a disc is seen from 0.1 to 80 metres down, not {m}"));
            }
        }
        if !(1.0..=30.0).contains(&l.wind_mps) || !(1.0..=5000.0).contains(&l.river_across_m) {
            return Err("wind_mps from 1 to 30, river_across_m from 1 to 5000".into());
        }
        if l.sends.iter().any(|s| !(0.0..=0.5).contains(s)) {
            return Err("sends: shares of the light, from 0 to 0.5".into());
        }
        Ok(l)
    }

    pub(crate) fn read() -> Self {
        let read = |b: &[u8]| Self::parse(std::str::from_utf8(b).map_err(|e| e.to_string())?);
        humanity_core::embedded_data::load_data_or_embedded(&humanity_core::storage::data_dir(), FILE, read).expect("the built-in water/lakes.ron reads (a test reads it)")
    }

    /// What a sheet's vertices carry (93-lakes.wgsl): how many times finer its waves are than the sea's, and how
    /// deep a disc is seen.
    pub(crate) fn uv(&self, across_m: f32, river: bool, name: Option<&str>) -> [f32; 2] {
        let across = if river { across_m.min(self.river_across_m) } else { across_m };
        let seen = self.named.iter().find(|n| name == Some(n.name.as_str())).map_or(if river { self.river_seen_m } else { self.seen_m }, |n| n.seen_m);
        [finer(across, self.wind_mps), seen]
    }

    /// Mark every inland water of a district, whose middle lies along `at`. A lake is cut at the borders of the
    /// map's tiles, so its size is the whole lake's in its pack.
    pub(crate) fn mark(&self, region: &mut OsmRegion, set: &MapSet, at: glam::DVec3) {
        for w in region.water.iter_mut().filter(|w| w.kind == WaterKind::Inland) {
            let body: Option<Body> = set.body(at, w.feature);
            let river = body.as_ref().is_some_and(|b| b.kind == WaterRingKind::River);
            let across = body.map_or(100.0, |b| b.area_m2.max(1.0).sqrt() as f32);
            w.uv = self.uv(across, river, w.name.as_deref());
        }
    }
}

/// How many times finer than the sea's the waves are that a wind of `wind` m/s raises over `across` metres of water,
/// a whole number (the pattern repeats only then). The length of the strongest is the JONSWAP measurements' (Hasselmann
/// and others 1973, 2.4.3): their frequency is 3.5 g/U (g x / U^2)^-0.33, and a wave on deep water is g / (2 pi f^2) long.
fn finer(across: f32, wind: f32) -> f32 {
    const G: f32 = 9.81;
    let f = 3.5 * G / wind * (G * across.max(1.0) / (wind * wind)).powf(-0.33);
    let long = G / (std::f32::consts::TAU * f * f);
    (PATTERN_WAVE_M / long).round().clamp(1.0, FINEST)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_file_reads_and_a_broken_one_says_why() {
        let text = humanity_core::embedded_data::WATER_LAKES_RON;
        let l = Lakes::parse(text).expect("the shipped file reads");
        assert!(l.river_seen_m < l.seen_m, "a river is murkier than a lake");
        let with = |a: &str, b: &str| {
            assert!(text.contains(a), "the file has {a}");
            Lakes::parse(&text.replacen(a, b, 1)).unwrap_err()
        };
        assert!(with("    seen_m: 3.0", "    seen_m: 0.0").contains("seen_m"));
        assert!(with("sends: (0.012", "sends: (12.0").contains("sends"));
        assert!(with("wind_mps: 5.0", "wind_mps: 0.0").contains("wind_mps"));
        assert!(with("river_across_m", "river_wide").contains("river_wide"));
    }

    /// A pond ripples, a big lake has the sea's waves, and between them the waves only grow. By hand at 5 m/s: 100 m
    /// of water makes waves 0.37 m long, a kilometre 1.7 m, and 5 km 4.9 m.
    #[test]
    fn small_water_has_small_waves() {
        assert_eq!([100.0, 1_000.0, 5_000.0, 50_000.0].map(|x| finer(x, 5.0)), [13.0, 3.0, 1.0, 1.0]);
        let all: Vec<f32> = (0..40).map(|i| finer(10.0 * 1.3f32.powi(i), 5.0)).collect();
        assert!(all.windows(2).all(|w| w[1] <= w[0]) && all.iter().all(|s| s.fract() == 0.0 && (1.0..=FINEST).contains(s)), "{all:?}");
    }

    #[test]
    fn a_measured_lake_is_as_clear_as_it_was_measured() {
        let mut l = Lakes::parse(humanity_core::embedded_data::WATER_LAKES_RON).unwrap();
        l.named = vec![Named { name: "Clear Lake".into(), seen_m: 12.0 }];
        assert_eq!(l.uv(5_000.0, false, Some("Clear Lake"))[1], 12.0);
        assert_eq!(l.uv(5_000.0, false, Some("Other Lake"))[1], l.seen_m);
        assert_eq!(l.uv(5_000.0, false, None)[1], l.seen_m);
        assert_eq!(l.uv(5_000.0, true, None), l.uv(l.river_across_m, true, None), "a long river's waves are its breadth's");
        assert_eq!(l.uv(5_000.0, true, None)[1], l.river_seen_m);
    }
}
