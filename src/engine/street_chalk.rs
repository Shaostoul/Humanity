//! CHALK ON THE SHIP'S STREETS (2026-12-24, docs/design/surface-marks.md, "Chalk"): suns, houses, a hopscotch, a greeting,
//! as children leave them on a quiet road, and some of it in chalk that glows after dark.
//!
//! Which drawings there are is data/art/drawings.ron; crates/humanity-art draws them once, on another core, and the
//! renderer keeps them (surface_art.rs). Where they lie is `chalk` in data/marks/paths.ron: a place every so many metres
//! along each street. A place's own number and the ship's date say what is on it, so everybody aboard sees the same
//! drawings, each is walked on for its week and then another stands there, and nothing is sent.

use std::path::Path;

use glam::DVec3;
use humanity_core::embedded_data::load_data_or_embedded;
use humanity_ship::floor::Floor;
use humanity_ship::ship_gen::RingGrid;

use crate::engine::street_grass::{dice, streets_near};
use crate::engine::path_stones::Chalk;
use crate::renderer::surface_art;

/// How far a drawing may be turned from square to its street, radians to each side.
const ASKEW: f32 = 0.22;

/// How big a drawing is, metres, and whether it may lie mirrored.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Sheet {
    size_m: (f32, f32),
    may_mirror: bool,
}

/// The drawings, drawn, and as the shader reads them.
struct Drawn {
    sheets: Vec<Sheet>,
    rows: Vec<[u32; 4]>,
}

/// One drawing on a street, in the plan's metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Laid {
    pub at: DVec3,
    pub up: DVec3,
    /// The way its top points.
    pub ahead: DVec3,
    /// Half of how wide and how high it is.
    pub half: (f32, f32),
    pub picture: u16,
    pub mirrored: bool,
    /// How much of it is still there, 0 to 1.
    pub left: f32,
    pub glows: bool,
}

/// The drawings of the data folder, drawn. None when a file does not read or they do not fit (said in the log).
fn drawn(dir: &Path) -> Option<Drawn> {
    let text = |b: &[u8]| std::str::from_utf8(b).map(str::to_string).map_err(|e| e.to_string());
    let letters = load_data_or_embedded(dir, "art/letters.ron", |b| humanity_art::drawing::letters(&text(b)?)).ok()?;
    load_data_or_embedded(dir, "art/drawings.ron", |b| {
        let all = humanity_art::drawing::Drawings::parse(&text(b)?, &letters)?;
        let pictures = all.draw(&letters);
        let sheets = pictures.iter().zip(&all.drawings).map(|(p, d)| Sheet { size_m: p.size_m(), may_mirror: d.may_mirror }).collect();
        Ok(Drawn { sheets, rows: surface_art::pack(&pictures)? })
    })
    .ok()
}

/// The drawings within `far_m` of `eye` on the ship's day `days` (counted on from its first, with its fraction).
fn gather(chalk: &Chalk, sheets: &[Sheet], rings: &[(&RingGrid, &Floor)], eye: DVec3, far_m: f64, days: f64) -> Vec<Laid> {
    let mut out = Vec::new();
    let (every, clear) = (f64::from(chalk.every_m), f64::from(chalk.clear_m));
    for (grid, floor) in rings {
        for (n, strip) in chalk.strips.iter().enumerate() {
            let wide = strip.across.1 - strip.across.0;
            for street in streets_near(grid, floor, strip.street, eye, far_m) {
                let places = ((street.long_m - 2.0 * clear) / every).floor() as i64;
                let near = |m: f64| ((m - clear) / every).floor() as i64;
                for i in near(street.eye_m - far_m).max(0)..=near(street.eye_m + far_m).min(places - 1) {
                    let place = [street.row * 8 + n as i64, street.block, i];
                    // Each place has its own day on which somebody draws anew.
                    let times = days / f64::from(chalk.days) + f64::from(dice([place[0], place[1], place[2], -1], 0));
                    let (time, age) = (times.floor(), times.fract() as f32);
                    let d = |k: u32| dice([place[0], place[1], place[2], time as i64], k);
                    if sheets.is_empty() || d(0) >= strip.share {
                        continue;
                    }
                    let picture = ((d(1) * sheets.len() as f32) as usize).min(sheets.len() - 1);
                    let (w, h) = sheets[picture].size_m;
                    // Its top points on along the street, back along it, or to either side, where there is room for that.
                    let quarter = if h <= wide { (d(2) * 4.0) as u8 } else { 2 * (d(2) * 2.0) as u8 };
                    let sideways = quarter % 2 == 1;
                    let (long, across) = if sideways { (w, h) } else { (h, w) };
                    if across > wide || f64::from(long) > every {
                        continue;
                    }
                    // As askew as the strip's width lets it be.
                    let askew = ASKEW.min((wide - across) / long) * (2.0 * d(3) - 1.0);
                    let room = (wide - across - long * askew.abs()).max(0.0);
                    let on = clear + (i as f64 + 0.5) * every + (every - f64::from(long + across * ASKEW)).max(0.0) * f64::from(d(4) - 0.5);
                    let (at, turned) = street.ground(on, f64::from((strip.across.0 + strip.across.1) / 2.0 + room * (d(5) - 0.5)));
                    if at.distance_squared(eye) > far_m * far_m {
                        continue;
                    }
                    let (up, along) = street.ways(turned);
                    let turn = f64::from(f32::from(quarter) * std::f32::consts::FRAC_PI_2 + askew);
                    // Drawn within the hour, walked on for its days, and washed away on the last of them.
                    let left = (1.0 - (1.0 - chalk.wears_to) * age) * (age / 0.006).min(1.0) * ((1.0 - age) / 0.02).min(1.0);
                    out.push(Laid {
                        at,
                        up,
                        ahead: along * turn.cos() + along.cross(up) * turn.sin(),
                        half: (w / 2.0, h / 2.0),
                        picture: picture as u16,
                        mirrored: sheets[picture].may_mirror && d(6) < 0.5,
                        left,
                        glows: d(7) < chalk.glows,
                    });
                }
            }
        }
    }
    out
}

/// The drawings of the streets.
#[derive(Default)]
pub(crate) struct StreetChalk {
    drawn: Option<Drawn>,
    drawing: Option<std::thread::JoinHandle<Option<Drawn>>>,
    /// Whether the renderer was given them.
    given: bool,
}

impl StreetChalk {
    /// The pictures for the renderer, when it does not have them: they are drawn beside the game, once, and again when their
    /// file was saved. `has`: whether it holds any.
    pub(crate) fn pictures(&mut self, has: bool) -> Option<&[[u32; 4]]> {
        if self.drawn.is_none() && self.drawing.is_none() {
            self.drawing = Some(std::thread::spawn(|| drawn(&humanity_core::storage::data_dir())));
        }
        if let Some(done) = self.drawing.take_if(|d| d.is_finished()) {
            self.drawn = Some(done.join().ok().flatten().unwrap_or(Drawn { sheets: Vec::new(), rows: Vec::new() }));
            self.given = false;
        }
        let rows = &self.drawn.as_ref()?.rows;
        let wants = !rows.is_empty() && !(self.given && has);
        self.given = true;
        wants.then_some(rows.as_slice())
    }

    /// Those near the eye, once they are drawn.
    pub(crate) fn near(&self, chalk: &Chalk, rings: &[(&RingGrid, &Floor)], eye: DVec3, far_m: f64, days: f64) -> Vec<Laid> {
        match &self.drawn {
            Some(d) if self.given => gather(chalk, &d.sheets, rings, eye, far_m, days),
            _ => Vec::new(),
        }
    }
}

#[cfg(test)]
#[path = "street_chalk_tests.rs"]
mod tests;
