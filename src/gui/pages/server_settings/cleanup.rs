//! Server settings > Clean up (2026-12-25): empty one channel, whichever is picked, or all of them, and free the
//! names nobody uses. And two small jobs of other topics: pin a channel's newest message, for moderators
//! (Channels), and delete the decided reports (Reports).
//!
//! What can't be undone asks first and says what is lost; all of it runs through the server's action registry
//! (`maintenance.*`, src/relay/admin/maintenance.rs), and what came of it is said under the topic (doing.rs). Until
//! then "Wipe" emptied whichever channel happened to be open in Chat.

use egui::Ui;
use humanity_core::i18n::{t, tf, tn};
use serde_json::{json, Value};

use super::doing;
use crate::gui::areas::servers::StatusLine;
use crate::gui::theme::Theme;
use crate::gui::widgets::ask_first::{self, Ask};
use crate::gui::widgets::{self, Button, Hint as _};
use crate::gui::GuiState;

/// How many were deleted, in a server's answer.
fn gone(answer: &Value) -> i64 {
    answer["gone"].as_i64().unwrap_or(0)
}

/// A channel to do something to: its id and its name. The one that is open in Chat, until another is picked.
fn channel_picked(ui: &mut Ui, theme: &Theme, state: &mut GuiState) -> Option<(String, String)> {
    let rooms = &state.chat.chat_channels;
    let picked = &mut state.servers.server_settings_channel_picked;
    let at = [picked.as_str(), state.chat.chat_active_channel.as_str()].iter().find_map(|id| rooms.iter().position(|c| c.id == *id)).unwrap_or(0);
    let now = rooms.get(at)?;
    let mut chosen = at;
    widgets::form_row(ui, theme, t("server_settings.cleanup.channel"), |ui| {
        egui::ComboBox::from_id_salt("server_settings_pick_channel")
            .selected_text(format!("# {}", now.name))
            .width((theme.font_size_body * 16.0).min(ui.available_width() - ui.spacing().item_spacing.x))
            .show_ui(ui, |ui| {
                for (i, c) in rooms.iter().enumerate() {
                    ui.selectable_value(&mut chosen, i, format!("# {}", c.name)).hint("server_settings.cleanup.channel_hint");
                }
            })
            .response
            .hint("server_settings.cleanup.channel_hint");
    });
    if chosen != at {
        picked.clone_from(&rooms[chosen].id);
        // Another one was asked about.
        state.servers.server_settings_confirm_action = None;
    }
    Some((now.id.clone(), now.name.clone()))
}

pub(super) fn draw(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    let title = |ui: &mut Ui, name: &str, about: &str| {
        widgets::subsection_label(ui, theme, name);
        widgets::body_hint(ui, theme, about);
        ui.add_space(theme.spacing_sm);
    };
    title(ui, t("server_settings.cleanup.one"), t("server_settings.cleanup.one_about"));
    match channel_picked(ui, theme, state) {
        None => widgets::body_hint(ui, theme, t("server_settings.channels.none_yet")),
        Some((id, name)) => {
            let named = |key: &'static str| tf(key, &[("name", &name)]);
            let (which, button, lost) = (format!("wipe:{id}"), named("server_settings.cleanup.one_button"), named("server_settings.cleanup.one_sure"));
            let ask = Ask { id: &which, button: &button, hint: "server_settings.cleanup.one_hint", lost: &lost, yes: t("server_settings.cleanup.one_yes") };
            if ask_first::show(ui, theme, &mut state.servers.server_settings_confirm_action, ask) {
                doing::run(state, "maintenance.wipe", json!({ "channel": id }), move |answer| tn("server_settings.cleanup.one_done", gone(answer), &[("name", &name)]));
            }
        }
    }
    ui.add_space(theme.spacing_xl);

    title(ui, t("server_settings.cleanup.names"), t("server_settings.cleanup.names_about"));
    if Button::secondary(t("server_settings.cleanup.names_button")).hint("server_settings.cleanup.names_hint").disabled(doing::waits(state, "maintenance.names_cleanup")).show(ui, theme) {
        doing::run(state, "maintenance.names_cleanup", json!({}), |answer| match answer["freed"].as_i64().unwrap_or(0) {
            0 => t("server_settings.cleanup.names_none").to_string(),
            n => tn("server_settings.cleanup.names_done", n, &[]),
        });
    }
    ui.add_space(theme.spacing_xl);

    ui.separator();
    ui.add_space(theme.spacing_md);
    title(ui, t("server_settings.cleanup.all"), t("server_settings.cleanup.all_about"));
    let ask = Ask { id: "wipe-all", button: t("server_settings.cleanup.all"), hint: "server_settings.cleanup.all_hint", lost: t("server_settings.cleanup.all_sure"), yes: t("server_settings.cleanup.all_yes") };
    if ask_first::show(ui, theme, &mut state.servers.server_settings_confirm_action, ask) {
        doing::run(state, "maintenance.wipe_all", json!({}), |answer| tn("server_settings.cleanup.all_done", gone(answer), &[]));
    }
}

/// Pin a channel's newest message at its top. For moderators: an admin has it in each channel (channels.rs).
pub(super) fn draw_pin(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    widgets::body_hint(ui, theme, t("server_settings.cleanup.pin_about"));
    ui.add_space(theme.spacing_sm);
    let Some((id, name)) = channel_picked(ui, theme, state) else {
        widgets::body_hint(ui, theme, t("server_settings.channels.none_yet"));
        return;
    };
    if Button::primary(t("server_settings.channels.pin_newest")).hint("server_settings.channels.pin_newest_hint").show(ui, theme) {
        let here = state.chat.ws_client.as_ref().is_some_and(|c| c.is_connected());
        state.servers.server_settings_status = if here {
            super::send_slash_in(state, &id, "/pin");
            StatusLine::done(tf("server_settings.channels.pin_asked", &[("name", &name)]))
        } else {
            StatusLine::problem(t("server_settings.channels.offline"))
        };
    }
}

/// Delete the reports somebody has decided.
pub(super) fn draw_reports_clear(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    let ask = Ask {
        id: "reports-clear",
        button: t("server_settings.cleanup.reports"),
        hint: "server_settings.cleanup.reports_hint",
        lost: t("server_settings.cleanup.reports_sure"),
        yes: t("server_settings.cleanup.one_yes"),
    };
    if ask_first::show(ui, theme, &mut state.servers.server_settings_confirm_action, ask) {
        doing::run(state, "members.reports_clear", json!({}), |answer| tn("server_settings.cleanup.reports_done", gone(answer), &[]));
    }
}

#[cfg(test)]
#[path = "cleanup_tests.rs"]
mod tests;
