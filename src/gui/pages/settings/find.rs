//! Settings > "Find a setting" (2026-12-24): a box over the sections; a word typed there lists the
//! settings it means, and a press goes to one and marks it. Asked for by the operator's own search:
//! "Where's the GUI scale slider? I want to see if the menu feels better if I increase my scale."
//! It was there, called "Font Size".
//!
//! WHAT IT FINDS is read off the page (widgets/named_rows.rs): every row the page drew in the frame
//! before, by the name it shows, so a new setting is found the day it is drawn. What people CALL
//! those things is data, data/gui/settings_find.json (the website's Settings reads the same file):
//! for a setting or a section, the key of its other words in data/i18n ("scale, GUI scale, zoom"),
//! so each language adds its own. How the app looks is on the Theme page, so words for that lead there.

use std::collections::BTreeMap;

use egui::{RichText, ScrollArea, Sense, Stroke, Vec2};
use humanity_core::i18n::{t, t_dyn};
use serde::Deserialize;

use super::{section_accent, section_name, SECTIONS};
use crate::gui::theme::Theme;
use crate::gui::widgets::named_rows::NamedRow;
use crate::gui::widgets::touch::TouchField;
use crate::gui::widgets::{self, Hint};
use crate::gui::{GuiPage, GuiState, SettingsCategory};

/// The data file, under the data folder.
const FILE: &str = "gui/settings_find.json";
/// How long a setting gone to stays marked, in seconds.
const MARKED_FOR: f64 = 5.0;
/// How far under the top of the page a setting gone to stands, so its section's title shows over it.
const ROOM_OVER: f32 = 110.0;

/// data/gui/settings_find.json: keys of the words people also use.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub(crate) struct OtherWords {
    /// By a setting's own words key.
    pub settings: BTreeMap<String, String>,
    /// By a section's id (`SECTIONS`, lower case). The website's own sections are here too.
    pub sections: BTreeMap<String, String>,
    /// For the Theme page.
    pub theme_page: String,
}

/// The file; none (and a line in the log) when it does not read: names alone still find a setting.
pub(crate) fn read() -> OtherWords {
    let path = humanity_core::storage::data_dir().join(FILE);
    match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|s| serde_json::from_str(&s).map_err(|e| e.to_string())) {
        Ok(words) => words,
        Err(e) => {
            eprintln!("[settings] the other words for settings were not read from {}: {e}", path.display());
            OtherWords::default()
        }
    }
}

/// Something the typed words mean.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Found {
    Section(SettingsCategory),
    /// A setting, by the name it shows.
    Setting(SettingsCategory, String),
    ThemePage,
}

/// A setting gone to: marked until `until` (egui's clock).
#[derive(Debug, Clone)]
struct Marked {
    section: SettingsCategory,
    name: String,
    until: f64,
}

/// The box's state, for as long as the app runs.
#[derive(Debug, Clone, Default)]
pub struct Finder {
    pub(crate) typed: String,
    other: OtherWords,
    /// The rows the page drew in the frame before, with their sections.
    pub(crate) rows: Vec<(SettingsCategory, NamedRow)>,
    /// The setting the next jump to its section stops at.
    wanted: Option<(SettingsCategory, String)>,
    marked: Option<Marked>,
}

impl Finder {
    pub(super) fn searching(&self) -> bool {
        !self.typed.trim().is_empty()
    }

    /// For a picture: the box with `words` typed.
    #[cfg(test)]
    pub(crate) fn looking_for(words: &str) -> Self {
        Self { typed: words.into(), other: read(), ..Default::default() }
    }

    /// Everything the typed words mean, the best first: a name that starts with them or a setting people
    /// call exactly that ("scale" is Size of everything before it is Render scale), a name that has them
    /// all, then other words for it. A section stands before a setting as good.
    pub(crate) fn found(&self) -> Vec<Found> {
        let typed = self.typed.trim().to_lowercase();
        let words: Vec<&str> = typed.split_whitespace().collect();
        if words.is_empty() {
            return Vec::new();
        }
        // 0, 1 or 2 for how well `name` or its other words are meant; none when they are not. The
        // section's name may give some of the words ("graphics shadows"), never all of them.
        let rank = |name: &str, other: &str, section: &str| {
            let (name, other, section) = (name.to_lowercase(), other.to_lowercase(), section.to_lowercase());
            let here = |w: &str| name.contains(w) || other.contains(w);
            let called = !section.is_empty() && other.split(',').any(|w| w.trim() == typed);
            if called || name.starts_with(&typed) {
                Some(0)
            } else if words.iter().all(|w| name.contains(*w)) {
                Some(1)
            } else if words.iter().any(|w| here(w)) && words.iter().all(|w| here(w) || section.contains(*w)) {
                Some(2)
            } else {
                None
            }
        };
        let words_at = |key: Option<&String>| key.filter(|k| !k.is_empty()).map(|k| t_dyn(k)).unwrap_or_default();
        let mut out: Vec<(u8, Found)> = Vec::new();
        for (id, cat) in SECTIONS {
            let other = words_at(self.other.sections.get(&id.to_lowercase()));
            out.extend(rank(section_name(*cat), other, "").map(|r| (r, Found::Section(*cat))));
        }
        out.extend(rank(t("nav.theme"), words_at(Some(&self.other.theme_page)), "").map(|r| (r, Found::ThemePage)));
        // A setting's other words by the name it shows now, in the person's language.
        let by_name: BTreeMap<&str, &str> = self.other.settings.iter().map(|(name, other)| (t_dyn(name), t_dyn(other))).collect();
        let mut seen = std::collections::BTreeSet::new();
        for (cat, row) in &self.rows {
            if !seen.insert((section_name(*cat), row.name.as_str())) {
                continue;
            }
            let other = by_name.get(row.name.as_str()).copied().unwrap_or_default();
            out.extend(rank(&row.name, other, section_name(*cat)).map(|r| (r, Found::Setting(*cat, row.name.clone()))));
        }
        out.sort_by_key(|(r, _)| *r);
        out.into_iter().map(|(_, f)| f).collect()
    }

    /// The jump to `section` has begun: the setting it stops at, now marked, when one was pressed.
    pub(super) fn jump_begins(&mut self, section: SettingsCategory, now: f64) -> Option<String> {
        let (cat, name) = self.wanted.take()?;
        if cat != section {
            return None;
        }
        self.marked = Some(Marked { section, name: name.clone(), until: now + MARKED_FOR });
        Some(name)
    }

    /// Where a setting stands in this frame, with the room kept over it.
    pub(super) fn place_of(&self, section: SettingsCategory, name: &str) -> Option<egui::Rect> {
        let mut r = self.rows.iter().find(|(c, row)| *c == section && row.name == name)?.1.rect;
        r.min.y -= ROOM_OVER;
        Some(r)
    }
}

/// The box's id, for the keyboard and the tests.
pub(crate) fn box_id() -> egui::Id {
    egui::Id::unique("settings_find_box")
}

/// The box, and under it, while something is typed, what it means. True while it does: the sections
/// give way to it. `tallest`: how tall the list of results may be.
pub(super) fn show(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, tallest: f32) -> bool {
    let still = state.prefs.settings.reduce_motion;
    let finder = &mut state.prefs.settings.find;
    let was = finder.searching();
    let field = ui.add(
        egui::TextEdit::singleline(&mut finder.typed)
            .id(box_id())
            .touch(ui)
            .hint_text(t("settings.find.box"))
            .desired_width(ui.available_width()),
    );
    crate::gui::visible_area::keep_in_view(ui, &field);
    let field = field.called(t("settings.find.box")).hint("settings.find.box_hint");
    let entered = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    if !finder.searching() {
        return false;
    }
    if !was {
        // Read as the first letter is typed, so an edit to the file is found without a restart.
        finder.other = read();
    }
    let found = finder.found();
    let mut go = if entered { found.first().cloned() } else { None };
    ui.add_space(theme.spacing_sm);
    if widgets::Button::secondary(t("settings.find.all")).hint("settings.find.all_hint").full_width().show(ui, theme) {
        finder.typed.clear();
    }
    ui.add_space(theme.spacing_sm);
    if found.is_empty() {
        ui.label(RichText::new(t("settings.find.none")).size(theme.font_size_body).color(theme.text_secondary()));
        return true;
    }
    let area = ScrollArea::vertical().max_height(tallest).auto_shrink([false, true]);
    let list = widgets::fling::vertical(ui, "settings_find_results", still, area, |ui| {
        for f in &found {
            if result(ui, theme, f).clicked() {
                go = Some(f.clone());
            }
        }
    });
    widgets::hint::name_scroll_area(ui, list.id, t("settings.find.box"), "settings.find.result_hint");
    if let Some(f) = go {
        open(state, f);
    }
    true
}

/// One result: its name, and under a setting's the section it is in, in that section's colour.
fn result(ui: &mut egui::Ui, theme: &Theme, found: &Found) -> egui::Response {
    let (name, section) = match found {
        Found::Section(cat) => (section_name(*cat).to_string(), Some(*cat)),
        Found::Setting(cat, name) => (name.clone(), Some(*cat)),
        Found::ThemePage => (t("nav.theme").to_string(), None),
    };
    let accent = section.map(|c| section_accent(c, theme)).unwrap_or(theme.text_primary());
    let under = match found {
        Found::Setting(cat, _) => section_name(*cat),
        _ => "",
    };
    let pad = Vec2::new(theme.spacing_sm, theme.spacing_xs);
    let width = ui.available_width();
    let room = width - pad.x * 2.0;
    let lay = |words: String, size: f32, color| ui.painter().layout(words, egui::FontId::proportional(size), color, room);
    let ink = if under.is_empty() { accent } else { theme.text_primary() };
    let name_words = lay(name.clone(), theme.font_size_body, ink);
    let under_words = (!under.is_empty()).then(|| lay(under.to_string(), theme.font_size_small, accent));
    let tall = name_words.size().y + under_words.as_ref().map_or(0.0, |w| w.size().y) + pad.y * 2.0;
    let size = Vec2::new(width, tall.max(ui.spacing().interact_size.y)).max(widgets::touch::min(ui));
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, if under.is_empty() { name.clone() } else { format!("{name}, {under}") }));
    if ui.is_rect_visible(rect) {
        let corners = egui::CornerRadius::same(theme.border_radius as u8);
        if resp.hovered() || resp.is_pointer_button_down_on() {
            ui.painter().rect_filled(rect, corners, crate::gui::theme::translucent(accent, 34));
        }
        let mut at = egui::pos2(rect.left() + pad.x, rect.center().y - (tall - pad.y * 2.0) / 2.0);
        let step = name_words.size().y;
        ui.painter().galley(at, name_words, ink);
        if let Some(w) = under_words {
            at.y += step;
            ui.painter().galley(at, w, accent);
        }
        widgets::focus_ring(ui, theme, &resp);
    }
    resp.hint("settings.find.result_hint")
}

/// For a picture: go to the first thing found, as Enter does.
#[cfg(test)]
pub(crate) fn open_first(state: &mut GuiState) {
    let first = state.prefs.settings.find.found().into_iter().next().expect("something is found");
    open(state, first);
}

/// Go to what was pressed: a step of the history, as a section pressed in the list is.
fn open(state: &mut GuiState, found: Found) {
    use crate::gui::{history::Place, How};
    let finder = &mut state.prefs.settings.find;
    finder.wanted = None;
    match found {
        Found::Section(cat) => state.go_to(Place::settings(cat), How::Beside),
        Found::Setting(cat, name) => {
            finder.wanted = Some((cat, name));
            state.go_to(Place::settings(cat), How::Beside);
        }
        Found::ThemePage => state.go(GuiPage::Theme, How::From),
    }
}

/// The ring round the setting gone to, for a few seconds.
pub(super) fn mark(ui: &egui::Ui, theme: &Theme, state: &mut GuiState) {
    let finder = &mut state.prefs.settings.find;
    let now = ui.input(|i| i.time);
    let Some(m) = finder.marked.clone() else { return };
    let left = m.until - now;
    if left <= 0.0 {
        finder.marked = None;
        return;
    }
    let Some((_, row)) = finder.rows.iter().find(|(c, row)| *c == m.section && row.name == m.name) else { return };
    let accent = section_accent(m.section, theme);
    let rect = row.rect.expand(theme.spacing_xs);
    let corners = egui::CornerRadius::same(theme.border_radius as u8);
    ui.painter().rect_filled(rect, corners, crate::gui::theme::translucent(accent, 34));
    ui.painter().rect_stroke(rect, corners, Stroke::new(theme.nav_active_border_width, accent), egui::StrokeKind::Outside);
    ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(left));
}

#[cfg(test)]
#[path = "find_tests.rs"]
mod tests;
