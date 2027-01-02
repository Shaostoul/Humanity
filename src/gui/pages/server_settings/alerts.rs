//! Server Settings > Health, "Tell me when something is wrong" (2026-10-22; docs/design/in-app-ops.md, "Alert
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
use crate::gui::widgets::ask_first::{self, Ask};
use crate::gui::widgets::Hint as _;
use crate::gui::{AlertDraft, GuiState};
use humanity_core::i18n::{t, tf};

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

/// How somebody gets the address each kind asks for, in a sentence or two.
fn how_to(kind: &str) -> &'static str {
    match kind {
        "ntfy" => t("server_settings.alerts.how_ntfy"),
        "discord" => t("server_settings.alerts.how_discord"),
        "telegram" => t("server_settings.alerts.how_telegram"),
        _ => t("server_settings.alerts.how_webhook"),
    }
}

pub(crate) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::subsection_label(ui, theme, t("server_settings.alerts.title"));
    widgets::body_hint(ui, theme, t("server_settings.alerts.intro"));
    ui.add_space(theme.spacing_sm);

    let connected = server_base(state).is_some();
    if connected && state.servers.admin_console.alerts.is_none() && state.servers.admin_console.alerts_status.1.is_empty() {
        state.servers.admin_console.alerts_status = (true, t("common.loading").into());
        run_action(state, "alerts.list", json!({}), None);
    }

    // What was pressed this frame, run after the drawing (the rows borrow the view).
    let mut to_run: Vec<(&'static str, Value)> = Vec::new();
    if let Some(v) = state.servers.admin_console.alerts.clone() {
        let places = v["channels"].as_array().map_or(&[][..], Vec::as_slice);
        if places.is_empty() {
            ui.add(egui::Label::new(RichText::new(t("server_settings.alerts.none_yet")).size(theme.font_size_body).color(theme.warning())).wrap());
        }
        for (row, ch) in places.iter().enumerate() {
            let ground = if row % 2 == 0 { theme.list_row_bg() } else { theme.list_row_alt_bg() };
            egui::Frame::NONE.fill(ground).inner_margin(theme.spacing_sm).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.push_id(row, |ui| place(ui, theme, state, ch, &mut to_run));
            });
        }
    }
    let (ok, words) = &state.servers.admin_console.alerts_status;
    if !words.is_empty() {
        ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_small).color(if *ok { theme.text_muted() } else { theme.danger() })).wrap());
    }
    if widgets::Button::ghost(t("line_admin.refresh")).hint("server_settings.alerts.refresh_hint").show(ui, theme) {
        to_run.push(("alerts.list", json!({})));
    }
    ui.add_space(theme.spacing_lg);
    add_one(ui, theme, state, connected, &mut to_run);
    for (action, inputs) in to_run {
        run_action(state, action, inputs, None);
    }
}

/// One place warnings go to: its switch, a test, and changing or removing it.
fn place(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, ch: &Value, to_run: &mut Vec<(&'static str, Value)>) {
    let i = ch["index"].as_u64().unwrap_or(0) as usize;
    let kind = ch["kind"].as_str().unwrap_or("").to_string();
    let label = ch["label"].as_str().unwrap_or("").trim();
    let name = if label.is_empty() { kind_words(&kind).to_string() } else { humanity_core::i18n::aside(label, kind_words(&kind)) };
    let mut on = ch["enabled"].as_bool().unwrap_or(true);
    let (yes, no) = (t("server_settings.alerts.on"), t("server_settings.alerts.off"));
    if widgets::with_hint(ui, "server_settings.alerts.enabled_hint", |ui| widgets::said_switch(ui, theme, &name, &mut on, yes, no)) {
        to_run.push(("alerts.set_enabled", json!({ "index": i, "enabled": on })));
    }
    let mut address = masked_words(&ch["address"]);
    if kind == "telegram" {
        address = tf("server_settings.alerts.telegram_where", &[("address", &address), ("chat", &masked_words(&ch["chat_id"]))]);
    }
    ui.add(egui::Label::new(RichText::new(address).size(theme.font_size_small).color(theme.text_muted())).wrap());
    ui.add_space(theme.spacing_xs);
    ui.horizontal_wrapped(|ui| {
        if widgets::Button::secondary(t("server_settings.alerts.send_test")).hint("server_settings.alerts.send_test_hint").show(ui, theme) {
            to_run.push(("alerts.test", json!({ "index": i })));
        }
        if widgets::Button::ghost(t("server_settings.alerts.change")).hint("server_settings.alerts.change_hint").show(ui, theme) {
            state.servers.admin_console.alert_edit = Some((i, AlertDraft { kind: kind.clone(), ..Default::default() }));
        }
    });
    let (which, lost) = (format!("alerts.remove:{i}"), tf("server_settings.alerts.remove_sure", &[("name", &name)]));
    let ask = Ask { id: &which, button: t("server_settings.alerts.remove"), hint: "server_settings.alerts.remove_hint", lost: &lost, yes: t("server_settings.alerts.remove_yes") };
    if ask_first::show(ui, theme, &mut state.servers.server_settings_confirm_action, ask) {
        to_run.push(("alerts.remove", json!({ "index": i })));
    }

    // The boxes to change it, under it.
    let Some((_, d)) = state.servers.admin_console.alert_edit.as_mut().filter(|(e, _)| *e == i) else { return };
    let (mut save, mut cancel) = (false, false);
    ui.add_space(theme.spacing_sm);
    let wide = theme.font_size_body * 18.0;
    ui.add(egui::TextEdit::singleline(&mut d.label).desired_width(wide).hint_text(t("server_settings.alerts.new_name"))).hint("server_settings.alerts.new_name_hint");
    widgets::secret_field::SecretField::new("alerts.edit_address", &mut d.address)
        .desired_width(wide)
        .hint_text(t("server_settings.alerts.new_address"))
        .show(ui, theme)
        .hint("server_settings.alerts.new_address_hint");
    if d.kind == "telegram" {
        ui.add(egui::TextEdit::singleline(&mut d.chat_id).desired_width(wide).hint_text(t("server_settings.alerts.new_chat"))).hint("server_settings.alerts.new_chat_hint");
    }
    ui.horizontal_wrapped(|ui| {
        save = widgets::Button::primary(t("common.save")).hint("server_settings.alerts.save_hint").show(ui, theme);
        cancel = widgets::Button::secondary(t("common.cancel")).hint("server_settings.alerts.cancel_edit_hint").show(ui, theme);
    });
    if save {
        to_run.push(("alerts.update", update_inputs(i, d)));
    }
    if cancel {
        state.servers.admin_console.alert_edit = None;
    }
}

/// Another place: what it is, how to get its address, and the boxes.
fn add_one(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, connected: bool, to_run: &mut Vec<(&'static str, Value)>) {
    widgets::subsection_label(ui, theme, t("server_settings.alerts.add_label"));
    let kinds = crate::relay::admin::alerts::KINDS;
    let d = &mut state.servers.admin_console.alert_draft;
    // The kinds are the relay's ids for them (ntfy, discord, webhook, telegram), each shown by kind_words.
    let names: Vec<String> = kinds.iter().map(|k| kind_words(k).to_string()).collect();
    let hints = vec![t("server_settings.alerts.kind_hint"); names.len()];
    let at = kinds.iter().position(|k| *k == d.kind).unwrap_or(0);
    if let Some(i) = ui.horizontal_wrapped(|ui| widgets::cover_tile::choice_pills(ui, theme, &names, at, &hints)).inner {
        d.kind = kinds[i].to_string();
    }
    widgets::body_hint(ui, theme, how_to(&d.kind));
    ui.add_space(theme.spacing_xs);
    let wide = theme.font_size_body * 18.0;
    // The Show / Hide eye beside it (widgets/secret_field.rs, 2026-11-22).
    widgets::secret_field::SecretField::new("alerts.new_address", &mut d.address)
        .desired_width(wide)
        .hint_text(address_hint(&d.kind))
        .show(ui, theme)
        .hint("server_settings.alerts.address_hint");
    if d.kind == "telegram" {
        ui.add(egui::TextEdit::singleline(&mut d.chat_id).desired_width(wide).hint_text(t("server_settings.alerts.chat_number"))).hint("server_settings.alerts.chat_hint");
    }
    ui.add(egui::TextEdit::singleline(&mut d.label).desired_width(wide).hint_text(t("server_settings.alerts.your_name"))).hint("server_settings.alerts.label_hint");
    ui.add_space(theme.spacing_xs);
    let ready = !d.address.trim().is_empty() && (d.kind != "telegram" || !d.chat_id.trim().is_empty());
    if widgets::Button::primary(t("server_settings.alerts.add_channel")).disabled(!ready || !connected).hint("server_settings.alerts.add_channel_hint").show(ui, theme) {
        to_run.push(("alerts.add", add_inputs(d)));
        let kind = d.kind.clone();
        *d = AlertDraft { kind, ..Default::default() };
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
