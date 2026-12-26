//! Your place: the one saved place, for every page that depends on where a person lives (2026-12-25,
//! docs/design/how-to.md, "Variants and places"). How-to names the office to call there and Laws shows
//! its rules. Web twin: web/shared/place.js.
//!
//! Nothing is chosen until the person chooses, and then nothing of any place is shown as theirs: a page
//! says what holds everywhere (BUG-NEW: a guide once told every reader in the world they were in
//! Silverdale). The choice is a place's id from data/laws/laws.json, kept in config.json on this device
//! (`prefs.settings.place`) and sent nowhere.

use egui::{RichText, Ui};
use humanity_core::i18n::{t, tf};

use crate::gui::laws::Laws;
use crate::gui::theme::Theme;
use crate::gui::widgets::Hint;

/// The picker: the list, "Not chosen" first, and what becomes of the choice. Everyone shares the root
/// (Humanity), so it is not offered: that is what not choosing shows. True when the choice changed, for
/// the page to keep it (`settings_dirty`).
pub fn show(ui: &mut Ui, theme: &Theme, laws: &Laws, place: &mut String) -> bool {
    let was = laws.chosen(place).to_string();
    let mut now = was.clone();
    ui.horizontal(|ui| {
        ui.label(RichText::new(t("place.label")).color(theme.text_secondary()).size(theme.font_size_small));
        let shown = if was.is_empty() { t("place.not_chosen").to_string() } else { laws.jurisdiction_name(&was) };
        egui::ComboBox::from_id_salt("your_place")
            .selected_text(shown)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut now, String::new(), t("place.not_chosen")).hint("place.hint");
                for j in laws.jurisdictions.iter().filter(|j| j.parent.is_some()) {
                    ui.selectable_value(&mut now, j.id.clone(), tf("laws.location_option", &[("name", &j.name), ("level", &j.level)])).hint("laws.location_option_hint");
                }
            })
            .response
            .hint("place.hint");
    });
    ui.add(egui::Label::new(RichText::new(t("place.kept")).color(theme.text_muted()).size(theme.font_size_small)).wrap());
    let changed = now != was;
    if changed {
        *place = now;
    }
    changed
}
