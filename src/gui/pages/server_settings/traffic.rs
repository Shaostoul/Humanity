//! Server Settings > Traffic (2026-12-23, docs/design/flood-defense.md section 17): what the host
//! allows, what is used and how long it lasts at this rate, and what the server does about it. Runs the registry's
//! `traffic.*` actions (src/relay/admin/traffic.rs); the website's Server settings page has the same panel
//! (web/pages/server-settings-console.js).

use egui::RichText;
use humanity_core::i18n::{t, tf};
use serde_json::{json, Value};

use super::admin_api::{run_action, server_base};
use super::numbers::{self, Number};
use crate::gui::pages::money::day_words;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Button};
use crate::gui::GuiState;

pub(crate) const NUMBERS: [Number; 3] = [
    Number { field: "allowance_gb", label: "traffic_admin.allowance_gb", hint: "traffic_admin.allowance_gb_hint", unit: "numbers.gb_month", zero: "numbers.no_limit" },
    Number { field: "begins_on", label: "traffic_admin.begins_on", hint: "traffic_admin.begins_on_hint", unit: "numbers.day_of_month", zero: "" },
    Number { field: "used_gb", label: "traffic_admin.used_gb", hint: "traffic_admin.used_gb_hint", unit: "numbers.gb", zero: "" },
];

/// What the server says of its month, in sentences: how much is used, how long it lasts, and what it does about it.
fn sentences(view: &Value) -> Vec<String> {
    let date = |v: &Value| day_words(v.as_str().unwrap_or(""));
    let ends = date(&view["ends"]);
    // Under ten, a tenth more or less says something; over it nobody needs it.
    let used = view["used_gb"].as_f64().map_or_else(String::new, |n| if n < 10.0 { format!("{n:.1}") } else { format!("{n:.0}") });
    let mut says = Vec::new();
    if let Some(percent) = view["percent"].as_f64() {
        says.push(tf("traffic_admin.used_of", &[("used", &used), ("allowed", &view["rules"]["allowance_gb"]), ("percent", &format!("{percent:.0}")), ("date", &ends)]));
        says.push(match view["lasts"].as_str() {
            Some("until") => tf("traffic_admin.lasts_until", &[("date", &date(&view["until"]))]),
            Some(_) => t("traffic_admin.lasts_month").to_string(),
            None => t("traffic_admin.lasts_unknown").to_string(),
        });
    } else {
        says.push(tf("traffic_admin.used", &[("used", &used), ("date", &ends)]));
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
    widgets::body_hint(ui, theme, t("traffic_admin.intro"));
    ui.add_space(theme.spacing_sm);
    if server_base(state).is_none() {
        widgets::body_hint(ui, theme, t("flood.connect_first"));
        return;
    }
    if state.servers.admin_console.traffic.is_none() && state.servers.admin_console.traffic_status.1.is_empty() {
        state.servers.admin_console.traffic_status = (true, t("traffic_admin.loading").to_string());
        run_action(state, "traffic.status", json!({}), None);
    }
    if let Some(view) = state.servers.admin_console.traffic.clone() {
        for (n, words) in sentences(&view).into_iter().enumerate() {
            let (size, ink) = if n == 0 { (theme.font_size_body, theme.text_primary()) } else { (theme.font_size_small, theme.text_secondary()) };
            ui.add(egui::Label::new(RichText::new(words).size(size).color(ink)).wrap());
        }
        ui.add_space(theme.spacing_md);
        let mut now = view["rules"].clone();
        now["used_gb"] = json!(view["used_gb"].as_f64().map_or(0, |n| n.round() as i64));
        numbers::form(ui, theme, state, "traffic.set", json!({}), &now, &NUMBERS);
        ui.add_space(theme.spacing_md);
        let on = view["rules"]["count_incoming"] == true;
        let words = ["traffic_admin.count_incoming", "traffic_admin.count_incoming_hint", "traffic_admin.count_incoming_on", "traffic_admin.count_incoming_off"];
        if numbers::switch(ui, theme, words, on) {
            run_action(state, "traffic.set", json!({ "count_incoming": !on }), None);
        }
    }
    let (ok, words) = &state.servers.admin_console.traffic_status;
    if !words.is_empty() {
        ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_small).color(if *ok { theme.text_muted() } else { theme.danger() })).wrap());
    }
    if Button::ghost(t("line_admin.refresh")).hint("traffic_admin.refresh_hint").show(ui, theme) {
        run_action(state, "traffic.status", json!({}), None);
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
        let sends: Vec<&str> = NUMBERS.iter().map(|n| n.field).chain(["count_incoming"]).collect();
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
        assert!(now.starts_with("1512 of 3000 GB used (50%). The count begins again on 1 January 2027. At this rate it lasts until 28 December 2026. The shared world takes 104 people"), "{now}");
        assert!(says(&view(json!("month"), Value::Null, Value::Null)).contains("it lasts the month. One person in the shared world costs 7.9 KB"));
        assert!(says(&view(Value::Null, Value::Null, json!(0))).contains("We can't tell yet how long it lasts: the server has counted for less than an hour. The shared world takes nobody new until 1 January 2027."));
        let mut open = view(Value::Null, Value::Null, Value::Null);
        open["percent"] = Value::Null;
        open["used_gb"] = json!(1.26);
        assert!(says(&open).starts_with("1.3 GB used"), "a tenth counts while it is little: {}", says(&open));
        open["used_gb"] = json!(1512.3);
        assert!(says(&open).starts_with("1512 GB used, with no limit set."), "{}", says(&open));
    }
}
