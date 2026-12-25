//! Server Settings > ADMIN > Homes: open or not, and how long one is kept (2026-12-24, questions 19 and 20 of
//! docs/design/ship-homes-and-logistics.md): whether people may have a home yet, whether the map of homes is shown, and
//! how many days a home is kept for somebody who does not sign in, once the ship is full. Runs the registry's `homes.*` actions (src/relay/admin/homes.rs); the website's Server settings page
//! has the same panel (web/pages/server-settings-console.js). A box left empty keeps the server's number.

use egui::RichText;
use humanity_core::i18n::t;
use serde_json::{json, Value};

use super::admin_api::{run_action, server_base};
use super::flood::{number_box, typed_numbers};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Button, Hint};
use crate::gui::GuiState;

/// The numbers, as (the rule's name in data/server/homes.ron, label key, hint key).
pub(crate) const NUMBERS: [(&str, &str, &str); 1] = [("away_days", "homes_admin.away_days", "homes_admin.away_days_hint")];

/// The switches, as (the rule's name, label key, hint key). Each is saved as it is turned.
pub(crate) const SWITCHES: [(&str, &str, &str); 2] = [("open", "homes_admin.open", "homes_admin.open_hint"), ("map", "homes_admin.map", "homes_admin.map_hint")];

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
            drafts.clear();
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
        let takes: Vec<String> = reg.actions.iter().find(|a| a.id == "homes.set").unwrap().inputs.iter().map(|i| i.name.clone()).collect();
        let mut sends: Vec<&str> = SWITCHES.iter().chain(&NUMBERS).map(|(f, _, _)| *f).collect();
        assert_eq!(takes, sends);
        assert_eq!(SWITCHES.map(|(f, _, _)| f), crate::relay::admin::homes::SWITCHES);
        let rules = json!(crate::relay::handlers::homes_away::Rules { open: false, map: false, away_days: 30 });
        let mut holds: Vec<&str> = rules.as_object().unwrap().keys().map(String::as_str).collect();
        sends.sort_unstable();
        holds.sort_unstable();
        assert_eq!(holds, sends);
    }
}
