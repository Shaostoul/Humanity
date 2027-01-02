//! Settings > Graphics > Presets, under the buttons while EVERYTHING AT ITS BEST is chosen (2026-12-23,
//! gui/graphics_presets.rs, docs/design/graphics-settings.md): what the person holds back, which levels
//! this computer's graphics card is too small for, and the video memory it takes against what the card has.

use super::graphics::{graphics_more, registry};
use crate::gui::graphics_presets as presets;
use crate::gui::theme::Theme;
use crate::gui::widgets::Hint;
use crate::gui::GuiState;
use crate::renderer::bounced_light_detail::{adapter_memory, mb_words};
use egui::RichText;
use humanity_core::i18n::{t, t_dyn, tf};
use serde_json::Value;

/// A setting's name as its own control says it.
pub(super) fn name_of(key: &str) -> String {
    let words = registry().row(key).and_then(|r| r.words.clone()).unwrap_or_else(|| format!("graphics.{key}"));
    let tree = humanity_core::lod_registry::category("tree").map_or(t("graphics.trees"), |c| c.label.as_str());
    t_dyn(&words).replace("{{tree}}", tree).trim_end_matches([':', '：']).to_string()
}

/// What a setting is set to, as its own control says it.
fn words_of(key: &str, value: &Value) -> String {
    match value {
        Value::Bool(on) => t(if *on { "graphics.best_is_on" } else { "graphics.best_is_off" }).to_string(),
        Value::String(id) => match presets::levels_of(key).into_iter().find(|l| l.id == *id) {
            Some(l) => l.name,
            None => t_dyn(&format!("graphics.{key}_choice.{id}")).to_string(),
        },
        _ => value.as_f64().map_or_else(|| value.to_string(), |n| format!("{}", (n * 100.0).round() / 100.0)),
    }
}

/// Draws the notes under the preset buttons; nothing while the choice is off.
pub(super) fn draw_best(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    if !state.prefs.settings.best.on {
        return;
    }
    let small = |text: String| RichText::new(text).size(theme.font_size_small);
    let muted = |ui: &mut egui::Ui, text: String| ui.label(small(text).color(theme.text_muted()));
    if state.prefs.settings.best.simple {
        muted(ui, t("graphics.best_simple").to_string());
        return;
    }
    ui.add_space(theme.spacing_sm);
    crate::gui::widgets::named_rows::heading(ui, theme, t("graphics.best"));
    let held = presets::held_back(state);
    let (most_share, warn_share) = state.prefs.settings.best.shares;
    let percent = |share: f64| format!("{:.0}", share * 100.0);
    let holds = presets::holds(state);
    let all: u64 = holds.iter().map(|(_, b)| b).sum();
    let card = adapter_memory();
    let passed = &state.prefs.settings.best.passed;
    graphics_more(ui, theme, hint, "best", |ui| {
        if held.is_empty() {
            muted(ui, t("graphics.best_none_held").to_string());
        }
        for p in passed {
            muted(ui, tf("graphics.best_passed", &[("setting", &name_of(&p.key)), ("level", &p.name), ("needs", &mb_words(p.bytes)), ("percent", &percent(most_share))]));
        }
        // What it takes, and what this computer has.
        muted(ui, humanity_core::i18n::sentences(&[&tf("graphics.best_holds", &[("memory", &mb_words(all))]), &crate::gui::garment_textures::card_line(card)]));
    });
    if let (Some(memory), Some((key, bytes))) = (presets::own_memory(card), holds.first()) {
        if all as f64 > memory as f64 * warn_share {
            let words = tf("graphics.best_much", &[("percent", &percent(warn_share)), ("setting", &name_of(key)), ("needs", &mb_words(*bytes))]);
            ui.label(small(words).color(theme.warning()));
        }
    }
    if held.is_empty() {
        return;
    }
    // What the person set themselves, each with the way back: in sight, since the choice's name says "best".
    muted(ui, t("graphics.best_held").to_string());
    let mut back = None;
    crate::gui::widgets::fitted_grid("held_back_from_the_best", 2, ui).show(ui, |ui| {
        for (key, value) in &held {
            ui.label(small(tf("graphics.best_held_row", &[("setting", &name_of(key)), ("value", &words_of(key, value))])).color(theme.text_primary()));
            if ui.button(small(t("graphics.best_give_back").to_string())).hint("graphics.best_give_back_hint").clicked() {
                back = Some(key.clone());
            }
            ui.end_row();
        }
    });
    if let Some(key) = back {
        presets::give_back(state, &key);
    }
}
