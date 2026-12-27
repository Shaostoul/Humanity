//! WHERE SNOW LIES FOR WEEKS (2026-12-26, docs/design/snow.md, "Snow caps"): by place, height and time of the year, on every mountain
//! and plain of a world that has a table of its air. The weather's own snow of today is ground_cover.rs; the two are added.
//!
//! A YEAR OF FALLING AND THAWING. What falls as snow is the share of the month's rain that falls in air near freezing; what thaws goes by
//! how many degrees over freezing the days of the month have (a degree-day model: US Army Corps of Engineers EM 1110-2-1406 chapter 6;
//! Hock 1999, J. Glaciol. 45(149)), and more the higher the Sun stands at noon (as in the US weather service's SNOW-17). Days are spread round the month's mean, so a month at -1 thaws a little and one at +3 still snows.
//! After a few years of it the same year comes back: where some is left at the end of the summer it lies all year, and that height is the
//! one glaciers live by (Ohmura, Kasser and Funk 1992, J. Glaciol. 38(130), fitted to 70 of them: the tests ask it).
//!
//! The air and the rain are measured ones, not a rule by latitude: data/environment/earth_climate_grid.csv, made by
//! scripts/climate-grid.js. By latitude alone London and Seattle would lie white all January.
//!
//! What the shader needs of all that is two heights for each cell of the table on this day: where the snow begins to show and where it
//! covers everything (`Lines`). Between them and above, its depth goes on in a straight line (`depth_m`; LOCKSTEP with
//! assets/shaders/pbr/84-lasting-snow.wgsl).

use humanity_core::det_math;
use serde::Deserialize;
use std::f64::consts::TAU;

/// The rule's file, and the table of the Earth's air.
pub const RULE_FILE: &str = "weather/lasting_snow.ron";
pub const EARTH_FILE: &str = "environment/earth_climate_grid.csv";

/// The table's cells: every 2.5 degrees, from 180 west eastward and from the north pole down.
pub const ACROSS: usize = 144;
pub const DOWN: usize = 73;
/// The heights the table has the air at, metres. Between them it goes in a straight line, and on beyond the last.
pub const AT_M: [f64; 4] = [0.0, 1500.0, 3000.0, 5500.0];
/// How finely a year is gone through.
pub const STEPS: usize = 24;
/// Heights the lines are looked for at.
const LOWEST_M: f64 = -500.0;
const HIGHEST_M: f64 = 9500.0;
const RUNG_M: f64 = 250.0;

/// data/weather/lasting_snow.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub day_spread_c: f64,
    pub snow_below_c: f64,
    pub melt_mm_per_c_day: f64,
    pub melt_by_sun_mm: f64,
    pub slopes_colder_c: f64,
    pub wetter_per_km: f64,
    pub wettest_at_km: f64,
    pub drier_per_km: f64,
    pub showers_from_c: f64,
    pub shows_mm: f64,
    pub covers_mm: f64,
    pub settled_kg_m3: f64,
    pub deepest_m: f64,
    pub ragged_m: f64,
    pub shady_m: f64,
    pub wood_keeps: f64,
}

impl Rule {
    pub fn from_ron(text: &str) -> Result<Self, String> {
        let r: Self = ron::from_str(text).map_err(|e| format!("{RULE_FILE}: {e}"))?;
        let within = |name: &str, v: f64, lo: f64, hi: f64| if (lo..=hi).contains(&v) { Ok(()) } else { Err(format!("{RULE_FILE}: {name} is {v}, and it has to be from {lo} to {hi}")) };
        within("day_spread_c", r.day_spread_c, 0.5, 10.0)?;
        within("snow_below_c", r.snow_below_c, -5.0, 5.0)?;
        within("melt_mm_per_c_day", r.melt_mm_per_c_day, 0.5, 15.0)?;
        within("melt_by_sun_mm", r.melt_by_sun_mm, 0.0, 15.0)?;
        within("slopes_colder_c", r.slopes_colder_c, 0.0, 6.0)?;
        within("wetter_per_km", r.wetter_per_km, 0.0, 3.0)?;
        within("wettest_at_km", r.wettest_at_km, 0.0, 9.0)?;
        within("drier_per_km", r.drier_per_km, 0.0, 3.0)?;
        within("showers_from_c", r.showers_from_c, -50.0, 60.0)?;
        within("shows_mm", r.shows_mm, 1.0, 500.0)?;
        within("covers_mm", r.covers_mm, r.shows_mm * 1.1, 5000.0)?;
        within("settled_kg_m3", r.settled_kg_m3, 50.0, 900.0)?;
        within("deepest_m", r.deepest_m, 0.05, 50.0)?;
        within("ragged_m", r.ragged_m, 0.0, 1000.0)?;
        within("shady_m", r.shady_m, 0.0, 1000.0)?;
        within("wood_keeps", r.wood_keeps, 0.0, 1.0)?;
        Ok(r)
    }

    /// How deep it is, in metres, `above_m` over the height it begins to show at.
    pub fn depth_m(&self, above_m: f64, lines: Lines) -> f64 {
        (above_m * self.deepens(lines)).clamp(0.0, self.deepest_m)
    }

    /// Metres of snow for each metre of height.
    fn deepens(&self, lines: Lines) -> f64 {
        (self.covers_mm - self.shows_mm) / self.settled_kg_m3 / f64::from(lines.covers_m - lines.shows_m).max(1.0)
    }
}

/// A year's course of one thing: its mean, and how it swings with the cosine and the sine of the time since the northern winter solstice.
pub type Course = [f32; 3];

fn at_time(c: Course, angle: f64) -> f64 {
    f64::from(c[0]) + f64::from(c[1]) * det_math::cos(angle) + f64::from(c[2]) * det_math::sin(angle)
}

/// The air and the rain over one cell of the table.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Cell {
    /// Degrees C at each of `AT_M`.
    pub air: [Course; 4],
    /// Millimetres of water a year.
    pub rain: Course,
    /// Degrees north, for how high the Sun stands.
    pub lat_deg: f32,
}

/// Over how many degrees of warmth the rain of storms gives way to that of showers.
const SHOWERS_OVER_C: f64 = 10.0;
/// From how high up the slopes are as much colder than the air round them as the rule says, metres.
const COLDER_FROM_M: f64 = 1500.0;
/// How far the Sun goes north and south, radians.
const TILT: f64 = 0.4091;

impl Cell {
    /// The air at a height, C.
    pub fn air_c(&self, height_m: f64, angle: f64) -> f64 {
        let k = (1..AT_M.len() - 1).find(|k| height_m < AT_M[*k]).unwrap_or(AT_M.len() - 1);
        let f = (height_m - AT_M[k - 1]) / (AT_M[k] - AT_M[k - 1]);
        let (low, high) = (at_time(self.air[k - 1], angle), at_time(self.air[k], angle));
        low + (high - low) * f
    }

    /// What falls there, rain and snow, mm of water a year at that time of it. Storms rise over a range and leave more on it the higher it is, up to
    /// some height; past that the air is too dry. The showers of hot lands do not, so that the Himalaya and the Andes of the tropics stay bare higher up.
    pub fn falls_mm(&self, rule: &Rule, height_m: f64, angle: f64) -> f64 {
        let km = height_m / 1000.0;
        let storms = 1.0 - ((at_time(self.air[0], angle) - rule.showers_from_c) / SHOWERS_OVER_C).clamp(0.0, 1.0);
        let wetter = 1.0 + rule.wetter_per_km * km.clamp(0.0, rule.wettest_at_km) * storms;
        at_time(self.rain, angle).max(0.0) * wetter * det_math::exp(-rule.drier_per_km * (km - rule.wettest_at_km).max(0.0))
    }

    /// The snow through a year at a height, mm of water, at the middle of each step: the year that comes back every year.
    pub fn year(&self, rule: &Rule, height_m: f64) -> [f64; STEPS] {
        const DAYS: f64 = 365.25 / STEPS as f64;
        let colder = rule.slopes_colder_c * (height_m / COLDER_FROM_M).clamp(0.0, 1.0);
        let north = f64::from(self.lat_deg).to_radians();
        // How much more comes than goes, in each step. (The days round a month's mean: the logistic curve for the normal one, 1.7 as wide.)
        let round = 1.7 / rule.day_spread_c;
        let mut more = [0.0; STEPS];
        for (k, more) in more.iter_mut().enumerate() {
            let angle = TAU * (k as f64 + 0.5) / STEPS as f64;
            let air = self.air_c(height_m, angle) - colder;
            // How high the Sun stands at noon: 0 on the horizon, 1 overhead.
            let sun = det_math::cos(north + TILT * det_math::cos(angle)).max(0.0);
            let melts = rule.melt_mm_per_c_day + rule.melt_by_sun_mm * sun;
            let falls = self.falls_mm(rule, height_m, angle) / STEPS as f64 / (1.0 + det_math::exp((round * (air - rule.snow_below_c)).min(60.0)));
            let over = det_math::ln_1p(det_math::exp((round * air).min(60.0))) / round;
            *more = falls - melts * over * DAYS;
        }
        let (mut lies, mut year) = (0.0f64, [0.0; STEPS]);
        for _ in 0..3 {
            for k in 0..STEPS {
                lies = (lies + more[k]).max(0.0);
                year[k] = lies;
            }
        }
        year
    }

    /// The two heights at the middle of each step.
    pub fn lines(&self, rule: &Rule) -> [Lines; STEPS] {
        let mut lines = [Lines { shows_m: HIGHEST_M as f32, covers_m: HIGHEST_M as f32 }; STEPS];
        let rungs = ((HIGHEST_M - LOWEST_M) / RUNG_M) as usize;
        // From the top down: the lowest height from which on up all has as much.
        let mut above = self.year(rule, HIGHEST_M);
        let mut done = [[false; 2]; STEPS];
        for i in (0..rungs).rev() {
            let height = LOWEST_M + i as f64 * RUNG_M;
            let here = self.year(rule, height);
            for k in 0..STEPS {
                for (j, asks) in [rule.shows_mm, rule.covers_mm].into_iter().enumerate() {
                    if done[k][j] {
                        continue;
                    }
                    let to = if above[k] < asks {
                        // Dry even here. A cold peak without snow is rare, and it has none below either, unless a lower rung says so.
                        continue;
                    } else if here[k] >= asks {
                        height
                    } else {
                        done[k][j] = true;
                        height + RUNG_M * (asks - here[k]) / (above[k] - here[k]).max(1.0e-6)
                    };
                    *(if j == 0 { &mut lines[k].shows_m } else { &mut lines[k].covers_m }) = to as f32;
                }
            }
            above = here;
            if done.iter().all(|d| d[0] && d[1]) {
                break;
            }
        }
        for l in &mut lines {
            l.covers_m = l.covers_m.max(l.shows_m + 20.0);
        }
        lines
    }
}

/// From where on up snow begins to show, and from where it covers everything, metres over the sea.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lines {
    pub shows_m: f32,
    pub covers_m: f32,
}

impl Lines {
    fn toward(self, to: Self, f: f32) -> Self {
        Self { shows_m: self.shows_m + (to.shows_m - self.shows_m) * f, covers_m: self.covers_m + (to.covers_m - self.covers_m) * f }
    }
}

/// The table of a world's air, row by row from the north pole.
#[derive(Debug, Clone, PartialEq)]
pub struct Air {
    pub cells: Vec<Cell>,
}

impl Air {
    /// Lines of fifteen whole numbers: the air at the four heights (mean, cosine, sine; tenths of a degree), then the rain (mm a year).
    pub fn from_csv(text: &str) -> Result<Self, String> {
        let mut cells = Vec::with_capacity(ACROSS * DOWN);
        for (n, line) in text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('#')) {
            let mut v = [0.0f32; 15];
            let mut many = 0;
            for t in line.split(',') {
                *v.get_mut(many).ok_or_else(|| format!("{EARTH_FILE}, line {}: more than 15 numbers", n + 1))? =
                    t.trim().parse::<i32>().map_err(|e| format!("{EARTH_FILE}, line {}: \"{t}\": {e}", n + 1))? as f32;
                many += 1;
            }
            if many != 15 {
                return Err(format!("{EARTH_FILE}, line {}: {many} numbers and not 15", n + 1));
            }
            let c = |k: usize, by: f32| [v[k] * by, v[k + 1] * by, v[k + 2] * by];
            let lat_deg = 90.0 - (cells.len() / ACROSS) as f32 * (180.0 / (DOWN - 1) as f32);
            cells.push(Cell { air: [c(0, 0.1), c(3, 0.1), c(6, 0.1), c(9, 0.1)], rain: c(12, 1.0), lat_deg });
        }
        if cells.len() != ACROSS * DOWN {
            return Err(format!("{EARTH_FILE}: {} cells and not {}", cells.len(), ACROSS * DOWN));
        }
        Ok(Self { cells })
    }
}

/// Which four cells are round a place, and how much each counts: (cell, share).
fn round_a_place(lat_deg: f64, lon_deg: f64) -> [(usize, f32); 4] {
    let x = ((lon_deg + 180.0) / 360.0).rem_euclid(1.0) * ACROSS as f64;
    let y = ((90.0 - lat_deg) / 180.0).clamp(0.0, 1.0) * (DOWN - 1) as f64;
    let (i, j) = (x.floor(), y.floor().min((DOWN - 2) as f64));
    let (f, g) = ((x - i) as f32, (y - j) as f32);
    let cell = |a: usize, b: usize| (j as usize + b) * ACROSS + (i as usize + a) % ACROSS;
    [(cell(0, 0), (1.0 - f) * (1.0 - g)), (cell(1, 0), f * (1.0 - g)), (cell(0, 1), (1.0 - f) * g), (cell(1, 1), f * g)]
}

/// A world's snow the year round, worked out once from its air and the rule.
#[derive(Debug, Clone)]
pub struct LastingSnow {
    pub rule: Rule,
    /// For each cell, each step of the year.
    lines: Vec<[Lines; STEPS]>,
}

impl LastingSnow {
    pub fn new(rule: Rule, air: &Air) -> Self {
        let lines = air.cells.iter().map(|c| c.lines(&rule)).collect();
        Self { rule, lines }
    }

    /// Every cell's two heights at a time: `since` is the share of a year since the northern winter solstice.
    pub fn now(&self, since: f64) -> Vec<Lines> {
        let at = (since - since.floor()) * STEPS as f64 - 0.5;
        let k = at.floor();
        let (a, f) = (k.rem_euclid(STEPS as f64) as usize, (at - k) as f32);
        self.lines.iter().map(|l| l[a].toward(l[(a + 1) % STEPS], f.round())).collect()
    }
}

/// The two heights at a place, from every cell's.
pub fn lines_at(now: &[Lines], lat_deg: f64, lon_deg: f64) -> Lines {
    let mut out = Lines { shows_m: 0.0, covers_m: 0.0 };
    for (cell, share) in round_a_place(lat_deg, lon_deg) {
        out.shows_m += now[cell].shows_m * share;
        out.covers_m += now[cell].covers_m * share;
    }
    out
}

/// Two heights in one number for the shader: quarter metres from 1,000 m under the sea.
pub fn packed(l: Lines) -> u32 {
    let q = |m: f32| ((m + 1000.0) * 4.0).round().clamp(0.0, 65535.0) as u32;
    q(l.shows_m) | q(l.covers_m) << 16
}

#[cfg(test)]
#[path = "lasting_snow_tests.rs"]
mod tests;
