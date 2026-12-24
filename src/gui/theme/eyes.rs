//! Colours for every kind of eye (docs/design/theme-page.md, step 5). About one man in twelve and one woman
//! in two hundred sees some colours alike that others see apart, most often red and green.
//!
//! [`seen`] is a colour as such eyes see it: Machado, Oliveira and Fernandes, "A Physiologically-based Model
//! for Simulation of Color Vision Deficiency" (IEEE TVCG 15(6), 2009), at full strength, laid on the amounts
//! of light as they have it. [`apart`] is how far two colours are from each other to them, in OKLab.
//!
//! The ready-made sets (`data/gui/looks/charts.json`) change the colours that carry a meaning by themselves:
//! the charts' and the music parts', the four messages' and the maps' lines. A set is the person's, like the
//! size of their words: a theme put on later leaves it, and one they send holds nothing of it (share.rs).

use std::sync::Arc;

use egui::ecolor::{gamma_u8_from_linear_f32, linear_f32_from_gamma_u8};
use egui::Color32;
use serde_json::{Map, Value};

use super::parts::named;
use super::{ready, share, Theme};

/// The file of the sets.
const FILE: &str = "gui/looks/charts.json";

/// A kind of eye, by what it lacks: nothing; the cones for long, middle or short waves; colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Eyes {
    #[default]
    Full,
    Protan,
    Deutan,
    Tritan,
    None,
}

impl Eyes {
    pub const ALL: [Eyes; 5] = [Eyes::Full, Eyes::Protan, Eyes::Deutan, Eyes::Tritan, Eyes::None];

    /// Its name in the words: `theme_page.charts.eyes.<id>`, `<id>_hint`.
    pub fn id(self) -> &'static str {
        match self {
            Eyes::Full => "full",
            Eyes::Protan => "protan",
            Eyes::Deutan => "deutan",
            Eyes::Tritan => "tritan",
            Eyes::None => "none",
        }
    }
}

/// Red, green and blue as amounts of light.
type Light = [f32; 3];

fn light(color: Color32) -> Light {
    [color.r(), color.g(), color.b()].map(linear_f32_from_gamma_u8)
}

fn seen_light(c: Light, eyes: Eyes) -> Light {
    let rows: [Light; 3] = match eyes {
        Eyes::Full => return c,
        Eyes::Protan => [[0.152286, 1.052583, -0.204868], [0.114503, 0.786281, 0.099216], [-0.003882, -0.048116, 1.051998]],
        Eyes::Deutan => [[0.367322, 0.860646, -0.227968], [0.280085, 0.672501, 0.047413], [-0.011820, 0.042940, 0.968881]],
        Eyes::Tritan => [[1.255528, -0.076749, -0.178779], [-0.078411, 0.930809, 0.147602], [0.004733, 0.691367, 0.303900]],
        // How bright it is, and nothing more.
        Eyes::None => [[0.2126, 0.7152, 0.0722]; 3],
    };
    rows.map(|row| (row[0] * c[0] + row[1] * c[1] + row[2] * c[2]).clamp(0.0, 1.0))
}

/// A solid colour as `eyes` see it.
pub fn seen(color: Color32, eyes: Eyes) -> Color32 {
    if eyes == Eyes::Full {
        return color;
    }
    let [r, g, b] = seen_light(light(color), eyes).map(gamma_u8_from_linear_f32);
    Color32::from_rgb(r, g, b)
}

/// How far apart two solid colours are to `eyes`: a hundred times their distance in OKLab, where 2 is just
/// about to be told apart side by side.
pub fn apart(a: Color32, b: Color32, eyes: Eyes) -> f32 {
    let lab = |c: Color32| {
        let [r, g, b] = seen_light(light(c), eyes);
        let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
        let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
        let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
        [0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s, 1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s, 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s]
    };
    let (a, b) = (lab(a), lab(b));
    100.0 * ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// Under this, two colours in one chart are taken for each other.
pub const TOO_CLOSE: f32 = 5.0;

/// The closest two of `colors` to `eyes`, by their places, and how far apart they are.
pub fn closest(colors: &[Color32], eyes: Eyes) -> Option<(usize, usize, f32)> {
    let pairs = colors.iter().enumerate().flat_map(|(at, a)| colors[..at].iter().enumerate().map(move |(before, b)| (before, at, apart(*b, *a, eyes))));
    pairs.min_by(|x, y| x.2.total_cmp(&y.2))
}

/// A ready-made set of colours, for the eyes it names.
pub struct Set {
    pub id: String,
    pub name: String,
    pub eyes: Vec<Eyes>,
    dark: Map<String, Value>,
    light: Map<String, Value>,
}

impl Set {
    fn values(&self, light: bool) -> &Map<String, Value> {
        if light { &self.light } else { &self.dark }
    }
}

/// The sets, in the file's order: the most needed first.
pub fn sets() -> Arc<Vec<Set>> {
    ready::kept("charts", || humanity_core::embedded_data::load_data_or_embedded(&humanity_core::storage::data_dir(), FILE, parse).unwrap_or_default())
}

pub(super) fn parse(bytes: &[u8]) -> Result<Vec<Set>, String> {
    #[derive(serde::Deserialize)]
    struct File {
        sets: Vec<Named>,
    }
    #[derive(serde::Deserialize)]
    struct Named {
        id: String,
        eyes: Vec<Eyes>,
        dark: Map<String, Value>,
        light: Map<String, Value>,
    }
    let file: File = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let shipped = named(Theme::as_shipped());
    let colors = |id: &str, values: Map<String, Value>| -> Result<Map<String, Value>, String> {
        let read = |(name, value): (String, Value)| -> Result<(String, Value), String> {
            shipped.get(&name).filter(|was| was.is_array()).ok_or_else(|| format!("the set {id:?}: {name:?} is no color of the theme"))?;
            let color = value.as_str().and_then(ready::color_of).ok_or_else(|| format!("the set {id:?}: {name}: {value} is no color like \"#rrggbb\""))?;
            Ok((name, Value::from(ready::hex_of(color))))
        };
        values.into_iter().map(read).collect()
    };
    file.sets
        .into_iter()
        .map(|s| Ok(Set { name: ready::words(&format!("theme_page.charts.sets.{}", s.id), &s.id), dark: colors(&s.id, s.dark)?, light: colors(&s.id, s.light)?, id: s.id, eyes: s.eyes }))
        .collect()
}

/// Is `name` a colour that a set changes?
pub(super) fn is_of_a_set(name: &str) -> bool {
    sets().iter().any(|s| s.dark.contains_key(name) || s.light.contains_key(name))
}

impl Theme {
    /// This look with every colour as `eyes` see it, for a sample.
    pub fn as_seen_by(&self, eyes: Eyes) -> Theme {
        if eyes == Eyes::Full {
            return self.clone();
        }
        let mut all = named(self);
        for value in all.values_mut().filter(|v| v.is_array()) {
            if let Ok((r, g, b, solid)) = serde_json::from_value::<super::C>(value.clone()) {
                let [r, g, b, _] = seen(Theme::c32(&(r, g, b, 1.0)), eyes).to_array().map(|v| f32::from(v) / 255.0);
                *value = serde_json::json!([r, g, b, solid]);
            }
        }
        serde_json::from_value(Value::Object(all)).unwrap_or_else(|_| self.clone())
    }

    /// The id of the set this look has on, all of it.
    pub fn color_set(&self) -> Option<String> {
        let (now, light) = (named(self), self.is_light());
        let has = |(name, color): (&String, &Value)| now.get(name).is_some_and(|value| share::written(value) == *color);
        sets().iter().find(|s| !s.values(light).is_empty() && s.values(light).iter().all(has)).map(|s| s.id.clone())
    }

    /// Put on the set by this id; None: those colours as the app comes with them.
    pub fn put_color_set(&mut self, id: Option<&str>) {
        let light = self.is_light();
        let mut other = share::start(light);
        if let Some(set) = sets().iter().find(|s| Some(s.id.as_str()) == id) {
            other.put(set.values(light));
        }
        self.take(&other, |name, _| is_of_a_set(name));
    }
}

#[cfg(test)]
#[path = "eyes_tests.rs"]
mod tests;
