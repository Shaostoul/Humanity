//! Server settings > Joining (2026-12-25): whether new people can sign up here, as a switch that says how it stands,
//! and a code that lets one person in while they can't, shown on the spot. Both run through the server's action
//! registry (`registration.*`, src/relay/admin/registration.rs).
//!
//! Until then a button turned the switch over without saying how it stood ("lockdown"), and the code turned up
//! among the chat's messages.

use egui::{RichText, Ui};
use humanity_core::i18n::{t, tf};
use serde_json::{json, Value};

use super::doing;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Button, Hint as _};
use crate::gui::GuiState;

/// Whether new people can join.
pub(super) fn draw(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    // What a press answers with is how it stands now.
    let answers = &mut state.servers.admin_console.answers;
    if let Some(now) = answers.remove("registration.open") {
        answers.insert("registration.status".to_string(), now);
    }
    let Some(now) = doing::known(ui, theme, state, "registration.status") else { return };
    let open = now["open"] == true;
    let mut wanted = open;
    let off = if now["by_itself"] == true { "server_settings.joining.closed_by_itself" } else { "server_settings.joining.off" };
    let flipped = widgets::with_hint(ui, "server_settings.joining.hint", |ui| {
        widgets::said_switch(ui, theme, t("server_settings.joining.open"), &mut wanted, t("server_settings.joining.on"), humanity_core::i18n::t_dyn(off))
    });
    if flipped && !doing::waits(state, "registration.open") {
        doing::run(state, "registration.open", json!({ "open": wanted }), |now| {
            t(if now["open"] == true { "server_settings.joining.opened" } else { "server_settings.joining.closed" }).to_string()
        });
    }
    if !open && now["restart_opens"] == true {
        ui.add_space(theme.spacing_xs);
        widgets::body_hint(ui, theme, t("server_settings.joining.restart_opens"));
    }
}

/// A code for one person, for whoever looks after the server: moderators too.
pub(super) fn draw_code(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    widgets::subsection_label(ui, theme, t("server_settings.joining.code_title"));
    widgets::body_hint(ui, theme, t("server_settings.joining.code_about"));
    ui.add_space(theme.spacing_sm);
    let made = state.servers.admin_console.answers.get("registration.invite").cloned().unwrap_or(Value::Null);
    if let Some(code) = made["code"].as_str() {
        ui.horizontal_wrapped(|ui| {
            ui.add(egui::Label::new(RichText::new(code).size(theme.font_size_title).monospace().color(theme.text_strong())).wrap()).hint("server_settings.joining.code_hint");
            if Button::secondary(t("common.copy")).hint("server_settings.joining.copy_hint").show(ui, theme) {
                ui.ctx().copy_text(code.to_string());
            }
        });
        widgets::body_hint(ui, theme, &tf("server_settings.joining.code_lasts", &[("hours", &made["hours"].as_u64().unwrap_or(24))]));
        ui.add_space(theme.spacing_sm);
    }
    let words = t(if made["code"].is_string() { "server_settings.joining.another" } else { "server_settings.joining.make" });
    if Button::primary(words).hint("server_settings.joining.make_hint").disabled(doing::waits(state, "registration.invite")).show(ui, theme) {
        doing::run(state, "registration.invite", json!({}), |_| t("server_settings.joining.made").to_string());
    }
}

#[cfg(test)]
#[path = "joining_tests.rs"]
mod tests;
