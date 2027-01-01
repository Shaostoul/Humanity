//! Server Settings > Waiting line (2026-12-23, docs/design/flood-defense.md section 15): how many people may be
//! in the shared world at once and what that costs, and who goes first; under "For experts", how long a turn, a
//! place and quiet last. Runs the registry's `line.*` actions (src/relay/admin/world_line.rs); the website's Server
//! settings page has the same panel (web/pages/server-settings-console.js).

use egui::RichText;
use humanity_core::i18n::{t, tf};
use serde_json::{json, Value};

use super::admin_api::{run_action, server_base};
use super::numbers::{self, Number};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Button};
use crate::gui::GuiState;

/// How many people at once.
pub(crate) const PEOPLE: [Number; 1] = [Number { field: "people", label: "line_admin.people", hint: "line_admin.people_hint", unit: "numbers.people", zero: "numbers.no_limit" }];

/// What only an expert touches.
pub(crate) const MORE: [Number; 6] = [
    Number { field: "address_share_percent", label: "line_admin.address_share_percent", hint: "line_admin.address_share_percent_hint", unit: "numbers.percent_places", zero: "" },
    Number { field: "friends_share_percent", label: "line_admin.friends_share_percent", hint: "line_admin.friends_share_percent_hint", unit: "numbers.percent_places", zero: "numbers.none" },
    Number { field: "turn_seconds", label: "line_admin.turn_seconds", hint: "line_admin.turn_seconds_hint", unit: "numbers.seconds", zero: "" },
    Number { field: "kept_minutes", label: "line_admin.kept_minutes", hint: "line_admin.kept_minutes_hint", unit: "numbers.minutes", zero: "" },
    Number { field: "idle_minutes_in_line", label: "line_admin.idle_minutes_in_line", hint: "line_admin.idle_minutes_in_line_hint", unit: "numbers.minutes", zero: "numbers.never" },
    Number { field: "idle_minutes_always", label: "line_admin.idle_minutes_always", hint: "line_admin.idle_minutes_always_hint", unit: "numbers.minutes", zero: "numbers.never" },
];

/// The switches: the rule's name, then the keys of its name, its hint, and what it means on and off.
pub(crate) const SWITCHES: [(&str, [&str; 4]); 3] = [
    ("verified_only", ["line_admin.verified_only", "line_admin.verified_only_hint", "line_admin.verified_only_on", "line_admin.verified_only_off"]),
    ("staff_go_ahead", ["line_admin.staff_go_ahead", "line_admin.staff_go_ahead_hint", "line_admin.staff_go_ahead_on", "line_admin.staff_go_ahead_off"]),
    ("members_go_ahead", ["line_admin.members_go_ahead", "line_admin.members_go_ahead_hint", "line_admin.members_go_ahead_on", "line_admin.members_go_ahead_off"]),
];

/// What the server says of its line, asked for when nobody has; None, and why, until it is here.
fn view(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) -> Option<Value> {
    if server_base(state).is_none() {
        widgets::body_hint(ui, theme, t("flood.connect_first"));
        return None;
    }
    if state.servers.admin_console.line.is_none() && state.servers.admin_console.line_status.1.is_empty() {
        state.servers.admin_console.line_status = (true, t("line_admin.loading").to_string());
        run_action(state, "line.status", json!({}), None);
    }
    state.servers.admin_console.line.clone()
}

pub(crate) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    if let Some(view) = view(ui, theme, state) {
        let n = |name: &str| view[name].as_u64().unwrap_or(0);
        ui.add(egui::Label::new(RichText::new(tf("line_admin.now", &[("inside", &n("in_world")), ("waiting", &n("waiting"))])).size(theme.font_size_body).color(theme.text_primary())).wrap());
        if view["full"] == true {
            widgets::body_hint(ui, theme, t("line_admin.room_full"));
        } else if let Some(people) = view["room_now"].as_u64() {
            widgets::body_hint(ui, theme, &tf("line_admin.room", &[("people", &people)]));
        }
        if let Some(people) = view["people_now"].as_u64() {
            widgets::body_hint(ui, theme, &tf("line_admin.traffic_fewer", &[("people", &people)]));
        }
        ui.add_space(theme.spacing_md);
        numbers::form(ui, theme, state, "line.set", json!({}), &view["rules"], &PEOPLE);
        widgets::body_hint(ui, theme, t("line_admin.cost"));
        ui.add_space(theme.spacing_md);
        for (name, words) in SWITCHES {
            if numbers::switch(ui, theme, words, view["rules"][name] == true) {
                run_action(state, "line.set", json!({ name: view["rules"][name] != true }), None);
            }
        }
    }
    answered(ui, theme, state);
    if Button::ghost(t("line_admin.refresh")).hint("line_admin.refresh_hint").show(ui, theme) {
        run_action(state, "line.status", json!({}), None);
    }
}

/// The numbers for experts.
pub(crate) fn draw_more(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    if let Some(view) = view(ui, theme, state) {
        numbers::form(ui, theme, state, "line.set", json!({}), &view["rules"], &MORE);
    }
}

fn answered(ui: &mut egui::Ui, theme: &Theme, state: &GuiState) {
    let (ok, words) = &state.servers.admin_console.line_status;
    if !words.is_empty() {
        ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_small).color(if *ok { theme.text_muted() } else { theme.danger() })).wrap());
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
        let takes: Vec<String> = reg.actions.iter().find(|a| a.id == "line.set").unwrap().inputs.iter().map(|i| i.name.clone()).collect();
        let sends: Vec<&str> = PEOPLE.iter().chain(&MORE).map(|n| n.field).chain(SWITCHES.map(|(f, _)| f)).collect();
        assert_eq!(takes, sends);
        let reads: Vec<&str> = crate::relay::admin::world_line::NUMBERS.into_iter().chain(crate::relay::admin::world_line::SWITCHES).collect();
        assert_eq!(reads, sends);
    }
}
