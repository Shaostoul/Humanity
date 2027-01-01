//! Server Settings > ADMIN > The line for the shared world (2026-12-23, docs/design/flood-defense.md section 15): how
//! many people may be in the shared world at once and what that costs, how the rest wait, and how many are in and in
//! line now. Runs the registry's `line.*` actions (src/relay/admin/world_line.rs); the website's Server settings page
//! has the same panel (web/pages/server-settings-console.js). A box left empty keeps the server's number.

use egui::RichText;
use humanity_core::i18n::{t, tf};
use serde_json::{json, Value};

use super::admin_api::{run_action, server_base, time_ago};
use super::flood::{number_box, typed_numbers};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Button, Hint};
use crate::gui::GuiState;

/// The numbers, as (the rule's name in data/server/world_line.ron, label key, hint key).
pub(crate) const NUMBERS: [(&str, &str, &str); 7] = [
    ("people", "line_admin.people", "line_admin.people_hint"),
    ("address_share_percent", "line_admin.address_share_percent", "line_admin.address_share_percent_hint"),
    ("friends_share_percent", "line_admin.friends_share_percent", "line_admin.friends_share_percent_hint"),
    ("turn_seconds", "line_admin.turn_seconds", "line_admin.turn_seconds_hint"),
    ("kept_minutes", "line_admin.kept_minutes", "line_admin.kept_minutes_hint"),
    ("idle_minutes_in_line", "line_admin.idle_minutes_in_line", "line_admin.idle_minutes_in_line_hint"),
    ("idle_minutes_always", "line_admin.idle_minutes_always", "line_admin.idle_minutes_always_hint"),
];

/// The switches, the same way.
pub(crate) const SWITCHES: [(&str, &str, &str); 3] = [
    ("verified_only", "line_admin.verified_only", "line_admin.verified_only_hint"),
    ("staff_go_ahead", "line_admin.staff_go_ahead", "line_admin.staff_go_ahead_hint"),
    ("members_go_ahead", "line_admin.members_go_ahead", "line_admin.members_go_ahead_hint"),
];

pub(crate) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::subsection_label(ui, theme, t("line_admin.title"));
    widgets::body_hint(ui, theme, t("line_admin.intro"));
    ui.add_space(theme.spacing_xs);
    if server_base(state).is_none() {
        widgets::body_hint(ui, theme, t("flood.connect_first"));
        return;
    }
    if state.servers.admin_console.line.is_none() && state.servers.admin_console.line_status.1.is_empty() {
        state.servers.admin_console.line_status = (true, t("line_admin.loading").to_string());
        run_action(state, "line.status", json!({}), None);
    }
    let mut to_run: Option<(&'static str, Value)> = None;
    if let Some(view) = state.servers.admin_console.line.clone() {
        let small = |words: String| RichText::new(words).size(theme.font_size_small).color(theme.text_secondary());
        let n = |name: &str| view[name].as_u64().unwrap_or(0);
        ui.label(RichText::new(tf("line_admin.now", &[("inside", &n("in_world")), ("waiting", &n("waiting"))])).size(theme.font_size_body).color(theme.text_primary()));
        if view["full"] == true {
            widgets::body_hint(ui, theme, t("line_admin.room_full"));
        } else if let Some(people) = view["room_now"].as_u64() {
            widgets::body_hint(ui, theme, &tf("line_admin.room", &[("people", &people)]));
        }
        if let Some(people) = view["people_now"].as_u64() {
            widgets::body_hint(ui, theme, &tf("line_admin.traffic_fewer", &[("people", &people)]));
        }
        ui.add_space(theme.spacing_xs);
        if view["rules"]["verified_only"] == true {
            to_run = draw_asks(ui, theme, &view["asks"]);
        }
        widgets::body_hint(ui, theme, t("line_admin.cost"));
        let rules = &view["rules"];
        let drafts = &mut state.servers.admin_console.line_drafts;
        egui::Grid::new("world_line_numbers").num_columns(2).spacing([theme.spacing_sm, theme.spacing_xs]).show(ui, |ui| {
            for (name, label, hint) in NUMBERS {
                ui.label(small(t(label).to_string())).hint(hint);
                number_box(ui, drafts, name, &rules[name], hint);
                ui.end_row();
            }
        });
        for (name, label, hint) in SWITCHES {
            let was = rules[name] == true;
            let mut on = was;
            widgets::with_hint(ui, hint, |ui| widgets::toggle(ui, theme, t(label), &mut on));
            if on != was {
                to_run = Some(("line.set", json!({ name: on })));
            }
        }
        widgets::body_hint(ui, theme, t("line_admin.empty_keeps"));
        ui.horizontal_wrapped(|ui| {
            if Button::primary(t("line_admin.save")).hint("line_admin.save_hint").show(ui, theme) {
                to_run = Some(("line.set", typed_numbers(drafts, NUMBERS.iter().map(|(f, _, _)| (*f, *f)))));
                drafts.clear();
            }
            if Button::secondary(t("line_admin.refresh")).hint("line_admin.refresh_hint").show(ui, theme) {
                to_run = Some(("line.status", json!({})));
            }
        });
    }
    if let Some((action, inputs)) = to_run {
        run_action(state, action, inputs, None);
    }
    let (ok, words) = &state.servers.admin_console.line_status;
    if !words.is_empty() {
        ui.label(RichText::new(words).size(theme.font_size_small).color(if *ok { theme.text_muted() } else { theme.danger() }));
    }
}

/// Who asks to be let in (relay/world_asks.rs `list`): name, when and what they wrote, with what an admin can do about each.
fn draw_asks(ui: &mut egui::Ui, theme: &Theme, asks: &Value) -> Option<(&'static str, Value)> {
    let first = asks["first"].as_array().map(Vec::as_slice).unwrap_or_default();
    let of = asks["of"].as_u64().unwrap_or(0);
    if first.is_empty() {
        widgets::body_hint(ui, theme, t("line_admin.asks_none"));
        return None;
    }
    let mut pressed = None;
    ui.label(RichText::new(tf("line_admin.asks_title", &[("n", &of)])).size(theme.font_size_body).color(theme.text_primary()));
    for ask in first {
        let name = match ask["name"].as_str() {
            None | Some("") => t("line_admin.ask_nameless"),
            Some(name) => name,
        };
        let found = ask["found"].as_str().unwrap_or("");
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(name).size(theme.font_size_body).strong().color(theme.text_primary()));
            ui.label(RichText::new(time_ago(ask["at"].as_i64().unwrap_or(0) * 1000)).size(theme.font_size_small).color(theme.text_muted()));
            ui.label(RichText::new(found).size(theme.font_size_body).color(theme.text_secondary()));
            for (action, label, hint) in [("line.let_in", "line_admin.ask_let_in", "line_admin.ask_let_in_hint"), ("line.ask_away", "line_admin.ask_away", "line_admin.ask_away_hint")] {
                if Button::secondary(t(label)).hint(hint).show(ui, theme) {
                    pressed = Some((action, json!({ "who": ask["who"] })));
                }
            }
        });
    }
    if of > first.len() as u64 {
        widgets::body_hint(ui, theme, &tf("line_admin.asks_more", &[("n", &(of - first.len() as u64))]));
    }
    ui.add_space(theme.spacing_xs);
    pressed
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
        let sends: Vec<&str> = NUMBERS.iter().chain(&SWITCHES).map(|(f, _, _)| *f).collect();
        assert_eq!(takes, sends);
        let reads: Vec<&str> = crate::relay::admin::world_line::NUMBERS.into_iter().chain(crate::relay::admin::world_line::SWITCHES).collect();
        assert_eq!(reads, sends);
    }

    /// Who asks to be let in and where they found the server: a short answer, the longest it takes, and somebody whose name is gone.
    #[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
    fn snapshot_admin_asks_in() {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64;
        let long = "A friend sent me a video of the ship at sunrise and the gardens in its rings, and under it somebody had written where to go. ".repeat(2);
        let ask = |who: &str, name: Option<&str>, ago: i64, found: &str| json!({ "who": who, "name": name, "at": now - ago, "found": found });
        let asks = json!({ "of": 4, "first": [
            ask("a", Some("Ben"), 120, "A post on X"),
            ask("b", Some("Carla"), 5_400, &long[..crate::gui::world_line::MOST_CHARS]),
            ask("c", None, 90_000, "reddit"),
            ask("d", Some("Dao"), 400_000, "pump.fun"),
        ] });
        crate::gui::ui_snapshots::render_page_png("admin_asks_in", 1000, 420, |ctx, theme, _| {
            theme.apply_to_egui(ctx);
            ctx.root_ui(|root| {
                egui::CentralPanel::default().show(root, |ui| draw_asks(ui, theme, &asks));
            });
        });
    }
}
