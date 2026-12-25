//! STONES LAID IN A PATH, the graphics half (2026-12-24, docs/design/surface-marks.md, "Glowing stones"):
//! what data/marks/paths.ron says, checked and packed for the shader (assets/shaders/pbr/87-path-stones.wgsl),
//! which works every stone out where it lies. Which paths there are this frame is engine/marks.rs.
//!
//! NO PICTURE and nothing kept: a path is 13 rows at the end of the marks' buffer, made again every frame. It
//! is drawn at any distance, for a far one costs the same few sums as a near one. Nothing is sent: the stones
//! come from the file and the glow from the ship's hour, so everybody aboard sees the same.
//!
//! BUDGET (stated before it was built): under 0.1 ms of graphics time standing on the path, next to nothing
//! where there is none; no video memory of its own.

use glam::{Quat, Vec3};
use humanity_ship::sunline::Sunline;
use serde::Deserialize;

use crate::renderer::light;

/// How thick the stones lie where (`path_pattern` in the shader, by number).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Pattern {
    Drifts,
    Swirls,
    Waves,
}

/// One kind of stones, a row of the file's `stones`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stones {
    pub id: String,
    pub cell_m: f32,
    pub stone_m: (f32, f32),
    pub glow: Vec<([f32; 3], f32)>,
    pub nits: f32,
    pub halves_h: f32,
    pub by_day: [f32; 3],
    pub bed: [f32; 3],
    pub bed_hides: f32,
    pub proud: f32,
}

/// One path, a row of the file's `laid`. Metres of the ship: along it and across it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Laid {
    pub stones: String,
    pub pattern: Pattern,
    pub from: (f32, f32),
    pub long_m: f32,
    pub wide_m: f32,
    pub thick: (f32, f32),
}

/// data/marks/paths.ron.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Paths {
    pub stones: Vec<Stones>,
    pub laid: Vec<Laid>,
}

/// The most paths there can be: every pixel of the ground asks each whether it lies there.
pub const MOST: usize = 16;
/// Rows of the buffer a path takes (`PATH_ROWS` in the shader), and the glow colors a kind can have.
pub const ROWS: usize = 13;
const COLORS: usize = 4;

impl Stones {
    fn check(&self) -> Result<(), String> {
        let shares = self.by_day.iter().chain(&self.bed).chain(self.glow.iter().flat_map(|(c, s)| c.iter().chain([s])));
        if shares.chain([&self.bed_hides, &self.proud]).any(|v| !(0.0..=1.0).contains(v)) {
            return Err("glow, by_day, bed, bed_hides and proud go from 0 to 1".into());
        }
        let (least, most) = self.stone_m;
        if !(0.01..=0.5).contains(&self.cell_m) || !(least > 0.0 && least <= most && most <= self.cell_m) {
            return Err("cell_m goes from 0.01 to 0.5, and stone_m from something up to cell_m".into());
        }
        let all: f32 = self.glow.iter().map(|g| g.1).sum();
        if !(1..=COLORS).contains(&self.glow.len()) || (all - 1.0).abs() > 0.01 {
            return Err(format!("glow holds 1 to {COLORS} colors whose shares make 1, not {all}"));
        }
        if !(0.0..=200.0).contains(&self.nits) || !(self.halves_h > 0.0 && self.halves_h.is_finite()) {
            return Err("nits goes from 0 to 200, and halves_h is more than 0".into());
        }
        Ok(())
    }

    /// How much of its glow is left at `hour` (a 24-hour dial), 0 to 1: full while the day's light falls on it,
    /// then half as much every `halves_h`.
    pub fn glow_left(&self, day: &Sunline, hour: f32) -> f32 {
        let lit = day.light_at(hour).lux / day.day.lux.max(1.0e-3);
        let dark_h = (hour - (day.dusk_h - day.ramp_h * 0.5)).rem_euclid(24.0);
        lit.max(0.5f32.powf(dark_h / self.halves_h)).min(1.0)
    }

    /// The average glow color.
    fn color(&self) -> [f32; 3] {
        std::array::from_fn(|i| self.glow.iter().map(|(c, s)| c[i] * s).sum())
    }

    /// Of an average square that holds a stone: the share it covers, that times how bright it glows, and how
    /// unlike each other squares are (the mean square over the square of the mean). The sums of `path_stone`.
    fn means(&self) -> [f32; 3] {
        const N: usize = 12;
        let mid = |i: usize| (i as f32 + 0.5) / N as f32;
        let (mut area, mut light, mut square) = (0.0, 0.0, 0.0);
        for i in 0..N * N * N {
            let (a, b, g) = (mid(i % N), mid(i / N % N), mid(i / N / N));
            let r = (self.stone_m.0 + (self.stone_m.1 - self.stone_m.0) * a * a * a) * 0.5 + 0.0015 * b;
            let covers = std::f32::consts::PI * r * r * (0.65 + 0.35 * b) / (self.cell_m * self.cell_m);
            let sends = covers * (0.18 + 0.82 * g * g);
            area += covers;
            light += sends;
            square += sends * sends;
        }
        let n = (N * N * N) as f32;
        [area / n, light / n, square / n / (light / n).powi(2)]
    }
}

impl Paths {
    /// What the file holds, or what is wrong with it.
    pub fn parse(text: &str) -> Result<Self, String> {
        let p: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        for (i, s) in p.stones.iter().enumerate() {
            s.check().map_err(|e| format!("{}: {e}", s.id))?;
            if p.stones[..i].iter().any(|o| o.id == s.id) {
                return Err(format!("{} is there twice", s.id));
            }
        }
        if p.laid.len() > MOST {
            return Err(format!("{} paths: there can be {MOST}", p.laid.len()));
        }
        for l in &p.laid {
            let (least, most) = l.thick;
            if p.of(l).is_none() {
                return Err(format!("no stones are called {}", l.stones));
            }
            if ![l.from.0, l.from.1].iter().all(|v| v.is_finite()) || !(3.0..=500.0).contains(&l.long_m) || !(0.5..=8.0).contains(&l.wide_m) || !(0.0 <= least && least <= most && most <= 0.95) {
                return Err(format!("the path from {:?}: long_m goes from 3 to 500, wide_m from 0.5 to 8, and thick from 0 up to 0.95", l.from));
            }
        }
        Ok(p)
    }

    /// The stones a path is laid with.
    pub fn of(&self, l: &Laid) -> Option<&Stones> {
        self.stones.iter().find(|s| s.id == l.stones)
    }
}

/// How boldly a regular pattern is drawn, 0 to 1, for an eye `over_m` above it. Looked down on from a balcony or
/// in flight, its bands would fill the view with more than five strong stripes, which can harm some people
/// (docs/reference/findings/2026-12-23-flash-and-pattern-limits.md, B5). So there they ease off, and come back
/// from so high that the path is a small part of the view.
pub fn bold(pattern: Pattern, over_m: f32, wide_m: f32) -> f32 {
    if pattern == Pattern::Drifts {
        return 1.0;
    }
    let step = |a: f32, b: f32| {
        let t = ((over_m.abs() - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    1.0 - 0.88 * step(2.1, 3.0) * (1.0 - step(1.8 * wide_m, 3.0 * wide_m))
}

/// A path's rows for the shader (87-path-stones.wgsl says what each holds): `at` where it starts, on its middle
/// line, and its turn (+Y up, +Z along), in the render frame; `left` of its glow; the eye there too.
pub fn rows(s: &Stones, l: &Laid, at: (Vec3, Quat), left: f32, eye: Vec3) -> [[f32; 4]; ROWS] {
    let over = (at.1.inverse() * (eye - at.0)).y;
    let c = s.color();
    let [area, light, spread] = s.means();
    let mut out = [[0.0; 4]; ROWS];
    out[0] = [at.0.x, at.0.y, at.0.z, l.wide_m * 0.5];
    out[1] = at.1.to_array();
    out[2] = [l.long_m, l.pattern as u32 as f32, bold(l.pattern, over, l.wide_m), s.proud];
    out[3] = [s.cell_m, s.stone_m.0, s.stone_m.1, light::units(s.nits, c) * left];
    out[4] = [l.thick.0, l.thick.1, 0.0, 0.0];
    out[5] = [s.bed[0], s.bed[1], s.bed[2], s.bed_hides];
    out[6] = [s.by_day[0], s.by_day[1], s.by_day[2], 0.0];
    out[7] = [area, light, spread, 0.0];
    out[8] = [c[0], c[1], c[2], 0.0];
    let mut upto = 0.0;
    for k in 0..COLORS {
        let (c, share) = s.glow[k.min(s.glow.len() - 1)];
        upto += share;
        out[9 + k] = [c[0], c[1], c[2], upto];
    }
    out
}

#[cfg(test)]
#[path = "path_stones_tests.rs"]
mod tests;
