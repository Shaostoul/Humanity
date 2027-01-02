//! Server Settings > Waiting line (2026-12-23, docs/design/flood-defense.md section 15): how many people may be
//! in the shared world at once and what that costs, and who goes first; under "For experts", how long a turn, a
//! place and quiet last. Runs the registry's `line.*` actions (src/relay/admin/world_line.rs); the website's Server
//! settings page has the same panel (web/pages/server-settings-console.js).

use egui::RichText;
use humanity_core::i18n::{t, tf};
use serde_json::{json, Value};

use super::admin_api::{run_action, server_base, time_ago};
use super::numbers::{self, Number};
use super::security;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Button, Hint as _};
use crate::gui::GuiState;

/// How many people at once.
pub(crate) const PEOPLE: [Number; 1] = [Number { field: "people", label: "line_admin.people", hint: "line_admin.people_hint", unit: "numbers.people", zero: "numbers.no_limit" }];

/// What only an expert touches.
pub(crate) const MORE: [Number; 9] = [
    Number { field: "visitors_share_percent", label: "line_admin.visitors_share_percent", hint: "line_admin.visitors_share_percent_hint", unit: "numbers.percent_places", zero: "" },
    Number { field: "sent_out_minutes", label: "line_admin.sent_out_minutes", hint: "line_admin.sent_out_minutes_hint", unit: "numbers.minutes", zero: "" },
    Number { field: "address_share_percent", label: "line_admin.address_share_percent", hint: "line_admin.address_share_percent_hint", unit: "numbers.percent_places", zero: "" },
    Number { field: "friends_share_percent", label: "line_admin.friends_share_percent", hint: "line_admin.friends_share_percent_hint", unit: "numbers.percent_places", zero: "numbers.none" },
    Number { field: "turn_seconds", label: "line_admin.turn_seconds", hint: "line_admin.turn_seconds_hint", unit: "numbers.seconds", zero: "" },
    Number { field: "kept_minutes", label: "line_admin.kept_minutes", hint: "line_admin.kept_minutes_hint", unit: "numbers.minutes", zero: "" },
    Number { field: "app_minutes", label: "line_admin.app_minutes", hint: "line_admin.app_minutes_hint", unit: "numbers.minutes", zero: "" },
    Number { field: "idle_minutes_in_line", label: "line_admin.idle_minutes_in_line", hint: "line_admin.idle_minutes_in_line_hint", unit: "numbers.minutes", zero: "numbers.never" },
    Number { field: "idle_minutes_always", label: "line_admin.idle_minutes_always", hint: "line_admin.idle_minutes_always_hint", unit: "numbers.minutes", zero: "numbers.never" },
];

/// The switches: the rule's name, then the keys of its name, its hint, and what it means on and off.
pub(crate) const SWITCHES: [(&str, [&str; 4]); 2] = [
    ("staff_go_ahead", ["line_admin.staff_go_ahead", "line_admin.staff_go_ahead_hint", "line_admin.staff_go_ahead_on", "line_admin.staff_go_ahead_off"]),
    ("members_go_ahead", ["line_admin.members_go_ahead", "line_admin.members_go_ahead_hint", "line_admin.members_go_ahead_on", "line_admin.members_go_ahead_off"]),
];

/// Who may enter (relay/world_line.rs `Who`): the rule's word, then the keys of its name and of what it means.
pub(crate) const WHO: [(&str, &str, &str); 4] = [
    ("verified", "line_admin.who_verified", "line_admin.who_verified_is"),
    ("visitors", "line_admin.who_visitors", "line_admin.who_visitors_is"),
    ("everybody", "line_admin.who_everybody", "line_admin.who_everybody_is"),
    ("nobody", "line_admin.who_nobody", "line_admin.who_nobody_is"),
];

/// The choice, and under it what the one that holds now means. What was pressed.
fn draw_who(ui: &mut egui::Ui, theme: &Theme, rules: &Value) -> Option<&'static str> {
    let now = WHO.iter().position(|(who, ..)| rules["who"] == *who)?;
    ui.label(RichText::new(t("line_admin.who")).size(theme.font_size_body).strong().color(theme.text_primary())).hint("line_admin.who_hint");
    let pressed = security::pills(ui, theme, now, WHO.map(|(_, name, _)| name), WHO.map(|(.., is)| is));
    widgets::body_hint(ui, theme, t(WHO[now].2));
    ui.add_space(theme.spacing_md);
    pressed.map(|i| WHO[i].0)
}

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
        if let Some(version) = view["other_ship"].as_str() {
            ui.add(egui::Label::new(RichText::new(tf("line_admin.other_ship", &[("version", &version)])).size(theme.font_size_body).color(theme.warning())).wrap());
            ui.add_space(theme.spacing_sm);
        }
        let n = |name: &str| view[name].as_u64().unwrap_or(0);
        ui.add(egui::Label::new(RichText::new(tf("line_admin.now", &[("inside", &n("in_world")), ("waiting", &n("waiting"))])).size(theme.font_size_body).color(theme.text_primary())).wrap());
        if n("visitors") > 0 {
            widgets::body_hint(ui, theme, &tf("line_admin.visitors_now", &[("n", &n("visitors"))]));
        }
        if n("getting_app") > 0 {
            widgets::body_hint(ui, theme, &tf("line_admin.getting_app", &[("people", &n("getting_app"))]));
        }
        if view["full"] == true {
            widgets::body_hint(ui, theme, t("line_admin.room_full"));
        } else if let Some(people) = view["room_now"].as_u64() {
            widgets::body_hint(ui, theme, &tf("line_admin.room", &[("people", &people)]));
        }
        if let Some(people) = view["people_now"].as_u64() {
            widgets::body_hint(ui, theme, &tf("line_admin.traffic_fewer", &[("people", &people)]));
        }
        ui.add_space(theme.spacing_md);
        if let Some(who) = draw_who(ui, theme, &view["rules"]) {
            run_action(state, "line.set", json!({ "who": who }), None);
        }
        if ["verified", "visitors"].iter().any(|who| view["rules"]["who"] == *who) {
            if let Some((action, who)) = draw_asks(ui, theme, &view["asks"]) {
                run_action(state, action, who, None);
            }
        }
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
        let sends: std::collections::BTreeSet<&str> = PEOPLE.iter().chain(&MORE).map(|n| n.field).chain(SWITCHES.map(|(f, _)| f)).chain(["who"]).collect();
        assert_eq!(takes.iter().map(String::as_str).collect::<std::collections::BTreeSet<_>>(), sends);
        let reads: std::collections::BTreeSet<&str> = crate::relay::admin::world_line::NUMBERS.into_iter().chain(crate::relay::admin::world_line::SWITCHES).chain(["who"]).collect();
        assert_eq!(reads, sends);
        // And every choice is one the rule knows.
        for (who, ..) in WHO {
            assert!(serde_json::from_value::<crate::relay::world_line::Who>(json!(who)).is_ok(), "{who}");
        }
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
