//! A whole look as a theme: a ready-made one (`data/gui/looks/themes.json`), one a person keeps under a name
//! (a file of its own in `data/gui/themes/`), or one someone sent them, as a file or as words to paste. The
//! website reads and writes the same (web/pages/theme-app.js; docs/design/theme-page.md, step 5).
//!
//! It holds names and values and nothing else, only those that differ from the look it starts from: the one
//! the app comes with, or, when its page is light, the ready-made light one ([`start`]):
//!
//! ```json
//! { "humanityos_theme": 1, "name": "Night garden", "by": "Ada", "values": { "accent": "#44cc66", "border_radius": 8, "text": { "border": 1 } } }
//! ```
//!
//! It may come from anyone, so it is checked before it is used: a number is held to its range, and what
//! this app does not know, or cannot read, is left out and named. What a person set for their own eyes and
//! hands is never in it and never changed by one ([`own`]).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::icon_look::IconLook;
use super::parts::{named, part_of};
use super::ready::{self, color_of, hex_of, ReadyMade};
use super::{eyes, Theme};

/// The ready-made ones, beside the looks of the icons, the words and the lines.
const FILE: &str = "gui/looks/themes.json";

/// Where a person's own are kept, under data/.
pub const OWN_FOLDER: &str = "gui/themes";

/// The largest file read as a theme: one that names every value is a tenth of it.
pub const MOST_BYTES: u64 = 256 * 1024;

/// The longest name kept, in letters.
pub const MOST_LETTERS: usize = 60;

/// A theme as its file holds it.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct ThemeFile {
    /// What the file is, and the shape it is in.
    #[serde(rename = "humanityos_theme")]
    pub shape: u32,
    #[serde(default)]
    pub name: String,
    /// Who made it, when they said so.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub by: String,
    pub values: Map<String, Value>,
}

/// Why a text is no theme, as the key of its words.
pub type Why = &'static str;

/// What a person sets for their own eyes and hands, so no theme holds it and none changes it: the words'
/// sizes and the room between them, the size of what a finger touches, and whether anything moves.
fn own(name: &str) -> bool {
    matches!(name, "animations_enabled" | "touch_target") || (name != "text" && part_of(name, false) == Some("text"))
}
const OWN_OF_TEXT: [&str; 2] = ["letters", "lines"];

/// The font is the person's too (one may be easier for them to read), unless the theme names one.
const FONT: [&str; 2] = ["font", "weight"];

/// A name as it is shown: one line, no invisible marks that would turn the words round it about.
fn tidy(name: &str) -> String {
    let marks = |c: char| c.is_control() || matches!(c, '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}');
    name.chars().filter(|c| !marks(*c)).take(MOST_LETTERS).collect::<String>().trim().to_string()
}

/// A value as the file writes it: a colour as "#rrggbb", a number without the tail its storage gives it.
pub(super) fn written(value: &Value) -> Value {
    match value {
        Value::Array(parts) => {
            let part = |at: usize| parts.get(at).and_then(Value::as_f64).unwrap_or(1.0) as f32;
            Value::from(hex_of((part(0), part(1), part(2), part(3))))
        }
        Value::Number(n) if n.is_f64() => Value::from((n.as_f64().unwrap_or(0.0) * 10_000.0).round() / 10_000.0),
        other => other.clone(),
    }
}

/// What of `mine` differs from `plain`, as the file writes it.
fn differing(mine: &Value, plain: &Value, skip: &[&str]) -> Map<String, Value> {
    let (Some(mine), Some(plain)) = (mine.as_object(), plain.as_object()) else { return Map::new() };
    mine.iter().filter(|(name, _)| !skip.contains(&name.as_str())).filter_map(|(name, value)| {
        let now = written(value);
        (plain.get(name).map(written).as_ref() != Some(&now)).then(|| (name.clone(), now))
    }).collect()
}

/// The look a theme starts from. A light page starts from the ready-made light one, so a theme that names a
/// pale page and little else still has dark words on it; the website starts it from its light mode, which is
/// that same one.
pub(super) fn start(light: bool) -> Theme {
    let mut look = Theme::as_shipped().clone();
    if light {
        look.put(&light_values());
    }
    look
}

/// The ready-made light theme's values.
fn light_values() -> Arc<Map<String, Value>> {
    ready::kept("light", || {
        let find = |bytes: &[u8]| read_all(bytes).and_then(|all| all.into_iter().find(|t| t.id == "light").map(|t| t.values).ok_or_else(|| "no light theme".to_string()));
        humanity_core::embedded_data::load_data_or_embedded(&humanity_core::storage::data_dir(), FILE, find).unwrap_or_default()
    })
}

/// This look as a theme's values: what differs from the look it starts from, and always the page of a light
/// one, which says that it is. The colours of a set for color-blind eyes are the person's (eyes.rs), so they
/// are left out while one is on.
pub fn values_of(theme: &Theme) -> Map<String, Value> {
    let set = theme.color_set().is_some();
    let (mine, shipped) = (named(theme), named(&start(theme.is_light())));
    let plain_icon = serde_json::to_value(IconLook::default()).unwrap_or_default();
    let mut out = Map::new();
    if theme.is_light() {
        out.insert("bg_primary".to_string(), written(&mine["bg_primary"]));
    }
    for (name, value) in &mine {
        if part_of(name, value.is_array()).is_none() || own(name) || set && eyes::is_of_a_set(name) {
            continue;
        }
        let was = &shipped[name];
        match value {
            Value::Object(icons) if name == "icons_own" => {
                let looks: Map<String, Value> = icons.iter().map(|(icon, look)| (icon.clone(), Value::Object(differing(look, &plain_icon, &[])))).collect();
                if !looks.is_empty() {
                    out.insert(name.clone(), Value::Object(looks));
                }
            }
            Value::Object(_) => {
                let some = differing(value, was, if name == "text" { &OWN_OF_TEXT } else { &[] });
                if !some.is_empty() {
                    out.insert(name.clone(), Value::Object(some));
                }
            }
            _ if written(value) != written(was) => {
                out.insert(name.clone(), written(value));
            }
            _ => {}
        }
    }
    out
}

/// Whether a theme's values are the look `now` is. What is the person's does not make a theme look as if it
/// were off: a set of colours for their eyes, and the font, unless the theme names one.
pub fn is_on(theme: &Map<String, Value>, now: &Theme) -> bool {
    let of_now = values_of(now);
    if now.color_set().is_none() {
        return same(theme, &of_now);
    }
    let without = theme.iter().filter(|(name, _)| !eyes::is_of_a_set(name)).map(|(name, value)| (name.clone(), value.clone())).collect();
    same(&without, &of_now)
}

fn same(theme: &Map<String, Value>, now: &Map<String, Value>) -> bool {
    let names_font = |values: &Map<String, Value>| values.get("text").is_some_and(|text| FONT.iter().any(|name| text.get(name).is_some()));
    if names_font(theme) || !names_font(now) {
        return theme == now;
    }
    let mut now = now.clone();
    let left = now.get("text").and_then(Value::as_object).map(|text| text.iter().filter(|(name, _)| !FONT.contains(&name.as_str())).map(|(name, v)| (name.clone(), v.clone())).collect::<Map<_, _>>()).unwrap_or_default();
    if left.is_empty() {
        now.remove("text");
    } else {
        now.insert("text".to_string(), Value::Object(left));
    }
    *theme == now
}

/// `value` as `was`, the same value of the look the app comes with, is kept: its kind the same, a number in
/// its range. None: it cannot be.
fn fits(name: &str, value: &Value, was: &Value) -> Option<Value> {
    match (was, value) {
        (Value::Array(_), Value::String(text)) => color_of(text).map(|c| serde_json::json!([c.0, c.1, c.2, c.3])),
        (Value::Bool(_), Value::Bool(_)) => Some(value.clone()),
        (Value::Number(kind), Value::Number(n)) => {
            let range = ready::range(name)?;
            let held = (n.as_f64()? as f32).clamp(*range.start(), *range.end());
            Some(if kind.is_f64() { Value::from(held) } else { Value::from(held.round() as u64) })
        }
        _ => None,
    }
}

/// Lay `values` over a look the theme holds as a set, one by one; what does not fit is named in `left`.
fn lay<L: ReadyMade>(look: &mut L, values: &Value, of: &str, skip: &[&str], left: &mut Vec<String>) {
    let Some(values) = values.as_object() else {
        left.push(of.to_string());
        return;
    };
    for (name, value) in values {
        let one = Map::from_iter([(name.clone(), value.clone())]);
        match ready::with(look, &one) {
            Ok(laid) if !skip.contains(&name.as_str()) => *look = laid,
            _ => left.push(format!("{of}.{name}")),
        }
    }
}

impl Theme {
    /// Take on the look these values are: the one a theme starts from ([`start`]), with them over it. What
    /// the person set for themselves stays ([`own`]), and so does a set of colours for their eyes, in the
    /// colours for this theme's page. The names of what could not be used come back.
    pub fn wear(&mut self, values: &Map<String, Value>) -> Vec<String> {
        let set = self.color_set();
        let over = |light: bool| {
            let mut look = start(light);
            let left = look.put(values);
            (look, left)
        };
        let (mut look, mut left) = over(false);
        if look.is_light() {
            (look, left) = over(true);
        }
        let mut now = named(self);
        for (name, value) in named(&look) {
            if part_of(&name, value.is_array()).is_some() && !own(&name) {
                now.insert(name, value);
            }
        }
        let mut theme = match serde_json::from_value::<Theme>(Value::Object(now)) {
            Ok(theme) => theme,
            Err(e) => {
                log::warn!("Theme: a theme could not be put on: {e}");
                return values.keys().cloned().collect();
            }
        };
        (theme.text.letters, theme.text.lines) = (self.text.letters, self.text.lines);
        if !FONT.iter().any(|name| values.get("text").is_some_and(|text| text.get(name).is_some())) {
            (theme.text.font, theme.text.weight) = (self.text.font.clone(), self.text.weight);
        }
        // The alert's line colour is this moment's (theme.rs), no part of a look.
        theme.alert_edges = self.alert_edges;
        *self = theme;
        if set.is_some() {
            self.put_color_set(set.as_deref());
        }
        left
    }

    /// Lay `values` over this look, one by one. The names of what could not be used come back.
    pub(super) fn put(&mut self, values: &Map<String, Value>) -> Vec<String> {
        let shipped = named(Theme::as_shipped());
        let mut left = Vec::new();
        let mut now = named(self);
        for (name, value) in values {
            let Some(was) = shipped.get(name).filter(|was| part_of(name, was.is_array()).is_some() && !own(name)) else {
                left.push(name.clone());
                continue;
            };
            if was.is_object() {
                continue; // a look of its own: below
            }
            match fits(name, value, was) {
                Some(value) => drop(now.insert(name.clone(), value)),
                None => left.push(name.clone()),
            }
        }
        let mut theme = match serde_json::from_value::<Theme>(Value::Object(now)) {
            Ok(theme) => theme,
            Err(e) => {
                log::warn!("Theme: a theme's values could not be laid over the look: {e}");
                return values.keys().cloned().collect();
            }
        };
        for (of, value) in values {
            match of.as_str() {
                "text" => lay(&mut theme.text, value, of, &OWN_OF_TEXT, &mut left),
                "lines" => lay(&mut theme.lines, value, of, &[], &mut left),
                "icons" => lay(&mut theme.icons, value, of, &[], &mut left),
                "game" => lay(&mut theme.game, value, of, &[], &mut left),
                "ground" => lay(&mut theme.ground, value, of, &[], &mut left),
                "icons_own" => {
                    for (icon, look) in value.as_object().into_iter().flatten() {
                        let mut alone = IconLook::default();
                        lay(&mut alone, look, &format!("{of}.{icon}"), &[], &mut left);
                        theme.icons_own.insert(icon.clone(), alone);
                    }
                }
                _ => {}
            }
        }
        *self = theme;
        left
    }

    /// Whether the pages are drawn dark on light.
    pub fn is_light(&self) -> bool {
        Self::contrast(self.bg_primary(), egui::Color32::BLACK) > Self::contrast(self.bg_primary(), egui::Color32::WHITE)
    }
}

impl ThemeFile {
    /// These values ([`values_of`]) under a name.
    pub fn of(values: Map<String, Value>, name: &str, by: &str) -> ThemeFile {
        ThemeFile { shape: 1, name: tidy(name), by: tidy(by), values }
    }

    /// The theme a text holds; Err is the key of what to say.
    pub fn read(text: &str) -> Result<ThemeFile, Why> {
        if text.len() as u64 > MOST_BYTES {
            return Err("theme_page.themes.too_big");
        }
        let theme: ThemeFile = serde_json::from_str(text.trim().trim_start_matches('\u{feff}')).map_err(|_| "theme_page.themes.not_a_theme")?;
        if theme.shape != 1 {
            return Err("theme_page.themes.newer");
        }
        Ok(ThemeFile { name: tidy(&theme.name), by: tidy(&theme.by), ..theme })
    }

    /// The theme in a file.
    pub fn open(path: &Path) -> Result<ThemeFile, Why> {
        let unread = |_| "theme_page.themes.unreadable";
        if std::fs::metadata(path).map_err(unread)?.len() > MOST_BYTES {
            return Err("theme_page.themes.too_big");
        }
        Self::read(&std::fs::read_to_string(path).map_err(|_| "theme_page.themes.not_a_theme")?)
    }

    /// The text to send someone, which is also the file's.
    pub fn text(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    /// The file it is kept in, in `folder`: its name, without what a file's name cannot hold.
    pub fn path(&self, folder: &Path) -> PathBuf {
        folder.join(crate::gui::pages::chat::save_name(&format!("{}.json", self.name)))
    }

    /// Keep it in `folder`, in place of one by the same name. False when nothing could be written.
    pub fn keep(&self, folder: &Path) -> bool {
        let path = self.path(folder);
        let kept = std::fs::create_dir_all(folder).and_then(|()| std::fs::write(&path, self.text()));
        ready::changed();
        kept.inspect_err(|e| log::warn!("Theme: {} was not written: {e}", path.display())).is_ok()
    }
}

/// A theme put on a look of its own, to draw a sample of it and to tell whether it is on.
pub struct Worn {
    pub look: Theme,
    /// Its values as [`values_of`] writes them, whichever way its file did.
    pub values: Map<String, Value>,
}

impl Worn {
    fn new(values: &Map<String, Value>) -> Worn {
        let mut look = Theme::as_shipped().clone();
        look.wear(values);
        Worn { values: values_of(&look), look }
    }
}

/// One of the person's own.
pub struct Own {
    pub path: PathBuf,
    pub file: ThemeFile,
    pub worn: Worn,
}

/// The person's own in `folder`, A to Z by name. One that does not read is said in the log.
pub fn own_in(folder: &Path) -> Vec<Own> {
    let mut all: Vec<Own> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e.eq_ignore_ascii_case("json")))
        .filter_map(|path| match ThemeFile::open(&path) {
            Ok(file) => Some(Own { path, worn: Worn::new(&file.values), file }),
            Err(why) => {
                log::warn!("Theme: {}: {}", path.display(), humanity_core::i18n::t_dyn(why));
                None
            }
        })
        .collect();
    all.sort_by_cached_key(|own| own.file.name.to_lowercase());
    all
}

/// A ready-made theme, with its words.
pub struct Made {
    pub id: String,
    pub name: String,
    pub worn: Worn,
}

/// The ready-made themes, the look the app comes with first and the rest A to Z.
pub fn all() -> Arc<Vec<Made>> {
    ready::kept("themes", || {
        let read = humanity_core::embedded_data::load_data_or_embedded(&humanity_core::storage::data_dir(), FILE, parse);
        let mut all = read.unwrap_or_default();
        all.sort_by_cached_key(|made| (!made.worn.values.is_empty(), made.name.to_lowercase()));
        all
    })
}

/// A theme as the file of ready-made ones holds it.
#[derive(Deserialize)]
struct Named {
    id: String,
    values: Map<String, Value>,
}

fn read_all(bytes: &[u8]) -> Result<Vec<Named>, String> {
    #[derive(Deserialize)]
    struct File {
        themes: Vec<Named>,
    }
    serde_json::from_slice::<File>(bytes).map(|file| file.themes).map_err(|e| e.to_string())
}

fn parse(bytes: &[u8]) -> Result<Vec<Made>, String> {
    Ok(read_all(bytes)?.into_iter().map(|t| Made { name: ready::words(&format!("theme_page.themes.names.{}", t.id), &t.id), id: t.id, worn: Worn::new(&t.values) }).collect())
}

#[cfg(test)]
#[path = "share_tests.rs"]
mod tests;
