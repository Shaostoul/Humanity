//! Server Settings > ADMIN > Flood defense (2026-11-27, docs/design/flood-defense.md, section 7):
//! what the server sees (the attack state, the connections in use, the puzzles asked), the attack
//! switch, the shared limits and each tier's allowance. Every control runs an action of the
//! server's registry (`flood.*`, src/relay/admin/flood.rs); the website's Server settings page has the same
//! panel (web/pages/server-settings-console.js). Every word by key (`flood.*`), every control with its hint.
//!
//! A box left empty keeps the server's number, which the box shows in grey; Save sends only what
//! was typed (the registry's "a field left empty keeps what it has").

use egui::RichText;
use humanity_core::i18n::{t, tf};
use serde_json::{json, Value};

use super::admin_api::{run_action, server_base};
use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::widgets::hint::Hint;
use crate::gui::GuiState;

/// The shared limits, as (settings field, label key, hint key).
pub(crate) const LIMITS: [(&str, &str, &str); 9] = [
    ("reserved_percent", "flood.reserved_percent", "flood.reserved_percent_hint"),
    ("opening_per_address", "flood.opening_per_address", "flood.opening_per_address_hint"),
    ("sign_ins_per_minute_per_address", "flood.sign_ins_per_minute_per_address", "flood.sign_ins_per_minute_per_address_hint"),
    ("known_after_days", "flood.known_after_days", "flood.known_after_days_hint"),
    ("attack_sign_ins_per_minute", "flood.attack_sign_ins_per_minute", "flood.attack_sign_ins_per_minute_hint"),
    ("puzzle_bits", "flood.puzzle_bits", "flood.puzzle_bits_hint"),
    ("puzzle_max_bits", "flood.puzzle_max_bits", "flood.puzzle_max_bits_hint"),
    ("new_accounts_per_hour", "flood.new_accounts_per_hour", "flood.new_accounts_per_hour_hint"),
    ("new_accounts_most_per_hour", "flood.new_accounts_most_per_hour", "flood.new_accounts_most_per_hour_hint"),
];

/// The switch beside them: room for many people behind one address.
pub(crate) const CROWD: &str = "crowd_at_one_address";

/// The tiers an admin sets, as (key, label key). The owner's allowance is no limit, always, and
/// has no row (flood.rs Tier::SETTABLE).
pub(crate) const TIERS: [(&str, &str); 5] = [
    ("new", "flood.tier_new"),
    ("member", "flood.tier_member"),
    ("verified", "flood.tier_verified"),
    ("mod", "flood.tier_mod"),
    ("admin", "flood.tier_admin"),
];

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

/// How many can be connected: what the server found by itself, and the owner's own number in its place. What to send when a
/// button was pressed.
fn room(ui: &mut egui::Ui, theme: &Theme, view: &Value, drafts: &mut std::collections::HashMap<String, String>) -> Option<Value> {
    const BOX: &str = "most";
    let n = |v: &Value| v.as_u64().unwrap_or(0) as usize;
    let words = |v: usize| crate::gui::model_view::load::thousands(v);
    let (fixed, found) = (n(&view["settings"]["connections"]), n(&view["room"]["found"]));
    let by = t(match view["room"]["by"].as_str() {
        Some("memory") => "flood.room_by_memory",
        Some("open_files") => "flood.room_by_open_files",
        _ => "flood.room_by_not_known",
    });
    ui.add_space(theme.spacing_xs);
    ui.label(RichText::new(t("flood.room_title")).size(theme.font_size_body).color(theme.text_primary()).strong()).hint("flood.room_hint");
    let key = if fixed > 0 { "flood.room_fixed" } else { "flood.room_found" };
    let line = tf(key, &[("connected", &words(n(&view["room"]["connected"]))), ("most", &words(fixed)), ("found", &words(found)), ("by", &by)]);
    ui.label(RichText::new(line).size(theme.font_size_small).color(theme.text_secondary()));
    if fixed > found {
        ui.label(RichText::new(t("flood.room_over")).size(theme.font_size_small).color(theme.warning()));
    }
    let mut send = None;
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(t("flood.room_most")).size(theme.font_size_small).color(theme.text_secondary())).hint("flood.room_most_hint");
        number_box(ui, drafts, BOX, &json!(if fixed > 0 { fixed } else { found }), "flood.room_most_hint");
        if widgets::Button::primary(t("flood.room_fix")).hint("flood.room_fix_hint").show(ui, theme) {
            send = Some(typed_numbers(drafts, [(BOX, BOX)])).filter(|typed| typed.get(BOX).is_some());
        }
        if fixed > 0 {
            if widgets::Button::secondary(t("flood.room_let_it")).hint("flood.room_let_it_hint").show(ui, theme) {
                send = Some(json!({ BOX: 0 }));
            }
        } else if widgets::Button::secondary(&tf("flood.room_fix_found", &[("found", &words(found))])).hint("flood.room_fix_found_hint").show(ui, theme) {
            send = Some(json!({ BOX: found }));
        }
    });
    if send.is_some() {
        drafts.remove(BOX);
    }
    send
}

pub(crate) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::subsection_label(ui, theme, t("flood.title"));
    widgets::body_hint(ui, theme, t("flood.intro"));
    ui.add_space(theme.spacing_xs);

    let connected = server_base(state).is_some();
    if !connected {
        widgets::body_hint(ui, theme, t("flood.connect_first"));
        return;
    }
    if state.servers.admin_console.flood.is_none() && state.servers.admin_console.flood_status.1.is_empty() {
        state.servers.admin_console.flood_status = (true, t("flood.loading").to_string());
        run_action(state, "flood.status", json!({}), None);
    }

    let mut to_run: Vec<(&'static str, Value)> = Vec::new();
    let view = state.servers.admin_console.flood.clone().unwrap_or(Value::Null);
    if !view.is_null() {
        let a = &view["attack"];
        let line = if a["on"] == true {
            tf("flood.on", &[("bits", &a["puzzle_bits"].as_u64().unwrap_or(0))])
        } else {
            t("flood.off").to_string()
        };
        let colour = if a["on"] == true { theme.warning() } else { theme.text_secondary() };
        ui.label(RichText::new(line).size(theme.font_size_body).color(colour).strong());
        // The server's own sentence for why (its words, like every relay notice).
        let because = a.get("why").and_then(Value::as_str).unwrap_or_default().to_string();
        ui.label(RichText::new(because).size(theme.font_size_small).color(theme.text_muted()));
        let s = &view["slots"];
        let n = |v: &Value| v.as_u64().unwrap_or(0);
        ui.label(
            RichText::new(tf(
                "flood.slots",
                &[("newcomers", &n(&s["newcomers"])), ("known", &n(&s["known"])), ("opening", &n(&s["opening"])), ("max", &n(&s["max"])), ("reserved", &n(&s["reserved"]))],
            ))
            .size(theme.font_size_small)
            .color(theme.text_secondary()),
        );
        let c = &view["counts"];
        ui.label(
            RichText::new(tf(
                "flood.counts",
                &[
                    ("asked", &n(&c["puzzles_asked"])),
                    ("answered", &n(&c["puzzles_answered"])),
                    ("refused", &n(&c["puzzles_refused"])),
                    ("no_room", &n(&c["refused_no_room"])),
                    ("held", &n(&c["messages_held"])),
                ],
            ))
            .size(theme.font_size_small)
            .color(theme.text_secondary()),
        );

        if let Some(inputs) = room(ui, theme, &view, &mut state.servers.admin_console.flood_drafts) {
            to_run.push(("flood.connections", inputs));
        }

        // The attack switch.
        ui.add_space(theme.spacing_xs);
        let current = view["settings"]["attack"].as_str().unwrap_or("auto").to_string();
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(t("flood.switch_label")).size(theme.font_size_small).color(theme.text_secondary()));
            for (key, label, hint) in [("auto", "flood.switch_auto", "flood.switch_auto_hint"), ("on", "flood.switch_on", "flood.switch_on_hint"), ("off", "flood.switch_off", "flood.switch_off_hint")] {
                let chosen = current == key;
                let b = if chosen { widgets::Button::primary(t(label)).hint(hint) } else { widgets::Button::secondary(t(label)).hint(hint) };
                if b.show(ui, theme) && !chosen {
                    to_run.push(("flood.attack", json!({ "switch": key })));
                }
            }
        });

        // The shared limits.
        ui.add_space(theme.spacing_xs);
        ui.label(RichText::new(t("flood.limits_title")).size(theme.font_size_body).color(theme.text_primary()).strong());
        widgets::body_hint(ui, theme, t("flood.limits_hint"));
        let settings = view["settings"].clone();
        let was = settings[CROWD] == true;
        let mut crowd = was;
        widgets::with_hint(ui, "flood.crowd_at_one_address_hint", |ui| widgets::toggle(ui, theme, t("flood.crowd_at_one_address"), &mut crowd));
        if crowd != was {
            to_run.push(("flood.limits", json!({ CROWD: crowd })));
        }
        egui::Grid::new("flood_limits").num_columns(2).spacing([theme.spacing_sm, theme.spacing_xs]).show(ui, |ui| {
            for (field, label, hint) in LIMITS {
                ui.label(RichText::new(t(label)).size(theme.font_size_small).color(theme.text_secondary())).hint(hint);
                number_box(ui, &mut state.servers.admin_console.flood_drafts, field, &settings[field], hint);
                ui.end_row();
            }
        });
        if widgets::Button::primary(t("flood.save_limits")).hint("flood.save_limits_hint").show(ui, theme) {
            let inputs = typed_numbers(&state.servers.admin_console.flood_drafts, LIMITS.iter().map(|(f, _, _)| (*f, *f)));
            to_run.push(("flood.limits", inputs));
            for (f, _, _) in LIMITS {
                state.servers.admin_console.flood_drafts.remove(f);
            }
        }

        // Each tier's allowance.
        ui.add_space(theme.spacing_xs);
        ui.label(RichText::new(t("flood.allowances_title")).size(theme.font_size_body).color(theme.text_primary()).strong());
        widgets::body_hint(ui, theme, t("flood.allowances_intro"));
        egui::Grid::new("flood_allowances").num_columns(4).spacing([theme.spacing_sm, theme.spacing_xs]).show(ui, |ui| {
            ui.label("");
            ui.label(RichText::new(t("flood.col_sign_ins")).size(theme.font_size_small).color(theme.text_secondary())).hint("flood.sign_ins_hint");
            ui.label(RichText::new(t("flood.col_messages")).size(theme.font_size_small).color(theme.text_secondary())).hint("flood.messages_hint");
            ui.label("");
            ui.end_row();
            for (tier, label) in TIERS {
                let now = &settings["allowances"][tier];
                ui.label(RichText::new(t(label)).size(theme.font_size_small).color(theme.text_primary()));
                let sign_key = format!("{tier}.sign_ins_per_minute");
                let msg_key = format!("{tier}.messages_per_minute");
                number_box(ui, &mut state.servers.admin_console.flood_drafts, &sign_key, &now["sign_ins_per_minute"], "flood.sign_ins_hint");
                number_box(ui, &mut state.servers.admin_console.flood_drafts, &msg_key, &now["messages_per_minute"], "flood.messages_hint");
                if widgets::Button::secondary(t("flood.save_tier")).hint("flood.save_tier_hint").show(ui, theme) {
                    let mut inputs = typed_numbers(&state.servers.admin_console.flood_drafts, [(sign_key.as_str(), "sign_ins_per_minute"), (msg_key.as_str(), "messages_per_minute")]);
                    inputs["tier"] = json!(tier);
                    to_run.push(("flood.allowance", inputs));
                    state.servers.admin_console.flood_drafts.remove(&sign_key);
                    state.servers.admin_console.flood_drafts.remove(&msg_key);
                }
                ui.end_row();
            }
        });
    }

    for (action, inputs) in to_run {
        run_action(state, action, inputs, None);
    }
    let (ok, words) = state.servers.admin_console.flood_status.clone();
    if !words.is_empty() {
        ui.label(RichText::new(words).size(theme.font_size_small).color(if ok { theme.text_muted() } else { theme.danger() }));
    }
    if widgets::Button::secondary(t("flood.refresh")).hint("flood.refresh_hint").show(ui, theme) {
        run_action(state, "flood.status", json!({}), None);
    }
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
        let sent = typed_numbers(&d, LIMITS.iter().map(|(f, _, _)| (*f, *f)));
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
        for (f, _, _) in LIMITS {
            assert!(limits.contains(&f.to_string()), "flood.limits takes {f}");
        }
        assert!(limits.contains(&CROWD.to_string()), "flood.limits takes the switch {CROWD}");
        assert_eq!(names("flood.connections"), ["most"]);
        let allowance = names("flood.allowance");
        for f in ["tier", "sign_ins_per_minute", "messages_per_minute"] {
            assert!(allowance.contains(&f.to_string()), "flood.allowance takes {f}");
        }
        let tiers = reg.actions.iter().find(|a| a.id == "flood.allowance").unwrap().inputs.iter().find(|i| i.name == "tier").unwrap().choices.clone();
        assert_eq!(tiers, TIERS.iter().map(|(k, _)| k.to_string()).collect::<Vec<_>>());
    }
}
