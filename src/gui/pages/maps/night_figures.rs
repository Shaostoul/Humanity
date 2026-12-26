//! What the Maps page's Night Sky draws from the star catalog, and where it stands on the map: the
//! stars bright enough to see, and the constellations' lines (2026-12-25).
//!
//! The figures are the 3D sky's own: the lines of `constellations.json`, their stars looked up in the
//! same catalog the sky draws (`renderer/stars.rs`, `StarCatalog::resolve_endpoint`). Until then the map
//! knew a star by its name in the short list `stars-catalog.json` only, and drew 97 of the 602 lines.
//! A line is drawn in short steps along the sky and carried over the map's edge ([`steps`]), so none
//! crosses the whole map (BUG-761).

use egui::Color32;
use glam::DVec3;
use std::collections::HashMap;
use std::sync::OnceLock;

use crate::renderer::stars::StarCatalog;

/// A place on the map: right ascension in hours (0 to 24), declination in degrees.
pub(super) type Spot = [f64; 2];

/// A constellation's lines, as the short steps they are drawn in, and the middle of its stars.
#[derive(Debug, Default)]
pub(super) struct Figure {
    pub(super) steps: Vec<[Spot; 2]>,
    pub(super) middle: Option<Spot>,
}

/// A star's dot.
pub(super) struct Dot {
    pub(super) at: Spot,
    pub(super) magnitude: f32,
    pub(super) colour: Color32,
}

/// What the map draws from the star catalog: the dots, and each constellation's figure by its
/// abbreviation.
#[derive(Default)]
pub(super) struct Sky {
    pub(super) dots: Vec<Dot>,
    pub(super) figures: HashMap<String, Figure>,
}

/// The faintest star drawn: about what the eye sees from a village.
const FAINTEST: f32 = 5.5;
/// The longest step of a figure's line, in degrees of sky.
const STEP_DEG: f64 = 2.0;

static SKY: OnceLock<Sky> = OnceLock::new();

/// Where a direction stands on the map (equatorial J2000, as the catalog's: x to the vernal equinox,
/// z to the north celestial pole).
fn spot(d: DVec3) -> Spot {
    let d = d.normalize_or_zero();
    [d.y.atan2(d.x).rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU * 24.0, d.z.clamp(-1.0, 1.0).asin().to_degrees()]
}

/// The line from star `a` to star `b` as the map draws it: short steps along the sky, so a line near a
/// pole bends as it does there. A step over the map's edge (0 hours beside 24) goes up to that edge and
/// on from the other one: drawn from end to end it crossed the whole map.
fn steps(a: DVec3, b: DVec3) -> Vec<[Spot; 2]> {
    let n = (a.angle_between(b).to_degrees() / STEP_DEG).ceil().max(1.0) as usize;
    let at = |i: usize| spot(a.lerp(b, i as f64 / n as f64));
    let mut out = Vec::with_capacity(n + 1);
    for i in 0..n {
        let (p, q) = (at(i), at(i + 1));
        let over = q[0] - p[0];
        if over.abs() <= 12.0 {
            out.push([p, q]);
            continue;
        }
        let (leave, enter) = if over < 0.0 { (24.0, 0.0) } else { (0.0, 24.0) };
        let t = (leave - p[0]) / (q[0] + leave - enter - p[0]);
        let dec = p[1] + (q[1] - p[1]) * t;
        out.push([p, [leave, dec]]);
        out.push([[enter, dec], q]);
    }
    out
}

/// Every constellation's figure, by its abbreviation, from the text of `constellations.json`.
fn figures(json: &str, catalog: &StarCatalog) -> HashMap<String, Figure> {
    let parsed: serde_json::Value = serde_json::from_str(json).unwrap_or_default();
    let star = |name: &serde_json::Value| Some(DVec3::from(catalog.resolve_endpoint(name.as_str()?)?.map(f64::from)));
    let one = |c: &serde_json::Value| {
        let (mut figure, mut middle) = (Figure::default(), DVec3::ZERO);
        for pair in c["lines"].as_array().into_iter().flatten() {
            let (Some(a), Some(b)) = (star(&pair[0]), star(&pair[1])) else { continue };
            figure.steps.extend(steps(a, b));
            middle += a + b;
        }
        figure.middle = (middle != DVec3::ZERO).then(|| spot(middle));
        Some((c["abbr"].as_str()?.to_string(), figure))
    };
    parsed.as_array().into_iter().flatten().filter_map(one).collect()
}

/// The stars and the lines, worked out once.
pub(super) fn sky() -> &'static Sky {
    SKY.get_or_init(|| {
        let dir = humanity_core::storage::data_dir();
        // The catalog that ships (tier 0): the larger ones hold only stars too faint to draw here.
        let Some(catalog) = StarCatalog::load(&dir, 0) else {
            log::warn!("Maps night sky: no star catalog, so no constellation lines and only the named stars");
            return Sky::default();
        };
        let dots = catalog
            .brighter_than(FAINTEST)
            .map(|(d, magnitude, ci)| {
                let [r, g, b] = crate::renderer::stars::ci_to_rgb(ci).map(|c| (c * 255.0) as u8);
                Dot { at: spot(DVec3::from(d.map(f64::from))), magnitude, colour: Color32::from_rgb(r, g, b) } // theme-exempt: star color from B-V index, physics, not theme
            })
            .collect();
        let json = humanity_core::embedded_data::read_data_or_embedded(&dir, "constellations.json").unwrap_or_default();
        Sky { dots, figures: figures(&json, &catalog) }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every line of every constellation is on the map, in steps no longer than their piece of sky, so
    /// none crosses the map from edge to edge.
    ///
    /// Seen red 2026-12-25 with each line one straight piece: "lines longer than their piece of sky:
    /// [\"Aqr [20.8, -9.5] to [21.5, -5.6]\", ...".
    #[test]
    fn every_line_is_drawn_and_none_crosses_the_map() {
        let data = std::path::PathBuf::from(env!("HUMANITY_REPO_ROOT")).join("data");
        let catalog = StarCatalog::load(&data, 0).expect("the star catalog that ships");
        let json = std::fs::read_to_string(data.join("constellations.json")).unwrap();
        let figures = figures(&json, &catalog);
        assert_eq!(figures.len(), 88, "every constellation");
        let bare: Vec<&str> = figures.iter().filter(|(_, f)| f.steps.is_empty() || f.middle.is_none()).map(|(abbr, _)| abbr.as_str()).collect();
        assert_eq!(bare, ["Vul"], "only Vulpecula, faint and drawn with no figure in the file, has no lines");
        let mut long = Vec::new();
        for (abbr, f) in &figures {
            for [p, q] in &f.steps {
                let across = (q[0] - p[0]).abs() * 15.0 * p[1].abs().max(q[1].abs()).to_radians().cos();
                if across > STEP_DEG * 1.1 || (q[1] - p[1]).abs() > STEP_DEG * 1.1 {
                    long.push(format!("{abbr} {p:.1?} to {q:.1?}"));
                }
            }
        }
        assert!(long.is_empty(), "lines longer than their piece of sky: {long:?}");
    }

    /// A line over the edge goes up to it and on from the other one, at one height.
    #[test]
    fn a_line_over_the_edge_goes_on_from_the_other_one() {
        let at = |ra: f64, dec: f64| {
            let (a, d) = ((ra * 15.0).to_radians(), dec.to_radians());
            DVec3::new(d.cos() * a.cos(), d.cos() * a.sin(), d.sin())
        };
        for (a, b, leave, enter) in [(at(23.9, 10.0), at(0.1, 12.0), 24.0, 0.0), (at(0.1, 12.0), at(23.9, 10.0), 0.0, 24.0)] {
            let s = steps(a, b);
            let i = s.iter().position(|[_, q]| q[0] == leave).expect("a step that ends at the edge");
            assert_eq!((s[i + 1][0][0], s[i + 1][0][1]), (enter, s[i][1][1]), "it goes on at the other edge, as high");
        }
    }
}
