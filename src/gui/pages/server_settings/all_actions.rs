//! Server Settings > ADMIN > Every admin action, and the admin log (2026-10-22;
//! docs/design/in-app-ops.md, the north star). Drawn entirely from the connected server's own
//! registry (`GET /api/admin/actions`, data/admin/actions.json): every action an admin or
//! moderator can take, grouped, with the role it needs, how dangerous it is and a form for its
//! inputs. An action that runs through the registry runs from here; one that is still a chat
//! command is sent as one; one with a panel of its own says where. Nothing here names an action:
//! a new entry in the server's file appears without a change to this page. The website's admin
//! page draws the same list (web/pages/server-settings-console.js).

use std::collections::HashMap;

use egui::RichText;
use serde_json::{json, Value};

use super::admin_api::{fetch_registry, run_action, server_base, time_ago};
use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::widgets::Hint as _;
use crate::gui::GuiState;
use crate::relay::admin::ActionDef;
use humanity_core::i18n::{t, t_marked, tf};

/// The inputs as typed, turned into what the action takes: numbers as numbers, yes-or-no as true
/// or false, empty boxes left out. The reason, when a number is not one.
pub(crate) fn inputs_from_form(def: &ActionDef, form: &HashMap<String, String>) -> Result<Value, String> {
    let mut out = serde_json::Map::new();
    for i in &def.inputs {
        let text = form.get(&i.name).map(|s| s.trim().to_string()).unwrap_or_default();
        if text.is_empty() {
            if i.kind == "bool" {
                out.insert(i.name.clone(), Value::Bool(false));
            }
            continue;
        }
        let v = match i.kind.as_str() {
            "number" => Value::from(text.parse::<i64>().map_err(|_| tf("server_settings.all_actions.not_a_number", &[("label", &i.label)]))?),
            "bool" => Value::Bool(text == "true"),
            _ => Value::String(text),
        };
        out.insert(i.name.clone(), v);
    }
    Ok(Value::Object(out))
}

/// The role an action needs, in words.
fn role_words(role: &str) -> &'static str {
    match role {
        "owner" => t("server_settings.all_actions.role_owner"),
        "admin" => t("server_settings.all_actions.role_admin"),
        "mod" => t("server_settings.all_actions.role_mod"),
        _ => t("server_settings.all_actions.role_anyone"),
    }
}

pub(crate) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::subsection_label(ui, theme, t("server_settings.all_actions.title"));
    widgets::glossary_words(ui, theme, t_marked("server_settings.all_actions.intro"), theme.font_size_small, theme.text_muted());
    ui.add_space(theme.spacing_xs);

    if server_base(state).is_some() && state.servers.admin_console.registry.is_none() && state.servers.admin_console.registry_status.is_empty() {
        fetch_registry(state);
    }
    if !state.servers.admin_console.registry_status.is_empty() {
        ui.label(RichText::new(&state.servers.admin_console.registry_status).size(theme.font_size_small).color(theme.text_muted()));
    }
    let Some(registry) = state.servers.admin_console.registry.clone() else {
        if widgets::Button::secondary(t("server_settings.all_actions.load_list")).hint("server_settings.all_actions.load_list_hint").show(ui, theme) {
            fetch_registry(state);
        }
        return;
    };

    ui.horizontal(|ui| {
        ui.label(RichText::new(t("server_settings.all_actions.find")).size(theme.font_size_small).color(theme.text_secondary()));
        ui.add(egui::TextEdit::singleline(&mut state.servers.admin_console.filter).desired_width(220.0).hint_text(t("server_settings.all_actions.filter_placeholder")))
            .hint("server_settings.all_actions.filter_hint");
    });
    let filter = state.servers.admin_console.filter.trim().to_lowercase();

    let mut to_run: Option<(String, Value, Option<String>)> = None;
    let mut to_chat: Option<String> = None;
    for cat in &registry.categories {
        let actions: Vec<&ActionDef> = registry
            .actions
            .iter()
            .filter(|a| a.category == cat.id)
            .filter(|a| filter.is_empty() || a.label.to_lowercase().contains(&filter) || a.description.to_lowercase().contains(&filter) || a.id.contains(&filter))
            .collect();
        if actions.is_empty() {
            continue;
        }
        egui::CollapsingHeader::new(RichText::new(humanity_core::i18n::aside(&cat.label, actions.len())).size(theme.font_size_body).color(theme.text_primary()))
            .id_salt(format!("admin_cat_{}", cat.id))
            .default_open(!filter.is_empty())
            .show(ui, |ui| {
                widgets::body_hint(ui, theme, &cat.description);
                for a in actions {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(&a.label).size(theme.font_size_body).color(theme.text_primary()).strong());
                        ui.label(RichText::new(tf("server_settings.all_actions.for_role", &[("role", &role_words(&a.role))])).size(theme.font_size_small).color(theme.text_muted()));
                        let (danger_words, danger_colour) = match a.danger.as_str() {
                            "destructive" => (t("server_settings.all_actions.danger_destructive"), theme.danger()),
                            "caution" => (t("server_settings.all_actions.danger_caution"), theme.warning()),
                            "read" => (t("server_settings.all_actions.danger_read"), theme.text_muted()),
                            _ => ("", theme.text_muted()),
                        };
                        if !danger_words.is_empty() {
                            ui.label(RichText::new(danger_words).size(theme.font_size_small).color(danger_colour));
                        }
                        let open = state.servers.admin_console.open_action.as_deref() == Some(a.id.as_str());
                        let (words, hint) = if open {
                            (t("common.close"), "server_settings.all_actions.close_hint")
                        } else {
                            (t("server_settings.all_actions.open"), "server_settings.all_actions.open_hint")
                        };
                        if widgets::Button::secondary(words).hint(hint).show(ui, theme) {
                            state.servers.admin_console.open_action = if open { None } else { Some(a.id.clone()) };
                            state.servers.admin_console.confirm_typed.clear();
                        }
                    });
                    ui.label(RichText::new(&a.description).size(theme.font_size_small).color(theme.text_secondary()));
                    if state.servers.admin_console.open_action.as_deref() == Some(a.id.as_str()) {
                        draw_form(ui, theme, state, a, &mut to_run, &mut to_chat);
                    }
                    if let Some((ok, words)) = state.servers.admin_console.results.get(&a.id) {
                        ui.label(RichText::new(words).size(theme.font_size_small).color(if *ok { theme.success() } else { theme.danger() }));
                    }
                    ui.add_space(theme.spacing_xs);
                }
            })
            .header_response
            .hint("server_settings.all_actions.category_hint");
    }
    if let Some((action, inputs, confirm)) = to_run {
        run_action(state, &action, inputs, confirm);
    }
    if let Some(text) = to_chat {
        super::send_slash(state, &text);
    }

    ui.add_space(theme.spacing_md);
    draw_log(ui, theme, state);
}

/// One action's form: its inputs, its confirm word when it cannot be undone, and its button.
fn draw_form(
    ui: &mut egui::Ui,
    theme: &Theme,
    state: &mut GuiState,
    a: &ActionDef,
    to_run: &mut Option<(String, Value, Option<String>)>,
    to_chat: &mut Option<String>,
) {
    let form = state.servers.admin_console.forms.entry(a.id.clone()).or_default();
    egui::Grid::new(format!("admin_form_{}", a.id)).num_columns(2).spacing([theme.spacing_md, theme.spacing_xs]).show(ui, |ui| {
        for i in &a.inputs {
            let label = if i.required { i.label.clone() } else { tf("server_settings.all_actions.input_optional", &[("label", &i.label)]) };
            ui.label(RichText::new(label).size(theme.font_size_small).color(theme.text_secondary()));
            let value = form.entry(i.name.clone()).or_default();
            match i.kind.as_str() {
                "bool" => {
                    let mut on = value == "true";
                    if ui.checkbox(&mut on, "").hint("server_settings.all_actions.bool_hint").changed() {
                        *value = on.to_string();
                    }
                }
                "choice" => {
                    egui::ComboBox::from_id_salt(format!("admin_choice_{}_{}", a.id, i.name))
                        .selected_text(if value.is_empty() { t("server_settings.all_actions.choose").to_string() } else { value.clone() })
                        .show_ui(ui, |ui| {
                            for c in &i.choices {
                                ui.selectable_value(value, c.clone(), c).hint("server_settings.all_actions.choice_hint");
                            }
                        })
                        .response
                        .hint("server_settings.all_actions.choice_hint");
                }
                kind => {
                    // The input's own placeholder from the server's list, when it has one.
                    let placeholder = i.hint.as_deref().unwrap_or("");
                    let resp = ui
                        .add(egui::TextEdit::singleline(value).desired_width(260.0).password(kind == "secret").hint_text(placeholder))
                        .hint("server_settings.all_actions.input_hint");
                    if kind == "secret" {
                        // On a phone, a password keyboard with no suggestions and no learning (BUG-461).
                        crate::gui::text_input::mark_private(ui.ctx(), resp.id);
                    }
                }
            }
            ui.end_row();
        }
    });
    let word = a.confirm_word.clone().unwrap_or_default();
    if a.is_destructive() {
        ui.horizontal(|ui| {
            ui.label(RichText::new(tf("server_settings.all_actions.confirm_type", &[("word", &word)])).size(theme.font_size_small).color(theme.danger()));
            ui.add(egui::TextEdit::singleline(&mut state.servers.admin_console.confirm_typed).desired_width(120.0)).hint("server_settings.all_actions.confirm_hint");
        });
    }
    let confirmed = !a.is_destructive() || state.servers.admin_console.confirm_typed.trim() == word;
    let form = state.servers.admin_console.forms.get(&a.id).cloned().unwrap_or_default();
    ui.horizontal(|ui| {
        if a.runs_here() {
            if widgets::Button::primary(t("server_settings.all_actions.run")).disabled(!confirmed).hint("server_settings.all_actions.run_hint").show(ui, theme) {
                match inputs_from_form(a, &form) {
                    Ok(inputs) => *to_run = Some((a.id.clone(), inputs, a.is_destructive().then(|| word.clone()))),
                    Err(why) => {
                        state.servers.admin_console.results.insert(a.id.clone(), (false, why));
                    }
                }
            }
        } else if a.chat.is_some() {
            if widgets::Button::primary(t("server_settings.all_actions.send_chat")).disabled(!confirmed).hint("server_settings.all_actions.send_chat_hint").show(ui, theme) {
                match inputs_from_form(a, &form) {
                    Ok(Value::Object(m)) => {
                        if let Some(text) = a.chat_text(&m) {
                            let sent = tf("server_settings.all_actions.sent_in_chat", &[("text", &text), ("channel", &state.chat.chat_active_channel)]);
                            state.servers.admin_console.results.insert(a.id.clone(), (true, sent));
                            *to_chat = Some(text);
                        }
                    }
                    Ok(_) => {}
                    Err(why) => {
                        state.servers.admin_console.results.insert(a.id.clone(), (false, why));
                    }
                }
            }
        } else if a.runs_on_device() {
            ui.label(RichText::new(humanity_core::i18n::t("orgs.registry_device")).size(theme.font_size_small).color(theme.text_muted()));
        } else if let Some(route) = &a.route {
            ui.label(RichText::new(tf("server_settings.all_actions.runs_at", &[("route", route)])).size(theme.font_size_small).color(theme.text_muted()));
        }
    });
}

/// The admin log: what admins changed here, when, and who.
fn draw_log(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::subsection_label(ui, theme, t("server_settings.all_actions.log_title"));
    widgets::body_hint(ui, theme, t("server_settings.all_actions.log_intro"));
    let (words, hint) = if state.servers.admin_console.log.is_some() {
        (t("common.refresh"), "server_settings.all_actions.log_refresh_hint")
    } else {
        (t("server_settings.all_actions.show_log"), "server_settings.all_actions.show_log_hint")
    };
    if widgets::Button::secondary(words).hint(hint).show(ui, theme) {
        run_action(state, "log.recent", json!({}), None);
    }
    if !state.servers.admin_console.log_status.is_empty() && state.servers.admin_console.log.is_none() {
        ui.label(RichText::new(&state.servers.admin_console.log_status).size(theme.font_size_small).color(theme.text_muted()));
    }
    if let Some(entries) = &state.servers.admin_console.log {
        if entries.is_empty() {
            widgets::body_hint(ui, theme, t("server_settings.all_actions.log_empty"));
        }
        egui::Grid::new("admin_log_grid").num_columns(4).spacing([theme.spacing_md, theme.spacing_xs]).striped(true).show(ui, |ui| {
            for e in entries.iter().take(50) {
                ui.label(RichText::new(time_ago(e["at"].as_i64().unwrap_or(0))).size(theme.font_size_small).color(theme.text_muted()));
                // The entry's fields, each as the server wrote it.
                let field = |name: &str| e[name].as_str().unwrap_or("").to_string();
                let (who, label, summary) = (field("who"), field("label"), field("summary"));
                ui.label(RichText::new(who).size(theme.font_size_small).color(theme.text_secondary()));
                ui.label(RichText::new(label).size(theme.font_size_small).color(theme.text_primary()));
                let ok = e["ok"] != false;
                ui.label(RichText::new(summary).size(theme.font_size_small).color(if ok { theme.text_secondary() } else { theme.danger() }));
                ui.end_row();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A form becomes the inputs the action takes: numbers as numbers, an unticked box as false,
    /// empty boxes left out, and a word in a number box refused before anything is sent. Seen red
    /// 2026-10-22 with every value sent as text: "a number is sent as a number".
    #[test]
    fn a_form_becomes_the_inputs_the_action_takes() {
        let reorder = crate::relay::admin::find("channels.reorder").unwrap();
        let mut f = HashMap::new();
        f.insert("name".to_string(), " global ".to_string());
        f.insert("position".to_string(), "3".to_string());
        assert_eq!(inputs_from_form(reorder, &f).unwrap(), json!({ "name": "global", "position": 3 }), "a number is sent as a number");
        f.insert("position".to_string(), "three".to_string());
        assert!(inputs_from_form(reorder, &f).is_err());
        let chan = crate::relay::admin::find("federation.channel").unwrap();
        let mut g = HashMap::new();
        g.insert("channel".to_string(), "global".to_string());
        assert_eq!(inputs_from_form(chan, &g).unwrap(), json!({ "channel": "global", "federated": false }), "an unticked box is false");
        let checked = crate::relay::admin::check_inputs(chan, &inputs_from_form(chan, &g).unwrap());
        assert!(checked.is_ok(), "and the relay takes what the form makes: {:?}", checked.err());
    }
}
