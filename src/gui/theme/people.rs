//! The colour of each person's name and picture (2026-12-25). The operator, of #global: "I feel like we should
//! make the user names different color from the text. Even the unverified/verified."
//!
//! WHICH COLOUR somebody has comes from their key (`humanity_protocol::did::hue_of`), the same in the app and on
//! the website. HOW it is drawn is the theme's: `person_strength` and `person_light` (data/gui/theme.ron, two
//! sliders among the Theme page's Colors) are how strong and how light a picture is, and a name has its picture's
//! colour, moved toward white on a dark page, or toward black on a light one, as far as it takes to be read on
//! everything a name stands on ([`READS`]). All names are moved the same way, so none looks louder than another.
//!
//! The colours are OKLCH's (lightness, strength, hue), in which equal numbers look equally light and equally
//! strong whatever the hue. The website draws them with CSS's own `oklch()`, from the two numbers and the names'
//! lightness worked out in web/shared/theme-values.js (`people`), in step with this file: both are held to
//! scripts/tests/fixtures/person-colors-v1.json.

use egui::Color32;

use super::Theme;

/// How strong a colour is at a `person_strength` of 1: where CSS has 100%.
const FULL: f64 = 0.4;
/// What a name needs to be read on its ground: WCAG's 4.5 to 1, and a little over it, so that rounding to a
/// screen's 255 steps never takes one below.
const READS: f64 = 4.6;
/// How strong the name of somebody who is offline is, beside one who is here: as light, so it reads as well, and
/// nearly grey.
const QUIET: f64 = 0.4;

/// How people's colours are drawn on some grounds. Working it out is a few microseconds: once for a list.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct People {
    strength: f64,
    picture: f64,
    name: f64,
}

impl Theme {
    /// People's colours where the chat's lines, its lists, its panels and its cards stand.
    pub fn people(&self) -> People {
        self.people_on(&[
            self.bg_primary(), self.bg_secondary(), self.bg_tertiary(), self.bg_card(), self.row_stripe(), self.bg_panel(), self.bg_sidebar(), self.bg_sidebar_dark(),
        ])
    }

    /// And on some other grounds: the rows of the direct messages, the feed over the world.
    pub fn people_on(&self, grounds: &[Color32]) -> People {
        // The numbers as the file has them, not as 32 bits do: 0.72, as on the website.
        let exact = |v: f32| (f64::from(v) * 1000.0).round() / 1000.0;
        let (strength, picture) = (exact(self.person_strength) * FULL, exact(self.person_light));
        let _ = light_that_reads(strength, picture, grounds);
        People { strength, picture, name: picture }
    }
}

impl People {
    /// Somebody's picture.
    pub fn picture(&self, hue: u16) -> Color32 { color(self.picture, self.strength, hue) }
    /// Their name.
    pub fn name(&self, hue: u16) -> Color32 { color(self.name, self.strength, hue) }
    /// Their name while they are offline.
    pub fn away(&self, hue: u16) -> Color32 { color(self.name, self.strength * QUIET, hue) }
}

/// The lightness nearest `from` at which every hue is read on every one of `grounds`: lighter where white stands
/// out on the first of them, the page's own, else darker. The end itself when nothing before it does.
fn light_that_reads(strength: f64, from: f64, grounds: &[Color32]) -> f64 {
    let grounds: Vec<f64> = grounds.iter().map(|g| luminance([g.r(), g.g(), g.b()].map(|v| linear(f64::from(v) / 255.0)))).collect();
    let up = grounds.first().is_none_or(|&page| contrast(1.0, page) >= contrast(0.0, page));
    let reads = |light: f64| (0..36).all(|k| {
        let ink = luminance(rgb(light, strength, f64::from(k) * 10.0));
        grounds.iter().all(|&g| contrast(ink, g) >= READS)
    });
    let step = if up { 0.01 } else { -0.01 };
    (0..=100).map(|k| from + step * f64::from(k)).take_while(|l| (0.0..=1.0).contains(l)).find(|&l| reads(l)).unwrap_or(if up { 1.0 } else { 0.0 })
}

/// A colour of OKLCH as linear red, green and blue (Björn Ottosson's numbers, CSS Color 4's), each cut to what a
/// screen has, as browsers cut it.
fn rgb(light: f64, strength: f64, hue: f64) -> [f64; 3] {
    let (b, a) = hue.to_radians().sin_cos();
    let (a, b) = (a * strength, b * strength);
    let l = (light + 0.3963377774 * a + 0.2158037573 * b).powi(3);
    let m = (light - 0.1055613458 * a - 0.0638541728 * b).powi(3);
    let s = (light - 0.0894841775 * a - 1.2914855480 * b).powi(3);
    [
        4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
        -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
        -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s,
    ].map(|v| v.clamp(0.0, 1.0))
}

fn color(light: f64, strength: f64, hue: u16) -> Color32 {
    let [r, g, b] = rgb(light, strength, f64::from(hue)).map(|v| {
        let on_screen = if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
        (on_screen * 255.0).round() as u8
    });
    Color32::from_rgb(r, g, b) // theme-exempt: worked out from the theme's person_strength and person_light
}

fn linear(v: f64) -> f64 { if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } }
fn luminance([r, g, b]: [f64; 3]) -> f64 { 0.2126 * r + 0.7152 * g + 0.0722 * b }
fn contrast(a: f64, b: f64) -> f64 { (a.max(b) + 0.05) / (a.min(b) + 0.05) }

#[cfg(test)]
#[path = "people_tests.rs"]
mod tests;
