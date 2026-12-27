//! Live Earth weather (v0.874): real global cloud cover in the game sky.
//!
//! Operator (2026-07-17): "Are you able to pull data from any source? Like a
//! global weather report and some how either bake one in and/or update it
//! dynamically? So, flying around Earth in-game shows the real-world
//! weather?" - yes: NASA GIBS serves the MODIS Cloud Fraction composite as
//! WMS imagery (public domain, the same source Worldview renders). A
//! background thread fetches the global equirect image, decodes the OFFICIAL
//! colormap back to fraction values, and hands the renderer a small RG8 grid:
//!   R = cloud fraction 0..255
//!   G = validity (255 = real data; 0 = no data here -> the shader falls
//!       back to procedural coverage for that spot)
//! Swath gaps and night-side no-data regions therefore blend seamlessly into
//! the procedural sky instead of leaving holes. The last good map is cached
//! on disk so an offline boot still shows yesterday's real weather.
//!
//! Endpoint: gibs.earthdata.nasa.gov WMS (no key, no account). The composite is
//! a day's, so once yesterday's is here nothing more is asked for until the next
//! day; until then a look every 30 min. Settings > Graphics > Planets carries the
//! "Live weather" toggle (off by default); off never spawns the thread.
//!
//! WHICH SATELLITE. Terra until 2026-12-26: it stopped observing on 2026-12-01, and
//! GIBS went on answering with empty maps, so the sky kept an old map or made its
//! clouds up and nobody was told. Aqua carries the same instrument, and its layer
//! names the same color table (compared that day: every dot of its maps is one of
//! [`PALETTE`]'s colors). NASA plans Aqua's end for about September 2027. The page
//! says how old the clouds are and whose they are ([`news`]).

use crate::net::http::RequestExt;
use std::path::PathBuf;
use std::sync::mpsc::Sender;

/// Weather grid dimensions (equirect). Canonical values live in the core
/// (`humanity_core::weather_map`, compiled in every feature set); aliased here for the fetcher.
pub const WEATHER_W: u32 = humanity_core::weather_map::WEATHER_MAP_W;
pub const WEATHER_H: u32 = humanity_core::weather_map::WEATHER_MAP_H;

const WMS_URL: &str = "https://gibs.earthdata.nasa.gov/wms/epsg4326/best/wms.cgi?SERVICE=WMS&REQUEST=GetMap&VERSION=1.3.0&LAYERS=MODIS_Aqua_Cloud_Fraction_Day&CRS=EPSG:4326&BBOX=-90,-180,90,180&WIDTH=1440&HEIGHT=720&FORMAT=image/png";

/// A map no older than this many days is the newest there is: a day's map is whole once that day is over.
const NEWEST_DAYS: i64 = 2;

/// The clouds of one day.
pub struct CloudMap {
    /// Two bytes a point: how much of it is cloud, and how far to trust that.
    pub grid: Vec<u8>,
    /// The day the satellite took them, in days since 1970-01-01, UTC.
    pub day: i64,
}

impl CloudMap {
    /// As it is kept on the disk: the day, then the grid.
    fn to_bytes(&self) -> Vec<u8> {
        [&self.day.to_le_bytes()[..], &self.grid].concat()
    }

    fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let (day, grid) = bytes.split_first_chunk::<8>()?;
        (grid.len() == (WEATHER_W * WEATHER_H * 2) as usize).then(|| Self { grid: grid.to_vec(), day: i64::from_le_bytes(*day) })
    }
}

/// What there is to say about the clouds on the sky, for the settings page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum News {
    /// No map yet, and the first look is still under way.
    Looking,
    /// None came: the clouds are made up.
    Nothing,
    /// The newest map there is, this many days old.
    Newest(i64),
    /// An older one, this many days old: no newer one has come.
    Old(i64),
}

/// The day of the map on the sky, and whether a look has ended.
static HELD: std::sync::Mutex<(Option<i64>, bool)> = std::sync::Mutex::new((None, false));

/// What the page says now.
pub fn news() -> News {
    let (day, looked) = *HELD.lock().unwrap_or_else(|e| e.into_inner());
    news_of(day, looked, today())
}

fn news_of(day: Option<i64>, looked: bool, today: i64) -> News {
    match day.map(|d| (today - d).max(0)) {
        None if looked => News::Nothing,
        None => News::Looking,
        Some(age) if age <= NEWEST_DAYS => News::Newest(age),
        Some(age) => News::Old(age),
    }
}

/// The days worth asking for, newest first: yesterday's and the day before's, but none the sky already has.
fn days_to_ask(held: Option<i64>, today: i64) -> impl Iterator<Item = i64> {
    (1..=NEWEST_DAYS).map(move |ago| today - ago).filter(move |&d| held.is_none_or(|h| d > h))
}

/// Today in days since 1970-01-01, UTC.
fn today() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64).div_euclid(86400)
}

/// Days-since-1970-01-01 -> (year, month, day): Hinnant's civil-from-days, so
/// one date needs no crate.
fn civil_from_unix_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// NASA GIBS MODIS_Cloud_Fraction colormap: RGB -> cloud fraction %.
/// Parsed from gibs.earthdata.nasa.gov/colormaps/v1.3/MODIS_Cloud_Fraction.xml
/// (101 entries, purple 0% -> red 100%; gray 192,192,192 = no-data fill).
const PALETTE: [([u8; 3], u8); 101] = [
    ([102, 0, 119], 0),
    ([102, 1, 119], 1),
    ([102, 2, 119], 2),
    ([102, 3, 119], 3),
    ([102, 4, 119], 4),
    ([102, 5, 119], 5),
    ([183, 15, 141], 6),
    ([183, 16, 141], 7),
    ([183, 17, 141], 8),
    ([183, 18, 141], 9),
    ([183, 19, 141], 10),
    ([183, 20, 141], 11),
    ([0, 0, 100], 12),
    ([0, 1, 100], 13),
    ([0, 2, 100], 14),
    ([0, 3, 100], 15),
    ([0, 4, 100], 16),
    ([0, 5, 100], 17),
    ([0, 6, 100], 18),
    ([0, 0, 170], 19),
    ([0, 1, 170], 20),
    ([0, 2, 170], 21),
    ([0, 3, 170], 22),
    ([0, 4, 170], 23),
    ([0, 5, 170], 24),
    ([0, 0, 255], 25),
    ([0, 1, 255], 26),
    ([0, 2, 255], 27),
    ([0, 3, 255], 28),
    ([0, 4, 255], 29),
    ([0, 5, 255], 30),
    ([0, 136, 238], 31),
    ([1, 136, 238], 32),
    ([2, 136, 238], 33),
    ([3, 136, 238], 34),
    ([4, 136, 238], 35),
    ([5, 136, 238], 36),
    ([6, 136, 238], 37),
    ([0, 80, 0], 38),
    ([1, 80, 0], 39),
    ([2, 80, 0], 40),
    ([3, 80, 0], 41),
    ([4, 80, 0], 42),
    ([5, 80, 0], 43),
    ([0, 136, 0], 44),
    ([1, 136, 0], 45),
    ([2, 136, 0], 46),
    ([3, 136, 0], 47),
    ([4, 136, 0], 48),
    ([5, 136, 0], 49),
    ([0, 220, 0], 50),
    ([1, 220, 0], 51),
    ([2, 220, 0], 52),
    ([3, 220, 0], 53),
    ([4, 220, 0], 54),
    ([5, 220, 0], 55),
    ([6, 220, 0], 56),
    ([255, 255, 0], 57),
    ([255, 255, 1], 58),
    ([255, 255, 2], 59),
    ([255, 255, 3], 60),
    ([255, 255, 4], 61),
    ([255, 255, 5], 62),
    ([240, 190, 64], 63),
    ([240, 190, 65], 64),
    ([240, 190, 66], 65),
    ([240, 190, 67], 66),
    ([240, 190, 68], 67),
    ([240, 190, 69], 68),
    ([187, 136, 0], 69),
    ([187, 136, 1], 70),
    ([187, 136, 2], 71),
    ([187, 136, 3], 72),
    ([187, 136, 4], 73),
    ([187, 136, 5], 74),
    ([187, 136, 6], 75),
    ([122, 90, 3], 76),
    ([122, 90, 4], 77),
    ([122, 90, 5], 78),
    ([122, 90, 6], 79),
    ([122, 90, 7], 80),
    ([122, 90, 8], 81),
    ([110, 0, 0], 82),
    ([110, 0, 1], 83),
    ([110, 0, 2], 84),
    ([110, 0, 3], 85),
    ([110, 0, 4], 86),
    ([110, 0, 5], 87),
    ([170, 0, 0], 88),
    ([170, 0, 1], 89),
    ([170, 0, 2], 90),
    ([170, 0, 3], 91),
    ([170, 0, 4], 92),
    ([170, 0, 5], 93),
    ([170, 0, 6], 94),
    ([255, 0, 0], 95),
    ([255, 0, 1], 96),
    ([255, 0, 2], 97),
    ([255, 0, 3], 98),
    ([255, 0, 4], 99),
    ([255, 0, 5], 100),
];

/// Where the last good map is cached (survives offline boots).
pub fn cache_path() -> PathBuf {
    // The OS folder (`storage::os_root`; a test build's stand-in folder, BUG-443).
    if let Some(root) = humanity_core::storage::os_root() {
        let dir = root.join("cache");
        let _ = std::fs::create_dir_all(&dir);
        return dir.join("earth_weather.rg");
    }
    PathBuf::from("earth_weather.rg")
}

/// Decode the WMS PNG into the RG8 grid. Exact palette matching against the
/// official colormap; anything else (gray fill, transparent, antialiased
/// off-palette pixels) becomes validity 0.
fn decode(png_bytes: &[u8]) -> Option<Vec<u8>> {
    // Under the one picture limit (BUG-442): bytes from the network.
    let img = humanity_protocol::picture_decode::decode_picture(png_bytes).ok()?.to_rgba8();
    if img.width() != WEATHER_W || img.height() != WEATHER_H {
        log::warn!("[Weather] unexpected image size {}x{}", img.width(), img.height());
        return None;
    }
    let mut out = vec![0u8; (WEATHER_W * WEATHER_H * 2) as usize];
    let mut valid_px = 0usize;
    // Nearest-palette classification, not exact matching: the WMS resamples
    // the source imagery to our grid, so most pixels are BLENDS of adjacent
    // palette colors (exact matching left only 12% valid on first boot).
    // The rainbow ramp is a smooth curve in RGB, so blends of neighbors stay
    // near the curve; blends into the gray/white no-data fill drift far from
    // every entry and fail the distance gate below.
    let dist2 = |a: [u8; 3], b: [u8; 3]| -> i32 {
        let dr = a[0] as i32 - b[0] as i32;
        let dg = a[1] as i32 - b[1] as i32;
        let db = a[2] as i32 - b[2] as i32;
        dr * dr + dg * dg + db * db
    };
    // Anything nearer to a no-data anchor than to every palette color is
    // invalid regardless of distance (gray fill, white unfilled tiles,
    // black background).
    const NO_DATA: [[u8; 3]; 3] = [[192, 192, 192], [255, 255, 255], [0, 0, 0]];
    // Max accepted squared distance to the nearest palette color (~55 per
    // channel total): rejects data/no-data boundary blends.
    const MAX_D2: i32 = 3000;
    for (i, p) in img.pixels().enumerate() {
        let [r, g, b, a] = p.0;
        if a < 128 {
            continue;
        }
        let px = [r, g, b];
        let mut best_d2 = i32::MAX;
        let mut best_frac = 0u8;
        for (rgb, frac) in PALETTE {
            let d = dist2(px, rgb);
            if d < best_d2 {
                best_d2 = d;
                best_frac = frac;
            }
        }
        let nodata_d2 = NO_DATA.iter().map(|n| dist2(px, *n)).min().unwrap_or(i32::MAX);
        if best_d2 <= MAX_D2 && best_d2 < nodata_d2 {
            out[i * 2] = (best_frac as u32 * 255 / 100) as u8;
            out[i * 2 + 1] = 255;
            valid_px += 1;
        }
    }
    // Swath-slit inpainting (v0.878.2, operator: "the cloud layer is tiling
    // a bunch"): MODIS orbits leave regular NARROW no-data slits between
    // swaths. Rendering them via the validity fallback put a drifting
    // PROCEDURAL stripe between two pinned REAL swaths - hard vertical
    // seams marching across the disc. Real cloud fields are continuous, so
    // fill any gap up to ~24 px (~6 deg longitude) by linear interpolation
    // between its row's bracketing REAL samples (with horizontal wrap);
    // wider gaps (night side of a partial composite) stay procedural.
    const MAX_GAP: usize = 24;
    let w = WEATHER_W as usize;
    for row in 0..WEATHER_H as usize {
        let base = row * w;
        let mut col = 0usize;
        while col < w {
            if out[(base + col) * 2 + 1] != 0 {
                col += 1;
                continue;
            }
            // A run of invalid columns [col, end).
            let mut end = col;
            while end < w && out[(base + end) * 2 + 1] == 0 {
                end += 1;
            }
            let run = end - col;
            // Wrapped neighbors: the column before the run and after it.
            let left = (col + w - 1) % w;
            let right = end % w;
            let lv = out[(base + left) * 2 + 1] != 0;
            let rv = out[(base + right) * 2 + 1] != 0;
            if run <= MAX_GAP && lv && rv {
                let a = out[(base + left) * 2] as f32;
                let b = out[(base + right) * 2] as f32;
                for (i, c) in (col..end).enumerate() {
                    let t = (i + 1) as f32 / (run + 1) as f32;
                    out[(base + c) * 2] = (a + (b - a) * t) as u8;
                    out[(base + c) * 2 + 1] = 255;
                    valid_px += 1;
                }
            }
            col = end;
        }
    }
    // Swath-boundary softening (v0.880, operator: "I still keep catching
    // hard seams in the clouds"): adjacent MODIS swaths are captured HOURS
    // apart, so the composite has razor-straight discontinuities where the
    // cloud field genuinely jumped between passes. A separable [1,2,1]
    // blur over the fraction channel (valid samples only) turns those steps
    // into gradients - soft fronts instead of knife lines - while real
    // weather structure keeps its shape. Widened to 3 passes per axis
    // (v0.1014, operator: "weird cloud artifacts indicated by the straight
    // hard lines"): one pass left a ~2-texel (~56 km) step that the
    // shader's coverage smoothstep re-sharpened into a visible ruler line
    // across thousand-km masses; three passes spread it over ~130 km, and
    // the procedural meso octaves re-add all the fine structure anyway
    // (the map is a placement mask, not an opacity).
    {
        let w = WEATHER_W as usize;
        let h = WEATHER_H as usize;
        let pass = |horizontal: bool, buf: &mut Vec<u8>| {
            let src: Vec<u8> = buf.clone();
            for y in 0..h {
                for x in 0..w {
                    let i = y * w + x;
                    if src[i * 2 + 1] == 0 {
                        continue;
                    }
                    let (pa, pb) = if horizontal {
                        (y * w + (x + w - 1) % w, y * w + (x + 1) % w)
                    } else {
                        (
                            y.saturating_sub(1) * w + x,
                            (y + 1).min(h - 1) * w + x,
                        )
                    };
                    let mut sum = src[i * 2] as u32 * 2;
                    let mut wt = 2u32;
                    for n in [pa, pb] {
                        if src[n * 2 + 1] != 0 {
                            sum += src[n * 2] as u32;
                            wt += 1;
                        }
                    }
                    buf[i * 2] = (sum / wt) as u8;
                }
            }
        };
        for _ in 0..3 {
            pass(true, &mut out);
            pass(false, &mut out);
        }
        // Date-line seam (v0.1025, operator: a razor-straight vertical
        // cloud WALL at lon ~180 in the 110 km screenshot): the daily
        // composite's day boundary meets itself there with a hard
        // fraction step that the global 3-pass blur only spreads ~130 km.
        // Extra horizontal-only passes restricted to the wrap columns
        // widen that one seam to a ~400 km front.
        let seam = 24usize;
        for _ in 0..8 {
            let src: Vec<u8> = out.clone();
            for y in 0..h {
                for x in (0..seam).chain(w - seam..w) {
                    let i = y * w + x;
                    if src[i * 2 + 1] == 0 {
                        continue;
                    }
                    let pa = y * w + (x + w - 1) % w;
                    let pb = y * w + (x + 1) % w;
                    let mut sum = src[i * 2] as u32 * 2;
                    let mut wt = 2u32;
                    for n in [pa, pb] {
                        if src[n * 2 + 1] != 0 {
                            sum += src[n * 2] as u32;
                            wt += 1;
                        }
                    }
                    out[i * 2] = (sum / wt) as u8;
                }
            }
        }
    }
    feather_validity(&mut out);
    // A mostly-empty map (endpoint hiccup, wrong layer state) is worse than
    // keeping the cache: require at least 20% real coverage to accept.
    if valid_px * 5 < (WEATHER_W * WEATHER_H) as usize {
        log::warn!(
            "[Weather] map only {:.0}% valid - keeping previous data",
            valid_px as f32 * 100.0 / (WEATHER_W * WEATHER_H) as f32
        );
        return None;
    }
    log::info!(
        "[Weather] live cloud map decoded: {:.0}% real data coverage",
        valid_px as f32 * 100.0 / (WEATHER_W * WEATHER_H) as f32
    );
    Some(out)
}

/// Validity feather (v0.1014, operator: "weird cloud artifacts indicated by
/// the straight hard lines"): the G channel used to be BINARY (255 real /
/// 0 procedural), so at every wide no-data border (night-side swath edges
/// beyond the inpainter's reach) the shader's `mix(proc, live, w.g)`
/// flipped between two entirely different cloud LAYOUTS inside one
/// bilinear texel (~28 km) - a razor-straight, planet-length seam. This
/// turns G into a distance ramp: 0 at the border, full 255 only
/// FEATHER_TX texels (~500 km) into real data, so live and procedural
/// skies crossfade over a real front's width. L1 chamfer distance
/// transform, two rounds so the propagation crosses the antimeridian wrap.
pub(crate) fn feather_validity(out: &mut [u8]) {
    const FEATHER_TX: u16 = 18;
    let w = WEATHER_W as usize;
    let h = WEATHER_H as usize;
    let mut dist = vec![u16::MAX; w * h];
    let mut any_invalid = false;
    for i in 0..w * h {
        if out[i * 2 + 1] == 0 {
            dist[i] = 0;
            any_invalid = true;
        }
    }
    if !any_invalid {
        return; // fully valid map - nothing to feather
    }
    for _round in 0..2 {
        // Forward: distance flows right/down (x wraps, y clamps).
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                let left = dist[y * w + (x + w - 1) % w].saturating_add(1);
                let up = if y > 0 { dist[(y - 1) * w + x].saturating_add(1) } else { u16::MAX };
                dist[i] = dist[i].min(left).min(up);
            }
        }
        // Backward: distance flows left/up.
        for y in (0..h).rev() {
            for x in (0..w).rev() {
                let i = y * w + x;
                let right = dist[y * w + (x + 1) % w].saturating_add(1);
                let down = if y + 1 < h { dist[(y + 1) * w + x].saturating_add(1) } else { u16::MAX };
                dist[i] = dist[i].min(right).min(down);
            }
        }
    }
    for i in 0..w * h {
        if out[i * 2 + 1] != 0 {
            let d = dist[i].min(FEATHER_TX) as u32;
            out[i * 2 + 1] = (d * 255 / FEATHER_TX as u32) as u8;
        }
    }
}

/// The newest map there is that the sky does not have yet.
fn fetch_newer(held: Option<i64>) -> Option<CloudMap> {
    // The current UTC day's composite is mostly-empty swaths until late in
    // the day (first boot measured 12% valid without TIME). Yesterday's
    // composite is complete; the day before is the fallback if yesterday is
    // still processing.
    for day in days_to_ask(held, today()) {
        let (y, m, d) = civil_from_unix_days(day);
        let url = format!("{WMS_URL}&TIME={y:04}-{m:02}-{d:02}");
        let Ok(resp) = crate::net::http::get(&url).within(std::time::Duration::from_secs(30)).call() else {
            continue;
        };
        let mut bytes = Vec::new();
        use std::io::Read as _;
        if resp.into_body().into_reader().take(16 * 1024 * 1024).read_to_end(&mut bytes).is_err() {
            continue;
        }
        if let Some(grid) = decode(&bytes) {
            return Some(CloudMap { grid, day });
        }
    }
    None
}

/// Spawn the background loop: send the kept map at once (offline first), then look for a newer
/// one every 30 minutes while there can be one. Each that comes is kept and sent to the render thread.
pub fn spawn(tx: Sender<CloudMap>) {
    std::thread::spawn(move || {
        let cache = cache_path();
        let note = |day: Option<i64>, looked: bool| *HELD.lock().unwrap_or_else(|e| e.into_inner()) = (day, looked);
        let kept = std::fs::read(&cache).ok().and_then(|b| CloudMap::from_bytes(&b));
        let mut held = kept.as_ref().map(|m| m.day);
        note(held, false);
        if let Some(map) = kept {
            log::info!("[Weather] the kept cloud map loaded, {} days old", today() - map.day);
            let _ = tx.send(map);
        }
        loop {
            if let Some(map) = fetch_newer(held) {
                held = Some(map.day);
                let _ = std::fs::write(&cache, map.to_bytes());
                if tx.send(map).is_err() {
                    return; // renderer gone - shut down quietly
                }
            }
            note(held, true);
            std::thread::sleep(std::time::Duration::from_secs(30 * 60));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_covers_the_full_fraction_range() {
        // 0% and 100% anchors from the official colormap must be present,
        // and every value 0..=100 must appear exactly once.
        let mut seen = [false; 101];
        for (_, v) in PALETTE {
            assert!(v <= 100, "fraction out of range: {v}");
            assert!(!seen[v as usize], "duplicate fraction {v}");
            seen[v as usize] = true;
        }
        assert!(seen.iter().all(|s| *s), "missing fraction values");
        let lut: std::collections::HashMap<[u8; 3], u8> = PALETTE.iter().copied().collect();
        assert_eq!(lut.get(&[102, 0, 119]), Some(&0), "purple = 0%");
        assert_eq!(lut.get(&[255, 0, 5]), Some(&100), "red = 100%");
        assert_eq!(lut.get(&[192, 192, 192]), None, "gray fill is NOT data");
    }

    /// The page never calls an old map new, nor made-up clouds real.
    #[test]
    fn the_page_says_how_old_the_clouds_are() {
        assert_eq!(news_of(None, false, 100), News::Looking);
        assert_eq!(news_of(None, true, 100), News::Nothing);
        assert_eq!((news_of(Some(99), true, 100), news_of(Some(98), true, 100)), (News::Newest(1), News::Newest(2)));
        assert_eq!((news_of(Some(97), true, 100), news_of(Some(60), false, 100)), (News::Old(3), News::Old(40)));
        assert_eq!(news_of(Some(101), true, 100), News::Newest(0), "a clock set back");
        let words = std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/data/i18n/en.json")).expect("the words");
        let words: serde_json::Value = serde_json::from_str(&words).expect("json");
        for line in ["live_weather_newest", "live_weather_old"] {
            for form in ["one", "other"] {
                let said = words["graphics"][line][form].as_str().unwrap_or_default();
                assert!(WMS_URL.contains("MODIS_Aqua_") && said.contains("Aqua") && said.contains("{{n}}"), "{line}.{form} names the satellite that is asked, and the days: {said}");
            }
        }
    }

    #[test]
    fn only_a_newer_map_is_asked_for() {
        let ask = |held| days_to_ask(held, 100).collect::<Vec<_>>();
        assert_eq!((ask(None), ask(Some(60))), (vec![99, 98], vec![99, 98]));
        assert_eq!((ask(Some(98)), ask(Some(99))), (vec![99], vec![]), "a day's map does not change any more");
    }

    /// A satellite that has stopped is answered for with an empty map (Terra, 2026-12-01): that is no map.
    #[test]
    fn an_empty_map_is_no_map() {
        let png = |dot: [u8; 4]| {
            let mut out = std::io::Cursor::new(Vec::new());
            image::RgbaImage::from_pixel(WEATHER_W, WEATHER_H, image::Rgba(dot)).write_to(&mut out, image::ImageFormat::Png).expect("a png");
            out.into_inner()
        };
        assert!(decode(&png([0, 0, 0, 0])).is_none(), "nothing in it");
        assert!(decode(&png([192, 192, 192, 255])).is_none(), "NASA's gray for no data");
        let half = decode(&png([0, 220, 0, 255])).expect("half covered, all over the world");
        assert!(half.chunks_exact(2).all(|p| p == [127, 255]), "{:?}", &half[..4]);
    }

    #[test]
    fn a_kept_map_knows_its_day() {
        let map = CloudMap { grid: vec![7; (WEATHER_W * WEATHER_H * 2) as usize], day: 20_812 };
        let back = CloudMap::from_bytes(&map.to_bytes()).expect("as it was kept");
        assert_eq!((back.day, back.grid), (map.day, map.grid.clone()));
        assert!(CloudMap::from_bytes(&map.grid).is_none(), "one without its day cannot say how old it is");
    }

    #[test]
    fn civil_date_known_answers() {
        assert_eq!(civil_from_unix_days(0), (1970, 1, 1));
        assert_eq!(civil_from_unix_days(19_723), (2024, 1, 1)); // leap year start
        assert_eq!(civil_from_unix_days(19_782), (2024, 2, 29)); // leap day
        assert_eq!(civil_from_unix_days(20_651), (2026, 7, 17));
    }

    #[test]
    fn feather_ramps_validity_from_wide_gap_borders() {
        // Left half valid, right half a wide no-data gap: validity must
        // ramp up gradually with distance from the border, not step.
        let w = WEATHER_W as usize;
        let h = WEATHER_H as usize;
        let mut buf = vec![0u8; w * h * 2];
        for y in 0..h {
            for x in 0..(w / 2) {
                buf[(y * w + x) * 2] = 128;
                buf[(y * w + x) * 2 + 1] = 255;
            }
        }
        feather_validity(&mut buf);
        let row = (h / 2) * w;
        let border = w / 2 - 1; // last valid column
        let near = buf[(row + border) * 2 + 1];
        let mid = buf[(row + border - 9) * 2 + 1];
        let deep = buf[(row + border - 30) * 2 + 1];
        assert!(near < 32, "border texel should be near-procedural: {near}");
        assert!(
            mid > near && mid < 240,
            "mid-feather should be a partial blend: {mid} (near {near})"
        );
        assert_eq!(deep, 255, "deep interior must stay fully live");
        // Invalid texels stay 0.
        assert_eq!(buf[(row + w / 2 + 5) * 2 + 1], 0);
    }

    #[test]
    fn feather_crosses_the_antimeridian_wrap() {
        // A gap at x=0 must feather the x = W-1 edge too (equirect wraps).
        let w = WEATHER_W as usize;
        let h = WEATHER_H as usize;
        let mut buf = vec![0u8; w * h * 2];
        for y in 0..h {
            for x in 8..w {
                buf[(y * w + x) * 2 + 1] = 255;
            }
        }
        feather_validity(&mut buf);
        let row = (h / 2) * w;
        let wrapped = buf[(row + w - 1) * 2 + 1];
        assert!(
            wrapped > 0 && wrapped < 255,
            "wrap-adjacent texel should be mid-feather: {wrapped}"
        );
    }

    #[test]
    fn feather_noops_on_a_fully_valid_map() {
        let w = WEATHER_W as usize;
        let h = WEATHER_H as usize;
        let mut buf = vec![0u8; w * h * 2];
        for i in 0..w * h {
            buf[i * 2 + 1] = 255;
        }
        feather_validity(&mut buf);
        assert!(buf.iter().skip(1).step_by(2).all(|v| *v == 255));
    }
}
