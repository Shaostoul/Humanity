//! Settings > Graphics > Presets, last: DOWNLOAD NEW PACKS AS THEY COME (2026-12-23, src/gui/new_packs.rs,
//! docs/design/graphics-settings.md). The switch, what this computer lacks and how large that is (said before
//! anything is turned on), a button for having it once without the switch, and what is happening.
//!
//! Not on a phone, whose app does not draw the 3D world: its maps have a setting of their own.

use super::graphics::graphics_hint;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Hint};
use crate::gui::GuiState;
use crate::gui::new_packs::{self as packs, End, Pack, Waits};
use crate::renderer::bounced_light_detail::mb_words;
use egui::{Color32, RichText};
use humanity_core::i18n::{t, tf};

fn line(ui: &mut egui::Ui, theme: &Theme, color: Color32, text: impl Into<String>) {
    ui.label(RichText::new(text.into()).color(color).size(theme.font_size_small));
}

/// Names, or packs' names, joined.
fn joined<'a>(names: impl Iterator<Item = &'a str>) -> String {
    names.collect::<Vec<_>>().join(t("common.list_separator"))
}

fn size<'a>(of: impl Iterator<Item = &'a Pack>) -> String {
    mb_words(of.map(|p| p.bytes).sum())
}

/// Draws the switch and what stands under it.
pub(super) fn draw_new_packs(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    if humanity_core::platform::device::phone() {
        return;
    }
    if widgets::toggle(ui, theme, t("graphics.new_packs"), &mut state.prefs.settings.new_packs.on) {
        state.prefs.settings_dirty = true;
    }
    graphics_hint(ui, theme, hint, "new_packs");
    if packs::lists_read() {
        draw_missing(ui, theme, state, &packs::missing(state));
    }
    if !packs::KNOWS_METERED {
        line(ui, theme, theme.text_muted(), t("new_packs.cannot_tell"));
    }
}

/// What this computer lacks (`lacking`, the smallest first), and what is being done about it.
fn draw_missing(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, lacking: &[Pack]) {
    let choice = &state.prefs.settings.new_packs;
    let muted = theme.text_muted();
    let free = format!("{:.0}", packs::rules().keep_free_gb);
    let progress = packs::progress(state);
    let mut now = packs::shared();
    if lacking.is_empty() {
        line(ui, theme, muted, t("new_packs.none"));
        return;
    }
    line(ui, theme, muted, tf("new_packs.missing", &[("size", &size(lacking.iter()))]));
    let out = |p: &&Pack| choice.left_out.contains(&p.what.key()) && !now.is_asked(p);
    crate::gui::widgets::fitted_grid("packs_not_here_yet", 2, ui).show(ui, |ui| {
        for p in lacking {
            let color = if out(&p) { muted } else { theme.text_primary() };
            line(ui, theme, color, p.name.as_str());
            line(ui, theme, color, mb_words(p.bytes));
            ui.end_row();
        }
    });
    let removed: Vec<&Pack> = lacking.iter().filter(out).collect();
    if !removed.is_empty() {
        line(ui, theme, muted, tf("new_packs.removed", &[("list", &joined(removed.iter().map(|p| p.name.as_str())))]));
    }
    if state.prefs.settings.best.on && lacking.iter().any(|p| p.what.is_seen()) {
        line(ui, theme, muted, t("new_packs.best_waits"));
    }

    // Once, without the switch: all of it, or what the 3D world draws.
    let wanted: Vec<&Pack> = lacking.iter().filter(|p| !now.is_asked(p) && !out(p)).collect();
    let seen: Vec<&Pack> = wanted.iter().copied().filter(|p| p.what.is_seen()).collect();
    let mut asked = None;
    if !choice.on && !wanted.is_empty() {
        ui.horizontal_wrapped(|ui| {
            if ui.button(tf("new_packs.all_now", &[("size", &size(wanted.iter().copied()))])).hint("new_packs.all_now_hint").clicked() {
                asked = Some(wanted.clone());
            }
            if !seen.is_empty() && seen.len() < wanted.len() && ui.button(tf("new_packs.seen_now", &[("size", &size(seen.iter().copied()))])).hint("new_packs.seen_now_hint").clicked() {
                asked = Some(seen.clone());
            }
        });
    }
    if let Some(asked) = asked {
        now.ask_for(asked);
    }

    // What is happening.
    if let (Some(name), Some((done, total))) = (now.arriving(), progress) {
        let words = tf("new_packs.arriving", &[("name", &name), ("done", &mb_words(done)), ("total", &mb_words(total))]);
        ui.add(egui::ProgressBar::new(if total > 0 { done as f32 / total as f32 } else { 0.0 }).text(words));
    }
    match now.waits {
        Some(Waits::Metered) => line(ui, theme, theme.warning(), t("new_packs.waits_metered")),
        Some(Waits::Disk) => line(ui, theme, theme.warning(), tf("new_packs.waits_disk", &[("free", &free)])),
        None => {}
    }
    // One that ended without the pack, and that somebody fetched since, is no news any more.
    let still = |name: &str| lacking.iter().any(|p| p.name == name);
    let ended = |end: End| joined(now.ended.iter().filter(|(n, e)| **e == end && (end == End::Here) != still(n)).map(|(n, _)| n.as_str()));
    let bad = theme.warning();
    for (end, words, color) in [(End::Here, "new_packs.arrived", muted), (End::Later, "new_packs.later", muted), (End::Refused, "new_packs.refused", bad), (End::NotWritten, "new_packs.not_written", bad)] {
        let list = ended(end);
        if !list.is_empty() {
            line(ui, theme, color, tf(words, &[("list", &list)]));
        }
    }
}
