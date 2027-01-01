//! The fine soundings of a coast: NOAA's Continuously Updated Digital Elevation Model (CUDEM), land and
//! sea floor in one, a sample every 3 m, in square files of a quarter degree. ETOPO's cell is 460 m,
//! wider than a strait like the Port Washington Narrows, which reads as land there; this one has the
//! channel. It covers the coasts of the United States only, and a build uses the squares it finds in the
//! folder: elsewhere the sea floor is ETOPO's.
//!
//! COST: a square is about 200 MB on disk and is read a tile at a time (`GeoTiff` from its file).

use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// A square's side, in degrees.
const SQUARE_DEG: f64 = 0.25;
/// Towards a square that is not in the folder the survey gives way to ETOPO over this far: the two differ
/// by metres, and the floor may not step.
const EDGE_M: f64 = 600.0;

/// A square by its north-west corner, in quarter degrees.
type Square = (i32, i32);

/// The squares in the folder.
#[derive(Default)]
pub struct Survey(HashMap<Square, PathBuf>);

impl Survey {
    /// The squares lying in `dir` (none, when there is no such folder).
    pub fn in_folder(dir: &Path) -> Self {
        let files = std::fs::read_dir(dir).into_iter().flatten().flatten();
        Survey(files.filter_map(|f| Some((square_of(f.file_name().to_str()?)?, f.path()))).collect())
    }

    #[allow(clippy::len_without_is_empty)]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// The file holding (lat, lon).
    pub fn file_at(&self, lat: f64, lon: f64) -> Option<&Path> {
        self.0.get(&square_at(lat, lon)).map(PathBuf::as_path)
    }

    /// How much of the floor at (lat, lon) is the survey's, 0 to 1: all of it, but for the fade beside a
    /// square that is missing.
    pub fn weight(&self, lat: f64, lon: f64) -> f64 {
        let (n, w) = square_at(lat, lon);
        if !self.0.contains_key(&(n, w)) {
            return 0.0;
        }
        let m_per_deg = (111_195.0, 111_195.0 * crate::det_math::cos(lat.to_radians()));
        let mut near = EDGE_M;
        for (dn, dw) in (-1..=1).flat_map(|a| (-1..=1).map(move |b| (a, b))) {
            if self.0.contains_key(&(n + dn, w + dw)) {
                continue;
            }
            let (north, west) = ((n + dn) as f64 * SQUARE_DEG, (w + dw) as f64 * SQUARE_DEG);
            let dy = (lat - north).max(north - SQUARE_DEG - lat).max(0.0) * m_per_deg.0;
            let dx = (west - lon).max(lon - west - SQUARE_DEG).max(0.0) * m_per_deg.1;
            near = near.min((dx * dx + dy * dy).sqrt());
        }
        let t = near / EDGE_M;
        t * t * (3.0 - 2.0 * t)
    }
}

fn square_at(lat: f64, lon: f64) -> Square {
    ((lat / SQUARE_DEG).ceil() as i32, (lon / SQUARE_DEG).floor() as i32)
}

/// The square a file holds, from NOAA's name for it: "ncei19_n47x75_w122x75_2023v1.tif".
fn square_of(name: &str) -> Option<Square> {
    let mut parts = name.strip_suffix(".tif")?.split('_').skip(1);
    let mut corner = |plus: char, minus: char| -> Option<i32> {
        let p = parts.next()?;
        let sign = if p.starts_with(plus) { 1.0 } else if p.starts_with(minus) { -1.0 } else { return None };
        let deg: f64 = p[1..].replace('x', ".").parse().ok()?;
        Some((sign * deg / SQUARE_DEG).round() as i32)
    };
    Some((corner('n', 's')?, corner('e', 'w')?))
}

/// The sea floor of a cell from the heights measured in it: the mean of those under water. A strait
/// narrower than the cell keeps its depth; counting the banks would fill it.
pub fn floor_of(heights: impl Iterator<Item = f64>) -> Option<f64> {
    let (mut sum, mut n) = (0.0, 0);
    for h in heights.filter(|h| *h < 0.0) {
        (sum, n) = (sum + h, n + 1);
    }
    (n > 0).then(|| sum / n as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Narrows lie in the square NOAA names after its north-west corner; the survey is whole inside,
    /// gone outside, and gives way without a step beside a missing square only. SEEN RED 2026-12-27
    /// with every neighbour taken as there: "at the west edge nothing is left of it: 1".
    #[test]
    fn a_square_fades_out_only_where_the_next_is_missing() {
        assert_eq!(square_of("ncei19_n47x75_w122x75_2023v1.tif"), Some(square_at(47.58, -122.64)));
        assert_eq!(square_of("ncei19_n47x75_w122x75_2023v1.json"), None);
        assert_eq!(square_of("readme.tif"), None);
        let s = Survey(["ncei19_n47x75_w122x75_a.tif", "ncei19_n47x75_w122x50_b.tif"].iter().map(|n| (square_of(n).unwrap(), PathBuf::from(n))).collect());
        assert_eq!(s.file_at(47.58, -122.64), Some(Path::new("ncei19_n47x75_w122x75_a.tif")));
        assert_eq!((s.weight(47.58, -122.64), s.weight(47.58, -122.80)), (1.0, 0.0));
        assert_eq!((s.weight(47.6, -122.5001), s.weight(47.6, -122.4999)), (1.0, 1.0), "two squares side by side are one sheet");
        assert!(s.weight(47.6, -122.7499) < 0.01, "at the west edge nothing is left of it: {}", s.weight(47.6, -122.7499));
        let walk: Vec<f64> = (0..=1000).map(|i| s.weight(47.6, -122.76 + i as f64 * 2e-5)).collect();
        assert!(walk.windows(2).all(|w| w[1] >= w[0] && w[1] - w[0] < 0.01) && walk[1000] > 0.9, "a step in the survey's edge");
    }

    /// Half the cell is a bank 10 m high, half a channel 9 m deep: the floor is the channel's. SEEN RED
    /// 2026-12-27 as the mean of all: 0.5 where -9 was sounded.
    #[test]
    fn a_channel_keeps_its_depth_between_its_banks() {
        assert_eq!(floor_of([10.0, -9.0, 10.0, -9.0].into_iter()), Some(-9.0));
        assert_eq!(floor_of([10.0, 3.0].into_iter()), None);
    }
}
