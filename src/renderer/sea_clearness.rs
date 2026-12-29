//! HOW CLEAR THE SEA IS WHERE YOU ARE (2026-12-27, docs/design/water-rendering.md section 2.7), from data/water/seas.ron.
//! Until then every sea was the open ocean's: at Silverdale one saw the sand and the weed on the bottom of the bay from
//! 50 m up, as in a lagoon, and at night the weed's beds lay on it as black patches with hard edges.
//! The shader half is `sea_loss` and `sea_hue` in assets/shaders/pbr/92-clear-water.wgsl.

use glam::DVec3;
use serde::Deserialize;

/// Its file under the data folder.
pub const FILE: &str = "water/seas.ron";
/// Earth's mean radius, kilometres: how far two places are apart.
const EARTH_KM: f64 = 6371.0;
/// The share of a sea's reach where it has all of its murk; it goes to nothing at the end of it.
const WHOLE_TO: f64 = 2.0 / 3.0;
/// From high up the eye sees many seas at once, and the picture has one clearness: from the first height on, metres, it goes
/// to the ocean's, which it has at the second.
const HEIGHTS_M: (f64, f64) = (5_000.0, 30_000.0);

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sea {
    pub name: String,
    pub at: (f64, f64),
    pub within_km: f64,
    pub seen_m: f64,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Seas {
    pub ocean_m: f64,
    pub named: Vec<Sea>,
}

fn fades(from: f64, to: f64, v: f64) -> f64 {
    let t = ((v - from) / (to - from)).clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

impl Seas {
    fn parse(text: &str) -> Result<Self, String> {
        let s: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        for (what, m) in s.named.iter().map(|n| (n.name.as_str(), n.seen_m)).chain([("ocean_m", s.ocean_m)]) {
            if !(0.1..=80.0).contains(&m) {
                return Err(format!("{what}: a disc is seen from 0.1 to 80 metres down, not {m}"));
            }
        }
        for n in &s.named {
            if !(-90.0..=90.0).contains(&n.at.0) || !(-180.0..=180.0).contains(&n.at.1) || !(1.0..=5000.0).contains(&n.within_km) {
                return Err(format!("{}: at is latitude and longitude in degrees, within_km from 1 to 5000", n.name));
            }
        }
        Ok(s)
    }

    pub(super) fn read() -> Self {
        let read = |b: &[u8]| Self::parse(std::str::from_utf8(b).map_err(|e| e.to_string())?);
        humanity_core::embedded_data::load_data_or_embedded(&humanity_core::storage::data_dir(), FILE, read).expect("the built-in water/seas.ron reads (a test reads it)")
    }

    /// How deep a white disc is seen in the sea under an eye at `lat`, `lon` (degrees), `height_m` over it.
    /// `on_earth` false: the ocean's, for no other world's seas have been measured.
    pub fn seen_m(&self, (lat, lon): (f64, f64), height_m: f64, on_earth: bool) -> f32 {
        let way = |(lat, lon): (f64, f64)| {
            let (la, lo) = (lat.to_radians(), lon.to_radians());
            DVec3::new(la.cos() * lo.cos(), la.cos() * lo.sin(), la.sin())
        };
        let here = way((lat, lon));
        let near = fades(HEIGHTS_M.0, HEIGHTS_M.1, height_m);
        // What the water takes a metre goes by one over the depth, so that is what is mixed.
        let ocean = 1.0 / self.ocean_m;
        let loss = |s: &Sea| {
            let km = here.angle_between(way(s.at)) * EARTH_KM;
            ocean + (1.0 / s.seen_m - ocean) * fades(s.within_km * WHOLE_TO, s.within_km, km) * near
        };
        let most = self.named.iter().filter(|_| on_earth && near > 0.0).map(loss).fold(ocean, f64::max);
        (1.0 / most) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn built_in() -> &'static str {
        include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/water/seas.ron"))
    }

    /// The bay at Silverdale is murky, the ocean off the coast is clear, and so is every sea from high up and on other worlds.
    #[test]
    fn a_bay_is_murky_and_the_ocean_is_clear() {
        let s = Seas::parse(built_in()).expect("the built-in file reads");
        let bay = (47.645, -122.69);
        assert_eq!(s.seen_m(bay, 50.0, true), 6.0);
        assert_eq!(s.seen_m((48.2, -122.5), 50.0, true), 3.0, "the murkier of two");
        for (at, height, earth) in [((47.6, -126.5), 50.0, true), (bay, 40_000.0, true), (bay, 50.0, false), ((21.3, -157.9), 2.0, true)] {
            assert_eq!(s.seen_m(at, height, earth), 40.0, "{at:?} from {height} m");
        }
        // No step on the way out to sea.
        let on_the_way: Vec<f32> = (0..=400).map(|i| s.seen_m((47.55, -122.55 - 0.004 * f64::from(i)), 10.0, true)).collect();
        assert!(on_the_way.windows(2).all(|w| w[1] >= w[0] && 1.0 / w[0] - 1.0 / w[1] < 0.003), "{on_the_way:?}");
    }

    #[test]
    fn a_wrong_file_says_what_is_wrong() {
        let with = |a: &str, b: &str| Seas::parse(&built_in().replacen(a, b, 1)).unwrap_err();
        assert!(with("ocean_m: 40.0", "ocean_m: 0.0").contains("ocean_m"));
        assert!(with("within_km: 75.0", "within_km: 0.0").contains("within_km"));
        assert!(with("(47.55,", "(147.55,").contains("latitude"));
    }

    /// The shader's ocean and the file's are the same water, and what a bay takes grows as the disc's depth falls.
    #[test]
    fn the_shader_has_the_same_ocean() {
        let part = |f: &str| std::fs::read_to_string(format!("{}/assets/shaders/pbr/{f}", env!("HUMANITY_REPO_ROOT"))).expect("a part of the shader");
        let main = part("90-fragment-main.wgsl");
        let green: f64 = main.split("const WATER_EXT_G: f32 = ").nth(1).and_then(|t| t.split(';').next()).and_then(|n| n.parse().ok()).expect("how water takes green");
        let s = Seas::parse(built_in()).expect("the built-in file reads");
        assert!((1.7 / s.ocean_m - green).abs() < 0.001, "a disc seen {} m down, and {green} a metre", s.ocean_m);
        let sea = part("92-clear-water.wgsl");
        assert!(sea.contains("max(1.7 / max(camera.sea_more.w, 0.1) - WATER_EXT_G, 0.0)"));
        assert_eq!(main.matches("WATER_EXT_G").count() + main.matches("WATER_EXT_R").count(), 2, "only where they are said: everything asks sea_loss()");
    }
}
