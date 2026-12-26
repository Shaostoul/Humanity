//! Whether new people can join this server (2026-12-25): a line of Security, where it is set ([`choice`]), a word
//! about it under Inviting people, and there a code that lets one person in while they can't, shown on the spot.
//! It all runs through the server's action registry (`registration.*`, src/relay/admin/registration.rs).
//!
//! Until then a button turned the switch over without saying how it stood ("lockdown"), and the code turned up
//! among the chat's messages.

use egui::{RichText, Ui};
use humanity_core::i18n::{sentences, t, tf};
use serde_json::{json, Value};

use super::{doing, security};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Button, Hint as _};
use crate::gui::GuiState;

/// The keys of the choices' names and hints: anybody may join, or whoever was invited.
const NAMES: [&str; 2] = ["server_settings.security.joining.anybody", "server_settings.security.joining.invited"];
const HINTS: [&str; 2] = ["server_settings.security.joining.anybody_hint", "server_settings.security.joining.invited_hint"];

/// What a press on the choice answers with is how it stands now.
pub(super) fn take_answer(state: &mut GuiState) {
    let answers = &mut state.servers.admin_console.answers;
    if let Some(now) = answers.remove("registration.open") {
        answers.insert("registration.status".to_string(), now);
    }
}

/// Whether the server closed it by itself, because too many strangers came at once.
pub(super) fn closed_itself(now: &Value) -> bool {
    now["open"] != true && now["by_itself"] == true
}

/// How it stands, in words.
pub(super) fn says(now: &Value) -> String {
    if now["open"] == true {
        return t("server_settings.security.joining.open").to_string();
    }
    let closed = t(if closed_itself(now) { "server_settings.security.joining.by_itself" } else { "server_settings.security.joining.closed" });
    sentences(&[closed, if now["restart_opens"] == true { t("server_settings.security.joining.restart_opens") } else { "" }])
}

/// The two choices, in Security.
pub(super) fn choice(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    let Some(now) = state.servers.admin_console.answers.get("registration.status") else { return };
    let chosen = usize::from(now["open"] != true);
    if let Some(i) = security::pills(ui, theme, chosen, NAMES, HINTS).filter(|_| !doing::waits(state, "registration.open")) {
        doing::run(state, "registration.open", json!({ "open": i == 0 }), |now| {
            t(if now["open"] == true { "server_settings.joining.opened" } else { "server_settings.joining.closed" }).to_string()
        });
    }
}

/// Under Inviting people, for admins: whether anybody can join now, and the way to where that is set.
pub(super) fn draw(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    take_answer(state);
    let Some(now) = doing::known(ui, theme, state, "registration.status") else { return };
    security::leads_here(ui, theme, state, &says(&now), t("server_settings.joining.change"), "server_settings.security.joining.name");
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
