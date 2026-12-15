//! Server Settings > ADMIN > Alert channels (2026-10-22; docs/design/in-app-ops.md, "Alert
//! channels"): where this server sends a warning when something goes wrong. The first panel that
//! WRITES: list, add, change, turn on or off, remove, and send a test, each one an action of the
//! server's registry (`alerts.*`, src/relay/admin/alerts.rs). The website's Server settings page has the
//! same panel (web/pages/server-settings-console.js).
//!
//! An address or token is typed here once and never shown whole again: the server answers with
//! its host and last characters only.

use egui::RichText;
use serde_json::{json, Value};

use super::admin_api::{run_action, server_base};
use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::widgets::Hint as _;
use crate::gui::{AlertDraft, GuiState};
use humanity_core::i18n::{t, t_marked, tf};

/// What each kind asks for in its address box.
fn address_hint(kind: &str) -> &'static str {
    match kind {
        "ntfy" => "https://ntfy.sh/a-long-random-name",
        "discord" => "https://discord.com/api/webhooks/...",
        "telegram" => t("server_settings.alerts.telegram_placeholder"),
        _ => "https://hooks.example.com/...",
    }
}

/// A kind as people read it: each service by its own name (the same in every language), a
/// webhook in words. The relay's ids (`KINDS`) stay what is sent.
fn kind_words(kind: &str) -> &str {
    match kind {
        "discord" => "Discord", // i18n-exempt: a service's own name
        "telegram" => "Telegram", // i18n-exempt: a service's own name
        "webhook" => t("server_settings.alerts.kind_webhook"),
        // ntfy writes its own name in lower case.
        other => other,
    }
}

/// A masked secret as words: "discord.com, ends ab12".
pub(crate) fn masked_words(m: &Value) -> String {
    if m["set"] != true {
        return t("server_settings.alerts.not_set").into();
    }
    let host = m["host"].as_str().unwrap_or("");
    let ends = m["ends"].as_str().unwrap_or("");
    match (host.is_empty(), ends.is_empty()) {
        (false, false) => tf("server_settings.alerts.host_ends", &[("host", &host), ("ends", &ends)]),
        (false, true) => host.to_string(),
        (true, false) => tf("server_settings.alerts.ends", &[("ends", &ends)]),
        (true, true) => t("server_settings.alerts.set").into(),
    }
}

/// The inputs `alerts.add` takes from a draft.
pub(crate) fn add_inputs(d: &AlertDraft) -> Value {
    let mut v = json!({ "kind": d.kind, "address": d.address.trim(), "enabled": true });
    if !d.label.trim().is_empty() {
        v["label"] = Value::String(d.label.trim().to_string());
    }
    if d.kind == "telegram" && !d.chat_id.trim().is_empty() {
        v["chat_id"] = Value::String(d.chat_id.trim().to_string());
    }
    v
}

/// The inputs `alerts.update` takes from an edit: only what was typed.
pub(crate) fn update_inputs(index: usize, d: &AlertDraft) -> Value {
    let mut v = json!({ "index": index });
    for (name, text) in [("label", &d.label), ("address", &d.address), ("chat_id", &d.chat_id)] {
        if !text.trim().is_empty() {
            v[name] = Value::String(text.trim().to_string());
        }
    }
    v
}

pub(crate) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::subsection_label(ui, theme, t("server_settings.alerts.title"));
    widgets::glossary_words(ui, theme, t_marked("server_settings.alerts.intro"), theme.font_size_small, theme.text_muted());
    ui.add_space(theme.spacing_xs);

    let connected = server_base(state).is_some();
    if connected && state.servers.admin_console.alerts.is_none() && state.servers.admin_console.alerts_status.1.is_empty() {
        state.servers.admin_console.alerts_status = (true, t("common.loading").into());
        run_action(state, "alerts.list", json!({}), None);
    }

    // What was clicked this frame, run after the drawing (the rows borrow the view).
    let mut to_run: Vec<(&'static str, Value)> = Vec::new();
    let view = state.servers.admin_console.alerts.clone();
    if let Some(v) = &view {
        let channels = v["channels"].as_array().cloned().unwrap_or_default();
        if channels.is_empty() {
            widgets::body_hint(ui, theme, t("server_settings.alerts.none_yet"));
        }
        for ch in &channels {
            let i = ch["index"].as_u64().unwrap_or(0) as usize;
            let kind = ch["kind"].as_str().unwrap_or("").to_string();
            ui.horizontal_wrapped(|ui| {
                let mut on = ch["enabled"].as_bool().unwrap_or(true);
                if ui.checkbox(&mut on, "").hint("server_settings.alerts.enabled_hint").changed() {
                    to_run.push(("alerts.set_enabled", json!({ "index": i, "enabled": on })));
                }
                let label = ch["label"].as_str().unwrap_or("");
                ui.label(RichText::new(label).size(theme.font_size_body).color(theme.text_primary()).strong());
                ui.label(RichText::new(kind_words(&kind)).size(theme.font_size_small).color(theme.text_secondary()));
                let mut where_words = masked_words(&ch["address"]);
                if kind == "telegram" {
                    where_words = tf("server_settings.alerts.telegram_where", &[("address", &where_words), ("chat", &masked_words(&ch["chat_id"]))]);
                }
                ui.label(RichText::new(where_words).size(theme.font_size_small).color(theme.text_muted()));
                if widgets::Button::ghost(t("server_settings.alerts.send_test")).hint("server_settings.alerts.send_test_hint").show(ui, theme) {
                    to_run.push(("alerts.test", json!({ "index": i })));
                }
                if widgets::Button::ghost(t("server_settings.alerts.change")).hint("server_settings.alerts.change_hint").show(ui, theme) {
                    state.servers.admin_console.alert_edit = Some((i, AlertDraft { kind: kind.clone(), ..Default::default() }));
                }
                let key = format!("alerts.remove:{i}");
                if state.servers.admin_console.confirm.as_deref() == Some(key.as_str()) {
                    if widgets::Button::danger(t("server_settings.alerts.really_remove")).hint("server_settings.alerts.really_remove_hint").show(ui, theme) {
                        to_run.push(("alerts.remove", json!({ "index": i })));
                        state.servers.admin_console.confirm = None;
                    }
                    if widgets::Button::secondary(t("common.cancel")).hint("server_settings.alerts.cancel_hint").show(ui, theme) {
                        state.servers.admin_console.confirm = None;
                    }
                } else if widgets::Button::ghost(t("server_settings.alerts.remove")).hint("server_settings.alerts.remove_hint").show(ui, theme) {
                    state.servers.admin_console.confirm = Some(key);
                }
            });
            // The change form, under its row.
            let editing = state.servers.admin_console.alert_edit.as_ref().is_some_and(|(e, _)| *e == i);
            if editing {
                let mut save = false;
                let mut cancel = false;
                if let Some((_, d)) = state.servers.admin_console.alert_edit.as_mut() {
                    ui.horizontal_wrapped(|ui| {
                        ui.add_space(theme.spacing_lg);
                        ui.add(egui::TextEdit::singleline(&mut d.label).desired_width(120.0).hint_text(t("server_settings.alerts.new_name"))).hint("server_settings.alerts.new_name_hint");
                        widgets::secret_field::SecretField::new("alerts.edit_address", &mut d.address)
                            .desired_width(260.0)
                            .hint_text(t("server_settings.alerts.new_address"))
                            .show(ui, theme)
                            .hint("server_settings.alerts.new_address_hint");
                        if d.kind == "telegram" {
                            ui.add(egui::TextEdit::singleline(&mut d.chat_id).desired_width(110.0).hint_text(t("server_settings.alerts.new_chat"))).hint("server_settings.alerts.new_chat_hint");
                        }
                        save = widgets::Button::primary(t("common.save")).hint("server_settings.alerts.save_hint").show(ui, theme);
                        cancel = widgets::Button::secondary(t("common.cancel")).hint("server_settings.alerts.cancel_edit_hint").show(ui, theme);
                    });
                }
                if save {
                    if let Some((idx, d)) = state.servers.admin_console.alert_edit.clone() {
                        to_run.push(("alerts.update", update_inputs(idx, &d)));
                    }
                }
                if cancel {
                    state.servers.admin_console.alert_edit = None;
                }
            }
        }
    }

    // Add one.
    ui.add_space(theme.spacing_xs);
    let mut add = false;
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(t("server_settings.alerts.add_label")).size(theme.font_size_small).color(theme.text_secondary()));
        let d = &mut state.servers.admin_console.alert_draft;
        // The kinds are the relay's ids for them (ntfy, discord, webhook, telegram), each shown by kind_words.
        egui::ComboBox::from_id_salt("alert_add_kind")
            .selected_text(kind_words(&d.kind).to_string())
            .width(90.0)
            .show_ui(ui, |ui| {
                for k in crate::relay::admin::alerts::KINDS {
                    ui.selectable_value(&mut d.kind, (*k).to_string(), kind_words(k)).hint("server_settings.alerts.kind_hint");
                }
            })
            .response
            .hint("server_settings.alerts.kind_hint");
        ui.add(egui::TextEdit::singleline(&mut d.label).desired_width(110.0).hint_text(t("server_settings.alerts.your_name"))).hint("server_settings.alerts.label_hint");
        // The Show / Hide eye beside it (widgets/secret_field.rs, 2026-11-22).
        widgets::secret_field::SecretField::new("alerts.new_address", &mut d.address)
            .desired_width(280.0)
            .hint_text(address_hint(&d.kind))
            .show(ui, theme)
            .hint("server_settings.alerts.address_hint");
        if d.kind == "telegram" {
            ui.add(egui::TextEdit::singleline(&mut d.chat_id).desired_width(110.0).hint_text(t("server_settings.alerts.chat_number"))).hint("server_settings.alerts.chat_hint");
        }
        let ready = !d.address.trim().is_empty() && (d.kind != "telegram" || !d.chat_id.trim().is_empty());
        add = widgets::Button::primary(t("server_settings.alerts.add_channel")).disabled(!ready || !connected).hint("server_settings.alerts.add_channel_hint").show(ui, theme);
    });
    if add {
        let inputs = add_inputs(&state.servers.admin_console.alert_draft);
        to_run.push(("alerts.add", inputs));
        let kind = state.servers.admin_console.alert_draft.kind.clone();
        state.servers.admin_console.alert_draft = AlertDraft { kind, ..Default::default() };
    }

    for (action, inputs) in to_run {
        run_action(state, action, inputs, None);
    }

    let (ok, words) = state.servers.admin_console.alerts_status.clone();
    if !words.is_empty() {
        ui.label(RichText::new(words).size(theme.font_size_small).color(if ok { theme.text_muted() } else { theme.danger() }));
    }
    if widgets::Button::secondary(t("common.refresh")).hint("server_settings.alerts.refresh_hint").show(ui, theme) {
        run_action(state, "alerts.list", json!({}), None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The add form sends the kind, the trimmed address, on, and a label or chat number only when
    /// typed; the change form sends only what was typed. Seen red 2026-10-22 with update_inputs
    /// sending every box: "an empty box keeps what the channel has".
    #[test]
    fn the_forms_send_only_what_was_typed() {
        let d = AlertDraft { kind: "telegram".into(), label: " ".into(), address: " 1:abc ".into(), chat_id: "42".into() };
        assert_eq!(add_inputs(&d), json!({ "kind": "telegram", "address": "1:abc", "enabled": true, "chat_id": "42" }));
        let e = AlertDraft { kind: "ntfy".into(), label: "phone".into(), ..Default::default() };
        assert_eq!(update_inputs(2, &e), json!({ "index": 2, "label": "phone" }), "an empty box keeps what the channel has");
    }

    #[test]
    fn a_masked_secret_reads_as_words() {
        assert_eq!(
            masked_words(&json!({ "set": true, "host": "discord.com", "ends": "ab12" })),
            tf("server_settings.alerts.host_ends", &[("host", &"discord.com"), ("ends", &"ab12")])
        );
        assert_eq!(masked_words(&json!({ "set": false })), t("server_settings.alerts.not_set"));
        assert_eq!(masked_words(&json!({ "set": true, "host": null, "ends": "9z" })), tf("server_settings.alerts.ends", &[("ends", &"9z")]));
    }
}
