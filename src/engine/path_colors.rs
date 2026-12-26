//! THE COLORS OF THE STREETS (2026-12-26, docs/design/surface-marks.md, "A palette for each street"): every street of a ring has
//! a palette, whose colors run one into the next along its pattern, and every stone glows, day and night, in its own color or in
//! the opposite one.
//!
//! A color has a name and two sides, by day and as a light; a palette is a list of names. All of it is `colors`, `glow` and
//! `palettes` in data/marks/paths.ron. `path_dye` in 87-path-stones.wgsl reads the rows made here.

use crate::renderer::light;
use serde::Deserialize;
use std::collections::BTreeMap;

/// One color: what glaze of it is by day, and what it sends out, linear red, green and blue.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dye {
    pub by_day: [f32; 3],
    pub glow: [f32; 3],
}

/// What a stone glows, beside what it is by day.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub enum Glow {
    /// Its own color.
    #[default]
    Same,
    /// The opposite one, as bright (`opposite`).
    Inverse,
    /// These, by name, one for each of the palette's colors.
    Named(Vec<String>),
}

/// A street's colors, a row of the file's `palettes`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Palette {
    pub id: String,
    /// One runs into the next along the pattern, and the last into the first.
    pub colors: Vec<String>,
    /// Those of the loose stones: most have the first, three in ten the second.
    pub strewn: (String, String),
    /// How many metres it takes until they come again.
    pub runs_m: f32,
    /// What its stones glow, where that is not the file's `glow`.
    #[serde(default)]
    pub glow: Option<Glow>,
    /// Its rows for the shader, worked out once when the file is read.
    #[serde(skip)]
    pub rows: Vec<[f32; 4]>,
}

/// The most colors one has, and the rows it takes: how many, how much of a round a metre is and whether it glows by day too; the
/// average glow and color; the strewn ones, glow and color each; and its own.
pub const MOST: usize = 8;
pub const ROWS: usize = 7 + 2 * MOST;
/// Glows of another color than the paint's come up as the daylight goes, between these, in lux: were the two as bright as each
/// other for long, they would mix to gray.
const WAKES_LUX: (f32, f32) = (60.0, 15.0);

/// How far the glows that wait for the dark have come in `lux` of daylight, 0 to 1.
pub fn woken(lux: f32) -> f32 {
    ((WAKES_LUX.0 / lux.max(1.0e-3)).ln() / (WAKES_LUX.0 / WAKES_LUX.1).ln()).clamp(0.0, 1.0)
}

/// Linear red, green and blue as OKLab has them (Björn Ottosson, 2020, public domain): how light, how red or green, how yellow
/// or blue.
pub fn oklab(c: [f32; 3]) -> [f32; 3] {
    let l = (0.412_221_47 * c[0] + 0.536_332_55 * c[1] + 0.051_445_995 * c[2]).cbrt();
    let m = (0.211_903_5 * c[0] + 0.680_699_5 * c[1] + 0.107_396_96 * c[2]).cbrt();
    let s = (0.088_302_46 * c[0] + 0.281_718_85 * c[1] + 0.629_978_7 * c[2]).cbrt();
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

fn from_oklab([l, a, b]: [f32; 3]) -> [f32; 3] {
    let cube = |v: f32| v * v * v;
    let (l, m, s) = (cube(l + 0.396_337_78 * a + 0.215_803_76 * b), cube(l - 0.105_561_346 * a - 0.063_854_17 * b), cube(l - 0.089_484_18 * a - 1.291_485_5 * b));
    [
        4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
        -1.268_438 * l + 2.609_757_4 * m - 0.341_319_4 * s,
        -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
    ]
}

/// How bright the opposite of a color may be, by what the eye makes of it (1: white): about as dark as the file's blue at the least and as its sky
/// at the most, so that a palette's opposites are no more uneven than the palette, and none looks brown.
const OPPOSITES: (f32, f32) = (0.24, 0.48);

/// The opposite of a light: across the wheel of colors as the eye has them (orange and blue, green and pink), as strong a color as a
/// screen shows there. White stays white.
pub fn opposite(c: [f32; 3]) -> [f32; 3] {
    let [_, a, b] = oklab(c);
    let strong = a.hypot(b);
    if strong < 0.07 {
        return c;
    }
    let (a, b) = (-a / strong, -b / strong);
    let shows = |c: [f32; 3]| c.iter().all(|v| (-1.0e-4..=1.0001).contains(v));
    // Of every lightness the strongest color that a screen can show.
    let all = (20..98).map(|i| {
        let l = i as f32 / 100.0;
        let (mut has, mut not) = (0.0f32, 0.4f32);
        for _ in 0..14 {
            let mid = (has + not) / 2.0;
            if shows(from_oklab([l, a * mid, b * mid])) { has = mid } else { not = mid }
        }
        (has, from_oklab([l, a * has, b * has]).map(|v| v.max(0.0)))
    });
    all.filter(|(_, c)| { let o = std::env::var("TRY_OPP").ok().and_then(|v| v.split_once(',').map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap()))).unwrap_or(OPPOSITES); o.0..=o.1 }.contains(&light::luminance(*c))).fold((0.0, c), |a, b| if b.0 > a.0 { b } else { a }).1
}

/// The colors by their names, each checked.
pub fn check(colors: &BTreeMap<String, Dye>) -> Result<(), String> {
    match colors.iter().find(|(_, d)| d.by_day.iter().chain(&d.glow).any(|v| !(0.0..=1.0).contains(v)) || light::luminance(d.glow) <= 0.0) {
        Some((name, _)) => Err(format!("colors: {name}: by_day and glow go from 0 to 1, and it glows")),
        None => Ok(()),
    }
}

/// The color of that name.
pub fn named(colors: &BTreeMap<String, Dye>, name: &str) -> Result<Dye, String> {
    colors.get(name).copied().ok_or_else(|| format!("no color is called {name}"))
}

impl Palette {
    /// Its rows, with an average glow of `nits`; `glow` is the file's own.
    pub fn made(&self, colors: &BTreeMap<String, Dye>, glow: &Glow, nits: f32) -> Result<Vec<[f32; 4]>, String> {
        let n = self.colors.len();
        if !(1..=MOST).contains(&n) || !(2.0..=200.0).contains(&self.runs_m) {
            return Err(format!("it has 1 to {MOST} colors, and runs_m goes from 2 to 200"));
        }
        let glow = self.glow.as_ref().unwrap_or(glow);
        let own = |name: &String| named(colors, name);
        let turned = |d: Dye| if *glow == Glow::Inverse { Dye { glow: opposite(d.glow), ..d } } else { d };
        let strewn = [turned(own(&self.strewn.0)?), turned(own(&self.strewn.1)?)];
        let mut all = self.colors.iter().map(own).collect::<Result<Vec<_>, _>>()?;
        if let Glow::Named(names) = glow {
            if names.len() != n {
                return Err(format!("Named has {} colors, and the palette {n}", names.len()));
            }
            for (d, name) in all.iter_mut().zip(names) {
                d.glow = own(name)?.glow;
            }
        }
        all.iter_mut().for_each(|d| *d = turned(*d));
        let mean = |of: &dyn Fn(&Dye) -> [f32; 3]| [0, 1, 2].map(|k| all.iter().map(|d| of(d)[k]).sum::<f32>() / n as f32);
        let (sends, by_day) = (mean(&|d| d.glow), mean(&|d| d.by_day));
        let strength = light::units(nits, sends);
        let with = |c: [f32; 3]| [c[0], c[1], c[2], 0.0];
        let both = |d: &Dye| [with(d.glow.map(|v| v * strength)), with(d.by_day)];
        let mut out = vec![[n as f32, 1.0 / self.runs_m, f32::from(*glow == Glow::Same), 0.0], with(sends.map(|v| v * strength)), with(by_day)];
        out.extend(strewn.iter().chain(&all).flat_map(both));
        out.resize(ROWS, [0.0; 4]);
        Ok(out)
    }
}
