//! A SETTING WITH A FEW LEVELS, ON ONE LINE (2027-01-01, docs/design/settings-page.md, section 7): its name, and its
//! levels side by side with a light on the chosen one, or in a box where they do not fit beside each other. What each
//! level is, what it holds and what it does this moment opens behind the ? at the end of the line, with what the
//! setting changes and costs (`graphics::graphics_more`). Until then every level was a line of its own with its words
//! beside it: Settings > Graphics was nineteen such lists.

use egui::{FontId, RichText, Ui};
use humanity_core::i18n::{has, t_dyn};

use super::graphics::graphics_more;
use crate::gui::theme::Theme;
use crate::gui::widgets::view_toggle::{show_choices, Choice, Picture};
use crate::gui::widgets::{self, Hint};
use crate::gui::HintDisplay;

/// One level: its saved word, its name, and what it is in a sentence (empty: its name says it).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Level {
    pub id: String,
    pub name: String,
    pub says: String,
    /// The key of its hint, where it has one of its own.
    pub hint: String,
}

impl Level {
    pub fn new(id: impl Into<String>, name: impl Into<String>, says: impl Into<String>) -> Self {
        Self { id: id.into(), name: name.into(), says: says.into(), hint: String::new() }
    }

    /// With a hint of its own, by key.
    pub fn hinted(mut self, key: &str) -> Self {
        self.hint = key.to_string();
        self
    }

    /// Its name and its words by key. One a person added to a data file has neither: its own word is its name.
    pub fn by_key(id: &str, name: &str, says: &str) -> Self {
        let name = if has(name) { t_dyn(name).to_string() } else { id.replace('_', " ") };
        let says = if has(says) { t_dyn(says).to_string() } else { String::new() };
        Self::new(id, name, says)
    }
}

/// The line, and behind its ? each level's words, then `more`, then what `id` changes and costs here. What was chosen,
/// if another was.
#[allow(clippy::too_many_arguments)]
pub(crate) fn row(
    ui: &mut Ui,
    theme: &Theme,
    mode: HintDisplay,
    id: &str,
    name: &str,
    hint: &str,
    levels: &[Level],
    now: &str,
    more: impl FnOnce(&mut Ui),
) -> Option<String> {
    let chosen = pick(ui, theme, id, name, hint, levels, now);
    graphics_more(ui, theme, mode, id, |ui| {
        each(ui, theme, levels, now);
        more(ui);
    });
    chosen
}

/// The line for a setting whose choice costs the computer nothing to speak of: behind its ? stand `says`, and each
/// level's words.
#[allow(clippy::too_many_arguments)]
pub(crate) fn plain(ui: &mut Ui, theme: &Theme, mode: HintDisplay, id: &str, name: &str, hint: &str, levels: &[Level], now: &str, says: &[&str]) -> Option<String> {
    let chosen = pick(ui, theme, id, name, hint, levels, now);
    words(ui, theme, mode, levels, now, says);
    chosen
}

/// [`plain`] for one out of a few: each with its word and the key of its hint, which stands behind the ? too.
pub(crate) fn one_of<T: PartialEq + Copy>(ui: &mut Ui, theme: &Theme, mode: HintDisplay, id: &str, name: &str, all: &[(T, &str, &str)], now: T, says: &[&str]) -> Option<T> {
    let levels: Vec<Level> = all.iter().enumerate().map(|(i, (_, word, hint))| Level::new(i.to_string(), *word, t_dyn(hint)).hinted(hint)).collect();
    let at = all.iter().position(|(value, _, _)| *value == now).map(|i| i.to_string()).unwrap_or_default();
    let hint = all.first().map_or("", |(_, _, hint)| *hint);
    let to = plain(ui, theme, mode, id, name, hint, &levels, &at, says)?;
    to.parse::<usize>().ok().and_then(|i| all.get(i)).map(|(value, _, _)| *value)
}

/// What stands behind the ? of [`plain`] (`says` may mark glossary terms); over it, resting, shows the first of `says`, or what the chosen level is.
pub(crate) fn words(ui: &mut Ui, theme: &Theme, mode: HintDisplay, levels: &[Level], now: &str, says: &[&str]) {
    let of_now = levels.iter().find(|l| l.id == now).map_or("", |l| l.says.as_str());
    let tip = says.iter().copied().chain([of_now]).find(|s| !s.is_empty()).unwrap_or_default();
    widgets::setting_more::show(ui, theme, mode, &humanity_core::words::plain(tip), None, |ui| {
        for line in says.iter().filter(|s| !s.is_empty()) {
            widgets::glossary_words(ui, theme, line, theme.font_size_small, theme.text_secondary());
        }
        each(ui, theme, levels, now);
    });
}

/// Each level's name and words, a line each, a dot before the chosen one.
pub(crate) fn each(ui: &mut Ui, theme: &Theme, levels: &[Level], now: &str) {
    for level in levels.iter().filter(|l| !l.says.is_empty()) {
        let (ink, mark) = if level.id == now { (theme.accent(), "\u{2022} ") } else { (theme.text_primary(), "") };
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("{mark}{}", level.name)).size(theme.font_size_small).color(ink).strong());
            ui.label(RichText::new(&level.says).size(theme.font_size_small).color(theme.text_secondary()));
        });
    }
}

/// The line alone.
pub(crate) fn pick(ui: &mut Ui, theme: &Theme, id: &str, name: &str, hint: &str, levels: &[Level], now: &str) -> Option<String> {
    let at = levels.iter().position(|l| l.id == now);
    let mut chosen = at.unwrap_or(usize::MAX);
    widgets::settings_row(ui, theme, name, |ui| {
        let least = widgets::touch::min(ui).x;
        let hint_of = |l: &'_ Level| -> String { if l.hint.is_empty() { hint.to_string() } else { l.hint.clone() } };
        let hints: Vec<String> = levels.iter().map(hint_of).collect();
        let size = |words: &str| ui.painter().layout_no_wrap(words.to_string(), FontId::proportional(theme.font_size_small), theme.text_primary()).size().x;
        let wide: f32 = levels.iter().map(|l| (size(&l.name) + theme.spacing_sm * 2.0).max(least)).sum();
        if wide <= ui.available_width() - widgets::setting_more::room(ui) {
            let choices: Vec<Choice> = levels.iter().zip(&hints).map(|(l, hint)| Choice { word: &l.name, hint, picture: Picture::None }).collect();
            show_choices(ui, theme, id, &choices, &mut chosen);
        } else {
            let shown = at.map_or("", |i| levels[i].name.as_str());
            egui::ComboBox::from_id_salt(("hos_levels", id))
                .selected_text(shown)
                .show_ui(ui, |ui| {
                    for (i, level) in levels.iter().enumerate() {
                        ui.selectable_value(&mut chosen, i, level.name.as_str()).hint_dyn(&hints[i]);
                    }
                })
                .response
                .hint_dyn(hint);
        }
    });
    (Some(chosen) != at).then(|| levels.get(chosen).map(|l| l.id.clone())).flatten()
}
