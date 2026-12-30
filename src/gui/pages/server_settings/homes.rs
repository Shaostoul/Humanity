//! Server Settings > ADMIN > Homes on the ship (2026-12-24, questions 19 and 20 of docs/design/ship-homes-and-logistics.md):
//! whether people may have a home yet, whether the map of homes is shown, how many days a home is kept for somebody who does not
//! sign in once the ship is full, the homes held for somebody, and the home numbers kept aside as gifts and prizes. Runs the
//! registry's `homes.*` actions (src/relay/admin/homes.rs); the website's Server settings page
//! has the same panel (web/pages/server-settings-console.js). A box left empty keeps the server's number.

use egui::RichText;
use humanity_core::i18n::{t, tf};
use serde_json::{json, Value};

use super::admin_api::{run_action, server_base};
use super::flood::{number_box, typed_numbers};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Button, Hint};
use crate::gui::GuiState;

/// The numbers, as (the rule's name in data/server/homes.ron, label key, hint key).
pub(crate) const NUMBERS: [(&str, &str, &str); 1] = [("away_days", "homes_admin.away_days", "homes_admin.away_days_hint")];

/// The switches, as (the rule's name, label key, hint key). Each is saved as it is turned.
pub(crate) const SWITCHES: [(&str, &str, &str); 3] = [("open", "homes_admin.open", "homes_admin.open_hint"), ("may_reset", "homes_admin.may_reset", "homes_admin.may_reset_hint"), ("map", "homes_admin.map", "homes_admin.map_hint")];

/// The two boxes that hold a home for somebody, the same way (`homes.hold`).
pub(crate) const HOLD: [(&str, &str, &str); 2] =
    [("home", "homes_admin.home", "homes_admin.home_hint"), ("person", "homes_admin.person", "homes_admin.person_hint")];

/// The input of `homes.aside`, and its draft: the server's list until something is typed.
pub(crate) const ASIDE: &str = "numbers";

/// A held home as a person reads it: "2 Street 18, home 1"; what was typed for one this ship does not have.
fn held_home(row: &Value) -> String {
    let word = |name: &str| row[name].as_str().unwrap_or_default();
    match (row["number"].as_u64(), row["ring"].as_u64().unwrap_or(1)) {
        (None, _) => tf("homes_admin.no_such_home", &[("home", &word("home"))]),
        (Some(n), 1) => tf("home_map.address_home", &[("address", &word("address")), ("n", &n)]),
        (Some(n), ring) => tf("home_map.address_ring_home", &[("address", &word("address")), ("ring", &ring), ("n", &n)]),
    }
}

pub(crate) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::subsection_label(ui, theme, t("homes_admin.title"));
    widgets::body_hint(ui, theme, t("homes_admin.intro"));
    ui.add_space(theme.spacing_xs);
    if server_base(state).is_none() {
        widgets::body_hint(ui, theme, t("flood.connect_first"));
        return;
    }
    if state.servers.admin_console.homes.is_none() && state.servers.admin_console.homes_status.1.is_empty() {
        state.servers.admin_console.homes_status = (true, t("homes_admin.loading").to_string());
        run_action(state, "homes.status", json!({}), None);
    }
    let mut to_run: Option<(&'static str, Value)> = None;
    if let Some(view) = state.servers.admin_console.homes.clone() {
        for (name, label, hint) in SWITCHES {
            let was = view["rules"][name] == true;
            let mut on = was;
            widgets::with_hint(ui, hint, |ui| widgets::toggle(ui, theme, t(label), &mut on));
            if on != was {
                to_run = Some(("homes.set", json!({ name: on })));
            }
        }
        ui.add_space(theme.spacing_xs);
        let numbers = if view["fixed"] == true { "homes_admin.numbers_stay" } else { "homes_admin.numbers_may_change" };
        widgets::body_hint(ui, theme, t(numbers));
        widgets::body_hint(ui, theme, t("homes_admin.away_rule"));
        let drafts = &mut state.servers.admin_console.homes_drafts;
        egui::Grid::new("homes_numbers").num_columns(2).spacing([theme.spacing_sm, theme.spacing_xs]).show(ui, |ui| {
            for (name, label, hint) in NUMBERS {
                ui.label(RichText::new(t(label)).size(theme.font_size_small).color(theme.text_secondary())).hint(hint);
                number_box(ui, drafts, name, &view["rules"][name], hint);
                ui.end_row();
            }
        });
        if Button::primary(t("line_admin.save")).hint("line_admin.save_hint").show(ui, theme) {
            to_run = Some(("homes.set", typed_numbers(drafts, NUMBERS.iter().map(|(f, _, _)| (*f, *f)))));
            NUMBERS.iter().for_each(|(name, _, _)| _ = drafts.remove(*name));
        }
        ui.add_space(theme.spacing_sm);
        ui.label(RichText::new(t("homes_admin.held_title")).strong().color(theme.text_primary()));
        widgets::body_hint(ui, theme, t("homes_admin.held_intro"));
        for row in view["held"].as_array().into_iter().flatten() {
            let word = |name: &str| row[name].as_str().unwrap_or_default();
            ui.horizontal_wrapped(|ui| {
                ui.label(tf("homes_admin.held_row", &[("home", &held_home(row)), ("person", &word("person"))]));
                if Button::secondary(t("homes_admin.let_go")).hint("homes_admin.let_go_hint").show(ui, theme) {
                    to_run = Some(("homes.hold", json!({ "home": word("home") })));
                }
            });
        }
        egui::Grid::new("homes_held").num_columns(2).spacing([theme.spacing_sm, theme.spacing_xs]).show(ui, |ui| {
            for (name, label, hint) in HOLD {
                ui.label(RichText::new(t(label)).size(theme.font_size_small).color(theme.text_secondary())).hint(hint);
                ui.add(egui::TextEdit::singleline(drafts.entry(name.to_string()).or_default()).desired_width(220.0)).hint(hint);
                ui.end_row();
            }
        });
        let ready = HOLD.iter().all(|(name, _, _)| drafts.get(*name).is_some_and(|text| !text.trim().is_empty()));
        ui.add_enabled_ui(ready, |ui| {
            if Button::secondary(t("homes_admin.hold")).hint("homes_admin.hold_hint").show(ui, theme) {
                to_run = Some(("homes.hold", HOLD.iter().map(|(name, _, _)| (name.to_string(), json!(drafts.remove(*name).unwrap_or_default().trim()))).collect()));
            }
        });
        ui.add_space(theme.spacing_sm);
        ui.label(RichText::new(t("homes_admin.aside_title")).strong().color(theme.text_primary()));
        widgets::body_hint(ui, theme, t("homes_admin.aside_intro"));
        let mut typed = drafts.get(ASIDE).cloned().unwrap_or_else(|| view["aside"].as_str().unwrap_or_default().to_string());
        if ui.add(egui::TextEdit::multiline(&mut typed).desired_rows(3).desired_width(f32::INFINITY)).hint("homes_admin.aside_hint").changed() {
            drafts.insert(ASIDE.to_string(), typed.clone());
        }
        if Button::secondary(t("homes_admin.aside_keep")).hint("homes_admin.aside_keep_hint").show(ui, theme) {
            to_run = Some(("homes.aside", json!({ ASIDE: typed.trim() })));
        }
    }
    if let Some((action, inputs)) = to_run {
        run_action(state, action, inputs, None);
    }
    let (ok, words) = &state.servers.admin_console.homes_status;
    if !words.is_empty() {
        ui.label(RichText::new(words).size(theme.font_size_small).color(if *ok { theme.text_muted() } else { theme.danger() }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every number the panel sends is one the registry's entry takes and one the server's rules hold, so no save is
    /// refused and no box does nothing.
    #[test]
    fn the_panel_sends_what_the_registry_takes() {
        let reg: crate::relay::admin::Registry = serde_json::from_str(crate::relay::admin::REGISTRY_JSON).unwrap();
        let takes = |id: &str| -> Vec<String> { reg.actions.iter().find(|a| a.id == id).unwrap().inputs.iter().map(|i| i.name.clone()).collect() };
        let sends: Vec<&str> = SWITCHES.iter().chain(&NUMBERS).map(|(f, _, _)| *f).collect();
        assert_eq!(takes("homes.set"), sends);
        assert_eq!(SWITCHES.map(|(f, _, _)| f), crate::relay::admin::homes::SWITCHES);
        assert_eq!(takes("homes.hold"), HOLD.map(|(f, _, _)| f));
        assert_eq!(takes("homes.aside"), [ASIDE]);
        // Everything the server keeps is on the panel, but the hens' number, which is one line of the file.
        let rules = json!(crate::relay::handlers::homes_away::Rules { open: false, may_reset: true, map: false, away_days: 30, held: Vec::new(), aside: Vec::new(), never: Vec::new() });
        assert_eq!(rules.as_object().unwrap().keys().collect::<Vec<_>>(), ["aside", "away_days", "held", "map", "may_reset", "never", "open"]);
    }
}
