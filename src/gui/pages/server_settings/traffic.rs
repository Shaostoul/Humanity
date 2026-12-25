//! Server Settings > ADMIN > Traffic this month (2026-12-23, docs/design/flood-defense.md section 17): what the host
//! allows, what is used and how long it lasts at this rate, and what the server does about it. Runs the registry's
//! `traffic.*` actions (src/relay/admin/traffic.rs); the website's Server settings page has the same panel
//! (web/pages/server-settings-console.js). A box left empty keeps the server's number.

use egui::RichText;
use humanity_core::i18n::{t, tf};
use serde_json::{json, Value};

use super::admin_api::{run_action, server_base};
use super::flood::{number_box, typed_numbers};
use crate::gui::pages::money::day_words;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Button, Hint};
use crate::gui::GuiState;

/// The numbers, as (the action's input, label key, hint key).
pub(crate) const NUMBERS: [(&str, &str, &str); 3] = [
    ("allowance_gb", "traffic_admin.allowance_gb", "traffic_admin.allowance_gb_hint"),
    ("begins_on", "traffic_admin.begins_on", "traffic_admin.begins_on_hint"),
    ("used_gb", "traffic_admin.used_gb", "traffic_admin.used_gb_hint"),
];

/// What the server says of its month, in sentences: how much is used, how long it lasts, and what it does about it.
fn sentences(view: &Value) -> Vec<String> {
    let date = |v: &Value| day_words(v.as_str().unwrap_or(""));
    let ends = date(&view["ends"]);
    let used = &view["used_gb"];
    let mut says = Vec::new();
    if view["percent"].is_number() {
        says.push(tf("traffic_admin.used_of", &[("used", used), ("allowed", &view["rules"]["allowance_gb"]), ("percent", &view["percent"]), ("date", &ends)]));
        says.push(match view["lasts"].as_str() {
            Some("until") => tf("traffic_admin.lasts_until", &[("date", &date(&view["until"]))]),
            Some(_) => t("traffic_admin.lasts_month").to_string(),
            None => t("traffic_admin.lasts_unknown").to_string(),
        });
    } else {
        says.push(tf("traffic_admin.used", &[("used", used), ("date", &ends)]));
    }
    match view["people"].as_u64() {
        Some(0) => says.push(tf("traffic_admin.closed", &[("date", &ends)])),
        Some(people) => says.push(tf("traffic_admin.fewer", &[("people", &people)])),
        None => {}
    }
    if view["person_kb_s"].is_number() {
        says.push(tf("traffic_admin.person", &[("kb", &view["person_kb_s"])]));
    }
    says.push(t(if view["counts"] == "machine" { "traffic_admin.counts_machine" } else { "traffic_admin.counts_server" }).to_string());
    says
}

pub(crate) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::subsection_label(ui, theme, t("traffic_admin.title"));
    widgets::body_hint(ui, theme, t("traffic_admin.intro"));
    ui.add_space(theme.spacing_xs);
    if server_base(state).is_none() {
        widgets::body_hint(ui, theme, t("flood.connect_first"));
        return;
    }
    if state.servers.admin_console.traffic.is_none() && state.servers.admin_console.traffic_status.1.is_empty() {
        state.servers.admin_console.traffic_status = (true, t("traffic_admin.loading").to_string());
        run_action(state, "traffic.status", json!({}), None);
    }
    let mut to_run: Option<(&'static str, Value)> = None;
    if let Some(view) = state.servers.admin_console.traffic.clone() {
        for (n, words) in sentences(&view).into_iter().enumerate() {
            if n == 0 {
                ui.label(RichText::new(words).size(theme.font_size_body).color(theme.text_primary()));
            } else {
                widgets::body_hint(ui, theme, &words);
            }
        }
        ui.add_space(theme.spacing_xs);
        let drafts = &mut state.servers.admin_console.traffic_drafts;
        egui::Grid::new("traffic_numbers").num_columns(2).spacing([theme.spacing_sm, theme.spacing_xs]).show(ui, |ui| {
            for (name, label, hint) in NUMBERS {
                ui.label(RichText::new(t(label)).size(theme.font_size_small).color(theme.text_secondary())).hint(hint);
                let now = if name == "used_gb" { json!(view[name].as_f64().map(|n| n.round() as u64)) } else { view["rules"][name].clone() };
                number_box(ui, drafts, name, &now, hint);
                ui.end_row();
            }
        });
        let was = view["rules"]["count_incoming"] == true;
        let mut on = was;
        widgets::with_hint(ui, "traffic_admin.count_incoming_hint", |ui| widgets::toggle(ui, theme, t("traffic_admin.count_incoming"), &mut on));
        if on != was {
            to_run = Some(("traffic.set", json!({ "count_incoming": on })));
        }
        widgets::body_hint(ui, theme, t("line_admin.empty_keeps"));
        ui.horizontal_wrapped(|ui| {
            if Button::primary(t("line_admin.save")).hint("line_admin.save_hint").show(ui, theme) {
                to_run = Some(("traffic.set", typed_numbers(drafts, NUMBERS.iter().map(|(f, _, _)| (*f, *f)))));
                drafts.clear();
            }
            if Button::secondary(t("line_admin.refresh")).hint("traffic_admin.refresh_hint").show(ui, theme) {
                to_run = Some(("traffic.status", json!({})));
            }
        });
    }
    if let Some((action, inputs)) = to_run {
        run_action(state, action, inputs, None);
    }
    let (ok, words) = &state.servers.admin_console.traffic_status;
    if !words.is_empty() {
        ui.label(RichText::new(words).size(theme.font_size_small).color(if *ok { theme.text_muted() } else { theme.danger() }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every input the panel sends is one the registry's entry takes and one the relay reads, so no save is refused
    /// and no box does nothing.
    #[test]
    fn the_panel_sends_what_the_registry_takes() {
        let reg: crate::relay::admin::Registry = serde_json::from_str(crate::relay::admin::REGISTRY_JSON).unwrap();
        let takes: Vec<String> = reg.actions.iter().find(|a| a.id == "traffic.set").unwrap().inputs.iter().map(|i| i.name.clone()).collect();
        let sends: Vec<&str> = NUMBERS.iter().map(|(f, _, _)| *f).chain(["count_incoming"]).collect();
        assert_eq!(takes, sends);
        let reads: Vec<&str> = crate::relay::admin::traffic::NUMBERS.into_iter().chain(crate::relay::admin::traffic::SWITCHES).collect();
        assert_eq!(reads, sends);
    }

    /// WHAT THE SERVER SAYS IS SAID AS IT IS: how long it lasts only when the server can tell, and the shared world's
    /// smaller number or its closed door in words. The view is what src/relay/traffic.rs `status` sends.
    #[test]
    fn the_month_is_said_as_the_server_says_it() {
        let view = |lasts: Value, until: Value, people: Value| {
            json!({ "rules": { "allowance_gb": 3000 }, "used_gb": 1512.3, "percent": 50.4, "ends": "2027-01-01", "lasts": lasts, "until": until, "person_kb_s": 7.9, "counts": "machine", "people": people })
        };
        let says = |v: &Value| sentences(v).join(" ");
        let now = says(&view(json!("until"), json!("2026-12-28"), json!(104)));
        assert!(now.starts_with("1512.3 of 3000 GB used (50.4%). The count begins again on 1 January 2027. At this rate it lasts until 28 December 2026. The shared world takes 104 people"), "{now}");
        assert!(says(&view(json!("month"), Value::Null, Value::Null)).contains("it lasts the month. One person in the shared world costs 7.9 KB"));
        assert!(says(&view(Value::Null, Value::Null, json!(0))).contains("We can't tell yet how long it lasts: the server has counted for less than an hour. The shared world takes nobody new until 1 January 2027."));
        let mut open = view(Value::Null, Value::Null, Value::Null);
        open["percent"] = Value::Null;
        assert!(says(&open).starts_with("1512.3 GB used, with no limit set."), "{}", says(&open));
    }
}
