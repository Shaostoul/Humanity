//! CHALK AND PAINT ON THE SHIP'S STREETS (2026-12-24, docs/design/surface-marks.md, "Chalk and paint"): suns, houses, a
//! hopscotch, as children leave them on a quiet road, sprayed words and flowers, and some of it glows after dark.
//!
//! Which drawings there are is data/art/drawings.ron; crates/humanity-art draws them once, on another core, and the
//! renderer keeps them (surface_art.rs). Where they lie is `art` in data/marks/paths.ron: a place every so many metres
//! along each street. A place's own number and the ship's date say what is on it, so everybody aboard sees the same
//! drawings, each is walked on for its days and then another lies there, and nothing is sent.

use std::path::Path;

use glam::DVec3;
use humanity_core::embedded_data::load_data_or_embedded;
use humanity_ship::floor::Floor;
use humanity_ship::ship_gen::RingGrid;

use crate::engine::street_grass::{dice, streets_near};
use crate::engine::path_stones::Art;
use crate::renderer::surface_art;

/// How far a drawing may be turned from square to its street, radians to each side.
const ASKEW: f32 = 0.22;

/// What a drawing is drawn with, how big it is, metres, and whether it may lie mirrored.
#[derive(Debug, Clone, PartialEq)]
struct Sheet {
    kind: String,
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
    /// Which of `Art::with` it is drawn with.
    pub with: usize,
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
        let sheets = pictures.iter().zip(&all.drawings).map(|(p, d)| Sheet { kind: d.kind.clone(), size_m: p.size_m(), may_mirror: d.may_mirror }).collect();
        Ok(Drawn { sheets, rows: surface_art::pack(&pictures)? })
    })
    .ok()
}

/// The drawings within `far_m` of `eye` on the ship's day `days` (counted on from its first, with its fraction).
fn gather(art: &Art, sheets: &[Sheet], rings: &[(&RingGrid, &Floor)], eye: DVec3, far_m: f64, days: f64) -> Vec<Laid> {
    let mut out = Vec::new();
    let (every, clear) = (f64::from(art.every_m), f64::from(art.clear_m));
    let of: Vec<Vec<usize>> = art.with.iter().map(|w| (0..sheets.len()).filter(|i| sheets[*i].kind == w.kind).collect()).collect();
    for (grid, floor) in rings {
        for (n, strip) in art.strips.iter().enumerate() {
            let wide = strip.across.1 - strip.across.0;
            for street in streets_near(grid, floor, strip.street, eye, far_m) {
                let places = ((street.long_m - 2.0 * clear) / every).floor() as i64;
                let near = |m: f64| ((m - clear) / every).floor() as i64;
                for i in near(street.eye_m - far_m).max(0)..=near(street.eye_m + far_m).min(places - 1) {
                    let place = [street.row * 8 + n as i64, street.block, i];
                    // The first that is drawn there. Each place has its own day on which somebody draws anew.
                    let drawn = art.with.iter().zip(&of).enumerate().find_map(|(w, (with, of))| {
                        let times = days / f64::from(with.days) + f64::from(dice([place[0], place[1], place[2], -1], w as u32));
                        let time = times.floor();
                        let d = move |k: u32| dice([place[0], place[1], place[2], time as i64], 16 * w as u32 + k);
                        (!of.is_empty() && d(0) < with.share[n]).then(|| (w, with, of[((d(1) * of.len() as f32) as usize).min(of.len() - 1)], d, times.fract() as f32))
                    });
                    let Some((w, with, picture, d, age)) = drawn else { continue };
                    let (w_m, h_m) = sheets[picture].size_m;
                    // Its top points on along the street, back along it, or to either side, where there is room for that.
                    let (on_room, side_room) = (w_m <= wide && f64::from(h_m) <= every, h_m <= wide && f64::from(w_m) <= every);
                    let quarter = match (on_room, side_room) {
                        (true, true) => (d(2) * 4.0) as u8,
                        (true, false) => 2 * (d(2) * 2.0) as u8,
                        (false, true) => 1 + 2 * (d(2) * 2.0) as u8,
                        (false, false) => continue,
                    };
                    let (long, across) = if quarter % 2 == 1 { (w_m, h_m) } else { (h_m, w_m) };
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
                    let left = (1.0 - (1.0 - with.wears_to) * age) * (age / 0.006).min(1.0) * ((1.0 - age) / 0.02).min(1.0);
                    out.push(Laid {
                        at,
                        up,
                        ahead: along * turn.cos() + along.cross(up) * turn.sin(),
                        half: (w_m / 2.0, h_m / 2.0),
                        picture: picture as u16,
                        with: w,
                        mirrored: sheets[picture].may_mirror && d(6) < 0.5,
                        left,
                        glows: d(7) < with.glows,
                    });
                }
            }
        }
    }
    out
}

/// The drawings of the streets.
#[derive(Default)]
pub(crate) struct StreetArt {
    drawn: Option<Drawn>,
    drawing: Option<std::thread::JoinHandle<Option<Drawn>>>,
    /// Whether the renderer was given them.
    given: bool,
}

impl StreetArt {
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
    pub(crate) fn near(&self, art: &Art, rings: &[(&RingGrid, &Floor)], eye: DVec3, far_m: f64, days: f64) -> Vec<Laid> {
        match &self.drawn {
            Some(d) if self.given => gather(art, &d.sheets, rings, eye, far_m, days),
            _ => Vec::new(),
        }
    }
}

#[cfg(test)]
#[path = "street_art_tests.rs"]
mod tests;
