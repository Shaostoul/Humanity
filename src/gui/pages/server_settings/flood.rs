//! The protection against attacks (2026-11-27, docs/design/flood-defense.md, section 7): a crowd of strangers at
//! once. Whether it wakes up by itself is a line of Server settings > Security ([`choice`]); how many can be connected
//! ([`room`]), its exact numbers and what was counted stand under "For experts" there ([`draw_more`]). Every control runs an action
//! of the server's registry (`flood.*`, src/relay/admin/flood.rs); the website's Server settings page has the same
//! (web/pages/server-settings-console.js).

use egui::RichText;
use humanity_core::i18n::{t, t_dyn, tf};
use serde_json::{json, Value};

use super::admin_api::{run_action, server_base};
use super::numbers::{self, Number};
use super::{doing, security};
use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::widgets::hint::Hint;
use crate::gui::GuiState;

/// The most connections, in place of what the server finds by itself (0).
pub(crate) const MOST: [Number; 1] = [Number { field: "most", label: "flood.room_most", hint: "flood.room_most_hint", unit: "numbers.connections", zero: "numbers.server_decides" }];

/// The shared limits.
pub(crate) const LIMITS: [Number; 9] = [
    Number { field: "reserved_percent", label: "flood.reserved_percent", hint: "flood.reserved_percent_hint", unit: "numbers.percent_places", zero: "numbers.none" },
    Number { field: "opening_per_address", label: "flood.opening_per_address", hint: "flood.opening_per_address_hint", unit: "numbers.at_once", zero: "" },
    Number { field: "sign_ins_per_minute_per_address", label: "flood.sign_ins_per_minute_per_address", hint: "flood.sign_ins_per_minute_per_address_hint", unit: "numbers.a_minute", zero: "" },
    Number { field: "known_after_days", label: "flood.known_after_days", hint: "flood.known_after_days_hint", unit: "numbers.days", zero: "numbers.role_only" },
    Number { field: "attack_sign_ins_per_minute", label: "flood.attack_sign_ins_per_minute", hint: "flood.attack_sign_ins_per_minute_hint", unit: "numbers.a_minute", zero: "" },
    Number { field: "puzzle_bits", label: "flood.puzzle_bits", hint: "flood.puzzle_bits_hint", unit: "numbers.of_16", zero: "" },
    Number { field: "puzzle_max_bits", label: "flood.puzzle_max_bits", hint: "flood.puzzle_max_bits_hint", unit: "numbers.of_16", zero: "" },
    Number { field: "new_accounts_per_hour", label: "flood.new_accounts_per_hour", hint: "flood.new_accounts_per_hour_hint", unit: "numbers.an_hour", zero: "numbers.none" },
    Number { field: "new_accounts_most_per_hour", label: "flood.new_accounts_most_per_hour", hint: "flood.new_accounts_most_per_hour_hint", unit: "numbers.an_hour", zero: "" },
];

/// What one person of a role may do in a minute.
pub(crate) const ALLOWANCE: [Number; 2] = [
    Number { field: "sign_ins_per_minute", label: "flood.col_sign_ins", hint: "flood.sign_ins_hint", unit: "numbers.a_minute", zero: "numbers.no_limit" },
    Number { field: "messages_per_minute", label: "flood.col_messages", hint: "flood.messages_hint", unit: "numbers.a_minute", zero: "numbers.no_limit" },
];

/// The switch beside them: room for many people behind one address. Then its name, its hint, and what it means on and off.
pub(crate) const CROWD: &str = "crowd_at_one_address";
const CROWD_WORDS: [&str; 4] = ["flood.crowd_at_one_address", "flood.crowd_at_one_address_hint", "flood.crowd_at_one_address_on", "flood.crowd_at_one_address_off"];

/// The tiers an admin sets, as (key, label key). The owner's allowance is no limit, always, and
/// has no row (flood.rs Tier::SETTABLE).
pub(crate) const TIERS: [(&str, &str); 5] = [
    ("new", "flood.tier_new"),
    ("member", "flood.tier_member"),
    ("verified", "flood.tier_verified"),
    ("mod", "flood.tier_mod"),
    ("admin", "flood.tier_admin"),
];

/// The protection's choices: the switch's value, then the keys of its name and its hint.
const PUZZLE: [(&str, &str, &str); 3] = [("auto", "flood.switch_auto", "flood.switch_auto_hint"), ("on", "flood.switch_on", "flood.switch_on_hint"), ("off", "flood.switch_off", "flood.switch_off_hint")];

/// The inputs a Save sends: each typed box that holds a whole number, by its name; nothing else.
pub(crate) fn typed_numbers<'a>(drafts: &std::collections::HashMap<String, String>, names: impl IntoIterator<Item = (&'a str, &'a str)>) -> Value {
    let mut out = serde_json::Map::new();
    for (draft_key, input_name) in names {
        if let Some(n) = drafts.get(draft_key).and_then(|t| t.trim().parse::<i64>().ok()) {
            out.insert(input_name.to_string(), json!(n));
        }
    }
    Value::Object(out)
}

/// One number box: what was typed, the server's number shown in grey when nothing was.
pub(crate) fn number_box(ui: &mut egui::Ui, drafts: &mut std::collections::HashMap<String, String>, key: &str, now: &Value, hint_key: &'static str) {
    let text = drafts.entry(key.to_string()).or_default();
    let shown = now.as_u64().map(|n| n.to_string()).unwrap_or_default();
    ui.add(egui::TextEdit::singleline(text).desired_width(70.0).hint_text(shown)).hint(hint_key);
}

/// What the server says of it, asked for when nobody has; None, and why, until it is here.
fn view(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) -> Option<Value> {
    if server_base(state).is_none() {
        widgets::body_hint(ui, theme, t("flood.connect_first"));
        return None;
    }
    if state.servers.admin_console.flood.is_none() && state.servers.admin_console.flood_status.1.is_empty() {
        state.servers.admin_console.flood_status = (true, t("flood.loading").to_string());
        run_action(state, "flood.status", json!({}), None);
    }
    state.servers.admin_console.flood.clone()
}

/// Whether it wakes up by itself, is always awake, or never: in its line of Security.
pub(super) fn choice(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let Some(view) = &state.servers.admin_console.flood else { return };
    let chosen = PUZZLE.iter().position(|(value, ..)| view["settings"]["attack"] == *value).unwrap_or(0);
    let pressed = security::pills(ui, theme, chosen, PUZZLE.map(|(_, name, _)| name), PUZZLE.map(|(.., hint)| hint));
    if let Some(i) = pressed.filter(|_| !doing::waits(state, "flood.attack")) {
        let (value, name, _) = PUZZLE[i];
        doing::run(state, "flood.attack", json!({ "switch": value }), move |_| tf("server_settings.security.attacks.set", &[("how", &t_dyn(name))]));
    }
}

/// How many can be connected: what the server found by itself, and the owner's own number in its place.
fn room(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, view: &Value) {
    let n = |v: &Value| v.as_u64().unwrap_or(0) as usize;
    let words = crate::gui::model_view::load::thousands;
    let (fixed, found) = (n(&view["settings"]["connections"]), n(&view["room"]["found"]));
    let by = t(match view["room"]["by"].as_str() {
        Some("memory") => "flood.room_by_memory",
        Some("open_files") => "flood.room_by_open_files",
        _ => "flood.room_by_not_known",
    });
    widgets::subsection_label(ui, theme, t("flood.room_title"));
    let key = if fixed > 0 { "flood.room_fixed" } else { "flood.room_found" };
    widgets::body_hint(ui, theme, &tf(key, &[("connected", &words(n(&view["room"]["connected"]))), ("most", &words(fixed)), ("found", &words(found)), ("by", &by)]));
    if fixed > found {
        ui.add(egui::Label::new(RichText::new(t("flood.room_over")).size(theme.font_size_body).color(theme.warning())).wrap());
    }
    ui.add_space(theme.spacing_xs);
    numbers::form(ui, theme, state, "flood.connections", json!({}), &json!({ "most": fixed }), &MOST);
}

/// For experts: how many can be connected, the shared limits, what each role may do in a minute, and what was counted.
pub(crate) fn draw_more(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let Some(view) = view(ui, theme, state) else { return };
    room(ui, theme, state, &view);
    ui.add_space(theme.spacing_lg);
    let settings = &view["settings"];
    widgets::subsection_label(ui, theme, t("flood.limits_title"));
    widgets::body_hint(ui, theme, t("flood.intro"));
    ui.add_space(theme.spacing_xs);
    // Why it is awake, in the server's own sentence (its words, like every relay notice).
    let attack = &view["attack"];
    if let Some(why) = attack["why"].as_str().filter(|why| !why.is_empty() && attack["on"] == true) {
        widgets::body_hint(ui, theme, why);
    }
    let s = |name: &str| view["slots"][name].as_u64().unwrap_or(0);
    let room = [("newcomers", s("newcomers")), ("known", s("known")), ("opening", s("opening")), ("max", s("max")), ("reserved", s("reserved"))];
    widgets::body_hint(ui, theme, &tf("flood.slots", &room.each_ref().map(|(name, n)| (*name, n as &dyn std::fmt::Display))));
    let n = |name: &str| view["counts"][name].as_u64().unwrap_or(0);
    widgets::body_hint(
        ui,
        theme,
        &tf(
            "flood.counts",
            &[("asked", &n("puzzles_asked")), ("answered", &n("puzzles_answered")), ("refused", &n("puzzles_refused")), ("no_room", &n("refused_no_room")), ("held", &n("messages_held"))],
        ),
    );
    ui.add_space(theme.spacing_sm);
    let crowd = settings[CROWD] == true;
    if numbers::switch(ui, theme, CROWD_WORDS, crowd) {
        run_action(state, "flood.limits", json!({ CROWD: !crowd }), None);
    }
    numbers::form(ui, theme, state, "flood.limits", json!({}), settings, &LIMITS);
    ui.add_space(theme.spacing_lg);
    widgets::subsection_label(ui, theme, t("flood.allowances_title"));
    widgets::body_hint(ui, theme, t("flood.allowances_intro"));
    ui.add_space(theme.spacing_xs);
    let at = state.servers.admin_console.flood_tier.min(TIERS.len() - 1);
    let names = TIERS.map(|(_, name)| t(name).to_string());
    if let Some(i) = ui.horizontal_wrapped(|ui| widgets::cover_tile::choice_pills(ui, theme, &names, at, &[t("flood.tier_hint"); 5])).inner {
        state.servers.admin_console.flood_tier = i;
    }
    ui.add_space(theme.spacing_sm);
    let tier = TIERS[at].0;
    numbers::form(ui, theme, state, "flood.allowance", json!({ "tier": tier }), &settings["allowances"][tier], &ALLOWANCE);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A Save sends only the boxes typed with a whole number, under the registry's input names.
    /// Seen red 2026-11-27 with typed_numbers sending every box (an empty one as 0): "an empty box
    /// keeps the server's number".
    #[test]
    fn a_save_sends_only_what_was_typed() {
        let mut d = std::collections::HashMap::new();
        d.insert("reserved_percent".to_string(), " 25 ".to_string());
        d.insert("opening_per_address".to_string(), String::new());
        d.insert("puzzle_bits".to_string(), "lots".to_string());
        let sent = typed_numbers(&d, LIMITS.iter().map(|n| (n.field, n.field)));
        assert_eq!(sent, json!({ "reserved_percent": 25 }), "an empty box keeps the server's number");
        d.insert("mod.messages_per_minute".to_string(), "0".to_string());
        let sent = typed_numbers(&d, [("mod.sign_ins_per_minute", "sign_ins_per_minute"), ("mod.messages_per_minute", "messages_per_minute")]);
        assert_eq!(sent, json!({ "messages_per_minute": 0 }), "0 is a number (no limit), not an empty box");
    }

    /// Every input the panel sends is one the registry's entry takes, so the server never refuses a
    /// save for an unknown field.
    #[test]
    fn the_panel_sends_only_inputs_the_registry_takes() {
        let reg: crate::relay::admin::Registry = serde_json::from_str(crate::relay::admin::REGISTRY_JSON).unwrap();
        let names = |id: &str| -> Vec<String> { reg.actions.iter().find(|a| a.id == id).map(|a| a.inputs.iter().map(|i| i.name.clone()).collect()).unwrap_or_default() };
        let limits = names("flood.limits");
        for n in LIMITS {
            assert!(limits.contains(&n.field.to_string()), "flood.limits takes {}", n.field);
        }
        assert!(limits.contains(&CROWD.to_string()), "flood.limits takes the switch {CROWD}");
        assert_eq!(names("flood.connections"), MOST.map(|n| n.field));
        let allowance = names("flood.allowance");
        for f in ["tier"].into_iter().chain(ALLOWANCE.map(|n| n.field)) {
            assert!(allowance.contains(&f.to_string()), "flood.allowance takes {f}");
        }
        let tiers = reg.actions.iter().find(|a| a.id == "flood.allowance").unwrap().inputs.iter().find(|i| i.name == "tier").unwrap().choices.clone();
        assert_eq!(tiers, TIERS.iter().map(|(k, _)| k.to_string()).collect::<Vec<_>>());
    }
}
